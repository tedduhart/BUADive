//! Runs a speech model over recordings, to compare models and microphone settings with the user's voice.
use crate::TranscribeEngine;
use anyhow::Result;
use buadive_core::VoiceConfig;
use std::{collections::VecDeque, time::{Duration, Instant}};

/// What the model in `cfg` hears in each recording, and the milliseconds that a typical one took.
/// Loads the model for this call only.
pub fn transcribe_all(cfg: &VoiceConfig, recordings: &[&[f32]], mut heard_one: impl FnMut()) -> Result<(Vec<String>, u64)> {
    let mut engine = TranscribeEngine::load_for_voice(cfg)?;
    let (mut texts, mut times) = (Vec::new(), Vec::new());
    for recording in recordings {
        let began = Instant::now();
        texts.push(engine.hear(recording)?.trim().to_owned());
        times.push(began.elapsed().as_millis() as u64);
        heard_one();
    }
    times.sort_unstable();
    Ok((texts, times.get(times.len() / 2).copied().unwrap_or(0)))
}

/// How a recording sounds, in decibels below full scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sound {
    pub voice: f32,
    pub noise: f32,
    /// The highest frequency that the voice still reaches, in hertz. A phone line stops near 3,400.
    pub reach: u32,
}

pub fn sound(pcm: &[f32]) -> Sound {
    let db = |power: f32| 10. * power.max(1e-10).log10();
    let mut frames: Vec<(f32, &[f32])> = pcm.chunks_exact(512).map(|f| (f.iter().map(|s| s * s).sum::<f32>() / 512., f)).collect();
    frames.sort_by(|a, b| a.0.total_cmp(&b.0));
    let at = |part: f32| frames.get(((frames.len() as f32 * part) as usize).min(frames.len().saturating_sub(1))).map_or(0., |f| f.0);
    // Energy near each frequency in the loudest quarter, by Goertzel's method.
    let loud = &frames[frames.len() - frames.len() / 4..];
    let energy = |hz: u32| -> f32 {
        let k = 2. * (std::f32::consts::TAU * hz as f32 / 16_000.).cos();
        loud.iter().map(|(_, frame)| {
            let (mut a, mut b) = (0f32, 0f32);
            for (i, s) in frame.iter().enumerate() {
                let window = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 511.).cos();
                (a, b) = (s * window + k * a - b, a);
            }
            a * a + b * b - k * a * b
        }).sum()
    };
    let bands: Vec<(u32, f32)> = (1..=15).map(|n| (n * 500, [0, 100, 200, 300, 400].map(|o| energy(n * 500 - 200 + o)).iter().sum())).collect();
    let most = bands.iter().map(|b| b.1).fold(0., f32::max);
    let reach = bands.iter().rev().find(|b| b.1 > most * 1e-5).map_or(0, |b| b.0);
    Sound { voice: db(at(0.9)), noise: db(at(0.1)), reach }
}

#[test]
fn a_recording_tells_how_loud_noisy_and_dull_it_is() {
    let tone = |hz: f32, level: f32| move |i: usize| level * (std::f32::consts::TAU * hz * i as f32 / 16_000.).sin();
    let quiet = tone(200., 0.001);
    let make = |high: bool| -> Vec<f32> {
        let voice = (tone(300., 0.1), tone(6_000., 0.02));
        (0..32_000).map(|i| quiet(i) + if (8_000..24_000).contains(&i) { voice.0(i) + if high { voice.1(i) } else { 0. } } else { 0. }).collect()
    };
    let clear = sound(&make(true));
    assert!((clear.voice + 23.).abs() < 1. && (clear.noise + 63.).abs() < 1. && clear.reach == 6_000, "{clear:?}");
    assert!(sound(&make(false)).reach <= 1_000);
    assert_eq!(sound(&[]).reach, 0);
}

/// A time as a number of 16 kHz samples.
pub(crate) fn samples(time: Duration) -> i64 {
    (time.as_secs_f64() * 16_000.) as i64
}

/// The last half minute of a second microphone stream, found again by time.
#[derive(Default)]
pub(crate) struct SideRecording {
    kept: VecDeque<f32>,
    /// The time right after the last sample, once there is one.
    end: Option<i64>,
}

impl SideRecording {
    const KEEP: usize = 480_000;
    /// Both streams start and lag a little differently, so take some more on each side.
    const MARGIN: i64 = 5_600;

    /// `now` places the first chunk. From then on the samples count the time themselves, because
    /// they arrive in bursts while a sentence is being decoded.
    pub(crate) fn push(&mut self, chunk: &[f32], now: i64) {
        self.end = Some(self.end.map_or(now, |end| end + chunk.len() as i64));
        self.kept.extend(chunk);
        let extra = self.kept.len().saturating_sub(Self::KEEP);
        self.kept.drain(..extra);
    }

    pub(crate) fn between(&self, from: i64, to: i64) -> Option<Vec<f32>> {
        let first = self.end? - self.kept.len() as i64;
        let place = |time: i64| (time - first).clamp(0, self.kept.len() as i64) as usize;
        let (from, to) = (place(from - Self::MARGIN), place(to + Self::MARGIN));
        (to > from).then(|| self.kept.range(from..to).copied().collect())
    }
}

#[test]
fn the_other_microphone_is_cut_at_the_same_time() {
    let mut side = SideRecording::default();
    assert!(side.between(0, 100).is_none());
    // The value of each sample is its own time. The first chunk ends at 1,000.
    let mut time = 840;
    for burst in [1, 700, 2] {
        for _ in 0..burst {
            let chunk: Vec<f32> = (time..time + 160).map(|t| t as f32).collect();
            time += 160;
            // Bursts arrive late, which must not move them.
            side.push(&chunk, if time == 1_000 { 1_000 } else { 999_999 });
        }
    }
    let cut = side.between(50_000, 60_000).unwrap();
    assert_eq!((cut[0], cut.len()), (50_000. - 5_600., 10_000 + 2 * 5_600));
    assert_eq!(side.between(0, 900).unwrap()[0], 840.);
    assert!(side.between(900_000, 910_000).is_none());
}

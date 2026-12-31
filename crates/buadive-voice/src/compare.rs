//! Runs a speech model over recordings, to compare models with the user's own voice.
use crate::TranscribeEngine;
use anyhow::Result;
use buadive_core::VoiceConfig;
use std::time::Instant;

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

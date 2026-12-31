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

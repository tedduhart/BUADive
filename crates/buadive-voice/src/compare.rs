//! Runs a speech model over recordings, to compare models with the user's own voice.
use crate::TranscribeEngine;
use anyhow::Result;
use buadive_core::{calibration::Take, VoiceConfig};
use std::time::Instant;

/// What the model in `cfg` hears in each recording, and the milliseconds that a typical one took.
/// Loads the model for this call only.
pub fn transcribe_all(cfg: &VoiceConfig, takes: &[Take], mut heard_one: impl FnMut()) -> Result<(Vec<String>, u64)> {
    let mut engine = TranscribeEngine::load_for_voice(cfg)?;
    let (mut texts, mut times) = (Vec::new(), Vec::new());
    for take in takes {
        let began = Instant::now();
        texts.push(engine.hear(&take.pcm)?.trim().to_owned());
        times.push(began.elapsed().as_millis() as u64);
        heard_one();
    }
    times.sort_unstable();
    Ok((texts, times.get(times.len() / 2).copied().unwrap_or(0)))
}

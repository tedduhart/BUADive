//! A few sentences of the user that the speech model hears right before a new one.
//!
//! A short command gives the model little to go by, so it writes what people usually say: "A ver qué
//! pasa" for "Abre WhatsApp". After hearing the same voice say "Abre Chrome, abre Final Cut", it
//! expects another command and other names. The text of the examples is then removed from the result.
use anyhow::{ensure, Context, Result};
use buadive_core::spanish::fold;
use std::path::{Path, PathBuf};

const RATE: usize = 16_000;
/// Silence between two sentences.
const PAUSE: usize = RATE / 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Examples {
    /// What is said in them, in order.
    pub says: Vec<String>,
    pcm: Vec<f32>,
}

fn words(text: &str) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if !c.is_alphanumeric() { continue; }
        match out.last_mut() {
            Some((word, last)) if *last == at => { word.push(c); *last = end; }
            _ => out.push((c.to_string(), end)),
        }
    }
    out.into_iter().map(|(word, end)| (fold(&word), end)).collect()
}

/// The part with speech, and a little around it.
fn speech(pcm: &[f32], around: usize) -> &[f32] {
    const STEP: usize = 320;
    let level: Vec<f32> = pcm.chunks(STEP).map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let most = level.iter().fold(0f32, |a, b| a.max(*b));
    let loud = |l: &f32| *l > most * 0.04;
    let (Some(first), Some(last)) = (level.iter().position(loud), level.iter().rposition(loud)) else { return pcm };
    &pcm[(first * STEP).saturating_sub(around)..((last + 1) * STEP + around).min(pcm.len())]
}

impl Examples {
    /// `None` without any example.
    pub fn new(takes: &[(&str, &[f32])]) -> Option<Self> {
        let mut pcm = Vec::new();
        for (_, take) in takes {
            pcm.extend_from_slice(speech(take, RATE / 8));
            pcm.resize(pcm.len() + PAUSE, 0.);
        }
        (!takes.is_empty()).then(|| Self { says: takes.iter().map(|t| t.0.to_owned()).collect(), pcm })
    }

    /// The examples followed by `sentence`, ready to be heard as one recording.
    pub fn before(&self, sentence: &[f32]) -> Vec<f32> {
        let mut out = self.pcm.clone();
        out.extend_from_slice(speech(sentence, RATE / 5));
        out.resize(out.len() + PAUSE, 0.);
        out
    }

    /// What follows the examples in `text`. `None` when they can't be told apart from the rest.
    pub fn after(&self, text: &str) -> Option<String> {
        let expected: Vec<String> = self.says.iter().flat_map(|s| words(s)).map(|w| w.0).collect();
        let got = words(text);
        let last = expected.last()?;
        // The model may join or split a word of the examples.
        let from = expected.len().saturating_sub(3);
        let end = (from..(expected.len() + 2).min(got.len())).filter(|i| got[*i].0 == *last)
            .min_by_key(|i| i.abs_diff(expected.len() - 1))?;
        let right = expected.iter().filter(|w| got[..=end].iter().any(|g| g.0 == **w)).count();
        if right * 3 < expected.len() * 2 {
            return None;
        }
        let rest = text[got[end].1..].trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | '!' | '?' | '…' | '»' | '"'));
        let mut chars = rest.chars();
        let first = chars.next()?;
        Some(first.to_uppercase().chain(chars).collect())
    }

    pub fn path() -> PathBuf {
        buadive_core::AppConfig::config_path().with_file_name("my-voice.wav")
    }

    /// Writes the examples to `path` and what they say next to it.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
        std::fs::write(path, wav(&self.pcm))?;
        std::fs::write(path.with_extension("txt"), self.says.join("\n"))?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let file = std::fs::read(path)?;
        ensure!(file.len() > 44 && file.starts_with(b"RIFF") && file.len() < 4_000_000, "not a short recording");
        let pcm = file[44..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_768.).collect();
        let says: Vec<String> = std::fs::read_to_string(path.with_extension("txt")).context("the text of the examples is missing")?
            .lines().filter(|l| !l.trim().is_empty()).map(String::from).collect();
        ensure!(!says.is_empty(), "the examples say nothing");
        Ok(Self { says, pcm })
    }

    pub fn forget(path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("txt"));
    }
}

/// One channel of 16 bit samples at 16 kHz.
pub fn wav(pcm: &[f32]) -> Vec<u8> {
    let size = pcm.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    // PCM, one channel, 16 kHz, 32,000 bytes per second, two bytes per sample.
    for half in [1u16, 1] { out.extend(half.to_le_bytes()); }
    for whole in [16_000u32, 32_000] { out.extend(whole.to_le_bytes()); }
    for half in [2u16, 16] { out.extend(half.to_le_bytes()); }
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(pcm.iter().flat_map(|s| ((s.clamp(-1., 1.) * 32_767.) as i16).to_le_bytes()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn examples() -> Examples {
        let mut take = vec![0.; 16_000];
        take[6_400..9_600].fill(0.5);
        Examples::new(&[("Abre Chrome", &take), ("Abre Final Cut", &take)]).unwrap()
    }

    #[test]
    fn the_examples_are_removed_from_what_was_heard() {
        let e = examples();
        // Transcripts of a real voice.
        for (text, rest) in [
            ("Abre Chrome, abre Final Cut, abre WhatsApp.", "Abre WhatsApp."), ("Abre Chrome, abre Final Cut, abre Final Cut.", "Abre Final Cut."),
            ("Abre Chrome, abre Final Cut, abre Chrome.", "Abre Chrome."), ("Abre Chrome. Abre Final Cut. ¿Qué hora es?", "¿Qué hora es?"),
            ("Abre Chrome, abre Final Cut. Muchas gracias por tu ayuda, nos vemos pronto.", "Muchas gracias por tu ayuda, nos vemos pronto."),
            ("Abre Chrome y abre Final Cut, abre UGN.", "Abre UGN."),
        ] {
            assert_eq!(e.after(text).as_deref(), Some(rest), "{text}");
        }
        for text in ["", "A ver, Ecrón, a ver si hay disfraz.", "Abre Chrome, abre Final Cut.", "Hola.", "Quiero que el cut final sea otro"] {
            assert_eq!(e.after(text), None, "{text}");
        }
    }

    #[test]
    fn the_sound_is_trimmed_joined_and_kept() {
        let e = examples();
        // 0.2 s of speech and an eighth of a second on each side, then the pause. Twice.
        assert_eq!(e.pcm.len(), 2 * (3_200 + 2 * 2_000 + 4_000));
        let mut sentence = vec![0.; 32_000];
        sentence[9_600..12_800].fill(0.3);
        assert_eq!(e.before(&sentence).len(), e.pcm.len() + 3_200 + 2 * 3_200 + 4_000);
        assert_eq!(e.before(&[]).len(), e.pcm.len() + 4_000);
        let path = std::env::temp_dir().join(format!("superdive-examples-{}/my-voice.wav", std::process::id()));
        assert!(Examples::load(&path).is_err());
        e.save(&path).unwrap();
        let back = Examples::load(&path).unwrap();
        assert_eq!((back.says, back.pcm.len()), (e.says, e.pcm.len()));
        assert!((back.pcm[2_100] - 0.5).abs() < 0.001);
        Examples::forget(&path);
        assert!(Examples::load(&path).is_err());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn no_example_is_no_context() {
        assert!(Examples::new(&[]).is_none());
    }
}

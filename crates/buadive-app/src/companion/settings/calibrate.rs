//! "Calibrate my voice": read aloud, compare the installed speech models, learn the names.
use super::super::*;
use buadive_core::{calibration::{self, Goal, Lesson, Step, Take}, heard, shortcuts::Shortcut, words::Word};

#[derive(Clone, PartialEq)]
pub(crate) enum Calibrating {
    No,
    Reading(Step),
    /// Recordings heard so far by all models, out of this many.
    Comparing(usize, usize),
    Done(Report),
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub(crate) struct Row {
    pub model: SpeechModel,
    /// Without the system's call filter.
    pub direct: bool,
    pub score: u32,
    /// Names and words understood, out of this many.
    pub names: (usize, usize),
    /// Percent of the words of whole sentences.
    pub sentences: u32,
    pub ms: u64,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Report {
    /// Best first.
    pub rows: Vec<Row>,
    /// "Heian → HeyGen"
    pub learned: Vec<String>,
    /// What the best one still gets wrong after learning, with what could be learned if the user agrees.
    pub missed: Vec<(String, Option<Lesson>)>,
}

/// Everything behind a report. It stays in memory unless the user saves it.
pub(crate) struct Evidence {
    takes: Vec<Take>,
    heard: Vec<(Row, Vec<String>)>,
}

fn wav(pcm: &[f32]) -> Vec<u8> {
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

impl Evidence {
    /// What each model heard in each recording, for people.
    fn summary(&self, microphone: &str) -> String {
        let mut out = format!("Microphone: {microphone}\n");
        for (row, _) in &self.heard {
            out += &format!("{}% · {} · {} · names {}/{} · sentences {}% · {} ms\n", row.score, row.model.label(),
                if row.direct { "direct" } else { "filtered" }, row.names.0, row.names.1, row.sentences, row.ms);
        }
        for (at, take) in self.takes.iter().enumerate() {
            out += &format!("\n{:02} {}\n", at + 1, take.phrase.say);
            for (name, pcm) in [("filtered", &take.filtered), ("direct", &take.direct)] {
                let Some(pcm) = pcm else { continue };
                let s = buadive_voice::sound(pcm);
                out += &format!("   {name}: {:.1} s · voice {:.0} dB · noise {:.0} dB · up to {} Hz\n", pcm.len() as f32 / 16_000., s.voice, s.noise, s.reach);
            }
            for (row, texts) in &self.heard {
                out += &format!("   {} · {}: {}\n", row.model.label(), if row.direct { "direct" } else { "filtered" }, texts.get(at).map_or("", String::as_str));
            }
        }
        out
    }

    fn save(&self, folder: &std::path::Path, microphone: &str) -> anyhow::Result<std::path::PathBuf> {
        use std::io::Write;
        let path = folder.join("SuperDive-mi-voz.zip");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("resultado.txt", options)?;
        zip.write_all(self.summary(microphone).as_bytes())?;
        for (at, take) in self.takes.iter().enumerate() {
            for (name, pcm) in [("filtro", &take.filtered), ("directo", &take.direct)] {
                let Some(pcm) = pcm else { continue };
                zip.start_file(format!("{:02}-{name}.wav", at + 1), options)?;
                zip.write_all(&wav(pcm))?;
            }
        }
        std::fs::write(&path, zip.finish()?.into_inner())?;
        Ok(path)
    }
}

impl Row {
    fn is_in_use(&self, s: &CompanionState) -> bool {
        self.model == s.speech_model && self.direct == s.cfg_snapshot.voice.raw_microphone
    }
}

/// Models that understand Spanish and can be chosen in Settings.
const MODELS: [SpeechModel; 3] = [SpeechModel::Cohere2, SpeechModel::Cohere2Nano, SpeechModel::ParakeetUltra];

struct Known<'a> {
    mine: &'a [Shortcut],
    installed: &'a [String],
    words: &'a [Word],
}

fn rate(model: SpeechModel, direct: bool, takes: &[Take], texts: &[String], ms: u64, known: &Known) -> Row {
    let scores: Vec<(bool, u32)> = takes.iter().zip(texts)
        .map(|(t, text)| (t.phrase.goal == Goal::Sentence, calibration::score(&t.phrase, text, known.mine, known.installed, known.words))).collect();
    let mean = |v: Vec<u32>| if v.is_empty() { 100 } else { v.iter().sum::<u32>() / v.len() as u32 };
    let names: Vec<u32> = scores.iter().filter(|s| !s.0).map(|s| s.1).collect();
    Row {
        model, direct, ms,
        score: mean(scores.iter().map(|s| s.1).collect()),
        names: (names.iter().filter(|s| **s == 100).count(), names.len()),
        sentences: mean(scores.iter().filter(|s| s.0).map(|s| s.1).collect()),
    }
}

/// Learns from what the model in use and the best one got wrong, and saves it.
fn learn(takes: &[Take], texts: &[&[String]], known: &Known, words: &mut [Word], file: &std::path::Path) -> Vec<String> {
    let mut learned = Vec::new();
    for (take, text) in texts.iter().flat_map(|t| takes.iter().zip(t.iter())) {
        let lesson = calibration::lesson(&take.phrase, text, known.mine, known.installed, known.words);
        let Some(lesson) = lesson.filter(Lesson::is_sure) else { continue };
        let line = apply(lesson, words, file);
        if !learned.contains(&line) { learned.push(line); }
    }
    learned
}

fn apply(lesson: Lesson, words: &mut [Word], file: &std::path::Path) -> String {
    match lesson {
        Lesson::Place(place) => {
            let line = format!("{} → {}", place.said, place.name);
            heard::remember(file, place);
            line
        }
        Lesson::Word { text, heard, .. } => {
            if let Some(word) = words.iter_mut().find(|w| w.text == text) && !word.heard.contains(&heard) {
                word.heard.push(heard.clone());
            }
            format!("{heard} → {text}")
        }
    }
}

impl CompanionState {
    pub(super) fn start_calibration(&mut self) {
        let Some(deps) = self.deps.clone() else { return };
        if !self.speech_installed || !self.voice_ui.ready {
            self.toast = Some("Install a speech model first.".into());
            return;
        }
        let voice = &self.cfg_snapshot.voice;
        deps.hub.calibration().start(calibration::phrases(&voice.shortcuts, &voice.words));
        self.mic_for_calibration = !deps.voice.is_listening();
        if self.mic_for_calibration {
            self.toggle_voice();
        } else {
            // Open the microphone again, so that it is recorded both ways.
            deps.voice.set_input_device(voice.input_device.clone());
        }
        self.check_calibration();
    }

    /// Follows the recording. Called while the microphone is on.
    pub(crate) fn check_calibration(&mut self) {
        let Some(deps) = self.deps.clone() else { return };
        let calibration = deps.hub.calibration();
        if let Some(step) = calibration.step() {
            self.calibrating = Calibrating::Reading(step);
        } else if let Some(takes) = calibration.finish() {
            self.end_calibration_mic();
            if takes.is_empty() { self.calibrating = Calibrating::No; } else { self.compare(takes); }
        } else if matches!(self.calibrating, Calibrating::Reading(_)) {
            // Esc, Stop or two minutes without reading.
            self.calibrating = Calibrating::No;
            self.end_calibration_mic();
        }
    }

    /// Learns something that only the user can judge.
    fn accept_lesson(&mut self, at: usize) {
        let Calibrating::Done(report) = &mut self.calibrating else { return };
        if at >= report.missed.len() || report.missed[at].1.is_none() { return; }
        let Some(lesson) = report.missed.remove(at).1 else { return };
        let line = apply(lesson, &mut self.cfg_snapshot.voice.words, &heard::path());
        report.learned.push(line);
        self.commit_config(true);
        if let Some(deps) = &self.deps { deps.voice.reload(self.cfg_snapshot.voice.clone()); }
    }

    fn save_evidence(&mut self) {
        let Some(evidence) = &self.evidence else { return };
        let folder = std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join("Downloads"));
        let microphone = self.cfg_snapshot.voice.input_device.clone().unwrap_or_else(|| format!("default ({})", self.voice_ui.mic_name));
        self.toast = Some(match folder.ok_or_else(|| anyhow::anyhow!("no home folder")).and_then(|f| evidence.save(&f, &microphone)) {
            Ok(_) => "Saved in Downloads as SuperDive-mi-voz.zip".into(),
            Err(error) => format!("Could not save the recordings. {error}"),
        });
    }

    fn use_calibrated(&mut self, model: SpeechModel, direct: bool) {
        self.cfg_snapshot.voice.raw_microphone = direct;
        if model == self.speech_model {
            self.activate_speech_model("active");
        } else {
            self.choose_speech_model(model);
        }
    }

    fn end_calibration_mic(&mut self) {
        if std::mem::take(&mut self.mic_for_calibration) && let Some(deps) = &self.deps {
            deps.voice.stop_listening();
            self.voice_ui = deps.companion_voice();
            crate::notch::wake();
        }
    }

    fn with_calibration(&mut self, act: impl FnOnce(&calibration::Calibration)) {
        if let Some(deps) = self.deps.clone() { act(deps.hub.calibration()); }
        self.check_calibration();
    }

    fn compare(&mut self, takes: Vec<Take>) {
        let (Some(deps), Some(handle)) = (self.deps.clone(), self.app_handle.clone()) else { return };
        let voice = self.cfg_snapshot.voice.clone();
        let current = (self.speech_model, voice.raw_microphone);
        let models: Vec<(SpeechModel, String)> = MODELS.into_iter().filter_map(|m| Some((m, m.installed_path()?))).collect();
        // Compare the two ways only if every sentence was recorded both ways.
        let sides: Vec<bool> = [false, true].into_iter()
            .filter(|direct| takes.iter().all(|t| if *direct { &t.direct } else { &t.filtered }.is_some())).collect();
        if sides.is_empty() {
            self.calibrating = Calibrating::Failed("The microphone changed while reading. Try again.".into());
            return;
        }
        let total = models.len() * sides.len() * takes.len();
        self.calibrating = Calibrating::Comparing(0, total);
        self.evidence = None;
        let installed: Vec<String> = deps.harness.installed_names();
        std::thread::spawn(move || {
            let known = Known { mine: &voice.shortcuts, installed: &installed, words: &voice.words };
            let mut heard_by: Vec<(Row, Vec<String>)> = Vec::new();
            let runs = models.into_iter().flat_map(|(model, path)| sides.iter().map(move |direct| (model, path.clone(), *direct)).collect::<Vec<_>>());
            for (at, (model, path, direct)) in runs.enumerate() {
                let mut done = at * takes.len();
                let config = buadive_core::VoiceConfig { stt_model_path: path, ..voice.clone() };
                let recordings: Vec<&[f32]> = takes.iter()
                    .filter_map(|t| if direct { t.direct.as_deref() } else { t.filtered.as_deref() }).collect();
                let result = buadive_voice::transcribe_all(&config, &recordings, || {
                    done += 1;
                    handle.update(move |s, _| s.calibrating = Calibrating::Comparing(done, total));
                });
                match result {
                    Ok((texts, ms)) => heard_by.push((rate(model, direct, &takes, &texts, ms, &known), texts)),
                    Err(error) => tracing::warn!("{} could not be compared: {error:#}", model.label()),
                }
            }
            heard_by.sort_by_key(|(row, _)| (std::cmp::Reverse(row.score), row.ms));
            let Some((best, best_texts)) = heard_by.first() else {
                handle.update(|s, _| s.calibrating = Calibrating::Failed("No speech model could be loaded.".into()));
                return;
            };
            let file = heard::path();
            let mut words = voice.words.clone();
            let used: Vec<&[String]> = heard_by.iter().filter(|(r, _)| (r.model, r.direct) == (best.model, best.direct) || (r.model, r.direct) == current).map(|(_, t)| t.as_slice()).collect();
            let learned = learn(&takes, &used, &known, &mut words, &file);
            let mine = heard::with(known.mine, &file);
            let after = Known { mine: &mine, installed: &installed, words: &words };
            let missed = takes.iter().zip(best_texts)
                .filter(|(t, text)| calibration::score(&t.phrase, text, after.mine, after.installed, after.words) < 100)
                .map(|(t, text)| {
                    let offer = calibration::lesson(&t.phrase, text, after.mine, after.installed, after.words);
                    (format!("{} → “{text}”", t.phrase.say), offer)
                }).collect();
            let report = Report { rows: heard_by.iter().map(|(r, _)| r.clone()).collect(), learned, missed };
            let evidence = Evidence { takes, heard: heard_by };
            handle.update(move |s, _| {
                s.calibrating = Calibrating::Done(report);
                s.evidence = Some(evidence);
                // Only what was learned, in case the list changed in the meantime.
                for word in words {
                    if let Some(old) = s.cfg_snapshot.voice.words.iter_mut().find(|w| w.text == word.text) { old.heard = word.heard; }
                }
                s.commit_config(true);
                if let Some(deps) = &s.deps { deps.voice.reload(s.cfg_snapshot.voice.clone()); }
            });
        });
    }
}

pub(super) fn calibration_card(s: &CompanionState, k: &Kit) -> El {
    let line = |t: String, size: f32, color: Color| rune::text(t).w_full().wrap().font(inter_style(size, 460.).lh(size * 1.45)).color(color);
    let buttons = || row().w_full().gap(8.).flex_wrap();
    let body = col().w_full().gap(12.);
    let start = |label: &'static str| Button::new(label).variant(ButtonVariant::Contrast)
        .on_press(|s: &mut CompanionState| s.start_calibration()).build(k).key("calibrate-start");
    let body = match &s.calibrating {
        Calibrating::No => body
            .child(field_label("Read about 20 short sentences aloud. The app compares the speech models with your voice and learns how your names sound. It takes about three minutes, and the recordings are only saved if you choose to."))
            .child(buttons().child(start("Calibrate my voice"))),
        Calibrating::Failed(error) => body.child(field_label(error)).child(buttons().child(start("Try again"))),
        Calibrating::Reading(step) => body
            .child(field_label(&format!("Read aloud · {} of {}", step.number, step.total)))
            .child(rune::text(step.say.clone()).w_full().wrap().font(inter_style(24., 600.).lh(32.)).color(text_primary()))
            .child(buttons()
                .child(Button::new("Repeat the previous one").variant(ButtonVariant::Neutral).disabled(step.number == 1)
                    .on_press(|s: &mut CompanionState| s.with_calibration(|c| c.again())).build(k).key("calibrate-again"))
                .child(Button::new("Skip").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| s.with_calibration(|c| c.skip())).build(k).key("calibrate-skip"))
                .child(Button::new("Cancel").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| s.with_calibration(|c| c.cancel())).build(k).key("calibrate-cancel"))),
        Calibrating::Comparing(done, total) => body
            .child(field_label(&format!("Comparing the models with your voice · {}%", 100 * done / (*total).max(1)))),
        Calibrating::Done(report) => {
            let mut body = body;
            for (at, r) in report.rows.iter().enumerate() {
                let detail = buadive_core::es::tr(&format!("Names {} of {} · Sentences {}% · {} ms", r.names.0, r.names.1, r.sentences, r.ms)).into_owned();
                body = body.child(row().w_full().gap(12.).items_center()
                    .child(rune::text(format!("{}%", r.score)).font(inter_style(20., 620.).lh(26.)).color(if at == 0 { switch_on() } else { text_muted() }).w(64.))
                    .child(col().grow(1.).shrink().min_w(0.)
                        .child(rune::text(format!("{} · {}", r.model.label(), buadive_core::es::tr(if r.direct { "direct microphone" } else { "with Apple's filter" })))
                            .font(inter_style(14., 510.).lh(19.)).color(text_primary()))
                        .child(rune::text(detail).font(inter_style(12.5, 420.).lh(17.)).color(text_dim())))
                    .children(r.is_in_use(s).then(|| field_label("In use"))));
            }
            if !report.learned.is_empty() {
                body = body.child(field_label("I learned these names:")).child(line(report.learned.join("   ·   "), 13.5, text_primary()));
            }
            if !report.missed.is_empty() {
                body = body.child(field_label("These still fail. Choose Learn if you never say those words for anything else:"));
                for (at, (missed, offer)) in report.missed.iter().enumerate() {
                    body = body.child(row().key(format!("missed-{at}")).w_full().gap(12.).items_center()
                        .child(col().grow(1.).shrink().min_w(0.).child(line(missed.clone(), 13., text_muted())))
                        .children(offer.is_some().then(|| Button::new("Learn").variant(ButtonVariant::Neutral).control_size(ControlSize::Small)
                            .on_press(move |s: &mut CompanionState| s.accept_lesson(at)).build(k))));
                }
            }
            let best = report.rows.first().filter(|r| !r.is_in_use(s)).map(|r| (r.model, r.direct));
            body.child(buttons()
                .children(best.map(|(model, direct)| Button::new("Use the best one").variant(ButtonVariant::Contrast)
                    .on_press(move |s: &mut CompanionState| s.use_calibrated(model, direct)).build(k).key("calibrate-use")))
                .child(Button::new("Calibrate again").variant(ButtonVariant::Neutral)
                    .on_press(|s: &mut CompanionState| s.start_calibration()).build(k).key("calibrate-start"))
                .children(s.evidence.is_some().then(|| Button::new("Save my recordings").variant(ButtonVariant::Neutral)
                    .on_press(|s: &mut CompanionState| s.save_evidence()).build(k).key("calibrate-save")))
                .child(Button::new("Close").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| { s.calibrating = Calibrating::No; s.evidence = None; }).build(k).key("calibrate-close")))
        }
    };
    section_card("Calibrate my voice", body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use buadive_core::calibration::Phrase;

    #[test]
    fn a_comparison_rates_the_model_and_keeps_what_it_got_wrong() {
        let take = |say: &str, goal| Take { phrase: Phrase { say: say.into(), goal }, filtered: None, direct: None };
        let takes = [take("Abre HeyGen", Goal::Open("HeyGen".into())), take("Abre Finder", Goal::Open("Finder".into())),
            take("Hoy trabajé con Marcela en la mañana", Goal::Word("Marcela".into())), take("Nos vemos muy pronto", Goal::Sentence)];
        let texts = ["Abre Heiran.", "Ahora Finder.", "Hoy trabajé con Marshall en la mañana.", "Nos vemos muy tonto."].map(String::from);
        let mine = [Shortcut::parse("HeyGen | app.heygen.com").unwrap()];
        let mut words = vec![Word { text: "Marcela".into(), heard: vec![] }];
        let old = words.clone();
        let known = Known { mine: &mine, installed: &[], words: &old };
        let row = rate(SpeechModel::Cohere2, false, &takes, &texts, 300, &known);
        assert_eq!((row.names, row.sentences, row.score), ((1, 3), 75, 43));
        let file = std::env::temp_dir().join(format!("superdive-calibrate-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        assert_eq!(learn(&takes, &[&texts, &texts], &known, &mut words, &file), ["heiran → HeyGen", "Marshall → Marcela"]);
        let mine = heard::with(&mine, &file);
        let row = rate(SpeechModel::Cohere2, false, &takes, &texts, 300, &Known { mine: &mine, installed: &[], words: &words });
        assert_eq!(row.names, (3, 3));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn saved_recordings_can_be_opened_and_explain_themselves() {
        use std::io::Read;
        let take = Take { phrase: Phrase { say: "Abre Finder".into(), goal: Goal::Open("Finder".into()) }, filtered: Some(vec![0.5; 16_000]), direct: None };
        let known = Known { mine: &[], installed: &[], words: &[] };
        let texts = vec!["Ahora Finder.".to_string()];
        let row = rate(SpeechModel::Cohere2, false, std::slice::from_ref(&take), &texts, 120, &known);
        let folder = std::env::temp_dir().join(format!("superdive-save-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = Evidence { takes: vec![take], heard: vec![(row, texts)] }.save(&folder, "MacBook").unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        let mut text = String::new();
        zip.by_name("resultado.txt").unwrap().read_to_string(&mut text).unwrap();
        assert!(text.contains("MacBook") && text.contains("01 Abre Finder") && text.contains("Ahora Finder.") && text.contains("1.0 s"), "{text}");
        let mut sound = Vec::new();
        zip.by_name("01-filtro.wav").unwrap().read_to_end(&mut sound).unwrap();
        assert_eq!((sound.len(), &sound[..4], &sound[8..12]), (44 + 32_000, &b"RIFF"[..], &b"WAVE"[..]));
        let _ = std::fs::remove_dir_all(folder);
    }
}

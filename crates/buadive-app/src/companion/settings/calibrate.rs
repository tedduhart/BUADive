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
    /// What the best model still gets wrong after learning.
    pub missed: Vec<String>,
}

/// Models that understand Spanish and can be chosen in Settings.
const MODELS: [SpeechModel; 3] = [SpeechModel::Cohere2, SpeechModel::Cohere2Nano, SpeechModel::ParakeetUltra];

struct Known<'a> {
    mine: &'a [Shortcut],
    installed: &'a [String],
    words: &'a [Word],
}

fn rate(model: SpeechModel, takes: &[Take], texts: &[String], ms: u64, known: &Known) -> Row {
    let scores: Vec<(bool, u32)> = takes.iter().zip(texts)
        .map(|(t, text)| (t.phrase.goal == Goal::Sentence, calibration::score(&t.phrase, text, known.mine, known.installed, known.words))).collect();
    let mean = |v: Vec<u32>| if v.is_empty() { 100 } else { v.iter().sum::<u32>() / v.len() as u32 };
    let names: Vec<u32> = scores.iter().filter(|s| !s.0).map(|s| s.1).collect();
    Row {
        model, ms,
        score: mean(scores.iter().map(|s| s.1).collect()),
        names: (names.iter().filter(|s| **s == 100).count(), names.len()),
        sentences: mean(scores.iter().filter(|s| s.0).map(|s| s.1).collect()),
    }
}

/// Learns from what the model in use and the best one got wrong, and saves it.
fn learn(takes: &[Take], texts: &[&[String]], known: &Known, words: &mut [Word], file: &std::path::Path) -> Vec<String> {
    let mut learned = Vec::new();
    for (take, text) in texts.iter().flat_map(|t| takes.iter().zip(t.iter())) {
        let line = match calibration::lesson(&take.phrase, text, known.mine, known.installed, known.words) {
            Some(Lesson::Place(place)) => {
                let line = format!("{} → {}", place.said, place.name);
                heard::remember(file, place);
                line
            }
            Some(Lesson::Word { text, heard }) => {
                let Some(word) = words.iter_mut().find(|w| w.text == text) else { continue };
                if !word.heard.contains(&heard) { word.heard.push(heard.clone()); }
                format!("{heard} → {text}")
            }
            None => continue,
        };
        if !learned.contains(&line) { learned.push(line); }
    }
    learned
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
        if self.mic_for_calibration { self.toggle_voice(); }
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
        let current = self.speech_model;
        let models: Vec<(SpeechModel, String)> = MODELS.into_iter().filter_map(|m| Some((m, m.installed_path()?))).collect();
        let total = models.len() * takes.len();
        self.calibrating = Calibrating::Comparing(0, total);
        let installed: Vec<String> = deps.harness.installed_names();
        std::thread::spawn(move || {
            let known = Known { mine: &voice.shortcuts, installed: &installed, words: &voice.words };
            let mut heard_by: Vec<(Row, Vec<String>)> = Vec::new();
            for (at, (model, path)) in models.into_iter().enumerate() {
                let mut done = at * takes.len();
                let config = buadive_core::VoiceConfig { stt_model_path: path, ..voice.clone() };
                let result = buadive_voice::transcribe_all(&config, &takes, || {
                    done += 1;
                    handle.update(move |s, _| s.calibrating = Calibrating::Comparing(done, total));
                });
                match result {
                    Ok((texts, ms)) => heard_by.push((rate(model, &takes, &texts, ms, &known), texts)),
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
            let used: Vec<&[String]> = heard_by.iter().filter(|(r, _)| r.model == best.model || r.model == current).map(|(_, t)| t.as_slice()).collect();
            let learned = learn(&takes, &used, &known, &mut words, &file);
            let mine = heard::with(known.mine, &file);
            let after = Known { mine: &mine, installed: &installed, words: &words };
            let missed = takes.iter().zip(best_texts)
                .filter(|(t, text)| t.phrase.goal != Goal::Sentence && calibration::score(&t.phrase, text, after.mine, after.installed, after.words) == 0)
                .map(|(t, text)| format!("{} → “{text}”", t.phrase.say)).collect();
            let report = Report { rows: heard_by.iter().map(|(r, _)| r.clone()).collect(), learned, missed };
            handle.update(move |s, _| {
                s.calibrating = Calibrating::Done(report);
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
            .child(field_label("Read about 20 short sentences aloud. The app compares the speech models with your voice and learns how your names sound. It takes about three minutes, and the recordings are never saved."))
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
                        .child(rune::text(r.model.label()).font(inter_style(14., 510.).lh(19.)).color(text_primary()))
                        .child(rune::text(detail).font(inter_style(12.5, 420.).lh(17.)).color(text_dim())))
                    .children((r.model == s.speech_model).then(|| field_label("In use"))));
            }
            if !report.learned.is_empty() {
                body = body.child(field_label("I learned these names:")).child(line(report.learned.join("   ·   "), 13.5, text_primary()));
            }
            if !report.missed.is_empty() {
                body = body.child(field_label("These still fail. Add another way to say them in My places, or read them again:"))
                    .child(line(report.missed.join("\n"), 13., text_muted()));
            }
            let best = report.rows.first().filter(|r| r.model != s.speech_model).map(|r| r.model);
            body.child(buttons()
                .children(best.map(|model| Button::new("Use the best one").variant(ButtonVariant::Contrast)
                    .on_press(move |s: &mut CompanionState| s.choose_speech_model(model)).build(k).key("calibrate-use")))
                .child(Button::new("Calibrate again").variant(ButtonVariant::Neutral)
                    .on_press(|s: &mut CompanionState| s.start_calibration()).build(k).key("calibrate-start"))
                .child(Button::new("Close").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| s.calibrating = Calibrating::No).build(k).key("calibrate-close")))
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
        let take = |say: &str, goal| Take { phrase: Phrase { say: say.into(), goal }, pcm: vec![] };
        let takes = [take("Abre HeyGen", Goal::Open("HeyGen".into())), take("Abre Finder", Goal::Open("Finder".into())),
            take("La palabra es Marcela", Goal::Word("Marcela".into())), take("Nos vemos muy pronto", Goal::Sentence)];
        let texts = ["Abre Heiran.", "Ahora Finder.", "La palabra es Marshall.", "Nos vemos muy tonto."].map(String::from);
        let mine = [Shortcut::parse("HeyGen | app.heygen.com").unwrap()];
        let mut words = vec![Word { text: "Marcela".into(), heard: vec![] }];
        let old = words.clone();
        let known = Known { mine: &mine, installed: &[], words: &old };
        let row = rate(SpeechModel::Cohere2, &takes, &texts, 300, &known);
        assert_eq!((row.names, row.sentences, row.score), ((1, 3), 75, 43));
        let file = std::env::temp_dir().join(format!("superdive-calibrate-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        assert_eq!(learn(&takes, &[&texts, &texts], &known, &mut words, &file), ["heiran → HeyGen", "Marshall → Marcela"]);
        let mine = heard::with(&mine, &file);
        let row = rate(SpeechModel::Cohere2, &takes, &texts, 300, &Known { mine: &mine, installed: &[], words: &words });
        assert_eq!(row.names, (3, 3));
        let _ = std::fs::remove_file(file);
    }
}

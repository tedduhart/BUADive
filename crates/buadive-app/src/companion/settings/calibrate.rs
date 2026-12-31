//! "Calibrate my voice": read aloud, compare the installed speech models, learn the names.
use super::super::*;
use buadive_voice::Examples;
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
    /// What the best one still gets wrong after learning, with what could be learned if the user agrees.
    pub missed: Vec<(String, Option<Lesson>)>,
    /// How often the microphone skipped part of a sentence.
    pub cuts: usize,
    /// How the best model does after hearing some of these recordings, and what they say.
    pub with_examples: Option<(Row, Vec<String>)>,
}

/// Everything behind a report. It stays in memory unless the user saves it.
pub(crate) struct Evidence {
    takes: Vec<Take>,
    heard: Vec<(Row, Vec<String>)>,
    cuts: usize,
    examples: Option<Examples>,
}

impl Evidence {
    /// What each model heard in each recording, for people.
    fn summary(&self, microphone: &str) -> String {
        let mut out = format!("Microphone: {microphone}\nSentences cut by the microphone: {}\n", self.cuts);
        for (row, _) in &self.heard {
            out += &format!("{}% · {} · names {}/{} · sentences {}% · {} ms\n", row.score, row.model.label(), row.names.0, row.names.1, row.sentences, row.ms);
        }
        for (at, take) in self.takes.iter().enumerate() {
            out += &format!("\n{:02} {}\n", at + 1, take.phrase.say);
            let s = buadive_voice::sound(&take.pcm);
            out += &format!("   {:.1} s · voice {:.0} dB · noise {:.0} dB · up to {} Hz\n", take.pcm.len() as f32 / 16_000., s.voice, s.noise, s.reach);
            for (row, texts) in &self.heard {
                out += &format!("   {}: {}\n", row.model.label(), texts.get(at).map_or("", String::as_str));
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
            zip.start_file(format!("{:02}.wav", at + 1), options)?;
            zip.write_all(&buadive_voice::wav(&take.pcm))?;
        }
        std::fs::write(&path, zip.finish()?.into_inner())?;
        Ok(path)
    }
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

fn plain(text: &str) -> String {
    let folded = buadive_core::spanish::fold(text);
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The recordings that give the most context: two commands and a sentence with one of the user's
/// words. More of them didn't help. A command must be written exactly. In the sentence the word is
/// what counts, and the rest may be a little off: "Hoy trabajé en un YouTube en la mañana".
fn best_examples(takes: &[Take], texts: &[String], known: &Known) -> Vec<usize> {
    let exact = |i: &usize| plain(&takes[*i].phrase.say) == plain(&texts[*i]);
    let all = || (0..takes.len()).filter(exact);
    let mut chosen: Vec<usize> = all().filter(|i| matches!(takes[*i].phrase.goal, Goal::Open(_))).collect();
    chosen.sort_by_key(|i| takes[*i].pcm.len());
    chosen.truncate(2);
    // Best of all a word that failed somewhere else, such as a place that was not understood.
    let failed = |word: &str| takes.iter().zip(texts).any(|(t, text)| matches!(&t.phrase.goal, Goal::Open(name) if plain(name) == plain(word))
        && calibration::score(&t.phrase, text, known.mine, known.installed, known.words) == 0);
    let right = |i: &usize| calibration::score(&takes[*i].phrase, &texts[*i], known.mine, known.installed, known.words) == 100;
    let words: Vec<(usize, bool)> = (0..takes.len()).filter(right)
        .filter_map(|i| match &takes[i].phrase.goal { Goal::Word(w) => Some((i, failed(w))), _ => None }).collect();
    chosen.extend(words.iter().find(|w| w.1).or(words.first()).map(|w| w.0));
    if chosen.len() < 2 { Vec::new() } else { chosen }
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
        if self.mic_for_calibration { self.toggle_voice(); }
        self.check_calibration();
    }

    /// Follows the recording. Called while the microphone is on.
    pub(crate) fn check_calibration(&mut self) {
        let Some(deps) = self.deps.clone() else { return };
        let calibration = deps.hub.calibration();
        if let Some(step) = calibration.step() {
            self.calibrating = Calibrating::Reading(step);
        } else if let Some((takes, cuts)) = calibration.finish() {
            self.end_calibration_mic();
            if takes.is_empty() { self.calibrating = Calibrating::No; } else { self.compare(takes, cuts); }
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

    fn use_examples(&mut self) {
        let Some(examples) = self.evidence.as_ref().and_then(|e| e.examples.as_ref()) else { return };
        match examples.save(&Examples::path()) {
            Ok(()) => {
                self.has_examples = true;
                self.toast = Some("Using your voice as an example.".into());
                if let Some(deps) = &self.deps { deps.voice.reload(self.cfg_snapshot.voice.clone()); }
            }
            Err(error) => self.toast = Some(format!("Could not save the recordings. {error}")),
        }
    }

    fn forget_examples(&mut self) {
        Examples::forget(&Examples::path());
        self.has_examples = false;
        self.toast = Some("Deleted.".into());
        if let Some(deps) = &self.deps { deps.voice.reload(self.cfg_snapshot.voice.clone()); }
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

    fn compare(&mut self, takes: Vec<Take>, cuts: usize) {
        let (Some(deps), Some(handle)) = (self.deps.clone(), self.app_handle.clone()) else { return };
        let voice = self.cfg_snapshot.voice.clone();
        let current = self.speech_model;
        let models: Vec<(SpeechModel, String)> = MODELS.into_iter().filter_map(|m| Some((m, m.installed_path()?))).collect();
        let total = models.len() * takes.len();
        self.calibrating = Calibrating::Comparing(0, total);
        self.evidence = None;
        let installed: Vec<String> = deps.harness.installed_names();
        std::thread::spawn(move || {
            let known = Known { mine: &voice.shortcuts, installed: &installed, words: &voice.words };
            let mut heard_by: Vec<(Row, Vec<String>)> = Vec::new();
            let recordings: Vec<&[f32]> = takes.iter().map(|t| t.pcm.as_slice()).collect();
            for (at, (model, path)) in models.into_iter().enumerate() {
                let mut done = at * takes.len();
                let config = buadive_core::VoiceConfig { stt_model_path: path, ..voice.clone() };
                let result = buadive_voice::transcribe_all(&config, &recordings, || {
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
            // Hear everything once more after the examples, except the examples themselves.
            let chosen = best_examples(&takes, best_texts, &known);
            let examples = Examples::new(&chosen.iter().map(|i| (takes[*i].phrase.say.as_str(), takes[*i].pcm.as_slice())).collect::<Vec<_>>())
                .filter(|_| best.model.is_cohere());
            let with_examples = examples.as_ref().and_then(|examples| {
                let path = best.model.installed_path()?;
                let joined: Vec<Vec<f32>> = takes.iter().map(|t| examples.before(&t.pcm)).collect();
                let config = buadive_core::VoiceConfig { stt_model_path: path, ..voice.clone() };
                let (texts, ms) = buadive_voice::transcribe_all(&config, &joined.iter().map(Vec::as_slice).collect::<Vec<_>>(), || {}).ok()?;
                let texts: Vec<String> = texts.iter().enumerate().map(|(i, text)| {
                    // As while listening: a place that was understood is opened at once.
                    let done = chosen.contains(&i) || buadive_core::shortcuts::spoken(&best_texts[i], known.mine, known.installed).is_some();
                    if done { best_texts[i].clone() } else { examples.after(text).unwrap_or_else(|| best_texts[i].clone()) }
                }).collect();
                Some((rate(best.model, &takes, &texts, best.ms + ms, &known), examples.says.clone(), texts))
            }).filter(|(row, ..)| row.score > best.score);
            let mut words = voice.words.clone();
            let used: Vec<&[String]> = heard_by.iter().filter(|(r, _)| r.model == best.model || r.model == current).map(|(_, t)| t.as_slice()).collect();
            let learned = learn(&takes, &used, &known, &mut words, &file);
            let mine = heard::with(known.mine, &file);
            let after = Known { mine: &mine, installed: &installed, words: &words };
            // With the examples, if they help, because that is how it will listen.
            let last_texts = with_examples.as_ref().map_or(best_texts, |(.., texts)| texts);
            let missed = takes.iter().zip(last_texts)
                .filter(|(t, text)| calibration::score(&t.phrase, text, after.mine, after.installed, after.words) < 100)
                .map(|(t, text)| {
                    let offer = calibration::lesson(&t.phrase, text, after.mine, after.installed, after.words);
                    (format!("{} → “{text}”", t.phrase.say), offer)
                }).collect();
            let report = Report { rows: heard_by.iter().map(|(r, _)| r.clone()).collect(), learned, missed, cuts,
                with_examples: with_examples.map(|(row, says, _)| (row, says)) };
            let evidence = Evidence { takes, heard: heard_by, cuts, examples };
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

fn row_line(score: &str, title: &str, detail: &str, color: Color) -> El {
    row().w_full().gap(12.).items_center()
        .child(rune::text(score.to_owned()).font(inter_style(20., 620.).lh(26.)).color(color).w(64.))
        .child(col().grow(1.).shrink().min_w(0.)
            .child(rune::text(title.to_owned()).font(inter_style(14., 510.).lh(19.)).color(text_primary()))
            .child(rune::text(detail.to_owned()).font(inter_style(12.5, 420.).lh(17.)).color(text_dim())))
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
            .child(buttons().child(start("Calibrate my voice"))
                .children(s.has_examples.then(|| Button::new("Delete my voice examples").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| s.forget_examples()).build(k).key("examples-forget")))),
        Calibrating::Failed(error) => body.child(field_label(error)).child(buttons().child(start("Try again"))),
        Calibrating::Reading(step) => body
            .child(field_label(&format!("Read aloud · {} of {}", step.number, step.total)))
            .children(step.cut.then(|| line(buadive_core::es::tr("The microphone cut out. Read it once more, please.").into_owned(), 13.5, switch_on())))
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
                body = body.child(row_line(&format!("{}%", r.score), r.model.label(), &detail, if at == 0 { switch_on() } else { text_muted() })
                    .children((r.model == s.speech_model).then(|| field_label("In use"))));
            }
            if let Some((row, says)) = &report.with_examples {
                body = body.child(col().w_full().gap(8.).px(14.).py(12.).radius(10.).border(1., switch_on())
                    .child(row_line(&format!("{}%", row.score), &buadive_core::es::tr("With your voice as an example"),
                        &buadive_core::es::tr(&format!("Names {} of {} · Sentences {}% · {} ms", row.names.0, row.names.1, row.sentences, row.ms)), switch_on()))
                    .child(field_label("Keeps these sentences on this Mac only and plays them to the speech model before each new one. Nobody hears them:"))
                    .child(line(says.iter().map(|s| format!("“{s}”")).collect::<Vec<_>>().join("   "), 13., text_primary()))
                    .children((!s.has_examples).then(|| buttons().child(Button::new("Use my voice as an example").variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut CompanionState| s.use_examples()).build(k).key("examples-use")))));
            }
            if report.cuts > 0 {
                body = body.child(field_label(&format!("Microphone cuts: {}", report.cuts)));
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
            let best = report.rows.first().filter(|r| r.model != s.speech_model).map(|r| r.model);
            body.child(buttons()
                .children(best.map(|model| Button::new("Use the best one").variant(ButtonVariant::Contrast)
                    .on_press(move |s: &mut CompanionState| s.choose_speech_model(model)).build(k).key("calibrate-use")))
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
        let take = |say: &str, goal| Take { phrase: Phrase { say: say.into(), goal }, pcm: vec![] };
        let takes = [take("Abre HeyGen", Goal::Open("HeyGen".into())), take("Abre Finder", Goal::Open("Finder".into())),
            take("Hoy trabajé con Marcela en la mañana", Goal::Word("Marcela".into())), take("Nos vemos muy pronto", Goal::Sentence)];
        let texts = ["Abre Heiran.", "Ahora Finder.", "Hoy trabajé con Marshall en la mañana.", "Nos vemos muy tonto."].map(String::from);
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

    #[test]
    fn the_examples_are_two_commands_and_a_word_that_failed() {
        let take = |say: &str, goal, length| Take { phrase: Phrase { say: say.into(), goal }, pcm: vec![0.; length] };
        let open = |name: &str, length| take(&format!("Abre {name}"), Goal::Open(name.into()), length);
        let word = |name: &str| take(&format!("Hoy trabajé con {name} en la mañana"), Goal::Word(name.into()), 9);
        let takes = [open("Finder", 50), open("Chrome", 20), open("Safari", 30), open("YouTube", 10), word("Marcela"), word("YouTube")];
        let mut texts: Vec<String> = takes.iter().map(|t| format!("{}.", t.phrase.say)).collect();
        texts[3] = "A ver qué tú.".into();
        texts[5] = "Hoy trabajé en un YouTube en la mañana.".into();
        let known = Known { mine: &[], installed: &[], words: &[] };
        assert_eq!(best_examples(&takes, &texts, &known), [1, 2, 5]);
        assert!(best_examples(&takes[..1], &texts[..1], &known).is_empty());
    }

    #[test]
    fn saved_recordings_can_be_opened_and_explain_themselves() {
        use std::io::Read;
        let take = Take { phrase: Phrase { say: "Abre Finder".into(), goal: Goal::Open("Finder".into()) }, pcm: vec![0.5; 16_000] };
        let known = Known { mine: &[], installed: &[], words: &[] };
        let texts = vec!["Ahora Finder.".to_string()];
        let row = rate(SpeechModel::Cohere2, std::slice::from_ref(&take), &texts, 120, &known);
        let folder = std::env::temp_dir().join(format!("superdive-save-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = Evidence { takes: vec![take], heard: vec![(row, texts)], cuts: 1, examples: None }.save(&folder, "MacBook").unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        let mut text = String::new();
        zip.by_name("resultado.txt").unwrap().read_to_string(&mut text).unwrap();
        assert!(text.contains("MacBook") && text.contains("01 Abre Finder") && text.contains("Ahora Finder.") && text.contains("1.0 s"), "{text}");
        let mut sound = Vec::new();
        zip.by_name("01.wav").unwrap().read_to_end(&mut sound).unwrap();
        assert_eq!((sound.len(), &sound[..4], &sound[8..12]), (44 + 32_000, &b"RIFF"[..], &b"WAVE"[..]));
        let _ = std::fs::remove_dir_all(folder);
    }
}

//! Calibration: the user reads some sentences aloud, every installed speech model hears the same
//! recording, and the names that come out wrong are learned. The audio stays in memory.
use crate::{heard::{self, Heard}, shortcuts::{self, Destination, Shortcut}, spanish, words::{self, Word}};
use parking_lot::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Goal {
    /// Naming this place has to open it.
    Open(String),
    /// This word has to be written right.
    Word(String),
    /// Every word counts.
    Sentence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    pub say: String,
    pub goal: Goal,
}

#[derive(Debug, Clone)]
pub struct Take {
    pub phrase: Phrase,
    pub pcm: Vec<f32>,
}

/// Shared by the voice thread, which records, and the window, which shows what to read.
#[derive(Default)]
pub struct Calibration(Mutex<Option<Run>>);

struct Run {
    phrases: Vec<Phrase>,
    takes: Vec<Option<Take>>,
    touched: Instant,
    /// How often the microphone skipped, and whether it did in the last try.
    cuts: usize,
    cut: bool,
}

/// A calibration that was left halfway must not keep the app from obeying.
const PATIENCE: Duration = Duration::from_secs(120);

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// From 1.
    pub number: usize,
    pub total: usize,
    pub say: String,
    /// The last try was cut short by the microphone.
    pub cut: bool,
}

impl Calibration {
    pub fn start(&self, phrases: Vec<Phrase>) {
        *self.0.lock() = (!phrases.is_empty()).then(|| Run { phrases, takes: Vec::new(), touched: Instant::now(), cuts: 0, cut: false });
    }

    /// Whether what is heard now belongs here.
    pub fn is_on(&self) -> bool {
        self.is_on_at(Instant::now())
    }

    fn is_on_at(&self, now: Instant) -> bool {
        let mut run = self.0.lock();
        if run.as_ref().is_some_and(|r| r.takes.len() < r.phrases.len() && now.saturating_duration_since(r.touched) > PATIENCE) {
            *run = None;
        }
        run.is_some()
    }

    pub fn step(&self) -> Option<Step> {
        let run = self.0.lock();
        let run = run.as_ref()?;
        let phrase = run.phrases.get(run.takes.len())?;
        Some(Step { number: run.takes.len() + 1, total: run.phrases.len(), say: phrase.say.clone(), cut: run.cut })
    }

    /// Keeps a recording of the current sentence. `text` only tells whether someone spoke.
    /// `cut` means that the microphone skipped part of it, so it has to be read again.
    pub fn hear(&self, text: &str, pcm: Vec<f32>, cut: bool) {
        if cut {
            if let Some(run) = self.0.lock().as_mut() {
                (run.cuts, run.cut) = (run.cuts + 1, true);
                run.touched = Instant::now();
            }
            return;
        }
        // Half a second at 16 kHz. Anything shorter is a cough or a click.
        if pcm.len() < 8_000 || !text.chars().any(char::is_alphanumeric) {
            return;
        }
        if let Some(run) = self.0.lock().as_mut() && let Some(phrase) = run.phrases.get(run.takes.len()) {
            let take = Take { phrase: phrase.clone(), pcm };
            run.takes.push(Some(take));
            run.cut = false;
            run.touched = Instant::now();
        }
    }

    pub fn skip(&self) {
        if let Some(run) = self.0.lock().as_mut() && run.takes.len() < run.phrases.len() {
            run.takes.push(None);
            run.touched = Instant::now();
        }
    }

    /// Goes back to read the previous sentence again.
    pub fn again(&self) {
        if let Some(run) = self.0.lock().as_mut() {
            run.takes.pop();
            run.touched = Instant::now();
        }
    }

    pub fn cancel(&self) {
        *self.0.lock() = None;
    }

    /// The recordings, once every sentence was read or skipped, and how often the microphone
    /// skipped. Ends the calibration.
    pub fn finish(&self) -> Option<(Vec<Take>, usize)> {
        let mut run = self.0.lock();
        run.as_ref().filter(|r| r.takes.len() == r.phrases.len())?;
        run.take().map(|r| (r.takes.into_iter().flatten().collect(), r.cuts))
    }
}

const PLACES: &[&str] = &["Finder", "YouTube", "WhatsApp", "Google Drive", "Spotify", "Chrome", "Claude", "ChatGPT", "Gmail", "Descargas"];
const SENTENCES: &[&str] = &[
    "Necesito que me mandes el informe antes del viernes.",
    "La reunión se cambió para el lunes en la mañana.",
    "Revisa el presupuesto y dime si falta algo.",
    "Quiero grabar un video corto para las redes sociales.",
    "Muchas gracias por tu ayuda, nos vemos pronto.",
    "Cierra esta ventana y vuelve a la página anterior.",
];

/// A word alone tells the model little, and nobody dictates like that. The ends show where it was.
const BEFORE: &str = "Hoy trabajé con";
const AFTER: &str = "en la mañana";

/// What to read: the user's own places and words first.
pub fn phrases(mine: &[Shortcut], words: &[Word]) -> Vec<Phrase> {
    let place = |name: &str| shortcuts::spoken(&format!("abre {name}"), mine, &[]).map(|s| s.place);
    let mut places: Vec<&str> = Vec::new();
    // "Fainder" in the user's list and "Finder" are one place, so one of them is enough.
    for name in mine.iter().map(|s| s.name.as_str()).chain(PLACES.iter().copied()) {
        if places.len() < 8 && !places.iter().any(|p| place(p) == place(name)) { places.push(name); }
    }
    let open = places.iter().map(|name| Phrase { say: format!("Abre {name}"), goal: Goal::Open((*name).into()) });
    let sentences = SENTENCES.iter().map(|s| Phrase { say: (*s).into(), goal: Goal::Sentence });
    let words = words.iter().take(8).map(|w| Phrase { say: format!("{BEFORE} {} {AFTER}", w.text), goal: Goal::Word(w.text.clone()) });
    open.chain(sentences).chain(words).collect()
}

fn plain(text: &str) -> Vec<String> {
    spanish::fold(text).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// How well `heard` served its purpose, from 0 to 100.
pub fn score(phrase: &Phrase, heard: &str, mine: &[Shortcut], installed: &[String], words: &[Word]) -> u32 {
    let right = match &phrase.goal {
        // What opens is what counts, whatever the place is called in the list.
        Goal::Open(name) => shortcuts::spoken(heard, mine, installed)
            .is_some_and(|s| shortcuts::spoken(&format!("abre {name}"), mine, installed).is_some_and(|wanted| wanted.place == s.place)),
        Goal::Word(word) => {
            let (wanted, got) = (plain(word), plain(&words::fix(heard, words)));
            got.windows(wanted.len().max(1)).any(|w| w == wanted)
        }
        Goal::Sentence => {
            let (wanted, got) = (plain(&phrase.say), plain(heard));
            let wrong = edits(&wanted, &got);
            return (100 * wanted.len().saturating_sub(wrong) / wanted.len().max(1)) as u32;
        }
    };
    if right { 100 } else { 0 }
}

fn edits(a: &[String], b: &[String]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let swap = last + usize::from(x != y);
            last = row[j + 1];
            row[j + 1] = swap.min(last + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// A name that came out wrong and what it should have been.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lesson {
    Place(Heard),
    Word {
        text: String,
        heard: String,
        /// The model took it for a name. In lower case it may be an everyday word, and replacing
        /// "alguien" everywhere would do harm, so the user decides.
        sure: bool,
    },
}

impl Lesson {
    /// Whether it is safe to learn without asking. A whole sentence, such as "Ahora voy", may be
    /// something that the user says for another reason.
    pub fn is_sure(&self) -> bool {
        match self {
            Self::Place(place) => !place.whole,
            Self::Word { sure, .. } => *sure,
        }
    }
}

/// What a wrong transcript teaches, or `None` when it was right or can't be told apart from other speech.
pub fn lesson(phrase: &Phrase, heard: &str, mine: &[Shortcut], installed: &[String], words: &[Word]) -> Option<Lesson> {
    if score(phrase, heard, mine, installed, words) > 0 {
        return None;
    }
    match &phrase.goal {
        Goal::Sentence => None,
        Goal::Open(name) => {
            // A sentence that already does something else must keep doing so. "Gracias por ver" is what
            // speech models make up when they understand nothing.
            if shortcuts::spoken(heard, mine, installed).is_some() || spanish::command(heard).is_some() || plain(heard).iter().any(|w| w == "gracias") {
                return None;
            }
            let place = shortcuts::spoken(&format!("abre {name}"), mine, installed)?;
            let (said, whole) = match heard::asked_name(heard) {
                Some(said) => (said, false),
                // "Padre Eugenio". One word alone could be anything.
                None => (Some(plain(heard)).filter(|w| (2..=6).contains(&w.len()))?.join(" "), true),
            };
            let target = match place.place { Destination::Url(t) | Destination::Path(t) | Destination::App(t) => t };
            Some(Lesson::Place(Heard { said, name: place.name, target, times: heard::SURE, whole }))
        }
        Goal::Word(word) => {
            let tokens: Vec<(&str, String)> = heard.split_whitespace().map(|t| (t, plain(t).join(""))).filter(|t| !t.1.is_empty()).collect();
            let is = |at: usize, text: &str| tokens.get(at).is_some_and(|t| t.1 == text);
            // The little words around it survive when the rest doesn't: "Fotografía con Haydn en alemán".
            let start = (1..tokens.len()).find(|i| is(*i, "con"))? + 1;
            let end = (start..tokens.len()).find(|i| is(*i, "en"))?;
            let said = tokens[start..end].iter().map(|t| t.0).collect::<Vec<_>>().join(" ");
            let said = said.trim_matches(|c: char| !c.is_alphanumeric()).to_owned();
            let fits = (3..=40).contains(&said.chars().count()) && end - start <= 4;
            let sure = said.chars().next().is_some_and(char::is_uppercase) && said.chars().count() >= 4;
            fits.then(|| Lesson::Word { text: word.clone(), heard: said, sure })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Vec<Word> {
        vec![Word { text: "HeyGen".into(), heard: vec![] }, Word { text: "Fidelizador".into(), heard: vec![] }]
    }

    #[test]
    fn it_goes_through_every_sentence_once() {
        let c = Calibration::default();
        assert!(!c.is_on() && c.finish().is_none());
        c.start(vec![Phrase { say: "Uno".into(), goal: Goal::Sentence }, Phrase { say: "Dos".into(), goal: Goal::Sentence }]);
        assert_eq!(c.step(), Some(Step { number: 1, total: 2, say: "Uno".into(), cut: false }));
        c.hear("tos", vec![0.; 100], false);
        c.hear("", vec![0.; 9000], false);
        c.hear("u", vec![0.; 9000], true);
        assert!(c.step().unwrap().cut);
        assert_eq!(c.step().unwrap().number, 1, "noise doesn't count");
        c.hear("uno", vec![0.; 9000], false);
        assert_eq!(c.step().unwrap().say, "Dos");
        c.again();
        assert_eq!(c.step().unwrap().say, "Uno");
        c.hear("uno", vec![0.; 9000], false);
        assert!(c.finish().is_none());
        c.skip();
        assert!(c.step().is_none() && c.is_on());
        let (takes, cuts) = c.finish().unwrap();
        assert_eq!((takes.len(), cuts), (1, 1));
        assert!(!c.is_on());
        c.start(vec![Phrase { say: "Uno".into(), goal: Goal::Sentence }]);
        assert!(c.is_on_at(Instant::now() + Duration::from_secs(60)));
        assert!(!c.is_on_at(Instant::now() + Duration::from_secs(180)) && c.step().is_none(), "nobody reads any more");
    }

    #[test]
    fn the_users_own_things_are_read_first() {
        let mine = vec![Shortcut::parse("Panel | panel.example.com").unwrap(), Shortcut::parse("youtube | youtube.com").unwrap()];
        let all = phrases(&mine, &words());
        assert_eq!((all[0].say.as_str(), all[2].say.as_str()), ("Abre Panel", "Abre Finder"));
        assert_eq!(all.iter().filter(|p| p.say.eq_ignore_ascii_case("abre youtube")).count(), 1);
        assert_eq!(all.len(), 8 + SENTENCES.len() + 2);
        let twice = [Shortcut::parse("Fainder | Finder").unwrap()];
        assert_eq!(phrases(&twice, &[]).iter().filter(|p| p.say.ends_with("inder")).count(), 1);
        assert!(PLACES.iter().all(|p| shortcuts::spoken(&format!("Abre {p}"), &[], &[]).is_some_and(|s| s.name == *p)));
    }

    #[test]
    fn a_transcript_is_judged_by_what_it_is_for() {
        let open = Phrase { say: "Abre Finder".into(), goal: Goal::Open("Finder".into()) };
        assert_eq!((score(&open, "Ahora Finder.", &[], &[], &[]), score(&open, "Abre YouTube", &[], &[], &[])), (100, 0));
        let word = Phrase { say: "Hoy trabajé con Fidelizador en la mañana".into(), goal: Goal::Word("Fidelizador".into()) };
        assert_eq!((score(&word, "Hoy trabajé con fidelisador en la mañana.", &[], &[], &words()), score(&word, "Hoy trabajé con final en la mañana.", &[], &[], &words())), (100, 0));
        let sentence = Phrase { say: "Revisa el presupuesto y dime si falta algo.".into(), goal: Goal::Sentence };
        assert_eq!(score(&sentence, "revisa el presupuesto y dime si falta algo", &[], &[], &[]), 100);
        assert_eq!(score(&sentence, "Revisa el supuesto y dime si falta algo.", &[], &[], &[]), 87);
        assert_eq!(score(&sentence, "", &[], &[], &[]), 0);
    }

    #[test]
    fn wrong_names_teach_and_everyday_words_do_not() {
        let mine = vec![Shortcut::parse("HeyGen | app.heygen.com").unwrap()];
        let open = Phrase { say: "Abre HeyGen".into(), goal: Goal::Open("HeyGen".into()) };
        let Some(Lesson::Place(place)) = lesson(&open, "Abre el Heiran.", &mine, &[], &[]) else { panic!() };
        assert_eq!((place.said.as_str(), place.name.as_str(), place.times), ("heiran", "HeyGen", heard::SURE));
        for text in ["Abre HeyGen", "Abre YouTube.", "Gracias por ver.", ""] {
            assert_eq!(lesson(&open, text, &mine, &[], &[]), None, "{text}");
        }
        // Transcripts of a real voice.
        let ugn = [Shortcut::parse("UGN | ugn.example.com").unwrap(), Shortcut::parse("Fainder | Finder").unwrap()];
        let open = |name: &str| Phrase { say: format!("Abre {name}"), goal: Goal::Open(name.into()) };
        assert_eq!(score(&open("Fainder"), "Abre Finder.", &ugn, &[], &[]), 100);
        assert_eq!(score(&open("UGN"), "Abre u ge ene.", &ugn, &[], &[]), 100);
        let Some(Lesson::Place(place)) = lesson(&open("UGN"), "Padre Eugenio.", &ugn, &[], &[]) else { panic!() };
        assert!(place.whole && place.said == "padre eugenio");
        assert!(!Lesson::Place(place).is_sure());
        let taught = [ugn[0].clone(), Shortcut { aliases: vec!["=padre eugenio".into()], ..ugn[0].clone() }];
        assert_eq!(shortcuts::spoken("¡Padre Eugenio!", &taught, &[]).map(|s| s.name).as_deref(), Some("UGN"));
        for said in ["El padre Eugenio viene hoy", "Eugenio", "Padre"] {
            assert_eq!(shortcuts::spoken(said, &taught, &[]), None, "{said}");
        }
        for text in ["Beatriz.", "Sube el volumen", "Muchas gracias"] {
            assert_eq!(lesson(&open("UGN"), text, &ugn, &[], &[]), None, "{text}");
        }
        let word = Phrase { say: "Hoy trabajé con HeyGen en la mañana".into(), goal: Goal::Word("HeyGen".into()) };
        let learn = |text: &str| lesson(&word, text, &[], &[], &words());
        let taught = |heard: &str, sure| Some(Lesson::Word { text: "HeyGen".into(), heard: heard.into(), sure });
        assert_eq!(learn("Hoy trabajé con «Eigen» en la mañana."), taught("Eigen", true));
        assert_eq!(learn("Hoy trabajé con alguien en la mañana."), taught("alguien", false));
        assert_eq!(learn("Fotografía con Haydn en alemán."), taught("Haydn", true));
        for text in ["Hoy trabajé con HeyGen en la mañana.", "Hoy trabajé en la mañana.", "Palabras, papá.", ""] {
            assert_eq!(learn(text), None, "{text}");
        }
    }
}

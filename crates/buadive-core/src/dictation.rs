//! Dictation: what the user says is typed where the cursor is, without going through the model.
//!
//! It starts with "Modo dictado" and ends with "Fin del dictado", Stop, Esc or muting the microphone.
use crate::{shortcuts, spanish};
use parking_lot::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    Type(String),
    /// Press Backspace this many times.
    Erase(usize),
    /// A line break that never sends a message.
    Line,
    Paragraph,
}

type Writer = Box<dyn Fn(&[Edit]) -> anyhow::Result<()> + Send>;

/// Shared by the voice thread, which hears, and the app, which types.
#[derive(Default)]
pub struct Dictation(Mutex<State>);

#[derive(Default)]
struct State {
    on: bool,
    draft: Draft,
    writer: Option<Writer>,
}

/// What became of a sentence.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Not dictation. It is a request like any other.
    PassOn,
    Done,
    /// The text could not be typed, for the reason given.
    Failed(String),
}

impl Dictation {
    /// Without a writer, dictation cannot be started.
    pub fn set_writer(&self, write: impl Fn(&[Edit]) -> anyhow::Result<()> + Send + 'static) {
        self.0.lock().writer = Some(Box::new(write));
    }

    pub fn is_on(&self) -> bool {
        self.0.lock().on
    }

    pub fn stop(&self) {
        self.0.lock().on = false;
    }

    pub fn hear(&self, said: &str) -> Outcome {
        let mut state = self.0.lock();
        let state = &mut *state;
        let Some(write) = &state.writer else { return Outcome::PassOn };
        if !state.on {
            if !starts(said) {
                return Outcome::PassOn;
            }
            state.on = true;
            state.draft = Draft::default();
            return Outcome::Done;
        }
        if ends(said) {
            state.on = false;
            return Outcome::Done;
        }
        if sends(said) {
            // Sending is a request of its own, with its usual confirmation.
            state.on = false;
            return Outcome::PassOn;
        }
        let edits = state.draft.write(said);
        if edits.is_empty() {
            return Outcome::Done;
        }
        match write(&edits) {
            Ok(()) => Outcome::Done,
            Err(error) => {
                state.on = false;
                Outcome::Failed(error.to_string())
            }
        }
    }
}

fn plain(said: &str) -> String {
    let folded = spanish::fold(said);
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Whether the whole sentence is one of these commands, allowing for one misheard sound:
/// "Moto dictado", "Borrar eso".
fn is_one(said: &str, commands: &[&str]) -> bool {
    // One word alone is too easily another word: "Dictador".
    let tolerant = |c: &str| c.contains(' ') || c == "envialo";
    commands.iter().any(|c| *c == said || (tolerant(c) && c.split(' ').count() == said.split(' ').count() && shortcuts::sounds_like(said, c)))
}

fn starts(said: &str) -> bool {
    let text = plain(said);
    let text = ["por favor ", "oye ", "ok ", "ahora "].iter().find_map(|p| text.strip_prefix(p)).unwrap_or(&text);
    let text = text.strip_suffix(" por favor").unwrap_or(text);
    is_one(text, &["modo dictado", "modo de dictado", "dictado", "activa el dictado", "activa el modo dictado", "activa el modo de dictado", "activar dictado", "activar modo dictado", "inicia el dictado", "iniciar dictado", "empieza el dictado", "empieza a dictar", "empezar dictado", "comienza el dictado", "comenzar dictado", "abre el dictado", "quiero dictar", "voy a dictar", "te voy a dictar", "toma dictado", "escribe lo que digo", "escribe lo que te digo", "escribe lo que diga", "dictation mode", "start dictation", "start dictating"])
}

fn ends(said: &str) -> bool {
    is_one(&plain(said), &["fin del dictado", "fin de dictado", "fin dictado", "termina el dictado", "terminar dictado", "termina dictado", "deten el dictado", "detener dictado", "para el dictado", "cierra el dictado", "desactiva el dictado", "apaga el dictado", "sal del dictado", "salir del dictado", "deja de escribir", "deja de dictar", "listo el dictado", "stop dictation", "end dictation", "stop dictating"])
        || spanish::is_stop(said)
}

fn sends(said: &str) -> bool {
    is_one(&plain(said), &["envialo", "enviala", "envia", "enviar", "envia el mensaje", "enviar mensaje", "envia el correo", "manda el mensaje", "mandalo", "mandala", "send it"])
}

/// The end of the text typed so far, enough to continue it well.
#[derive(Default)]
struct Draft {
    last: Option<char>,
    /// The full stop at the end came with the pause, not from the user.
    soft_stop: bool,
    /// Characters typed for each sentence, for "Borra eso".
    typed: Vec<usize>,
}

/// Sentences don't usually start with these, so a pause before one was only a breath.
const GOES_ON: &[&str] = &["que", "de", "del", "al", "y", "e", "o", "u", "ni", "sino", "con", "sin", "porque"];

const OWNERS: &[&str] = &["la", "una", "esta", "esa", "otra", "nuestra", "su", "tu", "mi", "el", "un", "este", "ese", "otro", "nuestro", "cada", "de"];

impl Draft {
    fn write(&mut self, said: &str) -> Vec<Edit> {
        let said = said.trim();
        match plain(said).as_str() {
            "" => return Vec::new(),
            text if is_one(text, &["borra eso", "borra de eso", "borralo", "borra lo ultimo", "borra la ultima frase", "elimina eso", "borra lo que dije", "delete that"]) => {
                let count = self.typed.pop().unwrap_or(0);
                // What came before is unknown now, except that it ended a sentence or nothing.
                self.last = if self.typed.is_empty() { None } else { Some('.') };
                self.soft_stop = false;
                return if count > 0 { vec![Edit::Erase(count)] } else { Vec::new() };
            }
            _ => {}
        }
        if let Some(mark) = mark(&plain(said)) {
            return self.punctuate(mark);
        }

        let mut edits = Vec::new();
        let mut text = String::new();
        let mut count = 0;
        let tokens: Vec<&str> = said.split_whitespace().collect();
        let folded: Vec<String> = tokens.iter().map(|t| plain(t)).collect();
        let mut i = 0;
        while i < tokens.len() {
            let owned = i > 0 && OWNERS.contains(&folded[i - 1].as_str());
            let Some((length, spoken)) = command(&folded[i..]).filter(|(_, c)| !owned || matches!(c, Spoken::End)) else {
                self.word(tokens[i], &folded[i], &mut text, &mut edits);
                i += 1;
                continue;
            };
            i += length;
            match spoken {
                Spoken::Open(c) => {
                    if !self.fresh() { text.push(' '); }
                    text.push(c);
                    self.last = Some(c);
                }
                Spoken::Close(c) => {
                    text.push(c);
                    self.last = Some(c);
                }
                Spoken::Line | Spoken::Paragraph | Spoken::End => {
                    if spoken == Spoken::End && self.last.is_some_and(|c| c == ',' || c.is_alphanumeric()) {
                        if text.ends_with(',') { text.pop(); }
                        text.push('.');
                    }
                    count += text.chars().count() + 1 + usize::from(spoken != Spoken::Line);
                    if !text.is_empty() { edits.push(Edit::Type(std::mem::take(&mut text))); }
                    edits.push(if spoken == Spoken::Line { Edit::Line } else { Edit::Paragraph });
                    self.last = Some('\n');
                }
            }
        }
        count += text.chars().count();
        if !text.is_empty() { edits.push(Edit::Type(text)); }
        self.typed.push(count);
        self.soft_stop = self.last == Some('.');
        edits
    }

    /// Whether the next word starts a line or follows an opening mark, so it needs no space.
    fn fresh(&self) -> bool {
        self.last.is_none_or(|c| c.is_whitespace() || matches!(c, '“' | '(' | '¿' | '¡'))
    }

    fn word(&mut self, token: &str, folded: &str, text: &mut String, edits: &mut Vec<Edit>) {
        let starts_sentence = self.last.is_none_or(|c| matches!(c, '\n' | '.' | '?' | '!' | '…'));
        let mut token = token.to_owned();
        if text.is_empty() && edits.is_empty() && !self.typed.is_empty() {
            // The model writes every sentence with a capital and a full stop, also after a breath.
            let breath = self.soft_stop && GOES_ON.contains(&folded);
            if breath {
                edits.push(Edit::Erase(1));
            }
            if breath || !starts_sentence { token = lower_first(&token); }
        } else if starts_sentence {
            token = upper_first(&token);
        }
        if !self.fresh() { text.push(' '); }
        text.push_str(&token);
        self.last = token.chars().last();
        self.soft_stop = false;
    }

    /// "Coma" or "Signo de pregunta" said on its own.
    fn punctuate(&mut self, mark: char) -> Vec<Edit> {
        let mut edits = Vec::new();
        if self.soft_stop { edits.push(Edit::Erase(1)); }
        edits.push(Edit::Type(mark.to_string()));
        if let Some(count) = self.typed.last_mut() { *count += usize::from(!self.soft_stop); }
        self.last = Some(mark);
        self.soft_stop = false;
        edits
    }
}

fn mark(said: &str) -> Option<char> {
    Some(match said {
        "coma" => ',',
        "punto" | "punto seguido" => '.',
        "dos puntos" => ':',
        "punto y coma" => ';',
        "puntos suspensivos" | "tres puntos" => '…',
        "signo de pregunta" | "signo de interrogacion" | "cierra interrogacion" => '?',
        "signo de exclamacion" | "cierra exclamacion" => '!',
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spoken {
    Line,
    Paragraph,
    /// "Punto y aparte" ends the sentence too.
    End,
    Open(char),
    Close(char),
}

/// The command at the start of `words` and its length. Only phrases that are rarely meant as text.
fn command(words: &[String]) -> Option<(usize, Spoken)> {
    const COMMANDS: &[(&[&str], Spoken)] = &[
        (&["punto", "y", "aparte"], Spoken::End), (&["punto", "aparte"], Spoken::End),
        (&["nueva", "linea"], Spoken::Line), (&["salto", "de", "linea"], Spoken::Line), (&["siguiente", "linea"], Spoken::Line),
        (&["nuevo", "parrafo"], Spoken::Paragraph), (&["siguiente", "parrafo"], Spoken::Paragraph),
        (&["abre", "comillas"], Spoken::Open('“')), (&["abrir", "comillas"], Spoken::Open('“')),
        (&["cierra", "comillas"], Spoken::Close('”')), (&["cerrar", "comillas"], Spoken::Close('”')),
        (&["abre", "parentesis"], Spoken::Open('(')), (&["abrir", "parentesis"], Spoken::Open('(')),
        (&["cierra", "parentesis"], Spoken::Close(')')), (&["cerrar", "parentesis"], Spoken::Close(')')),
    ];
    COMMANDS.iter().find(|(phrase, _)| words.len() >= phrase.len() && phrase.iter().zip(words).all(|(a, b)| a == b))
        .map(|(phrase, spoken)| (phrase.len(), *spoken))
}

fn upper_first(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// Leaves "CNN" and "WhatsApp" alone.
fn lower_first(word: &str) -> String {
    if word.chars().skip(1).any(char::is_uppercase) { return word.to_owned(); }
    let mut chars = word.chars();
    chars.next().map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Arc};

    /// The text on screen after dictating these sentences.
    fn screen(said: &[&str]) -> String {
        let mut draft = Draft::default();
        let mut out = String::new();
        for sentence in said {
            for edit in draft.write(sentence) {
                match edit {
                    Edit::Type(text) => out += &text,
                    Edit::Erase(n) => for _ in 0..n { out.pop(); },
                    Edit::Line => out.push('\n'),
                    Edit::Paragraph => out += "\n\n",
                }
            }
        }
        out
    }

    #[test]
    fn sentences_follow_each_other_like_written_text() {
        assert_eq!(screen(&["Hola, Ana.", "Te escribo por la reunión."]), "Hola, Ana. Te escribo por la reunión.");
        assert_eq!(screen(&["Necesito el informe.", "Que me prometiste ayer."]), "Necesito el informe que me prometiste ayer.");
        assert_eq!(screen(&["Compra pan", "Leche y huevos."]), "Compra pan leche y huevos.");
        assert_eq!(screen(&["Compra pan", "CNN lo dijo."]), "Compra pan CNN lo dijo.");
        // A new sentence that starts with one of the words that also continue.
        assert_eq!(screen(&["¿Vienes?", "Y trae a Luis."]), "¿Vienes? Y trae a Luis.");
    }

    #[test]
    fn spoken_marks_become_marks() {
        assert_eq!(screen(&["Hola Ana, nueva línea, te escribo por la reunión."]), "Hola Ana,\nTe escribo por la reunión.");
        assert_eq!(screen(&["Eso es todo, punto y aparte, saludos."]), "Eso es todo.\n\nSaludos.");
        assert_eq!(screen(&["Hola.", "Coma", "Ana."]), "Hola, ana.");
        assert_eq!(screen(&["Dijo abre comillas ya voy cierra comillas y se fue."]), "Dijo “ya voy” y se fue.");
        assert_eq!(screen(&["¿Cómo estás", "Signo de pregunta"]), "¿Cómo estás?");
        assert_eq!(screen(&["Primero.", "Nuevo párrafo.", "Segundo."]), "Primero.\n\nSegundo.");
    }

    #[test]
    fn words_that_only_look_like_commands_are_text() {
        for text in ["Lanzamos una nueva línea de productos.", "El punto es importante.", "Come una coma.", "Escribe otro nuevo párrafo aquí."] {
            assert_eq!(screen(&[text]), text);
        }
    }

    #[test]
    fn the_last_sentence_can_be_taken_back() {
        assert_eq!(screen(&["Hola, Ana.", "Esto no va.", "Borra eso", "Esto sí."]), "Hola, Ana. Esto sí.");
        assert_eq!(screen(&["Hola.", "Borra eso", "Borra eso", "Buenos días."]), "Buenos días.");
        assert_eq!(screen(&["Uno.", "Dos, nueva línea, tres.", "Borra eso."]), "Uno.");
    }

    #[test]
    fn commands_survive_one_misheard_sound() {
        // As the speech model wrote them for four voices.
        assert!(starts("Moto dictado.") && starts("Activa el dictado.") && ends("Fin del dictado.") && sends("Envígalo."));
        for said in ["¡bora eso!", "Borrar eso.", "Borra de eso.", "Borra eso."] {
            assert_eq!(screen(&["Uno.", said]), "", "{said}");
        }
        for text in ["El fin del mercado.", "Borra el archivo.", "Modo avión.", "Dictador.", "Envía el lunes."] {
            assert!(!starts(text) && !ends(text) && !sends(text), "{text}");
            assert_eq!(screen(&[text]), text);
        }
    }

    #[test]
    fn it_starts_ends_and_leaves_sending_to_the_assistant() {
        let dictation = Dictation::default();
        assert_eq!(dictation.hear("Modo dictado"), Outcome::PassOn, "nobody can type yet");
        let (tx, rx) = mpsc::channel();
        dictation.set_writer(move |edits| Ok(tx.send(edits.to_vec())?));
        assert_eq!(dictation.hear("Abre Finder"), Outcome::PassOn);
        assert_eq!(dictation.hear("Por favor, activa el modo dictado."), Outcome::Done);
        assert_eq!(dictation.hear("Abre Finder."), Outcome::Done);
        assert_eq!(rx.try_recv().unwrap(), [Edit::Type("Abre Finder.".into())]);
        assert_eq!(dictation.hear("Fin del dictado."), Outcome::Done);
        assert!(!dictation.is_on() && rx.try_recv().is_err());
        dictation.hear("Voy a dictar");
        assert_eq!(dictation.hear("Envíalo."), Outcome::PassOn);
        assert!(!dictation.is_on());
        dictation.hear("Modo dictado");
        assert_eq!(dictation.hear("Para mañana necesito esto."), Outcome::Done);
        assert_eq!(dictation.hear("Detente"), Outcome::Done);
        assert!(!dictation.is_on());
        dictation.set_writer(|_| anyhow::bail!("no field"));
        dictation.hear("Modo dictado");
        assert_eq!(dictation.hear("Hola"), Outcome::Failed("no field".into()));
        assert!(!Arc::new(dictation).is_on());
    }
}

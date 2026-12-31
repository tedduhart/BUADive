//! The user's own words: names, brands and terms that a speech model doesn't know how to write.
use crate::{shortcuts, spanish};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Word {
    /// As it must be written.
    pub text: String,
    /// How the speech model wrote it when this user said it.
    #[serde(default)]
    pub heard: Vec<String>,
}

fn plain(text: &str) -> String {
    let folded = spanish::fold(text);
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Adds words separated by commas or lines. Returns how many were new.
pub fn add(words: &mut Vec<Word>, text: &str) -> usize {
    let before = words.len();
    for new in text.split([',', '\n', ';']).map(str::trim).filter(|w| (2..=60).contains(&w.chars().count())) {
        match words.iter_mut().find(|w| plain(&w.text) == plain(new)) {
            Some(old) => old.text = new.into(),
            None => words.push(Word { text: new.into(), heard: Vec::new() }),
        }
    }
    words.truncate(300);
    words.len().saturating_sub(before)
}

/// Whether `said` is a slip of `term`. Another ending makes another word: "fidelizadores" is not a
/// misheard "Fidelizador", nor "Marcelo" a misheard "Marcela".
fn is_slip(said: &str, term: &str) -> bool {
    let (a, b) = (shortcuts::sound(&said.replace(' ', "")), shortcuts::sound(&term.replace(' ', "")));
    let size = a.chars().count().min(b.chars().count());
    if a == b {
        return size >= 4;
    }
    let allowed = match size { 0..=5 => 0, 6..=9 => 1, _ => 2 };
    let same_start = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    let longest = a.chars().count().max(b.chars().count());
    shortcuts::distance(&a, &b) <= allowed && same_start + 2 < longest
}

/// `text` with the user's words written the way they want.
pub fn fix(text: &str, words: &[Word]) -> String {
    if words.is_empty() {
        return text.to_owned();
    }
    // Where each word of the text starts and ends, without its punctuation.
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for (at, c) in text.char_indices() {
        if !c.is_alphanumeric() { continue; }
        match spans.last_mut() {
            Some((_, end)) if *end == at => *end = at + c.len_utf8(),
            _ => spans.push((at, at + c.len_utf8())),
        }
    }
    let terms: Vec<(&Word, String, Vec<String>)> = words.iter()
        .map(|w| (w, plain(&w.text), w.heard.iter().map(|h| plain(h)).collect())).collect();
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut i) = (0, 0);
    while i < spans.len() {
        let hit = (1..=4.min(spans.len() - i)).rev().find_map(|n| {
            let group = &spans[i..i + n];
            // Only spaces between the words, or a hyphen as in "Hey-Gen".
            if group.windows(2).any(|w| text[w[0].1..w[1].0].chars().any(|c| !c.is_whitespace() && c != '-')) {
                return None;
            }
            let said = plain(&text[group[0].0..group[n - 1].1]);
            let exact = terms.iter().find(|(_, term, heard)| *term == said || heard.contains(&said));
            let exact = exact.or_else(|| terms.iter().find(|(w, ..)| shortcuts::spelled(&w.text)
                .is_some_and(|s| {
                    // "Un GN" is what a quick "UGN" sounds like. Letters are compared as they are said.
                    let letters: String = text[group[0].0..group[n - 1].1].split_whitespace()
                        .map(|t| shortcuts::spelled(t).unwrap_or_else(|| plain(t))).collect::<String>().replace(' ', "");
                    let (term, said) = (shortcuts::sound(&s.replace(' ', "")), shortcuts::sound(&letters));
                    let slip = usize::from(w.text.len() >= 3 && n > 1);
                    shortcuts::distance(&term, &said) <= slip
                })));
            exact.or_else(|| terms.iter().find(|(_, term, _)| {
                // In "a marcela" the name is already complete without its neighbour.
                let whole_without = |rest: Option<(&str, &str)>, first: bool| rest
                    .is_some_and(|(a, b)| { let part = if first { b } else { a }; part == term || is_slip(part, term) });
                n <= term.split(' ').count() + 1 && is_slip(&said, term)
                    && !whole_without(said.split_once(' '), true) && !whole_without(said.rsplit_once(' '), false)
            })).map(|(word, ..)| (n, word))
        });
        let Some((n, word)) = hit else {
            i += 1;
            continue;
        };
        out.push_str(&text[copied..spans[i].0]);
        out.push_str(&word.text);
        copied = spans[i + n - 1].1;
        i += n;
    }
    out.push_str(&text[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mine() -> Vec<Word> {
        let mut words = Vec::new();
        assert_eq!(add(&mut words, "Fidelizador, HeyGen, Marcela\nposgrado; After Effects, fidelizador, UGN"), 6);
        words[0].text = "Fidelizador".into();
        words[1].heard.push("Heian".into());
        words
    }

    #[test]
    fn the_users_words_are_written_their_way() {
        let words = mine();
        for (heard, fixed) in [
            ("Abre fidelisador, por favor.", "Abre Fidelizador, por favor."), ("El fideliza dor no carga.", "El Fidelizador no carga."),
            ("Hazlo en Heian y listo.", "Hazlo en HeyGen y listo."), ("Hazlo en hey gen.", "Hazlo en HeyGen."),
            ("El postgrado parte en marzo.", "El posgrado parte en marzo."), ("Llama a marcela.", "Llama a Marcela."), ("Dile a marsela que sí.", "Dile a Marcela que sí."),
            ("Ábrelo en after efects.", "Ábrelo en After Effects."), ("Trabajo en la u ge ene.", "Trabajo en la UGN."), ("Yo trabajé con un GN ayer.", "Yo trabajé con UGN ayer."),
        ] {
            assert_eq!(fix(heard, &words), fixed);
        }
    }

    #[test]
    fn other_words_stay_as_they_are() {
        let words = mine();
        for text in ["", "Los fidelizadores trabajan bien.", "Llama a Marcelo.", "Los posgrados son caros.", "Hay gente en la sala.",
            "Después, efectos especiales.", "¿Qué tal?", "La marca es nueva.", "Fidelizar cuesta.", "Compré un GMC rojo.", "Un gemelo es igual.", "Tengo un PC nuevo."] {
            assert_eq!(fix(text, &words), text);
        }
        assert_eq!(fix("fidelisador", &[]), "fidelisador");
    }
}

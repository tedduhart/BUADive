//! Finding a command in an app's menu bar by its name, as spoken or as the model writes it.
use crate::{shortcuts, spanish};

/// "Message > Mark All as Read", split into its titles.
pub type Path = Vec<String>;

pub fn display(path: &[String]) -> String {
    path.join(" > ")
}

/// Lower case words without accents, articles or the dots of "Export…".
fn words(text: &str) -> Vec<String> {
    spanish::fold(text).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
        .filter(|w| !matches!(*w, "el" | "la" | "los" | "las" | "the")).map(String::from).collect()
}

/// "Marca" and "marcar" name the same action, and so do "cierra" and "cerrar".
fn stem(word: &str) -> &str {
    let word = spanish::imperative(word);
    let word = word.strip_suffix('r').unwrap_or(word);
    if word.chars().count() > 3 { word.trim_end_matches(['a', 'e', 'i']) } else { word }
}

/// The command whose whole title was said: "Marca todos como leídos" for "Marcar todos como leídos".
/// Two words at least, because one alone comes up in any conversation.
pub fn spoken<'a>(said: &str, all: &'a [Path]) -> Option<&'a Path> {
    let said = words(&spanish::request(said));
    if !(2..=8).contains(&said.len()) {
        return None;
    }
    let mut hits = all.iter().filter(|path| {
        let title = words(path.last().map_or("", String::as_str));
        title.len() == said.len() && stem(&title[0]) == stem(&said[0])
            && title[1..].iter().zip(&said[1..]).all(|(a, b)| a == b || shortcuts::sounds_like(a, b))
    });
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

/// The one command that `name` gives exactly, as a title or as a path. The caller asks the user to
/// approve `name`, so nothing that is only similar may count.
pub fn exact<'a>(name: &str, all: &'a [Path]) -> Option<&'a Path> {
    let clean = |s: &str| s.trim().trim_end_matches(['…', '.']).trim().to_lowercase();
    let wanted: Vec<String> = name.split('>').map(clean).filter(|p| !p.is_empty()).collect();
    if wanted.is_empty() {
        return None;
    }
    let mut hits = all.iter().filter(|path| {
        path.len() >= wanted.len() && path[path.len() - wanted.len()..].iter().zip(&wanted).all(|(a, b)| clean(a) == *b)
    });
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

/// Commands that share words with `query`, best first.
pub fn similar<'a>(query: &str, all: &'a [Path], limit: usize) -> Vec<&'a Path> {
    let query = words(query);
    let matches = |a: &str, b: &str| {
        let (a, b) = (stem(a), stem(b));
        a == b || (a.len().min(b.len()) >= 4 && (a.starts_with(b) || b.starts_with(a)))
    };
    let mut scored: Vec<(usize, usize, &Path)> = all.iter().filter_map(|path| {
        let (title, parents) = path.split_last()?;
        let title = words(title);
        let parents: Vec<String> = parents.iter().flat_map(|p| words(p)).collect();
        let score: usize = query.iter().map(|q| {
            if title.iter().any(|t| matches(t, q)) { 3 } else { usize::from(parents.iter().any(|t| matches(t, q))) }
        }).sum();
        (score > 0).then_some((score, title.len(), path))
    }).collect();
    scored.sort_by_key(|(score, length, _)| (std::cmp::Reverse(*score), *length));
    scored.into_iter().take(limit).map(|(.., path)| path).collect()
}

/// "cmd+shift+e" from what the Accessibility API reports: the key and Carbon's modifier bits.
pub fn keys(key: &str, modifiers: i64) -> Option<String> {
    let key = key.trim().to_lowercase();
    if key.chars().count() != 1 {
        return None;
    }
    let mut out = String::new();
    for (bit, name) in [(4, "ctrl+"), (2, "option+"), (1, "shift+")] {
        if modifiers & bit != 0 { out += name; }
    }
    // Command is implied unless the fourth bit says otherwise.
    if modifiers & 8 == 0 { out.insert_str(0, "cmd+"); }
    Some(out + &key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outlook() -> Vec<Path> {
        ["Archivo > Nuevo > Correo electrónico", "Archivo > Cerrar ventana", "Edición > Eliminar", "Mensaje > Eliminar",
         "Mensaje > Marcar como leído", "Mensaje > Marcar todos como leídos", "Mensaje > Responder a todos", "Ver > Vista previa",
         "Efecto > Desenfocar y enfocar > Desenfoque gaussiano", "Archivo > Exportar…"]
            .map(|p| p.split(" > ").map(String::from).collect()).into()
    }

    #[test]
    fn a_title_said_out_loud_finds_its_command() {
        let all = outlook();
        let find = |said: &str| spoken(said, &all).map(|p| p.last().unwrap().as_str());
        for (said, title) in [
            ("Marca todos como leídos.", "Marcar todos como leídos"), ("Por favor, marcar todos como leidos", "Marcar todos como leídos"),
            ("Marca como leído", "Marcar como leído"), ("Responde a todos", "Responder a todos"),
            ("Desenfoque gausiano", "Desenfoque gaussiano"), ("Cierra la ventana", "Cerrar ventana"),
        ] {
            assert_eq!(find(said), Some(title), "{said}");
        }
        for said in ["", "Eliminar", "Exporta", "Marca todos los correos como leídos", "Nos vemos mañana", "Responde a María", "Vista de pájaro"] {
            assert_eq!(find(said), None, "{said}");
        }
    }

    #[test]
    fn only_a_complete_name_counts_as_exact() {
        let all = outlook();
        assert_eq!(exact("Mensaje > Marcar todos como leídos", &all).map(|p| display(p)).as_deref(), Some("Mensaje > Marcar todos como leídos"));
        assert!(exact("marcar todos como leídos", &all).is_some() && exact("Exportar...", &all).is_some());
        // Two menus have it, so the path decides.
        assert!(exact("Eliminar", &all).is_none() && exact("Edición > Eliminar", &all).is_some());
        for name in ["", " > ", "Marcar", "todos como leídos", "Mensaje", "Archivo > Eliminar"] {
            assert!(exact(name, &all).is_none(), "{name}");
        }
    }

    #[test]
    fn a_search_lists_the_closest_first() {
        let all = outlook();
        let first = |query: &str| similar(query, &all, 5).first().map(|p| display(p));
        assert_eq!(first("marcar todos leídos").as_deref(), Some("Mensaje > Marcar todos como leídos"));
        assert_eq!(first("desenfoque").as_deref(), Some("Efecto > Desenfocar y enfocar > Desenfoque gaussiano"));
        assert_eq!(similar("mensaje", &all, 10).len(), 4);
        assert!(similar("impresora", &all, 5).is_empty());
    }

    #[test]
    fn shortcuts_are_written_like_the_hotkey_tool_reads_them() {
        assert_eq!(keys("T", 2).as_deref(), Some("cmd+option+t"));
        assert_eq!(keys("E", 0).as_deref(), Some("cmd+e"));
        assert_eq!(keys("A", 5).as_deref(), Some("cmd+ctrl+shift+a"));
        assert_eq!(keys("K", 8).as_deref(), Some("k"));
        assert_eq!(keys("", 0), None);
    }
}

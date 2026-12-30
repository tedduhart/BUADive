//! Apps, sites and folders that open at once when they are named, without asking the model.
//!
//! The user's own list comes first, then a short list of common ones. A name is matched by how it
//! sounds, because speech models write "yutub", "espotifai" and "guasap" for well-known brands.
use crate::spanish;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub name: String,
    /// Other ways to say it.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// An address, a folder such as "~/Documents/Clientes", or the name of an app.
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Url(String),
    Path(String),
    App(String),
}

/// Name, other ways to say it, target. App names are the ones in the Mac's Applications folder,
/// which stay in English when macOS runs in Spanish.
const COMMON: &[(&str, &[&str], &str)] = &[
    ("YouTube", &["yutub", "yutu", "yu tub", "you tube"], "https://www.youtube.com/"),
    ("Gmail", &["gemeil", "jimeil", "correo de google"], "https://mail.google.com/"),
    ("Google", &["gugul"], "https://www.google.com/"),
    ("Google Drive", &["drive", "draiv"], "https://drive.google.com/"),
    ("Google Docs", &["docs"], "https://docs.google.com/"),
    ("Google Sheets", &["hojas de calculo de google", "sheets"], "https://sheets.google.com/"),
    ("Google Slides", &["presentaciones de google"], "https://slides.google.com/"),
    ("Google Calendar", &["calendario de google"], "https://calendar.google.com/"),
    ("Google Maps", &["mapas de google"], "https://maps.google.com/"),
    ("WhatsApp", &["wasap", "guasap", "watsap", "whats"], "https://web.whatsapp.com/"),
    ("Instagram", &["insta"], "https://www.instagram.com/"),
    ("Facebook", &["feisbuk", "face"], "https://www.facebook.com/"),
    ("TikTok", &["tic toc"], "https://www.tiktok.com/"),
    ("LinkedIn", &["linkedin", "linked in"], "https://www.linkedin.com/"),
    ("Netflix", &[], "https://www.netflix.com/"),
    ("ChatGPT", &["chat gpt", "chat ge pe te", "chat yi pi ti"], "https://chatgpt.com/"),
    ("Claude", &["clod", "cloud ai"], "https://claude.ai/"),
    ("Gemini", &["yemini", "geminis"], "https://gemini.google.com/"),
    ("GitHub", &["git hub", "guitjab"], "https://github.com/"),
    ("Canva", &["canvas"], "https://www.canva.com/"),
    ("Figma", &[], "https://www.figma.com/"),
    ("Notion", &["nocion"], "https://www.notion.so/"),
    ("Calculadora", &["calculator"], "Calculator"),
    ("Notas", &["las notas"], "Notes"),
    ("Calendario", &["agenda"], "Calendar"),
    ("Correo", &["mail"], "Mail"),
    ("Mensajes", &["imessage"], "Messages"),
    ("Fotos", &[], "Photos"),
    ("Recordatorios", &[], "Reminders"),
    ("Mapas", &[], "Maps"),
    ("Spotify", &["espotifai", "espotify", "spotifai"], "Spotify"),
    ("Safari", &[], "Safari"),
    ("Chrome", &["google chrome", "crom"], "Google Chrome"),
    ("Finder", &["el finder", "fainder"], "Finder"),
    ("Ajustes", &["ajustes del sistema", "configuracion", "preferencias"], "System Settings"),
    ("Descargas", &[], "Downloads"),
    ("Documentos", &[], "Documents"),
    ("Escritorio", &[], "Desktop"),
];

const FOLDERS: &[&str] = &["downloads", "documents", "desktop", "pictures", "movies"];

impl Shortcut {
    /// "Canva | https://www.canva.com" or "Clientes, carpeta clientes | ~/Documents/Clientes".
    pub fn parse(line: &str) -> Option<Self> {
        let (names, target) = line.split_once('|')?;
        let mut names = names.split(',').map(str::trim).filter(|n| !n.is_empty()).map(String::from);
        let target = target.trim();
        // A target that would run a program with options does not belong in a list of places.
        (!target.is_empty() && !target.contains(['\n', '"', '`'])).then_some(())?;
        Some(Self { name: names.next()?, aliases: names.collect(), target: target.into() })
    }

    pub fn destination(&self) -> Destination {
        destination(&self.target)
    }
}

fn destination(target: &str) -> Destination {
    let target = target.trim();
    let low = target.to_ascii_lowercase();
    if low.starts_with("https://") || low.starts_with("http://") {
        Destination::Url(target.into())
    } else if target.starts_with(['/', '~']) || FOLDERS.contains(&low.as_str()) {
        Destination::Path(target.into())
    } else if !target.contains(' ') && target.rsplit_once('.').is_some_and(|(site, end)| {
        !site.is_empty() && (2..=6).contains(&end.len()) && !end.eq_ignore_ascii_case("app")
            && end.chars().all(|c| c.is_ascii_alphabetic())
    }) || low.split_once('/').is_some_and(|(host, _)| host.contains('.') && !host.contains(' ')) {
        Destination::Url(format!("https://{target}"))
    } else {
        Destination::App(target.trim_end_matches(".app").into())
    }
}

/// How a name sounds to a Spanish speaker, so spellings of the same brand meet.
fn sound(name: &str) -> String {
    let folded = spanish::fold(name);
    let mut text: String = folded.chars().filter(|c| c.is_alphanumeric()).collect();
    for (from, to) in [
        ("you", "yu"), ("ph", "f"), ("sh", "s"), ("ch", "x"), ("qu", "k"), ("ck", "k"), ("ce", "se"), ("ci", "si"),
        ("ge", "je"), ("gi", "ji"), ("ll", "y"), ("oo", "u"), ("ee", "i"), ("w", "gu"), ("v", "b"), ("z", "s"), ("c", "k"), ("h", ""),
    ] {
        text = text.replace(from, to);
    }
    // "Spotify" is said "espotifai".
    if let Some(rest) = text.strip_prefix("es").filter(|r| r.starts_with(|c: char| !"aeiou".contains(c))) {
        text = format!("s{rest}");
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cost = last + usize::from(x != *y);
            last = row[j + 1];
            row[j + 1] = cost.min(last + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// One slip in a name of five or more sounds, two in a long one. Short names must match.
fn slips(sound: &str) -> usize {
    match sound.chars().count() {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    }
}

/// The place that `said` names, with its own spelling, or `None` when nothing or two places sound alike.
pub fn find(said: &str, mine: &[Shortcut]) -> Option<(String, Destination)> {
    let heard = sound(said);
    if heard.is_empty() {
        return None;
    }
    let own = mine.iter().map(|s| (s.name.as_str(), s.aliases.iter().map(String::as_str).collect::<Vec<_>>(), s.target.as_str()));
    let common = COMMON.iter().map(|(name, aliases, target)| (*name, aliases.to_vec(), *target));
    let mut best: Option<(usize, &str, &str)> = None;
    let mut tied = false;
    for (name, aliases, target) in own.chain(common) {
        let Some(off) = std::iter::once(name).chain(aliases).map(sound)
            .filter_map(|s| {
                let off = distance(&heard, &s);
                (off <= slips(&s).min(slips(&heard))).then_some(off)
            }).min()
        else {
            continue;
        };
        match best {
            // The user's own entry comes first and wins over a common one with the same name.
            Some((seen, _, other)) if off > seen || (off == seen && (off == 0 || other == target)) => {}
            Some((seen, ..)) if off == seen => tied = true,
            _ => {
                best = Some((off, name, target));
                tied = false;
            }
        }
    }
    best.filter(|_| !tied).map(|(_, name, target)| (name.to_owned(), destination(target)))
}

/// Names for the model, so it can recognize them in a misheard sentence. The user's own come first.
pub fn names(mine: &[Shortcut]) -> Vec<String> {
    let mut out: Vec<String> = mine.iter().map(|s| s.name.clone()).collect();
    out.extend(COMMON.iter().map(|c| c.0.to_owned()).filter(|n| !mine.iter().any(|s| s.name.eq_ignore_ascii_case(n))));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mine() -> Vec<Shortcut> {
        ["Clientes, carpeta clientes | ~/Documents/Clientes", "Panel de ventas | ventas.example.com/panel",
         "After Effects, after | Adobe After Effects 2026", "Canva | https://www.canva.com/projects"]
            .into_iter().map(|l| Shortcut::parse(l).unwrap()).collect()
    }

    #[test]
    fn brands_are_found_the_way_they_are_heard() {
        for (said, name) in [
            ("YouTube", "YouTube"), ("yutub", "YouTube"), ("you tube", "YouTube"), ("yutú", "YouTube"),
            ("espotifai", "Spotify"), ("spotify", "Spotify"), ("Spotifi", "Spotify"), ("guasap", "WhatsApp"), ("whatsapp", "WhatsApp"),
            ("instagram", "Instagram"), ("istagram", "Instagram"), ("calculadora", "Calculadora"), ("la calculadora", "Calculadora"),
            ("chat gpt", "ChatGPT"), ("gmail", "Gmail"), ("google drive", "Google Drive"), ("netflis", "Netflix"), ("notas", "Notas"), ("motas", "Notas"),
        ] {
            assert_eq!(find(said, &[]).map(|f| f.0).as_deref(), Some(name), "{said}");
        }
    }

    #[test]
    fn other_words_are_not_forced_into_a_brand() {
        for said in ["", "el correo de maria", "contrato", "nota de credito", "la puerta", "mesa", "reunion", "presupuesto"] {
            assert_eq!(find(said, &mine()), None, "{said}");
        }
    }

    #[test]
    fn the_users_own_places_come_first() {
        let found = |said: &str| find(said, &mine()).unwrap();
        assert_eq!(found("clientes").1, Destination::Path("~/Documents/Clientes".into()));
        assert_eq!(found("carpeta clientes").0, "Clientes");
        assert_eq!(found("panel de ventas").1, Destination::Url("https://ventas.example.com/panel".into()));
        assert_eq!(found("after effects").1, Destination::App("Adobe After Effects 2026".into()));
        assert_eq!(found("canva").1, Destination::Url("https://www.canva.com/projects".into()));
        assert_eq!(find("descargas", &[]).unwrap().1, Destination::Path("Downloads".into()));
        assert!(names(&mine()).starts_with(&["Clientes".into(), "Panel de ventas".into()]));
        assert_eq!(names(&mine()).iter().filter(|n| *n == "Canva").count(), 1);
    }

    #[test]
    fn lines_without_a_target_are_rejected() {
        for line in ["", "Canva", "| https://x.com", "Canva |", "Canva | \"open\" -a"] {
            assert_eq!(Shortcut::parse(line), None, "{line}");
        }
    }
}

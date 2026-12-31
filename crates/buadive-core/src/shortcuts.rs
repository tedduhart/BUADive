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
    ("Google Drive", &["drive", "draiv", "drai", "drei"], "https://drive.google.com/"),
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
    ("Notion", &["nocion", "nouchon"], "https://www.notion.so/"),
    ("Calculadora", &["calculator"], "Calculator"),
    ("Notas", &["las notas"], "Notes"),
    ("Calendario", &["agenda"], "Calendar"),
    ("Correo", &["mail"], "Mail"),
    ("Mensajes", &["imessage"], "Messages"),
    ("Fotos", &[], "Photos"),
    ("Recordatorios", &[], "Reminders"),
    ("Mapas", &[], "Maps"),
    ("Contactos", &[], "Contacts"),
    ("Vista previa", &["preview"], "Preview"),
    ("Notas de voz", &["grabadora"], "Voice Memos"),
    ("Monitor de actividad", &[], "Activity Monitor"),
    ("Spotify", &["espotifai", "espotify", "spotifai"], "Spotify"),
    ("Safari", &[], "Safari"),
    ("Chrome", &["google chrome", "crom"], "Google Chrome"),
    ("Finder", &["el finder", "fainder"], "Finder"),
    ("Reloj", &[], "Clock"),
    ("Ajustes", &["ajustes del sistema", "configuracion", "preferencias"], "System Settings"),
    ("Descargas", &[], "Downloads"),
    ("Documentos", &[], "Documents"),
    ("Escritorio", &[], "Desktop"),
];

/// Common places whose name is an everyday word.
const ORDINARY: &[&str] = &["Calculadora", "Notas", "Calendario", "Correo", "Mensajes", "Fotos", "Recordatorios", "Mapas",
    "Contactos", "Reloj", "Ajustes", "Descargas", "Documentos", "Escritorio"];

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
pub(crate) fn sound(name: &str) -> String {
    let folded = spanish::fold(name);
    let mut text: String = folded.chars().filter(|c| c.is_alphanumeric()).collect();
    for (from, to) in [
        ("x", "ks"), ("you", "yu"), ("ph", "f"), ("sh", "s"), ("ch", "x"), ("qu", "k"), ("ck", "k"), ("ce", "se"), ("ci", "si"),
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

pub(crate) fn distance(a: &str, b: &str) -> usize {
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

/// Whether two words are the same or one slip apart by ear, for words long enough to tell.
pub(crate) fn sounds_like(a: &str, b: &str) -> bool {
    let (a, b) = (sound(a), sound(b));
    a == b || distance(&a, &b) <= slips(&a).min(slips(&b)).min(1)
}

/// One slip in a name of five or more sounds, two in a long one. Short names must match.
fn slips(sound: &str) -> usize {
    match sound.chars().count() {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    }
}

/// The cost of hearing `a` as `b`, in halves: sounds that are easily confused cost half as much.
fn confusion(a: &str, b: &str) -> usize {
    const CLOSE: &[&str] = &["bpfm", "dtr", "gkj", "sxj", "mn", "lr", "iey", "aeo", "ou", "ug", "lnr", "xty"];
    let cost = |x: char, y: char| if x == y { 0 } else if CLOSE.iter().any(|c| c.contains(x) && c.contains(y)) { 1 } else { 2 };
    let skip = |c: char| if "aeiou".contains(c) { 1 } else { 2 };
    let b: Vec<char> = b.chars().collect();
    let mut row = vec![0];
    for c in &b { row.push(row[row.len() - 1] + skip(*c)); }
    for x in a.chars() {
        let mut last = row[0];
        row[0] += skip(x);
        for (j, y) in b.iter().enumerate() {
            let swap = last + cost(x, *y);
            last = row[j + 1];
            row[j + 1] = swap.min(last + skip(x)).min(row[j] + skip(*y));
        }
    }
    row[b.len()]
}

/// What people call "Adobe Photoshop 2026", "Microsoft Teams" or "Final Cut Pro".
fn short(name: &str) -> Option<&str> {
    let mut out = ["Microsoft ", "Adobe ", "Google ", "Apple "].iter().find_map(|maker| name.strip_prefix(maker)).unwrap_or(name);
    out = out.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '.');
    for end in [" Pro", " CC", " Classic", " Desktop", " (Beta)"] {
        out = out.strip_suffix(end).unwrap_or(out);
    }
    (out.len() >= 3 && out != name).then_some(out)
}

/// How Spanish speakers say "UGN": "u ge ene". Only for short names in capitals.
pub(crate) fn spelled(name: &str) -> Option<String> {
    if !(2..=5).contains(&name.len()) || !name.chars().all(|c| c.is_ascii_uppercase()) {
        return None;
    }
    let letter = |c| match c {
        'B' => "be", 'C' => "ce", 'D' => "de", 'F' => "efe", 'G' => "ge", 'H' => "ache", 'J' => "jota", 'K' => "ka", 'L' => "ele", 'M' => "eme",
        'N' => "ene", 'P' => "pe", 'Q' => "cu", 'R' => "erre", 'S' => "ese", 'T' => "te", 'V' => "ve", 'W' => "doble ve", 'X' => "equis", 'Y' => "ye",
        'Z' => "zeta", 'A' => "a", 'E' => "e", 'I' => "i", 'O' => "o", _ => "u",
    };
    Some(name.chars().map(letter).collect::<Vec<_>>().join(" "))
}

/// Whether hearing `heard` means one of the things that the folder or app `place` holds:
/// "Abre el documento" is one document, not the Documents folder.
fn is_one_of(heard: &str, place: &str) -> bool {
    place.strip_suffix('s').is_some_and(|one| one == heard && one.ends_with(['a', 'e', 'o']))
}

/// Every place: the user's own, the common ones, then the apps installed on this computer.
fn places<'a>(mine: &'a [Shortcut], installed: &'a [String]) -> impl Iterator<Item = (&'a str, Vec<&'a str>, &'a str)> {
    mine.iter().map(|s| (s.name.as_str(), s.aliases.iter().map(String::as_str).chain(short(&s.name)).collect(), s.target.as_str()))
        // The user's own address for "Claude" also counts for the ways it is misheard.
        .chain(COMMON.iter().map(|(name, aliases, target)| (*name, aliases.to_vec(),
            mine.iter().find(|s| s.name.eq_ignore_ascii_case(name)).map_or(*target, |s| s.target.as_str()))))
        .chain(installed.iter().map(|app| (app.as_str(), short(app).into_iter().collect(), app.as_str())))
}

/// The place that `said` names, with its own spelling, or `None` when nothing or two places sound alike.
pub fn find(said: &str, mine: &[Shortcut]) -> Option<(String, Destination)> {
    find_in(said, mine, &[])
}

fn find_in(said: &str, mine: &[Shortcut], installed: &[String]) -> Option<(String, Destination)> {
    let heard = sound(said);
    if heard.is_empty() {
        return None;
    }
    let mut best: Option<(usize, &str, &str)> = None;
    let mut tied = false;
    for (name, aliases, target) in places(mine, installed) {
        let Some(off) = std::iter::once(name).chain(aliases).map(sound).chain(spelled(name).map(|s| sound(&s)))
            .filter_map(|s| {
                let off = distance(&heard, &s);
                (off <= slips(&s).min(slips(&heard)) && !is_one_of(&heard, &s)).then_some(off)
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

/// The place that sounds most like `said`, when it is close enough and clearly closer than the rest.
fn nearest(said: &str, mine: &[Shortcut], installed: &[String]) -> Option<(String, Destination)> {
    let heard = sound(said);
    let size = heard.chars().count();
    if size < 4 || said.split(' ').count() > 4 {
        return None;
    }
    // Percent of the name that would have to be misheard.
    let mut all: Vec<(usize, &str, &str)> = places(mine, installed).filter_map(|(name, aliases, target)| {
        std::iter::once(name).chain(aliases).map(|n| {
            let s = sound(n);
            if is_one_of(&heard, &s) { 100 } else { confusion(&heard, &s) * 50 / size.max(s.chars().count()).max(1) }
        }).min().map(|off| (off, name, target))
    }).collect();
    all.sort_by_key(|p| p.0);
    let &(off, name, target) = all.first()?;
    let next = all.iter().find(|p| p.2 != target && !p.1.eq_ignore_ascii_case(name)).map_or(100, |p| p.0);
    (off <= NEAR && next >= off + APART).then(|| (name.to_owned(), destination(target)))
}

/// Strict on purpose. Out of 1,000 everyday sentences only requests such as "Abre el correo" open something.
const NEAR: usize = 20;
const APART: usize = 6;

/// What speech models write for "Claude" said in Spanish, right after "abre". A Mac has an app called
/// Clock, which Spanish speakers call "el reloj". Only these exact words, because "Claro" is a company.
const CLAUDE: &[&str] = &["clock", "cloud", "club", "clo", "claw", "clod", "clot", "clog", "clon", "clone", "clones", "claud", "clau", "clow",
    "klaus", "claus", "crow", "glo", "cloro", "clavo", "cloude", "clode", "cloth", "clout"];

/// A place asked for out loud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spoken {
    pub name: String,
    pub place: Destination,
    pub back: bool,
    pub goes_on: bool,
}

fn meant_claude(asked: &mut spanish::Opening, mine: &[Shortcut]) {
    let own = mine.iter().any(|s| std::iter::once(&s.name).chain(&s.aliases).any(|n| spanish::fold(n) == asked.name));
    if CLAUDE.contains(&asked.name.as_str()) && !own {
        asked.name = "claude".into();
        asked.noun = false;
    }
}

/// "Ari, WhatsApp" and "Alguien WhatsApp": a quick "abre" turns into any short word with an A. Only
/// for a whole sentence that ends in the exact name of a brand.
fn after_a_blurred_verb(said: &str, mine: &[Shortcut], installed: &[String]) -> Option<Spoken> {
    const MEANT: &[&str] = &["amo", "ama", "antes", "ante", "algun", "alguna", "aquel", "aquella", "aquella", "aun", "aqui", "asi", "alla", "ahi", "anda", "arriba", "abajo", "adios"];
    let (first, name) = said.split_once(' ')?;
    let blurred = (3..=7).contains(&first.len()) && first.starts_with(['a', 'h']) && first.trim_start_matches('h').starts_with('a') && !MEANT.contains(&first);
    if !blurred || name.split(' ').count() > 3 {
        return None;
    }
    let (found, place) = find_in(name, mine, installed)?;
    let exact = std::iter::once(found.as_str()).chain(short(&found)).any(|n| sound(n) == sound(name));
    (exact && !ORDINARY.contains(&found.as_str())).then_some(Spoken { name: found, place, back: false, goes_on: false })
}

/// The place that a spoken sentence asks to open, allowing for one part of it being misheard: the
/// verb when the name is clear ("Ahora Finder"), or the name when the verb is ("Abre el fikma").
pub fn spoken(raw: &str, mine: &[Shortcut], installed: &[String]) -> Option<Spoken> {
    let found = |o: spanish::Opening, (name, place): (String, Destination)| Spoken { name, place, back: o.back, goes_on: o.goes_on };
    // A whole sentence that this user's voice is known to turn into.
    let whole = spanish::fold(raw).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    if let Some(s) = mine.iter().find(|s| s.aliases.iter().any(|a| a.strip_prefix('=').is_some_and(|said| said == whole))) {
        return Some(Spoken { name: s.name.clone(), place: s.destination(), back: false, goes_on: false });
    }
    if let Some(mut o) = spanish::opening(raw) {
        // "WhatsApp web" is WhatsApp, unless the user has a place with that name.
        meant_claude(&mut o, mine);
        if find_in(&o.name, mine, installed).is_none() && let Some(name) = ON_THE_WEB.iter().find_map(|end| o.name.strip_suffix(end)) {
            o.name = name.trim().to_owned();
        }
        if let Some(hit) = find_in(&o.name, mine, installed) {
            // "Abre la firma" is about a signature. A brand after "la" has to match exactly.
            let exact = std::iter::once(hit.0.as_str()).chain(short(&hit.0)).any(|n| sound(n) == sound(&o.name));
            let expected = !o.noun || exact || ORDINARY.contains(&hit.0.as_str()) 
                || (mine.iter().any(|m| m.name == hit.0) && !COMMON.iter().any(|c| c.0.eq_ignore_ascii_case(&hit.0)));
            return expected.then(|| found(o, hit));
        }
        if o.noun || o.goes_on {
            return None;
        }
        return nearest(&o.name, mine, installed).map(|hit| found(o, hit));
    }
    let Some(repaired) = spanish::repair_opening(raw) else { return after_a_blurred_verb(&whole, mine, installed) };
    let mut o = spanish::opening(&repaired).filter(|o| !o.goes_on)?;
    meant_claude(&mut o, mine);
    let hit = find_in(&o.name, mine, installed)?;
    // "Ahora el calendario" is something people say. "Ahora descargas" and "Ahora el Finder" aren't.
    if (o.noun || repaired.starts_with("abre el ")) && ORDINARY.contains(&hit.0.as_str()) {
        return None;
    }
    Some(found(o, hit))
}

/// An address without what doesn't matter: "chatgpt.com" for "https://www.chatgpt.com/".
fn plain_address(url: &str) -> String {
    let url = url.trim_end_matches('/').to_ascii_lowercase();
    let url = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(&url);
    url.strip_prefix("www.").unwrap_or(url).to_owned()
}

/// Said at the end of "Abre WhatsApp web" or "Abre ChatGPT en Chrome".
const ON_THE_WEB: &[&str] = &[" web", " en la web", " en chrome", " en google chrome", " en safari", " en el navegador", " en internet", " en el browser"];

/// Whether the user asked for the site and not for the app.
pub fn wants_the_site(said: &str) -> bool {
    let said = spanish::fold(said);
    let said = said.trim().trim_end_matches(|c: char| !c.is_alphanumeric());
    ON_THE_WEB.iter().any(|end| said.ends_with(end)) || said.split(' ').any(|w| matches!(w, "pagina" | "sitio" | "website" | "browser"))
}

/// The installed app of a well-known site, when `url` is its front page. A page inside the site has
/// no counterpart in the app. Google's apps on a computer only sync files, so they don't count.
pub fn app_of_site(url: &str, installed: &[String]) -> Option<String> {
    let letters = |s: &str| spanish::fold(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let url = plain_address(url);
    // Other front pages of the same service.
    let url = match url.as_str() { "whatsapp.com" => "web.whatsapp.com", "chat.openai.com" => "chatgpt.com", "claude.com" => "claude.ai", url => url };
    let (name, ..) = COMMON.iter().find(|(name, _, target)| !name.starts_with("Google") && plain_address(target) == url)?;
    // WhatsApp's name starts with an invisible mark on a Mac.
    installed.iter().any(|app| letters(app) == letters(name)).then(|| (*name).to_owned())
}

/// The known place at this address or path. A page inside a site is not the site.
pub(crate) fn holding(place: &Destination, mine: &[Shortcut]) -> Option<(String, Destination)> {
    let plain = |d: &Destination| match d {
        Destination::Url(u) => plain_address(u),
        Destination::Path(p) | Destination::App(p) => p.trim_end_matches('/').to_ascii_lowercase(),
    };
    places(mine, &[]).map(|(name, _, target)| (name.to_owned(), destination(target)))
        .find(|(_, d)| std::mem::discriminant(d) == std::mem::discriminant(place) && plain(d) == plain(place))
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
    fn one_misheard_part_is_enough_to_understand_the_rest() {
        let installed: Vec<String> = ["Microsoft Teams", "Final Cut Pro", "Adobe Photoshop 2026", "Google Chrome", "Slack"].map(String::from).into();
        let open = |said: &str| spoken(said, &mine(), &installed).map(|s| s.name);
        for (said, name) in [
            ("Ahora Finder.", "Finder"), ("Vea Finder", "Finder"), ("Bea Finder", "Finder"), ("Ver Finder", "Finder"), ("Be a finder.", "Finder"),
            ("Abra el Finder", "Finder"), ("Ahora el Instagram.", "Instagram"), ("Vea Safari.", "Safari"), ("Ahora descargas.", "Descargas"),
            ("Abre Teams", "Microsoft Teams"), ("Vea Final Cut.", "Final Cut Pro"), ("Abre Fotochop", "Adobe Photoshop 2026"),
            ("Ari, WhatsApp.", "WhatsApp"), ("¿Alguien WhatsApp?", "WhatsApp"), ("Audio WhatsApp.", "WhatsApp"), ("Hay WhatsApp", "WhatsApp"),
            ("Abre Kanva", "Canva"), ("Abre el eslac", "Slack"), ("Abre Chrome", "Chrome"),
        ] {
            assert_eq!(open(said).as_deref(), Some(name), "{said}");
        }
        for said in [
            "Ahora voy", "Ahora el calendario", "Ver la puerta", "Vea usted", "Abre la ventana", "Abre el documento", "Abre el mensaje", "Abre el banner",
            "Abre el candado", "Abre el informe", "Ahora Finder no funciona", "Me gusta Instagram", "Estoy usando Teams", "Amo Spotify", "A Instagram", "Aquí WhatsApp", "Alguien quiere WhatsApp", "Uso Slack", "Hay notas", "Abre la firma", "",
        ] {
            assert_eq!(open(said), None, "{said}");
        }
    }

    #[test]
    fn claude_is_not_a_clock() {
        let installed: Vec<String> = ["Clock", "Claude"].map(String::from).into();
        let open = |said: &str, mine: &[Shortcut]| spoken(said, mine, &installed).map(|s| s.name);
        for said in ["Abre Claude", "Abre Clock.", "Abre el clo.", "Abre Cloud", "Abre cloro.", "Ahora Clock", "Abre el club."] {
            assert_eq!(open(said, &[]).as_deref(), Some("Claude"), "{said}");
        }
        assert_eq!(open("Abre el reloj", &[]).as_deref(), Some("Reloj"));
        for said in ["Abre Claro", "El club está cerrado", "Compra cloro", "Abre la clave"] {
            assert_eq!(open(said, &[]), None, "{said}");
        }
        let figma = [Shortcut::parse("Figma | figma.com/files").unwrap()];
        assert_eq!(spoken("Abre la firma", &figma, &[]), None);
        assert_eq!(spoken("Abre Figma", &figma, &[]).unwrap().place, Destination::Url("https://figma.com/files".into()));
        // The user's own names win, and so does their address for Claude.
        let mine = ["Club | club.example.com", "Claude | claude.ai/projects"].map(|l| Shortcut::parse(l).unwrap());
        assert_eq!(open("Abre el club", &mine).as_deref(), Some("Club"));
        assert_eq!(spoken("Abre Clock", &mine, &installed).unwrap().place, Destination::Url("https://claude.ai/projects".into()));
    }

    #[test]
    fn an_installed_app_is_preferred_to_its_site() {
        let installed: Vec<String> = ["ChatGPT", "\u{200e}WhatsApp", "Google Drive", "Clock"].map(String::from).into();
        let app = |url: &str| app_of_site(url, &installed);
        assert_eq!(app("https://chatgpt.com/").as_deref(), Some("ChatGPT"));
        assert_eq!(app("https://web.whatsapp.com").as_deref(), Some("WhatsApp"));
        assert_eq!(app("https://www.whatsapp.com/").as_deref(), Some("WhatsApp"));
        for url in ["https://chatgpt.com/c/123", "https://drive.google.com/", "https://claude.ai/", "https://chatgpt.com.example.com/", ""] {
            assert_eq!(app(url), None, "{url}");
        }
        for said in ["Abre WhatsApp web", "Abre ChatGPT en Chrome.", "Abre la página de ChatGPT", "Abre Claude en el navegador"] {
            assert!(wants_the_site(said), "{said}");
            assert!(matches!(spoken(said, &[], &installed).map(|s| s.place), Some(Destination::Url(_))), "{said}");
        }
        assert!(!wants_the_site("Abre WhatsApp") && !wants_the_site("Abre ChatGPT."));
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

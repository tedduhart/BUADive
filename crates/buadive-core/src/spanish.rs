//! Spanish command phrases, mapped onto the English ones the local matchers already know, and the
//! Spanish labels of controls that send, publish, buy, move money or delete.
//!
//! A command must match a known phrase completely after polite words are removed, so "baja" scrolls
//! and "baja el archivo" goes to the model. The model always receives the user's own words.

/// Whole utterances. The first verb is in the "tú" imperative: `imperative` brings "abrir", "abra"
/// and "ábreme" here.
const PHRASES: &[(&str, &[&str])] = &[
    ("stop", &[
        "para", "para para", "para eso", "para ya", "detente", "deten eso", "deten", "alto", "basta", "basta ya", "frena", "stop",
        "quieto", "no sigas", "deja de escribir", "deja de hacer clic", "deja de dibujar", "no hagas nada", "no toques nada",
    ]),
    ("cancel", &["cancela", "cancela eso", "cancela la tarea"]),
    ("stop everything", &["para todo", "deten todo", "cancela todo"]),
    ("wait", &["espera", "espera un poco", "espera un momento", "espera un segundo", "un momento", "un segundo", "esperate"]),
    ("scratch that", &["olvidalo", "olvida eso", "dejalo", "deja eso", "deja", "descarta eso"]),
    ("never mind", &["no importa", "da igual", "da lo mismo", "nada", "no nada", "no te preocupes"]),
    ("continue", &["continua", "sigue", "sigue asi", "adelante", "dale", "prosigue"]),
    ("yes", &["si", "asi es", "claro", "claro que si", "por supuesto"]),
    ("no", &["no"]),
    ("okay", &["de acuerdo", "esta bien", "vale", "listo"]),
    ("go back", &["atras", "vuelve", "vuelve atras", "ve atras", "vuelve a la pagina anterior", "pagina anterior", "ve a la pagina anterior"]),
    ("go forward", &["avanza", "ve adelante", "pagina siguiente", "ve a la pagina siguiente"]),
    ("refresh page", &["actualiza", "actualiza la pagina", "recarga", "recarga la pagina", "refresca", "refresca la pagina"]),
    ("close tab", &["cierra la pestana", "cierra esta pestana", "cierra pestana", "cierra la pagina", "cierra esta pagina"]),
    ("new tab", &["nueva pestana", "pestana nueva", "abre una pestana", "abre una pestana nueva", "abre una nueva pestana", "abre otra pestana"]),
    ("next tab", &["siguiente pestana", "pestana siguiente", "ve a la siguiente pestana", "cambia de pestana", "cambia a la siguiente pestana"]),
    ("previous tab", &["pestana anterior", "ve a la pestana anterior", "vuelve a la pestana anterior", "cambia a la pestana anterior"]),
    ("reopen closed tab", &["reabre la pestana", "reabre la ultima pestana", "vuelve a abrir la pestana", "vuelve a abrir la ultima pestana"]),
    ("undo", &["deshaz", "deshaz eso", "deshaz lo ultimo", "deshaz el ultimo cambio"]),
    ("redo", &["rehaz", "rehaz eso"]),
    ("copy", &["copia", "copia eso", "copia esto", "copia el texto", "copialo"]),
    ("paste", &["pega", "pega eso", "pega esto", "pega aqui", "pegalo", "pegalo aqui", "pega el texto"]),
    ("cut", &["corta el texto", "corta esto", "cortalo"]),
    ("select all", &["selecciona todo", "selecciona todo el texto", "marca todo"]),
    ("save", &["guarda", "guardalo", "guarda esto", "guarda el archivo", "guarda el documento", "guarda los cambios"]),
    ("zoom in", &["acerca", "acercate", "haz zoom", "zoom", "aumenta el zoom", "agranda la pagina"]),
    ("zoom out", &["aleja", "alejate", "quita zoom", "reduce el zoom", "achica la pagina"]),
    ("reset zoom", &["zoom normal", "tamano normal", "quita el zoom"]),
    ("find on page", &["busca en la pagina", "busca en esta pagina"]),
    ("press enter", &["presiona enter", "aprieta enter", "pulsa enter", "dale enter", "dale a enter", "enter"]),
    ("press escape", &["presiona escape", "aprieta escape", "pulsa escape", "escape"]),
    ("volume up", &[
        "sube el volumen", "sube un poco el volumen", "sube volumen", "sube el sonido", "mas fuerte", "un poco mas fuerte",
        "aumenta el volumen", "pon mas fuerte", "mas volumen",
    ]),
    ("volume down", &[
        "baja el volumen", "baja un poco el volumen", "baja volumen", "baja el sonido", "mas bajito", "un poco mas bajo el volumen",
        "reduce el volumen", "menos volumen",
    ]),
    ("mute", &["silencia", "silencia el sonido", "quita el sonido", "quita el volumen", "silencio", "pon en silencio", "mutea"]),
    ("unmute", &["activa el sonido", "pon el sonido", "quita el silencio"]),
    ("pause", &["pausa", "pon pausa", "pon en pausa", "pausa la musica", "pausa el video", "para la musica", "para el video"]),
    ("play", &["reproduce", "dale play", "play", "quita la pausa", "reanuda", "reanuda la musica", "reanuda el video"]),
    ("fullscreen", &["pantalla completa", "pon pantalla completa", "pon en pantalla completa", "pon el video en pantalla completa"]),
    ("exit fullscreen", &["sal de pantalla completa", "sal de la pantalla completa", "quita la pantalla completa", "quita pantalla completa"]),
    ("next track", &["siguiente cancion", "cancion siguiente", "cambia la cancion", "cambia de cancion", "pasa la cancion", "salta la cancion"]),
    ("previous track", &["cancion anterior", "vuelve a la cancion anterior", "pon la cancion anterior"]),
    ("minimize window", &["minimiza", "minimiza la ventana", "minimiza esta ventana"]),
    ("maximize window", &["maximiza", "maximiza la ventana", "agranda la ventana"]),
    ("page down", &["baja una pagina"]),
    ("page up", &["sube una pagina"]),
    ("scroll down", &["baja", "baja mas", "baja la pagina", "sigue bajando", "mas abajo", "hacia abajo", "abajo"]),
    ("scroll down a bit", &["baja un poco", "baja un poco mas", "baja un poquito", "un poco mas abajo"]),
    ("scroll up", &["sube", "sube mas", "sube la pagina", "sigue subiendo", "mas arriba", "hacia arriba", "arriba"]),
    ("scroll up a bit", &["sube un poco", "sube un poco mas", "sube un poquito", "un poco mas arriba"]),
    ("scroll to the top", &[
        "sube al principio", "sube al inicio", "sube hasta arriba", "sube todo", "ve al principio", "ve al inicio de la pagina",
        "ve hasta arriba", "ve arriba del todo", "vuelve arriba",
    ]),
    ("scroll to the bottom", &["baja al final", "baja hasta abajo", "baja todo", "baja hasta el final", "ve al final", "ve al final de la pagina", "ve hasta abajo"]),
];

const FILLERS: &[&str] = &[
    "eh", "em", "este", "bueno", "ya", "a ver", "oye", "mira", "hola", "ok", "okay", "ahora", "entonces", "por favor", "porfa", "porfavor",
    "porfis", "me puedes", "puedes", "podrias", "me podrias", "quiero que", "quisiera que", "necesito que", "quiero", "necesito",
    "por fa", "y", "me", "superdive", "super dive", "super daiv", "superdaiv",
];

const TRAILERS: &[&str] = &[
    "por favor", "porfa", "porfavor", "porfis", "por fa", "gracias", "ahora", "ya", "ahora mismo", "al tiro", "altiro", "rapido",
    "de nuevo", "pues", "po",
];

/// Verb forms people use to ask for the same thing, including "vos" and "usted".
const VERBS: &[(&str, &[&str])] = &[
    ("abre", &["abrir", "abras", "abra", "abreme", "abri", "abrirme", "abrime", "lanza", "lanzar", "inicia", "iniciar", "ejecuta"]),
    ("cierra", &["cerrar", "cierres", "cierre", "cierrame", "cerra"]),
    ("pon", &["poner", "pongas", "ponga", "ponme", "ponerme", "pone", "poneme", "coloca", "colocar"]),
    ("busca", &["buscar", "busques", "busque", "buscame", "buscarme", "encuentra", "encuentrame"]),
    ("ve", &["ir", "vaya", "vayas", "anda", "vamos", "entra", "entrar", "navega", "llevame"]),
    ("vuelve", &["volver", "vuelvas", "vuelva", "volve", "regresa", "regresar", "regrese", "devuelvete"]),
    ("sube", &["subir", "subas", "suba", "subi", "subele"]),
    ("baja", &["bajar", "bajes", "baje", "bajale"]),
    ("muestra", &["mostrar", "muestres", "muestre", "muestrame", "mostrame", "ensename"]),
    ("deten", &["detener", "detenga", "detengas"]),
    ("detente", &["detengase"]),
    ("para", &["parar", "pares", "pare", "parate"]),
    ("cancela", &["cancelar", "canceles", "cancele"]),
    ("espera", &["esperar", "espere", "esperes"]),
    ("continua", &["continuar", "continue"]),
    ("sigue", &["seguir", "siga", "segui"]),
    ("quita", &["quitar", "quites", "quite", "quitale", "saca", "sacar", "sacale"]),
    ("silencia", &["silenciar", "silencie"]),
    ("guarda", &["guardar", "guardes", "guarde"]),
    ("copia", &["copiar", "copies", "copie"]),
    ("pega", &["pegar", "pegues", "pegue"]),
    ("corta", &["cortar", "cortes", "corte"]),
    ("selecciona", &["seleccionar", "selecciones", "seleccione"]),
    ("deshaz", &["deshacer", "deshaga", "deshace"]),
    ("rehaz", &["rehacer", "rehaga", "rehace"]),
    ("actualiza", &["actualizar", "actualice"]),
    ("recarga", &["recargar", "recargue"]),
    ("refresca", &["refrescar", "refresque"]),
    ("maximiza", &["maximizar", "maximice"]),
    ("minimiza", &["minimizar", "minimice"]),
    ("reproduce", &["reproducir", "reproduzca", "reproduceme", "toca", "tocame", "tocar"]),
    ("pausa", &["pausar", "pause", "pausees"]),
    ("cambia", &["cambiar", "cambies", "cambie", "cambiate"]),
    ("reabre", &["reabrir", "reabra"]),
    ("sal", &["salir", "salga", "salte"]),
    ("presiona", &["presionar", "presione"]),
    ("aumenta", &["aumentar", "aumente"]),
    ("reduce", &["reducir", "reduzca", "disminuye"]),
];

const ON_YOUTUBE: &[&str] = &["en youtube", "en you tube", "en yutub", "en yutu"];
const ON_THE_WEB: &[&str] = &["en google", "en internet", "en la web"];

pub(crate) fn imperative(word: &str) -> &str {
    VERBS.iter().find(|(_, forms)| forms.contains(&word)).map_or(word, |(verb, _)| verb)
}

/// `rest` of `text` after the whole words `prefix`.
fn after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(prefix)?;
    if rest.is_empty() { Some(rest) } else { rest.strip_prefix(' ') }
}

/// Folded words without polite ones around them, the first verb in the "tú" imperative.
pub(crate) fn request(raw: &str) -> String {
    let folded = fold(raw);
    let mut all = words(&folded);
    all.dedup();
    let joined = all.join(" ");
    let mut text = joined.as_str();
    loop {
        let before = text;
        if let Some(rest) = FILLERS.iter().filter_map(|f| after(text, f)).filter(|r| !r.is_empty()).min_by_key(|r| r.len()) {
            text = rest;
        }
        for tail in TRAILERS {
            if let Some(rest) = text.strip_suffix(tail).and_then(|r| r.strip_suffix(' ')) {
                text = rest;
            }
        }
        if text == before {
            break;
        }
    }
    let (first, rest) = text.split_once(' ').unwrap_or((text, ""));
    let verb = imperative(first);
    if rest.is_empty() { verb.to_owned() } else { format!("{verb} {rest}") }
}

fn lookup(text: &str) -> Option<&'static str> {
    PHRASES.iter().find(|(_, forms)| forms.contains(&text)).map(|(english, _)| *english)
}

/// The English command for a complete Spanish one: "Sube el volumen, por favor." -> "volume up".
pub fn command(raw: &str) -> Option<String> {
    // Whole phrases first, because "ya" and "para" are also polite words or endings.
    let folded = fold(raw);
    let mut all = words(&folded);
    all.dedup();
    if let Some(english) = lookup(&all.join(" ")).or_else(|| lookup(&request(raw))) {
        return Some(english.into());
    }
    search(raw)
}

/// "Busca recetas de pan en YouTube" -> "search youtube for recetas de pan". Without a place, only
/// "busca ... en Google" and YouTube count: "busca el archivo" is about this computer.
fn search(raw: &str) -> Option<String> {
    let text = request(raw);
    let rest = after(&text, "busca").or_else(|| after(&text, "pon")).or_else(|| after(&text, "reproduce"))
        .or_else(|| after(&text, "abre youtube y busca"))?;
    if text.starts_with("abre youtube y busca") {
        return query(rest).map(|q| format!("search youtube for {q}"));
    }
    let on = |places: &[&str]| places.iter().find_map(|p| {
        after(rest, p).map(str::to_owned).or_else(|| rest.strip_suffix(p)?.strip_suffix(' ').map(str::to_owned))
    });
    if let Some(what) = on(ON_YOUTUBE) {
        let what = query(&what)?;
        return Some(if text.starts_with("busca") { format!("search youtube for {what}") } else { format!("play {what} on youtube") });
    }
    text.starts_with("busca").then(|| on(ON_THE_WEB)).flatten().and_then(|w| query(&w)).map(|q| format!("search google for {q}"))
}

/// The words to look for, or `None` when they hold another request ("... y abre el primero").
fn query(text: &str) -> Option<String> {
    let all: Vec<&str> = text.split_whitespace().collect();
    let goes_on = all.windows(2).any(|w| matches!(w[0], "y" | "luego" | "despues") && VERBS.iter().any(|(v, _)| *v == imperative(w[1])));
    (text.chars().count() >= 2 && all.len() <= 12 && !goes_on).then(|| text.to_owned())
}

/// What to open in "Abre YouTube", "Llévame a Gmail" or "Vuelve a Figma", and the request that follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    pub name: String,
    /// "Vuelve a ..." returns to something that is already open.
    pub back: bool,
    /// Another request follows: "Abre YouTube y busca recetas".
    pub goes_on: bool,
    /// "La puerta", "mis fotos": an ordinary noun rather than a brand, which takes "el" or nothing.
    pub noun: bool,
}

/// How speech models write "abre" and "ve a" when they miss them. "Abre Finder" often comes back as
/// "Ahora Finder" and "Ve a Finder" as "Vea Finder", with the name itself right.
const MISHEARD_OPENINGS: &[&str] = &[
    "ahora", "abra", "abran", "abren", "abri", "abrir", "abro", "abres", "habre", "habra", "abre a", "sobre", "are", "ara", "aure", "apre", "acre",
    "vea", "bea", "be a", "ve", "ver", "ver a", "ven a", "ven", "vean", "vela", "via", "voy a", "vaya", "vaya a", "vete a", "veo", "beba", "bebe", "de a",
];

/// `raw` with a misheard first word put right. Only trust it when a known place follows.
pub fn repair_opening(raw: &str) -> Option<String> {
    let folded = fold(raw);
    let text = words(&folded).join(" ");
    let rest = MISHEARD_OPENINGS.iter().filter_map(|m| after(&text, m)).min_by_key(|rest| rest.len())?;
    let rest = ["a ", "al "].iter().find_map(|p| rest.strip_prefix(p)).unwrap_or(rest);
    (rest.split(' ').count() <= 5).then(|| format!("abre {rest}"))
}

pub fn opening(raw: &str) -> Option<Opening> {
    let text = request(raw);
    let (rest, back) = ["abre", "ve a", "ve al", "muestra", "pon"].iter().find_map(|v| after(&text, v)).map(|r| (r, false))
        .or_else(|| ["vuelve a", "vuelve al", "cambia a", "cambia al"].iter().find_map(|v| after(&text, v)).map(|r| (r, true)))?;
    let (name, goes_on) = [" y luego ", " y despues ", " y "].iter().find_map(|sep| rest.split_once(sep))
        // "Abre YouTube y ..." stopped before the second request.
        .or_else(|| [" y luego", " y despues", " y"].iter().find_map(|end| rest.strip_suffix(end)).map(|name| (name, "")))
        .map_or((rest, false), |(name, _)| (name, true));
    let mut name = name;
    let noun = ["la ", "los ", "las ", "mi ", "mis ", "un ", "una ", "esa ", "ese ", "esta ", "este "].iter().any(|p| name.starts_with(p));
    for group in [
        &["la aplicacion ", "la app ", "la pagina de ", "la pagina ", "el sitio de ", "el sitio ", "la carpeta de ", "la carpeta ", "el programa "][..],
        &["el ", "la ", "los ", "las ", "mi ", "mis ", "de "][..],
    ] {
        name = group.iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name);
    }
    (!name.trim().is_empty()).then(|| Opening { name: name.trim().to_owned(), back, goes_on, noun })
}

/// Whether the sentence starts by asking for something to be done, so its first safe step can run
/// while the rest is still being planned.
pub fn is_request(raw: &str) -> bool {
    const ASKS: &[&str] = &[
        "escribe", "escribeme", "haz", "hazme", "crea", "creame", "envia", "enviale", "manda", "mandale", "responde", "respondele",
        "lee", "leeme", "resume", "resumeme", "explica", "explicame", "traduce", "dime", "agrega", "anade", "elimina", "borra",
        "mueve", "descarga", "sube", "compra", "revisa", "dibuja", "edita", "corrige", "calcula", "programa", "agenda", "llena",
        "completa", "ordena", "organiza", "compara", "haz clic", "clic",
    ];
    let text = request(raw);
    let first = text.split(' ').next().unwrap_or("");
    text.contains(' ') && (ASKS.contains(&first) || VERBS.iter().any(|(verb, _)| *verb == first))
}

/// How many 32 ms frames of silence end the sentence `heard` so far, up to `limit`. A complete command
/// or a known place needs no more words. A sentence that ends in a full stop probably doesn't either.
pub fn silence_frames(heard: &str, mine: &[crate::shortcuts::Shortcut], limit: usize) -> usize {
    let known = command(heard).is_some()
        || crate::shortcuts::spoken(heard, mine, &[]).is_some_and(|s| !s.goes_on);
    let ended = heard.trim_end().ends_with(['.', '!', '?']) && heard.split_whitespace().count() >= 4;
    let wanted = if known { 13 } else if ended { 17 } else { limit };
    wanted.min(limit)
}

/// Whether the whole text stops, pauses or drops the task.
pub fn is_control(raw: &str) -> bool {
    command(raw).is_some_and(|c| matches!(c.as_str(), "stop" | "cancel" | "stop everything" | "wait" | "scratch that" | "never mind"))
}

/// A complete "Para" or "Cancela" that must stop the task at once.
pub fn is_stop(raw: &str) -> bool {
    command(raw).is_some_and(|c| matches!(c.as_str(), "stop" | "cancel" | "stop everything"))
}

/// "Para" and "Cancela" also start other requests: "Para mañana ...", "Cancela la reunión".
pub fn stop_may_go_on(raw: &str) -> bool {
    let folded = fold(raw);
    matches!(words(&folded).as_slice(), ["para" | "cancela" | "cancelar" | "alto" | "deten" | "frena"])
}

/// "Gracias", "Perfecto": courtesy that must not interrupt or extend a running task.
pub fn is_thanks(raw: &str) -> bool {
    let folded = fold(raw);
    matches!(words(&folded).join(" ").as_str(), "gracias" | "muchas gracias" | "mil gracias" | "gracias a ti" | "perfecto" | "genial"
        | "excelente" | "buenisimo" | "bacan" | "super" | "que bien" | "muy bien" | "bien hecho" | "buen trabajo" | "te pasaste")
}

/// A task that deletes something must not be resumed on its own after an interruption.
pub fn is_destructive(goal: &str) -> bool {
    let folded = fold(goal);
    let all = words(&folded);
    all.iter().any(|w| matches!(*w, "elimina" | "eliminar" | "borra" | "borrar" | "borre" | "elimine" | "desinstala" | "desinstalar"))
        || all.join(" ").contains("vacia la papelera")
}

/// Lower case without accents, so "Envía", "ENVÍA" and a decomposed "Envi\u{301}a" are the same.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}'))
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            '\u{a0}' | '\u{202f}' => ' ',
            c => c,
        })
        .collect()
}

fn words(folded: &str) -> Vec<&str> {
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect()
}

/// Folded words with single spaces, to compare a name on screen with what was said.
pub fn plain(s: &str) -> String {
    words(&fold(s)).join(" ")
}

/// Something the user wants to see pointed out, and the app or site they said it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sought {
    pub what: String,
    pub place: Option<String>,
}

const WHERE: &[&str] = &[
    "donde esta", "donde estan", "donde queda", "donde quedan", "donde quedo", "donde aparece", "donde aparecen", "donde sale", "donde salen",
    "donde dice", "donde encuentro", "donde puedo encontrar", "donde puedo ver", "donde puedo", "donde veo", "donde hay", "donde se",
    "donde hago clic para", "donde hago click para", "donde aprieto para", "donde pincho para", "donde presiono para", "donde tengo que apretar para",
    "donde",
];
const ARTICLES: &[&str] = &["el", "la", "los", "las", "un", "una", "mi", "mis", "al"];
/// Verbs that only bring something up, so its name is enough: "para abrir una nueva conversación".
const BRINGS_UP: &[&str] = &["abrir", "abro", "abre", "crear", "creo", "hacer", "hago", "iniciar", "inicio", "empezar", "empiezo", "ver", "veo", "ir a"];

/// "¿Cuál es el botón para abrir una nueva conversación en Claude?" -> "nueva conversacion", Claude.
pub fn location(raw: &str) -> Option<Sought> {
    let strip = |text: &str, options: &[&str]| options.iter().filter_map(|o| after(text, o)).filter(|r| !r.is_empty())
        .min_by_key(|r| r.len()).map(str::to_owned);
    let mut text = request(raw);
    let points = strip(&text, &["senala", "senalame", "senalar", "resalta", "resaltame", "apunta", "indica", "indicame", "encierra"]);
    let shows = strip(&text, &["muestra", "dime", "sabes", "ve"]);
    let pointing = points.is_some();
    let showing = shows.is_some();
    if let Some(rest) = points.or(shows) { text = rest; }
    let mut what = match strip(&text, WHERE) {
        Some(rest) => rest,
        None => {
            let asked = strip(&text, &["cual es", "cual era", "cual seria"]);
            let which = asked.is_none().then(|| strip(&text, &["que", "con que", "en que"])).flatten();
            let strict = asked.is_none();
            if !(pointing || showing || asked.is_some() || which.is_some()) { return None; }
            let rest = asked.or(which).unwrap_or(text);
            let named = strip(&rest, ARTICLES).unwrap_or(rest);
            // "Muéstrame la pestaña de Gmail" asks to go there, and "¿qué opción me conviene?" for advice.
            let control = strip(&named, &["boton", "icono"]).is_some() || matches!(named.as_str(), "boton" | "icono")
                || (!strict && ["opcion", "menu", "enlace", "link", "pestana", "campo", "casilla"].iter()
                    .any(|c| after(&named, c).is_some_and(|r| ["de", "del", "para", "que"].iter().any(|w| after(r, w).is_some()))));
            if !pointing && !control { return None; }
            named
        }
    };
    for end in [" en la pantalla", " en pantalla", " en esta pagina", " en esta ventana", " en esta app", " en esta aplicacion", " aqui"] {
        if let Some(rest) = what.strip_suffix(end) { what = rest.to_owned(); }
    }
    let mut place = None;
    if let Some((head, tail)) = what.rsplit_once(" en ") {
        let tail = strip(tail, ARTICLES).unwrap_or_else(|| tail.to_owned());
        if let Some((name, _)) = crate::shortcuts::find(&tail, &[]) {
            place = Some(name);
            what = head.to_owned();
        }
    }
    loop {
        let before = what.len();
        if let Some(rest) = strip(&what, ARTICLES) { what = rest; }
        for control in ["boton", "icono", "opcion", "menu", "enlace", "link", "pestana", "campo", "casilla", "archivo", "documento", "carpeta", "palabra"] {
            let Some(rest) = after(&what, control) else { continue };
            if let Some(rest) = strip(rest, &["que dice", "que sirve para", "que es para", "es para", "sirve para", "para", "del", "de", "llamado", "llamada", "que"]) {
                what = rest;
                break;
            }
            if matches!(control, "archivo" | "documento" | "carpeta" | "palabra") && !rest.is_empty() {
                what = rest.to_owned();
                break;
            }
        }
        if let Some(rest) = strip(&what, BRINGS_UP) { what = rest; }
        if what.len() == before { break; }
    }
    (!what.is_empty()).then_some(Sought { what, place })
}

/// Whether the user expects words back. A doubtful sentence counts, because the model can still say
/// that its reply only confirms something.
pub fn wants_an_answer(raw: &str) -> bool {
    const ASKS: &[&str] = &[
        "que", "cual", "cuales", "quien", "quienes", "como", "cuando", "donde", "cuanto", "cuanta", "cuantos", "cuantas", "por que", "para que",
        "de que", "de quien", "en que", "a que", "con que", "hay", "es", "son", "esta", "estan", "tengo", "tiene", "tienes", "sabes", "crees", "existe",
        "lee", "leer", "resume", "resumir", "traduce", "traducir", "describe", "calcula", "compara", "analiza", "averigua", "revisa", "define",
        "recomienda", "sugiere", "responde", "contesta", "confirma", "explica", "opina", "investiga",
        "what", "which", "who", "why", "how", "when", "where", "is", "are", "do", "does", "did", "read", "summarize", "explain", "translate", "tell",
    ];
    /// Anywhere in the sentence: "abre Outlook y dime cuántos correos tengo".
    const TELL_ME: &[&str] = &[
        "dime", "decirme", "digas", "cuentame", "contarme", "explicame", "explicarme", "leeme", "leerme", "resumeme", "resumirme", "resumen",
        "traduceme", "avisame", "avisarme", "describeme", "recomiendame", "sugiereme", "respondeme", "contestame", "cuanto", "cuanta", "cuantos", "cuantas",
    ];
    let text = request(raw);
    let known_order = VERBS.iter().any(|(verb, _)| after(&text, verb).is_some());
    ASKS.iter().any(|w| after(&text, w).is_some()) || text.split(' ').any(|w| TELL_ME.contains(&w)) || (raw.contains('?') && !known_order)
}

/// Whole labels. "Ordenar" (sort), "Recargar" (reload), "Girar" (rotate) and "Cancelar" also move
/// money in some countries, but nearly every app uses them for something harmless.
const LABELS: &[&str] = &[
    "enviar", "envia", "envie", "publicar", "publique", "postear", "postea", "tuitear", "twittear", "comentar",
    "pagar", "paga", "pague", "comprar", "compre", "pedir", "transferir", "transfiere", "transfiera", "abonar",
    "depositar", "donar", "retirar", "autorizar", "apostar", "pujar",
    "eliminar", "elimina", "elimine", "borrar", "borra", "borre", "suprimir", "quitar", "remover", "desinstalar",
];

/// Labels that go on: "Enviar mensaje", "Pagar $5.000", "Eliminar para siempre".
const PREFIXES: &[&str] = &[
    "enviar ", "envia ", "envie ", "publicar ", "publique ", "postear ", "pagar ", "paga ", "pague ", "comprar ",
    "compre ", "compra ahora", "compra ya", "transferir ", "transfiere ", "transfiera ", "donar ",
    "eliminar ", "elimina ", "elimine ", "borrar ", "borra ", "borre ", "suprimir ", "desinstalar ",
    "compartir ahora", "pedir ahora", "ordenar ahora", "recargar saldo", "retirar dinero", "retirar fondos",
    "darse de baja", "darme de baja",
];

/// Layer order in drawing apps, store departments and filters. Nothing is sent, bought or lost.
const HARMLESS: &[&str] = &[
    "enviar al fondo", "enviar atras", "enviar hacia atras", "enviar detras", "comprar por ",
    "borrar filtro", "borrar formato", "borrar busqueda", "eliminar filtro", "eliminar formato",
];

/// "Confirmar la compra", "Finaliza tu pedido", "Aceptar y pagar", "Vaciar papelera": the first word
/// is harmless alone, so it only counts with what follows it.
const COMMITS: &[(&[&str], &[&str])] = &[
    (
        &[
            "confirmar", "confirma", "confirme", "finalizar", "finaliza", "finalice", "completar", "completa",
            "complete", "realizar", "realiza", "realice", "hacer", "haz", "haga", "tramitar", "tramita", "tramite",
            "efectuar", "autorizar", "autoriza", "autorice", "aprobar", "aceptar", "acepta", "acepte", "continuar",
            "proceder", "ir",
        ],
        &[
            "compra", "pedido", "orden", "pago", "transferencia", "giro", "deposito", "retiro", "envio", "donacion",
            "eliminacion", "pagar", "comprar", "enviar", "transferir", "publicar", "eliminar", "borrar",
        ],
    ),
    (&["vaciar", "vacia", "vacie"], &["papelera", "basura", "cuenta"]),
    (&["cerrar", "cancelar"], &["cuenta", "suscripcion"]),
];

/// Words between the two halves of a commit: "Proceder al pago", "Realiza tu pedido".
const LINKS: &[&str] = &[
    "a", "al", "con", "de", "el", "ella", "en", "la", "las", "los", "mi", "mis", "su", "sus", "tu", "tus", "un",
    "una", "y",
];

/// Whether a control with this label sends, publishes, buys, pays or deletes something.
pub fn is_consequential_label(label: &str) -> bool {
    let low = fold(label);
    // "Eliminar…", "🗑 Eliminar" and "¡Comprar ahora!"
    let low = low.trim_matches(|c: char| !c.is_alphanumeric());
    if HARMLESS.iter().any(|p| low.starts_with(p)) {
        return false;
    }
    if LABELS.contains(&low) || PREFIXES.iter().any(|p| low.starts_with(p)) {
        return true;
    }
    let words = words(low);
    let Some((verb, rest)) = words.split_first() else {
        return false;
    };
    let Some(object) = rest.iter().find(|w| !LINKS.contains(w)) else {
        return false;
    };
    COMMITS.iter().any(|(verbs, objects)| verbs.contains(verb) && objects.contains(object))
}

/// Whether Enter in a text box with this label sends a message, comment or post.
pub fn is_message_field(label: &str) -> bool {
    let low = fold(label);
    !is_search_field(label)
        && (words(&low).iter().any(|w| {
            ["mensaje", "comentario", "responder", "respuesta"].iter().any(|p| w.starts_with(p)) || *w == "responde"
        }) || ["que esta pasando", "que estas pensando", "que hay de nuevo", "que novedades"]
            .iter()
            .any(|p| low.contains(p)))
}

pub fn is_search_field(label: &str) -> bool {
    words(&fold(label)).iter().any(|w| ["buscar", "busca", "buscador", "busque", "busqueda"].contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_commands_map_to_known_english_ones() {
        for (es, en) in [
            ("Para.", "stop"), ("¡Detente!", "stop"), ("Para, para, para", "stop"), ("Basta ya", "stop"), ("Cancela", "cancel"),
            ("Cancelar", "cancel"), ("Olvídalo", "scratch that"), ("Espera un momento", "wait"), ("No importa", "never mind"),
            ("Baja", "scroll down"), ("Baja un poco, por favor", "scroll down a bit"), ("Sube al inicio", "scroll to the top"),
            ("¿Puedes subir el volumen?", "volume up"), ("Bájale el volumen", "volume down"), ("Silencio", "mute"),
            ("Cierra la pestaña", "close tab"), ("Quiero que cierres esta pestaña", "close tab"), ("Nueva pestaña", "new tab"),
            ("Oye, deshaz eso", "undo"), ("Copiar", "copy"), ("Pégalo aquí", "paste"), ("Selecciona todo", "select all"),
            ("Pantalla completa", "fullscreen"), ("Siguiente canción", "next track"), ("Pausa la música", "pause"),
            ("Busca recetas de pan en YouTube", "search youtube for recetas de pan"),
            ("Busca en YouTube recetas de pan", "search youtube for recetas de pan"),
            ("Abre YouTube y busca recetas de pan", "search youtube for recetas de pan"),
            ("Búscame vuelos a Santiago en Google, porfa", "search google for vuelos a santiago"),
            ("Pon música chilena en YouTube", "play musica chilena on youtube"),
        ] {
            assert_eq!(command(es).as_deref(), Some(en), "{es}");
        }
    }

    #[test]
    fn things_to_point_out_are_named_without_the_question() {
        let find = |said: &str| location(said).map(|s| (s.what, s.place.unwrap_or_default()));
        for (said, what, place) in [
            ("Oye, ¿cuál es el botón para abrir una nueva conversación en Claude?", "nueva conversacion", "Claude"),
            ("¿Dónde está el botón de enviar?", "enviar", ""),
            ("¿Dónde queda la configuración?", "configuracion", ""),
            ("Muéstrame dónde está el archivo Presupuesto", "presupuesto", ""),
            ("Muéstrame el botón de compartir", "compartir", ""),
            ("Señálame el botón que dice Guardar", "guardar", ""),
            ("¿Qué botón es para borrar la conversación?", "borrar la conversacion", ""),
            ("¿Dónde veo las notificaciones en WhatsApp?", "notificaciones", "WhatsApp"),
            ("¿Dónde hago clic para crear un grupo?", "grupo", ""),
            ("¿Cuál es el botón de borrar la conversación?", "borrar la conversacion", ""),
        ] {
            assert_eq!(find(said), Some((what.into(), place.into())), "{said}");
        }
        for said in ["Abre Claude", "¿Qué opción me conviene?", "¿Cuál es la capital de Perú?", "Muéstrame los correos", "Muéstrame la pestaña de Gmail", "¿Qué es esto?", ""] {
            assert_eq!(find(said), None, "{said}");
        }
    }

    #[test]
    fn only_questions_want_an_answer() {
        for said in ["¿Qué es esto?", "Qué dice este correo", "Abre Outlook y dime cuántos correos tengo", "Resume esta página", "Léeme el mensaje",
            "¿Cuánto es 15 por 4?", "Oye, ¿por qué no funciona?", "¿Está abierto Chrome?", "Explícame este gráfico"] {
            assert!(wants_an_answer(said), "{said}");
        }
        for said in ["Abre Chrome", "¿Puedes abrir Chrome?", "Cierra la ventana", "Pon música en Spotify", "Busca zapatillas en Mercado Libre",
            "Marca los correos como leídos", "Escribe hola en el chat", "Baja un poco", "¿Me puedes cerrar esto?"] {
            assert!(!wants_an_answer(said), "{said}");
        }
    }

    #[test]
    fn requests_for_the_model_are_left_alone() {
        for text in [
            "Baja el archivo que me mandó Ana", "Para la reunión de mañana prepara un resumen", "Abre el correo de María",
            "Busca el contrato", "Busca vuelos en Google y abre el primero", "Copia el título en una nota", "Sube la foto a Instagram",
            "¿Qué hora es?", "Cancela la reunión del lunes", "Cierra la sesión", "Stop the music", "Para qué sirve este botón",
            "Guarda este correo en la carpeta de clientes", "",
        ] {
            assert_eq!(command(text), None, "{text}");
        }
    }

    #[test]
    fn openings_name_the_destination_and_what_follows() {
        let opening = |raw: &str| opening(raw).map(|o| Opening { noun: false, ..o });
        let open = |name: &str, back, goes_on| Some(Opening { name: name.into(), back, goes_on, noun: false });
        assert_eq!(opening("Abre YouTube."), open("youtube", false, false));
        assert_eq!(opening("¿Me puedes abrir la calculadora, por favor?"), open("calculadora", false, false));
        assert_eq!(opening("Ábreme la página de Canva"), open("canva", false, false));
        for text in ["Llévame a Gmail", "Ve a Gmail", "Entra a Gmail"] {
            assert_eq!(opening(text), open("gmail", false, false), "{text}");
        }
        assert_eq!(opening("Vuelve a Figma"), open("figma", true, false));
        assert_eq!(opening("Abre Notas y escribe una lista de compras"), open("notas", false, true));
        assert_eq!(opening("Cierra Safari"), None);
        assert!(super::opening("Abre la puerta").unwrap().noun && !super::opening("Abre el Finder").unwrap().noun);
        assert_eq!(repair_opening("Vea Final Cut.").as_deref(), Some("abre final cut"));
    }

    #[test]
    fn a_known_command_ends_sooner_than_an_open_sentence() {
        for (text, frames) in [
            ("Abre YouTube.", 13), ("Abre espotifai", 13), ("Sube el volumen.", 13), ("Detente", 13),
            ("Escribe un correo a María.", 17), ("Escribe un correo a", 24), ("Abre YouTube y", 24), ("Abre el", 24), ("Hola.", 24),
        ] {
            assert_eq!(silence_frames(text, &[], 24), frames, "{text}");
        }
        assert_eq!(silence_frames("Escribe un correo a María.", &[], 12), 12);
        assert!(is_request("Escribe un correo a María") && is_request("¿Me puedes buscar el contrato?"));
        assert!(!is_request("Creo que Ana viene mañana") && !is_request("Oye, ¿viste el partido de ayer?"));
    }

    #[test]
    fn stopping_works_in_one_word_but_not_inside_a_request() {
        for text in ["Para", "¡Para!", "Detente", "Cancela", "Stop", "Para todo", "Ya para"] {
            assert!(is_stop(text), "{text}");
        }
        for text in ["Para mañana", "Para la música", "Espera", "No pares", "Cancela la suscripción"] {
            assert!(!is_stop(text), "{text}");
        }
        assert!(is_control("Olvídalo") && is_thanks("¡Muchas gracias!") && !is_thanks("Gracias por abrir Canva"));
        assert!(is_destructive("Borra el archivo viejo") && !is_destructive("Abre el archivo viejo"));
    }

    #[test]
    fn labels_that_send_pay_or_delete_need_approval() {
        for label in [
            "Enviar", "ENVIAR", "Envía", "Envi\u{301}a", "Enviá", "Enviar mensaje", "Enviar todo", "Publicar",
            "Publicar ahora", "Postear", "Comentar", "Pagar", "Pagar $5.000", "Pagar\u{a0}ahora", "Pagar con Webpay",
            "Comprar", "Comprar ahora", "¡Compra ahora!", "Transferir", "Donar", "Recargar saldo",
            "Eliminar", "Eliminar…", "🗑 Eliminar", "ELIMINAR PARA SIEMPRE", "Eliminar definitivamente", "Borrar",
            "Borrar historial", "Suprimir", "Quitar", "Desinstalar", "Darse de baja",
        ] {
            assert!(is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn a_harmless_verb_needs_approval_with_what_it_commits_to() {
        for label in [
            "Confirmar compra", "Confirmar la compra", "Confirma tu pedido", "Finalizar compra", "Finaliza tu compra",
            "Realizar pedido", "Realiza tu pedido y paga", "Hacer pedido", "Tramitar pedido", "Proceder al pago",
            "Continuar con el pago", "Ir a pagar", "Aceptar y pagar", "Confirmar y enviar", "Confirmar transferencia",
            "Confirmar eliminación", "Autorizar pago", "Vaciar papelera", "Vaciar la papelera", "Cerrar mi cuenta",
            "Cancelar suscripción", "Cancelar mi suscripción",
        ] {
            assert!(is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn ordinary_labels_do_not_ask() {
        for label in [
            "", "…", "Cancelar", "Cerrar", "Cerrar sesión", "Cerrar ventana", "Guardar", "Aceptar", "Confirmar",
            "Continuar", "Continuar con Google", "Finalizar", "Hacer clic", "Ir a inicio", "Abrir", "Enviados",
            "Envíos", "Elementos eliminados", "Pagos", "Métodos de pago", "Página siguiente", "Mis compras",
            "Mis pedidos", "Carrito", "Compra protegida", "Comprar por categoría", "Publicaciones", "Pública",
            "Pública en la web", "Comentarios", "Responder", "Ordenar", "Ordenar por fecha", "Recargar", "Girar",
            "Enviar al fondo", "Enviar atrás", "Enviar hacia atrás", "Borrar filtros", "Borrar búsqueda", "Papelera",
        ] {
            assert!(!is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn message_boxes_are_told_from_search_boxes() {
        for label in [
            "Escribe un mensaje", "Mensaje", "Mensajes a Ana", "Agrega un comentario…", "Añadir un comentario",
            "Responder a Ana", "Postea tu respuesta", "¿Qué está pasando?", "¿Qué estás pensando?",
        ] {
            assert!(is_message_field(label), "{label}");
        }
        for label in [
            "Buscar", "Buscar mensajes", "Busca en los comentarios", "Búsqueda de mensajes", "Título", "Correo",
            "Correspondencia", "Nombre", "",
        ] {
            assert!(!is_message_field(label), "{label}");
        }
    }
}

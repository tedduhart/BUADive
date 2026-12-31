//! Names that the speech model keeps getting wrong for this user, learned from what the model did.
//!
//! When "Abre Heian" ends with the assistant opening HeyGen, that is remembered. Once the same thing
//! happens again, "Heian" opens HeyGen at once. The list stays in a local file that the user can prune.
use crate::{shortcuts::{self, Destination, Shortcut}, spanish};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    pub said: String,
    pub name: String,
    pub target: String,
    pub times: u32,
    /// `said` is the whole sentence, verb included: "Padre Eugenio" for "Abre UGN".
    #[serde(default)]
    pub whole: bool,
}

/// How often the assistant must agree before a name opens without it.
pub const SURE: u32 = 2;
const LIMIT: usize = 200;

pub fn path() -> PathBuf {
    crate::AppConfig::config_path().with_file_name("heard.json")
}

pub fn load(path: &Path) -> Vec<Heard> {
    std::fs::read(path).ok().and_then(|body| serde_json::from_slice(&body).ok()).unwrap_or_default()
}

fn save(path: &Path, all: &[Heard]) {
    let write = || -> anyhow::Result<()> {
        if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
        Ok(std::fs::write(path, serde_json::to_vec_pretty(all)?)?)
    };
    if let Err(error) = write() {
        tracing::warn!("could not save the learned names: {error}");
    }
}

/// The names that are certain by now.
pub fn known(path: &Path) -> Vec<Heard> {
    load(path).into_iter().filter(|h| h.times >= SURE).collect()
}

/// The user's places followed by the learned names, for matching.
pub fn with(mine: &[Shortcut], path: &Path) -> Vec<Shortcut> {
    let learned = known(path).into_iter().map(|h| Shortcut { name: h.name, aliases: vec![if h.whole { format!("={}", h.said) } else { h.said }], target: h.target });
    mine.iter().cloned().chain(learned).collect()
}

pub fn forget(path: &Path, said: &str) {
    let mut all = load(path);
    all.retain(|h| h.said != said);
    save(path, &all);
}

pub fn remember(path: &Path, lesson: Heard) {
    let mut all = load(path);
    match all.iter_mut().find(|h| h.said == lesson.said && h.whole == lesson.whole) {
        Some(old) if old.target == lesson.target => old.times = old.times.saturating_add(1),
        // It meant something else this time, so start over.
        Some(old) => *old = lesson,
        None => all.push(lesson),
    }
    let extra = all.len().saturating_sub(LIMIT);
    all.drain(..extra);
    save(path, &all);
}

/// The name in a sentence that only asks to open something.
pub(crate) fn asked_name(raw: &str) -> Option<String> {
    let asked = spanish::opening(raw).or_else(|| spanish::opening(&spanish::repair_opening(raw)?))?;
    let fits = !asked.goes_on && !asked.noun && asked.name.split(' ').count() <= 3 && asked.name.chars().count() >= 3;
    fits.then_some(asked.name)
}

/// What a finished request teaches: the user asked to open one thing, no known place sounded like it,
/// and opening one known place was all that the assistant did.
pub fn lesson(raw: &str, actions: &[(String, Value)], mine: &[Shortcut], installed: &[String]) -> Option<Heard> {
    if shortcuts::spoken(raw, mine, installed).is_some() {
        return None;
    }
    let said = asked_name(raw)?;
    let mut opened: Vec<&(String, Value)> = actions.iter().filter(|a| a.0 != "wait").collect();
    opened.dedup();
    let [(tool, args)] = opened.as_slice() else { return None };
    let arg = |key: &str| args.get(key).and_then(Value::as_str);
    let (name, place) = match tool.as_str() {
        "open_app" => shortcuts::spoken(&format!("abre {}", arg("app")?), mine, installed).map(|s| (s.name, s.place))?,
        "open_path" => shortcuts::holding(&Destination::Path(arg("path")?.into()), mine)?,
        "open_url" => shortcuts::holding(&Destination::Url(arg("url")?.into()), mine)?,
        "switch_tab" => shortcuts::holding(&Destination::Url(arg("fallback_url")?.into()), mine)?,
        _ => return None,
    };
    let target = match place { Destination::Url(t) | Destination::Path(t) | Destination::App(t) => t };
    Some(Heard { said, name, target, times: 1, whole: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn act(tool: &str, args: Value) -> (String, Value) {
        (tool.into(), args)
    }

    #[test]
    fn a_name_is_used_once_the_assistant_agreed_twice() {
        let dir = std::env::temp_dir().join(format!("buadive-heard-{}", std::process::id()));
        let file = dir.join("heard.json");
        let _ = std::fs::remove_file(&file);
        let mine = vec![Shortcut::parse("HeyGen | https://app.heygen.com").unwrap()];
        let opened = [act("open_url", json!({"url": "https://app.heygen.com/"}))];
        let lesson = lesson("Abre el Heiran.", &opened, &mine, &[]).unwrap();
        assert_eq!((lesson.said.as_str(), lesson.name.as_str()), ("heiran", "HeyGen"));
        let open = || shortcuts::spoken("Abre Heiran", &with(&mine, &file), &[]).map(|s| s.name);
        remember(&file, lesson.clone());
        assert_eq!(open(), None);
        remember(&file, lesson.clone());
        assert_eq!(open().as_deref(), Some("HeyGen"));
        // The assistant changed its mind, so the old meaning no longer applies.
        remember(&file, Heard { name: "Gmail".into(), target: "https://mail.google.com/".into(), ..lesson });
        assert_eq!(open(), None);
        forget(&file, "heiran");
        assert!(load(&file).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_a_plain_opening_teaches_a_name() {
        let app = |name: &str| act("open_app", json!({"app": name}));
        let installed = ["Slack".to_string()];
        let learn = |raw: &str, actions: &[(String, Value)]| lesson(raw, actions, &[], &installed).map(|h| h.name);
        assert_eq!(learn("Abre Veneza", &[app("Slack")]).as_deref(), Some("Slack"));
        assert_eq!(learn("Ahora Veneza", &[act("wait", json!({})), app("Slack")]).as_deref(), Some("Slack"));
        for (raw, actions) in [
            ("Abre Slack", vec![app("Slack")]),
            ("Abre Veneza", vec![app("Unknown thing")]),
            ("Abre Veneza", vec![app("Slack"), act("click", json!({"id": "e1"}))]),
            ("Abre Veneza y escribe hola", vec![app("Slack")]),
            ("Abre la conversación", vec![app("Slack")]),
            ("Necesito hablar con Ana", vec![app("Slack")]),
            ("Abre Veneza", vec![act("open_url", json!({"url": "https://www.google.com/search?q=veneza"}))]),
            ("Abre Veneza", vec![]),
        ] {
            assert_eq!(learn(raw, &actions), None, "{raw} {actions:?}");
        }
    }
}

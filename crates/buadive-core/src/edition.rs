//! The personal edition: its own name, Spanish interface, light window and only the parts in use.
//! Built with `--features personal`. Without it this is BUA Dive, so changes from there merge cleanly.

pub const PERSONAL: bool = cfg!(feature = "personal");

pub const APP_NAME: &str = if PERSONAL { "Ted's Voice Control" } else { "BUA Dive" };

/// Matches `CFBundleIdentifier`, which `scripts/package-mac.sh` writes.
pub const BUNDLE_ID: &str = if PERSONAL { "com.tedduhart.voicecontrol" } else { "com.buadive.app" };

/// Whether `name` is this app, however it is written: "BUA Dive.app", "Ted’s voice control".
pub fn is_own_name(name: &str) -> bool {
    let compact = |s: &str| s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    let name = compact(name.trim().trim_end_matches(".app").trim_end_matches(".exe"));
    matches!(name.as_str(), "buadive" | "buadivecomputer") || (PERSONAL && (name == compact(APP_NAME) || name == "voicecontrol"))
}

#[test]
fn the_app_knows_its_own_names() {
    for name in ["BUA Dive", "buadive.exe", "BUADive-Computer", APP_NAME] {
        assert!(is_own_name(name), "{name}");
    }
    for name in ["", "Dive", "Voice Memos", "Ted", "Terminal"] {
        assert!(!is_own_name(name), "{name}");
    }
}

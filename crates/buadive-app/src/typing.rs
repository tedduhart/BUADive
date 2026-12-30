//! Types dictated text into the app in front.
#[cfg(target_os = "macos")]
use buadive_core::dictation::Edit;

/// How an app starts a new line without sending anything.
#[derive(Debug, PartialEq, Eq)]
enum Break {
    /// An editor, where Enter only moves on.
    Enter,
    /// Chats, web pages and anything unknown, where Enter may send.
    ShiftEnter,
    /// A shell would run the line in either case.
    Never,
}

fn line_break(app: &str) -> Break {
    match app.trim().to_lowercase().as_str() {
        "microsoft word" | "microsoft excel" | "microsoft powerpoint" | "microsoft outlook" | "pages" | "numbers" | "keynote" | "textedit"
        | "notes" | "notas" | "mail" | "visual studio code" | "code" | "cursor" | "obsidian" | "bear" | "scrivener" | "final draft" => Break::Enter,
        "terminal" | "iterm2" | "iterm" | "warp" | "ghostty" | "alacritty" | "kitty" | "wezterm" => Break::Never,
        _ => Break::ShiftEnter,
    }
}

#[cfg(target_os = "macos")]
pub fn connect(hub: &buadive_core::SteeringHub) {
    hub.dictation().set_writer(|edits| write(edits).inspect_err(|error| {
        buadive_cursor::show_caption(&error.to_string(), std::time::Duration::from_secs(5));
    }));
}

#[cfg(target_os = "macos")]
fn write(edits: &[Edit]) -> anyhow::Result<()> {
    use buadive_cursor::{send_hotkey, type_unicode_text};
    let window = buadive_uia::foreground_window()
        .filter(|w| buadive_uia::window_pid(w.hwnd) != Some(std::process::id() as i32))
        .ok_or_else(|| anyhow::anyhow!("Haz clic donde quieres escribir y di “modo dictado” otra vez."))?;
    let line = line_break(&window.process_name);
    let new_line = || match line {
        Break::Enter => send_hotkey("enter"),
        Break::ShiftEnter => send_hotkey("shift+enter"),
        Break::Never => type_unicode_text(" "),
    };
    for edit in edits {
        match edit {
            Edit::Type(text) => type_unicode_text(text)?,
            Edit::Erase(count) => for _ in 0..(*count).min(1500) { send_hotkey("backspace")?; },
            Edit::Line => new_line()?,
            // Word processors already leave space between paragraphs, but "Borra eso" counts two.
            Edit::Paragraph => { new_line()?; new_line()?; }
        }
    }
    Ok(())
}

#[test]
fn a_new_line_never_sends_a_message_or_runs_a_command() {
    for (app, expected) in [
        ("Microsoft Word", Break::Enter), ("Notas", Break::Enter), ("Google Chrome", Break::ShiftEnter), ("WhatsApp", Break::ShiftEnter),
        ("ChatGPT", Break::ShiftEnter), ("Claude", Break::ShiftEnter), ("Terminal", Break::Never), ("iTerm2", Break::Never), ("", Break::ShiftEnter),
    ] {
        assert_eq!(line_break(app), expected, "{app}");
    }
}

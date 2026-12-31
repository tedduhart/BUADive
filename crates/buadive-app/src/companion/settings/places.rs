//! Apps, sites and folders that open at once when the user names them.
use super::super::*;
use buadive_core::{heard, shortcuts::{self, Shortcut}};

impl CompanionState {
    fn add_words(&mut self) {
        let text = self.new_words.text.clone();
        if buadive_core::words::add(&mut self.cfg_snapshot.voice.words, &text) == 0 {
            self.toast = Some("Write a word that isn't in the list yet.".into());
            return;
        }
        self.new_words = TextEdit::new("");
        self.save_places();
    }

    pub(super) fn load_learned(&mut self) {
        self.learned = heard::known(&heard::path());
    }

    fn save_places(&mut self) {
        self.commit_config(true);
        // The microphone uses the names to know when a sentence is complete.
        if let Some(deps) = &self.deps {
            deps.voice.reload(self.cfg_snapshot.voice.clone());
        }
    }

    fn put_place(&mut self, place: Shortcut) {
        let mine = &mut self.cfg_snapshot.voice.shortcuts;
        match mine.iter_mut().find(|p| p.name.eq_ignore_ascii_case(&place.name)) {
            Some(old) => *old = place,
            None => mine.push(place),
        }
    }

    fn add_place(&mut self) {
        let line = format!("{} | {}", self.place_name.text, self.place_target.text);
        let Some(place) = Shortcut::parse(&line) else {
            self.toast = Some("Write a name and where it goes.".into());
            return;
        };
        let note = format!("Added {}.", place.name);
        self.put_place(place);
        self.place_name = TextEdit::new("");
        self.place_target = TextEdit::new("");
        self.save_places();
        self.toast = Some(note);
    }

    pub(super) fn paste_places(&mut self, text: &str) {
        let places: Vec<Shortcut> = text.lines().filter_map(Shortcut::parse).take(200).collect();
        if places.is_empty() {
            self.toast = Some("No places found. Write one per line: Name | address".into());
            return;
        }
        let note = format!("Added {} places.", places.len());
        for place in places {
            self.put_place(place);
        }
        self.save_places();
        self.toast = Some(note);
    }

    fn remove_place(&mut self, name: &str) {
        self.cfg_snapshot.voice.shortcuts.retain(|p| p.name != name);
        self.save_places();
        self.toast = Some(format!("Removed {name}."));
    }
}

fn line(place: &Shortcut) -> String {
    let names = std::iter::once(&place.name).chain(&place.aliases).cloned().collect::<Vec<_>>().join(", ");
    format!("{names} | {}", place.target)
}

pub(super) fn place_settings(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let field = |edit: &TextEdit, hint: &str, key: &'static str, get: fn(&mut CompanionState) -> &mut TextEdit| {
        TextInput::new(edit).width(None).placeholder(buadive_core::es::tr(hint)).label(buadive_core::es::tr(hint))
            .on_edit(get).on_submit(|s: &mut CompanionState, _| s.add_place()).build(k).key(key)
    };
    let form = (if stack { col() } else { row().items_center() }).w_full().gap(10.)
        .child(col().grow(1.).shrink().min_w(0.).child(
            field(&s.place_name, "Name, other names", "place-name", |s| &mut s.place_name)))
        .child(col().grow(1.4).shrink().min_w(0.).child(
            field(&s.place_target, "Address, app or folder", "place-target", |s| &mut s.place_target)))
        .child(Button::new("Add").variant(ButtonVariant::Contrast)
            .on_press(|s: &mut CompanionState| s.add_place()).build(k).key("place-add"));

    let mut list = col().w_full();
    if s.cfg_snapshot.voice.shortcuts.is_empty() {
        list = list.child(field_label("Nothing here yet. Add your first place or paste a list."));
    }
    for place in &s.cfg_snapshot.voice.shortcuts {
        let name = place.name.clone();
        let detail = if place.aliases.is_empty() { place.target.clone() } else {
            format!("{}  ·  {}", place.aliases.join(", "), place.target)
        };
        list = list.child(row().key(format!("place-{name}")).w_full().py(9.).gap(12.).items_center()
            .border_sides([1., 0., 0., 0.], border_subtle())
            .child(col().grow(1.).shrink().min_w(0.).gap(2.)
                // The user's own words, so they are never translated.
                .child(rune::text(place.name.clone()).font(inter_style(14., 510.).lh(19.)).color(text_primary()).truncate())
                .child(rune::text(detail).font(inter_style(12.5, 420.).lh(17.)).color(text_dim()).truncate()))
            .child(Button::new("Remove").variant(ButtonVariant::GhostMuted).control_size(ControlSize::Small)
                .on_press(move |s: &mut CompanionState| s.remove_place(&name)).build(k)));
    }

    let transfer = row().w_full().gap(8.).flex_wrap()
        .child(Button::new("Paste a list").variant(ButtonVariant::Neutral)
            .on_press(|s: &mut CompanionState| match read_clipboard() {
                Ok(text) => s.paste_places(&text),
                Err(_) => s.toast = Some("Could not read the clipboard.".into()),
            }).build(k).key("places-paste"))
        .child(Button::new("Copy my list").variant(ButtonVariant::GhostMuted)
            .disabled(s.cfg_snapshot.voice.shortcuts.is_empty())
            .on_press(|s: &mut CompanionState| {
                let all = s.cfg_snapshot.voice.shortcuts.iter().map(line).collect::<Vec<_>>().join("\n");
                s.copy_text(&all, "list");
                s.toast = Some("Copied your list.".into());
            }).build(k).key("places-copy"));

    let mine = section_card("My places", col().w_full().gap(14.)
        .child(field_label("Say “Open” and one of these names. It opens at once, without asking the model, even if the name is heard a little wrong."))
        .child(form).child(list).child(transfer)
        .child(field_label("Copy one place per line, such as: Final Cut | Final Cut Pro")));
    let known = shortcuts::names(&[]).join("  ·  ");
    let included = section_card("Already included", rune::text(known).w_full().wrap()
        .font(inter_style(13., 430.).lh(21.)).color(text_muted()));
    let learned = (!s.learned.is_empty()).then(|| {
        let mut list = col().w_full().child(field_label("When a name is heard wrong and the assistant works it out twice, it opens at once from then on."));
        for h in &s.learned {
            let said = h.said.clone();
            list = list.child(row().key(format!("heard-{said}")).w_full().py(7.).gap(12.).items_center()
                .child(rune::text(format!("“{}”  →  {}", h.said, h.name)).font(inter_style(14., 460.).lh(19.)).color(text_primary()).truncate())
                .child(el().grow(1.))
                .child(Button::new("Forget").variant(ButtonVariant::GhostMuted).control_size(ControlSize::Small)
                    .on_press(move |s: &mut CompanionState| {
                        heard::forget(&heard::path(), &said);
                        s.learned.retain(|h| h.said != said);
                        s.toast = Some("Forgotten.".into());
                    }).build(k)));
        }
        section_card("What I learned from your voice", list)
    });
    let words = PERSONAL.then(|| {
        let form = (if stack { col() } else { row().items_center() }).w_full().gap(10.)
            .child(col().grow(1.).shrink().min_w(0.).child(TextInput::new(&s.new_words).width(None)
                .placeholder(buadive_core::es::tr("Words separated by commas")).label(buadive_core::es::tr("Words separated by commas"))
                .on_edit(|s: &mut CompanionState| &mut s.new_words).on_submit(|s: &mut CompanionState, _| s.add_words()).build(k).key("new-words")))
            .child(Button::new("Add").variant(ButtonVariant::Contrast).on_press(|s: &mut CompanionState| s.add_words()).build(k).key("words-add"));
        let mut list = row().w_full().flex_wrap().gap(8.);
        for word in &s.cfg_snapshot.voice.words {
            let text = word.text.clone();
            let label = if word.heard.is_empty() { text.clone() } else { format!("{text}  ({})", word.heard.join(", ")) };
            list = list.child(row().key(format!("word-{text}")).items_center().gap(2.).pl(11.).radius(8.).border(1., border_subtle())
                .child(rune::text(label).font(inter_style(13.5, 460.).lh(18.)).color(text_primary()))
                .child(Button::new("✕").help(buadive_core::es::tr("Remove")).variant(ButtonVariant::GhostMuted).control_size(ControlSize::Small)
                    .on_press(move |s: &mut CompanionState| {
                        s.cfg_snapshot.voice.words.retain(|w| w.text != text);
                        s.save_places();
                    }).build(k)));
        }
        section_card("My words", col().w_full().gap(14.)
            .child(field_label("Names, brands and terms to write your way, also while you dictate. Then calibrate your voice, so I learn how they sound."))
            .child(form).child(list))
    });
    col().w_full().gap(16.).child(mine).children(words).children(learned).child(included)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_list_is_added_once_and_can_be_removed() {
        let mut s = CompanionState::preview_demo();
        s.paste_places("Canva | canva.com/projects\nnot a place\nClientes, carpeta clientes | ~/Documents/Clientes\n");
        s.paste_places("canva | canva.com");
        let mine = |s: &CompanionState| s.cfg_snapshot.voice.shortcuts.iter().map(line).collect::<Vec<_>>();
        assert_eq!(mine(&s), ["canva | canva.com", "Clientes, carpeta clientes | ~/Documents/Clientes"]);
        s.paste_places("nothing here");
        assert_eq!(mine(&s).len(), 2);
        s.remove_place("canva");
        assert_eq!(mine(&s), ["Clientes, carpeta clientes | ~/Documents/Clientes"]);
    }
}

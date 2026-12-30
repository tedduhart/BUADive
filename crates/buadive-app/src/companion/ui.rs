//! Text and buttons in the language of this edition. The rest of the window uses them like Rune's own.
use buadive_core::es::tr;
use rune::El;

pub(super) fn text(content: impl Into<String>) -> El {
    rune::text(tr(&content.into()).into_owned())
}

pub(super) struct Button;

impl Button {
    #[allow(clippy::new_ret_no_self)]
    pub(super) fn new(label: impl AsRef<str>) -> rune_kit::Button {
        rune_kit::Button::new(tr(label.as_ref()).into_owned())
    }
}

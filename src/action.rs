//! User-level actions produced by the keymap.

use crossterm::event::KeyEvent;

/// A single command that [`crate::app::App::update`] knows how to apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    MoveUp,
    MoveDown,
    NextFocus,
    PreviousFocus,
    NewNote,
    EditNote,
    RequestDeleteNote,
    ConfirmYes,
    ConfirmNo,
    Cancel,
    Input(KeyEvent),
}

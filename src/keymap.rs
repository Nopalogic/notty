//! Maps key events to actions based on the current mode.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    action::Action,
    mode::{Mode, ModeKind},
};

/// Translates a key press into an [`Action`] for the given mode.
pub fn map(mode: &Mode, key: KeyEvent) -> Option<Action> {
    match mode.kind() {
        ModeKind::Normal => map_normal(key),
        ModeKind::EditNote => map_edit(key),
        ModeKind::Confirm => map_confirm(key),
    }
}

fn map_normal(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
        KeyCode::Tab => Some(Action::NextFocus),
        KeyCode::BackTab => Some(Action::PreviousFocus),
        KeyCode::Char('n') => Some(Action::NewNote),
        KeyCode::Char('e') => Some(Action::EditNote),
        KeyCode::Char('d') => Some(Action::RequestDeleteNote),
        _ => None,
    }
}

fn map_edit(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Esc => Some(Action::Cancel),
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Action::Cancel),
        _ => Some(Action::Input(key)),
    }
}

fn map_confirm(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Char('y') => Some(Action::ConfirmYes),
        KeyCode::Char('n') | KeyCode::Esc => Some(Action::ConfirmNo),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::map;
    use crate::{
        action::Action,
        mode::{ConfirmKind, Mode},
    };

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn normal_navigation_and_crud_keys() {
        let mode = Mode::Normal;
        assert_eq!(map(&mode, key(KeyCode::Char('q'))), Some(Action::Quit));
        assert_eq!(map(&mode, key(KeyCode::Char('j'))), Some(Action::MoveDown));
        assert_eq!(map(&mode, key(KeyCode::Down)), Some(Action::MoveDown));
        assert_eq!(map(&mode, key(KeyCode::Char('k'))), Some(Action::MoveUp));
        assert_eq!(map(&mode, key(KeyCode::Up)), Some(Action::MoveUp));
        assert_eq!(map(&mode, key(KeyCode::Tab)), Some(Action::NextFocus));
        assert_eq!(
            map(&mode, key(KeyCode::BackTab)),
            Some(Action::PreviousFocus)
        );
        assert_eq!(map(&mode, key(KeyCode::Char('n'))), Some(Action::NewNote));
        assert_eq!(map(&mode, key(KeyCode::Char('e'))), Some(Action::EditNote));
        assert_eq!(
            map(&mode, key(KeyCode::Char('d'))),
            Some(Action::RequestDeleteNote)
        );
    }

    #[test]
    fn edit_mode_forwards_input_but_esc_cancels() {
        let mode = Mode::EditNote;
        assert_eq!(map(&mode, key(KeyCode::Esc)), Some(Action::Cancel));
        assert_eq!(
            map(&mode, key(KeyCode::Char('a'))),
            Some(Action::Input(key(KeyCode::Char('a'))))
        );

        let ctrl_s = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
        assert_eq!(map(&mode, ctrl_s), Some(Action::Cancel));
    }

    #[test]
    fn confirm_mode_maps_yes_no() {
        let mode = Mode::Confirm(ConfirmKind::DeleteNote);
        assert_eq!(
            map(&mode, key(KeyCode::Char('y'))),
            Some(Action::ConfirmYes)
        );
        assert_eq!(map(&mode, key(KeyCode::Char('n'))), Some(Action::ConfirmNo));
        assert_eq!(map(&mode, key(KeyCode::Esc)), Some(Action::ConfirmNo));
        assert_eq!(map(&mode, key(KeyCode::Char('x'))), None);
    }
}

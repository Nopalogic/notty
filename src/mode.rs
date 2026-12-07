//! Application modes and pane focus.

/// Top-level interaction mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    EditNote,
    Confirm(ConfirmKind),
}

/// What a confirmation popup is asking about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmKind {
    DeleteNote,
}

/// Payload-free tag for a [`Mode`].
///
/// The keymap branches on this tag instead of destructuring mode payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeKind {
    Normal,
    EditNote,
    Confirm,
}

impl Mode {
    /// Returns the discriminator for this mode.
    pub fn kind(&self) -> ModeKind {
        match self {
            Mode::Normal => ModeKind::Normal,
            Mode::EditNote => ModeKind::EditNote,
            Mode::Confirm(_) => ModeKind::Confirm,
        }
    }
}

/// Which pane currently has keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    NoteList,
    Body,
    Todos,
}

impl Focus {
    /// Cycles to the next pane.
    pub fn next(self) -> Self {
        match self {
            Focus::NoteList => Focus::Body,
            Focus::Body => Focus::Todos,
            Focus::Todos => Focus::NoteList,
        }
    }

    /// Cycles to the previous pane.
    pub fn previous(self) -> Self {
        match self {
            Focus::NoteList => Focus::Todos,
            Focus::Body => Focus::NoteList,
            Focus::Todos => Focus::Body,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConfirmKind, Focus, Mode, ModeKind};

    #[test]
    fn kind_ignores_confirm_payload() {
        assert_eq!(
            Mode::Confirm(ConfirmKind::DeleteNote).kind(),
            ModeKind::Confirm
        );
    }

    #[test]
    fn focus_cycles_forward_and_back() {
        assert_eq!(Focus::NoteList.next(), Focus::Body);
        assert_eq!(Focus::Body.next(), Focus::Todos);
        assert_eq!(Focus::Todos.next(), Focus::NoteList);
        assert_eq!(Focus::NoteList.previous(), Focus::Todos);
    }
}

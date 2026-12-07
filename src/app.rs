//! Application state.

use crate::model::Note;

/// All state the UI needs to render a frame.
pub struct App {
    pub notes: Vec<Note>,
    pub selected_note: usize,
}

impl App {
    /// Builds an app from a fixed set of notes.
    pub fn new(notes: Vec<Note>) -> Self {
        Self {
            notes,
            selected_note: 0,
        }
    }

    /// The note under the current selection, if any.
    pub fn current_note(&self) -> Option<&Note> {
        self.notes.get(self.selected_note)
    }

    /// Moves the selection down, clamped to the last note.
    pub fn select_next(&mut self) {
        if !self.notes.is_empty() {
            self.selected_note = (self.selected_note + 1).min(self.notes.len() - 1);
        }
    }

    /// Moves the selection up, clamped to the first note.
    pub fn select_previous(&mut self) {
        self.selected_note = self.selected_note.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::App;
    use crate::model::Note;

    fn app_with_notes(count: usize) -> App {
        let notes = (0..count)
            .map(|i| Note {
                title: format!("Note {i}"),
                body: String::new(),
                todos: Vec::new(),
            })
            .collect();
        App::new(notes)
    }

    #[test]
    fn select_next_clamps_to_last_note() {
        let mut app = app_with_notes(3);
        for _ in 0..5 {
            app.select_next();
        }
        assert_eq!(app.selected_note, 2);
    }

    #[test]
    fn select_previous_clamps_to_first_note() {
        let mut app = app_with_notes(3);
        app.select_next();
        for _ in 0..5 {
            app.select_previous();
        }
        assert_eq!(app.selected_note, 0);
    }

    #[test]
    fn selection_stays_zero_with_no_notes() {
        let mut app = app_with_notes(0);
        app.select_next();
        app.select_previous();
        assert_eq!(app.selected_note, 0);
        assert!(app.current_note().is_none());
    }
}

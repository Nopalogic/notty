//! Application state and the only place state changes.

use crate::{
    action::Action,
    editor::Editor,
    mode::{ConfirmKind, Focus, Mode},
    model::Note,
};

/// All state the UI needs to render a frame.
pub struct App {
    pub notes: Vec<Note>,
    pub selected_note: usize,
    pub mode: Mode,
    pub focus: Focus,
    pub editor: Option<Editor>,
    pub should_quit: bool,
}

impl App {
    /// Builds an app from a fixed set of notes.
    pub fn new(notes: Vec<Note>) -> Self {
        Self {
            notes,
            selected_note: 0,
            mode: Mode::Normal,
            focus: Focus::NoteList,
            editor: None,
            should_quit: false,
        }
    }

    /// Applies one action to the app state.
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::MoveUp => self.select_previous(),
            Action::MoveDown => self.select_next(),
            Action::NextFocus => self.focus = self.focus.next(),
            Action::PreviousFocus => self.focus = self.focus.previous(),
            Action::NewNote => self.new_note(),
            Action::EditNote => self.edit_selected_note(),
            Action::RequestDeleteNote => self.request_delete_note(),
            Action::ConfirmYes => self.confirm_yes(),
            Action::ConfirmNo => self.mode = Mode::Normal,
            Action::Cancel => self.cancel(),
            Action::Input(key) => {
                if let Some(editor) = &mut self.editor {
                    editor.handle_key(key);
                }
            }
        }
    }

    /// The note under the current selection, if any.
    pub fn current_note(&self) -> Option<&Note> {
        self.notes.get(self.selected_note)
    }

    fn new_note(&mut self) {
        self.notes.push(Note {
            title: String::new(),
            body: String::new(),
            todos: Vec::new(),
        });
        self.selected_note = self.notes.len().saturating_sub(1);
        self.editor = Some(Editor::new());
        self.mode = Mode::EditNote;
    }

    fn edit_selected_note(&mut self) {
        let editor = self.current_note().map(Editor::from_note);
        if let Some(editor) = editor {
            self.editor = Some(editor);
            self.mode = Mode::EditNote;
        }
    }

    fn request_delete_note(&mut self) {
        if self.current_note().is_some() {
            self.mode = Mode::Confirm(ConfirmKind::DeleteNote);
        }
    }

    fn confirm_yes(&mut self) {
        if let Mode::Confirm(ConfirmKind::DeleteNote) = self.mode {
            self.mode = Mode::Normal;
            self.delete_selected_note();
        }
    }

    fn cancel(&mut self) {
        if let Some(editor) = self.editor.take()
            && let Some(note) = self.notes.get_mut(self.selected_note)
        {
            let (title, body) = editor.into_text();
            note.title = title;
            note.body = body;
        }
        self.mode = Mode::Normal;
    }

    fn delete_selected_note(&mut self) {
        if self.selected_note < self.notes.len() {
            self.notes.remove(self.selected_note);
        }
        self.clamp_selection();
    }

    fn clamp_selection(&mut self) {
        self.selected_note = self.selected_note.min(self.notes.len().saturating_sub(1));
    }

    /// Moves the selection down, clamped to the last note.
    fn select_next(&mut self) {
        if !self.notes.is_empty() {
            self.selected_note = (self.selected_note + 1).min(self.notes.len() - 1);
        }
    }

    /// Moves the selection up, clamped to the first note.
    fn select_previous(&mut self) {
        self.selected_note = self.selected_note.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::App;
    use crate::{
        action::Action,
        mode::{ConfirmKind, Focus, Mode},
        model::Note,
    };

    fn note(title: &str) -> Note {
        Note {
            title: title.to_string(),
            body: String::new(),
            todos: Vec::new(),
        }
    }

    fn app_with_notes(titles: &[&str]) -> App {
        App::new(titles.iter().map(|title| note(title)).collect())
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn type_text(app: &mut App, text: &str) {
        for c in text.chars() {
            app.update(Action::Input(key(KeyCode::Char(c))));
        }
    }

    #[test]
    fn new_note_creates_one_and_enters_edit_mode() {
        let mut app = App::new(Vec::new());
        app.update(Action::NewNote);

        assert_eq!(app.notes.len(), 1);
        assert_eq!(app.selected_note, 0);
        assert_eq!(app.mode, Mode::EditNote);
        assert!(app.editor.is_some());
    }

    #[test]
    fn edit_note_loads_current_content() {
        let mut app = app_with_notes(&["Alpha"]);
        app.update(Action::EditNote);

        let editor = app.editor.as_ref().expect("editor should be open");
        let title: String = editor.title.iter().collect();
        assert_eq!(title, "Alpha");
    }

    #[test]
    fn cancel_saves_title_and_body() {
        let mut app = App::new(Vec::new());
        app.update(Action::NewNote);
        type_text(&mut app, "Groceries");
        app.update(Action::Input(key(KeyCode::Enter)));
        type_text(&mut app, "Milk and eggs");
        app.update(Action::Cancel);

        assert_eq!(app.mode, Mode::Normal);
        assert!(app.editor.is_none());
        assert_eq!(app.notes[0].title, "Groceries");
        assert_eq!(app.notes[0].body, "Milk and eggs");
    }

    #[test]
    fn edit_saves_changes_to_selected_note() {
        let mut app = app_with_notes(&["Old"]);
        app.update(Action::EditNote);
        type_text(&mut app, "!");
        app.update(Action::Cancel);

        assert_eq!(app.notes[0].title, "Old!");
    }

    #[test]
    fn confirm_yes_deletes_and_clamps_selection() {
        let mut app = app_with_notes(&["A", "B", "C"]);
        app.selected_note = 2;

        app.update(Action::RequestDeleteNote);
        assert_eq!(app.mode, Mode::Confirm(ConfirmKind::DeleteNote));

        app.update(Action::ConfirmYes);
        assert_eq!(app.mode, Mode::Normal);
        assert_eq!(app.notes.len(), 2);
        assert_eq!(app.selected_note, 1);
    }

    #[test]
    fn confirm_no_keeps_note() {
        let mut app = app_with_notes(&["A"]);
        app.update(Action::RequestDeleteNote);
        app.update(Action::ConfirmNo);

        assert_eq!(app.mode, Mode::Normal);
        assert_eq!(app.notes.len(), 1);
    }

    #[test]
    fn deleting_last_note_shows_empty_state() {
        let mut app = app_with_notes(&["Only"]);
        app.update(Action::RequestDeleteNote);
        app.update(Action::ConfirmYes);

        assert!(app.notes.is_empty());
        assert_eq!(app.selected_note, 0);
        assert!(app.current_note().is_none());
    }

    #[test]
    fn request_delete_without_notes_stays_normal() {
        let mut app = App::new(Vec::new());
        app.update(Action::RequestDeleteNote);

        assert_eq!(app.mode, Mode::Normal);
    }

    #[test]
    fn movement_clamps_to_bounds() {
        let mut app = app_with_notes(&["A", "B"]);
        for _ in 0..5 {
            app.update(Action::MoveDown);
        }
        assert_eq!(app.selected_note, 1);

        for _ in 0..5 {
            app.update(Action::MoveUp);
        }
        assert_eq!(app.selected_note, 0);
    }

    #[test]
    fn focus_cycles_in_both_directions() {
        let mut app = app_with_notes(&["A"]);
        app.update(Action::NextFocus);
        assert_eq!(app.focus, Focus::Body);
        app.update(Action::PreviousFocus);
        assert_eq!(app.focus, Focus::NoteList);
    }

    #[test]
    fn quit_sets_should_quit() {
        let mut app = app_with_notes(&["A"]);
        app.update(Action::Quit);
        assert!(app.should_quit);
    }
}

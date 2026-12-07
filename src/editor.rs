//! Minimal custom text editor for a note's title and body.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::model::Note;

/// Which editor field has focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Title,
    Body,
}

impl Focus {
    fn toggle(self) -> Self {
        match self {
            Focus::Title => Focus::Body,
            Focus::Body => Focus::Title,
        }
    }
}

/// Editable buffers for one note.
///
/// Buffers are stored as `Vec<char>` so cursor movement never splits a
/// multi-byte character; they are converted back to `String` when saved.
#[derive(Debug, Clone)]
pub struct Editor {
    pub title: Vec<char>,
    pub body: Vec<char>,
    pub focus: Focus,
    pub title_cursor: usize,
    pub body_cursor: usize,
}

impl Editor {
    /// Creates an empty editor focused on the title.
    pub fn new() -> Self {
        Self {
            title: Vec::new(),
            body: Vec::new(),
            focus: Focus::Title,
            title_cursor: 0,
            body_cursor: 0,
        }
    }

    /// Creates an editor seeded with a note's current text.
    pub fn from_note(note: &Note) -> Self {
        let title: Vec<char> = note.title.chars().collect();
        let body: Vec<char> = note.body.chars().collect();
        Self {
            title_cursor: title.len(),
            body_cursor: body.len(),
            title,
            body,
            focus: Focus::Title,
        }
    }

    /// Consumes the editor, returning the title and body as strings.
    pub fn into_text(self) -> (String, String) {
        (
            self.title.into_iter().collect(),
            self.body.into_iter().collect(),
        )
    }

    /// Applies one key press to the focused field.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            || key.modifiers.contains(KeyModifiers::ALT)
        {
            return;
        }

        match key.code {
            KeyCode::Char(c) => self.insert(c),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left => self.move_left(),
            KeyCode::Right => self.move_right(),
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Home => self.move_home(),
            KeyCode::End => self.move_end(),
            KeyCode::Enter => self.enter(),
            KeyCode::Tab | KeyCode::BackTab => self.focus = self.focus.toggle(),
            _ => {}
        }
    }

    fn active_mut(&mut self) -> (&mut Vec<char>, &mut usize) {
        match self.focus {
            Focus::Title => (&mut self.title, &mut self.title_cursor),
            Focus::Body => (&mut self.body, &mut self.body_cursor),
        }
    }

    fn insert(&mut self, c: char) {
        let (buffer, cursor) = self.active_mut();
        let at = (*cursor).min(buffer.len());
        buffer.insert(at, c);
        *cursor = at + 1;
    }

    fn backspace(&mut self) {
        let (buffer, cursor) = self.active_mut();
        if *cursor > 0 {
            *cursor -= 1;
            buffer.remove(*cursor);
        }
    }

    fn delete(&mut self) {
        let (buffer, cursor) = self.active_mut();
        if *cursor < buffer.len() {
            buffer.remove(*cursor);
        }
    }

    fn move_left(&mut self) {
        let (_, cursor) = self.active_mut();
        *cursor = cursor.saturating_sub(1);
    }

    fn move_right(&mut self) {
        let (buffer, cursor) = self.active_mut();
        *cursor = (*cursor + 1).min(buffer.len());
    }

    fn move_up(&mut self) {
        if self.focus != Focus::Body {
            return;
        }

        let start = line_start(&self.body, self.body_cursor);
        if start == 0 {
            return;
        }

        let previous_end = start - 1;
        let previous_start = line_start(&self.body, previous_end);
        let column = self.body_cursor - start;
        self.body_cursor = previous_start + column.min(previous_end - previous_start);
    }

    fn move_down(&mut self) {
        if self.focus != Focus::Body {
            return;
        }

        let start = line_start(&self.body, self.body_cursor);
        let end = line_end(&self.body, start);
        if end >= self.body.len() {
            return;
        }

        let next_start = end + 1;
        let next_end = line_end(&self.body, next_start);
        let column = self.body_cursor - start;
        self.body_cursor = next_start + column.min(next_end - next_start);
    }

    fn move_home(&mut self) {
        let (buffer, cursor) = self.active_mut();
        *cursor = line_start(buffer.as_slice(), *cursor);
    }

    fn move_end(&mut self) {
        let (buffer, cursor) = self.active_mut();
        *cursor = line_end(buffer.as_slice(), *cursor);
    }

    fn enter(&mut self) {
        match self.focus {
            Focus::Title => self.focus = Focus::Body,
            Focus::Body => self.insert('\n'),
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

fn line_start(buffer: &[char], cursor: usize) -> usize {
    buffer[..cursor.min(buffer.len())]
        .iter()
        .rposition(|&c| c == '\n')
        .map(|index| index + 1)
        .unwrap_or(0)
}

fn line_end(buffer: &[char], cursor: usize) -> usize {
    let start = cursor.min(buffer.len());
    buffer[start..]
        .iter()
        .position(|&c| c == '\n')
        .map(|offset| start + offset)
        .unwrap_or(buffer.len())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::{Editor, Focus};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn title(editor: &Editor) -> String {
        editor.title.iter().collect()
    }

    #[test]
    fn inserts_characters_at_cursor() {
        let mut editor = Editor::new();
        editor.handle_key(key(KeyCode::Char('a')));
        editor.handle_key(key(KeyCode::Char('b')));
        assert_eq!(title(&editor), "ab");
        assert_eq!(editor.title_cursor, 2);
    }

    #[test]
    fn enter_moves_to_body_then_adds_newlines() {
        let mut editor = Editor::new();
        editor.handle_key(key(KeyCode::Char('T')));
        editor.handle_key(key(KeyCode::Enter));
        assert_eq!(editor.focus, Focus::Body);

        editor.handle_key(key(KeyCode::Char('a')));
        editor.handle_key(key(KeyCode::Enter));
        editor.handle_key(key(KeyCode::Char('b')));
        let body: String = editor.body.iter().collect();
        assert_eq!(body, "a\nb");
    }

    #[test]
    fn backspace_removes_previous_character() {
        let mut editor = Editor::new();
        editor.handle_key(key(KeyCode::Char('a')));
        editor.handle_key(key(KeyCode::Char('b')));
        editor.handle_key(key(KeyCode::Backspace));
        assert_eq!(title(&editor), "a");
    }

    #[test]
    fn tab_switches_fields() {
        let mut editor = Editor::new();
        editor.handle_key(key(KeyCode::Tab));
        assert_eq!(editor.focus, Focus::Body);
        editor.handle_key(key(KeyCode::Tab));
        assert_eq!(editor.focus, Focus::Title);
    }

    #[test]
    fn cursor_stays_within_bounds() {
        let mut editor = Editor::new();
        editor.handle_key(key(KeyCode::Left));
        assert_eq!(editor.title_cursor, 0);
        editor.handle_key(key(KeyCode::Right));
        assert_eq!(editor.title_cursor, 0);
    }
}

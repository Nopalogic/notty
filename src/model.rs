//! Pure data types for Notty.

/// A note with a free-text body and its own todo list.
#[derive(Debug, Clone)]
pub struct Note {
    pub title: String,
    pub body: String,
    pub todos: Vec<Todo>,
}

impl Note {
    /// Returns `(done, total)` todo counts.
    pub fn todo_progress(&self) -> (usize, usize) {
        let total = self.todos.len();
        let done = self.todos.iter().filter(|todo| todo.done).count();
        (done, total)
    }

    /// Human-readable progress for the note list (`2/5`, or `—` when empty).
    pub fn progress_label(&self) -> String {
        match self.todo_progress() {
            (0, 0) => "—".to_string(),
            (done, total) => format!("{done}/{total}"),
        }
    }
}

/// A single todo item inside a note.
#[derive(Debug, Clone)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

#[cfg(test)]
mod tests {
    use super::{Note, Todo};

    fn todo(text: &str, done: bool) -> Todo {
        Todo {
            text: text.to_string(),
            done,
        }
    }

    fn note(todos: Vec<Todo>) -> Note {
        Note {
            title: "Test".to_string(),
            body: String::new(),
            todos,
        }
    }

    #[test]
    fn counts_done_and_total_todos() {
        let note = note(vec![todo("a", true), todo("b", false), todo("c", true)]);
        assert_eq!(note.todo_progress(), (2, 3));
    }

    #[test]
    fn progress_label_shows_counts() {
        let note = note(vec![todo("a", true), todo("b", false)]);
        assert_eq!(note.progress_label(), "1/2");
    }

    #[test]
    fn progress_label_uses_dash_when_empty() {
        assert_eq!(note(Vec::new()).progress_label(), "—");
    }
}

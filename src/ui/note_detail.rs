//! Right pane: the selected note's body and todos.

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    widgets::{Block, List, ListItem, Paragraph, Wrap},
};

use crate::{app::App, mode::Focus};

/// Renders the selected note's body (top) and todos (bottom).
pub fn render(frame: &mut Frame, app: &App, body_area: Rect, todos_area: Rect) {
    let Some(note) = app.current_note() else {
        let message = Paragraph::new("No notes yet. Press n to create one.")
            .alignment(Alignment::Center)
            .block(Block::bordered().title("Notty"));
        frame.render_widget(message, body_area);
        return;
    };

    let body = Paragraph::new(note.body.as_str())
        .block(
            Block::bordered()
                .title(note.title.as_str())
                .border_style(super::border_style(app.focus == Focus::Body)),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(body, body_area);

    let (done, total) = note.todo_progress();
    let title = if total == 0 {
        "Todos".to_string()
    } else {
        format!("Todos ({done}/{total})")
    };

    let items: Vec<ListItem> = note
        .todos
        .iter()
        .map(|todo| {
            let marker = if todo.done { 'x' } else { ' ' };
            ListItem::new(format!("[{marker}] {}", todo.text))
        })
        .collect();

    let list = List::new(items).block(
        Block::bordered()
            .title(title)
            .border_style(super::border_style(app.focus == Focus::Todos)),
    );
    frame.render_widget(list, todos_area);
}

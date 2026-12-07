//! Left pane: the list of notes.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState},
};

use crate::{app::App, mode::Focus};

/// Renders the note list with the current selection highlighted.
pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .notes
        .iter()
        .map(|note| {
            let line = Line::from(vec![
                Span::raw(note.title.as_str()),
                Span::raw("  "),
                Span::styled(
                    note.progress_label(),
                    Style::default().add_modifier(Modifier::DIM),
                ),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::bordered()
                .title("Notes")
                .border_style(super::border_style(app.focus == Focus::NoteList)),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");

    let mut state = ListState::default().with_selected(Some(app.selected_note));
    frame.render_stateful_widget(list, area, &mut state);
}

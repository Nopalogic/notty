//! Right pane while editing a note's title and body.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    widgets::{Block, Paragraph},
};

use crate::editor::{Editor, Focus};

/// Renders the editor and places the terminal cursor in the focused field.
pub fn render(frame: &mut Frame, editor: &Editor, area: Rect) {
    let [title_area, body_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(3)]).areas(area);

    let title_text: String = editor.title.iter().collect();
    let body_text: String = editor.body.iter().collect();
    let title_focused = editor.focus == Focus::Title;

    frame.render_widget(
        Paragraph::new(title_text.as_str()).block(
            Block::bordered()
                .title("Title")
                .border_style(super::border_style(title_focused)),
        ),
        title_area,
    );

    let body_inner = body_area.inner(Margin::new(1, 1));
    let (row, column) = row_column(&editor.body, editor.body_cursor);
    let visible_rows = usize::from(body_inner.height).max(1);
    let scroll = row.saturating_sub(visible_rows - 1);

    frame.render_widget(
        Paragraph::new(body_text.as_str())
            .block(
                Block::bordered()
                    .title("Body")
                    .border_style(super::border_style(!title_focused)),
            )
            .scroll((scroll.min(usize::from(u16::MAX)) as u16, 0)),
        body_area,
    );

    frame.set_cursor_position(cursor_position(
        editor, title_area, body_inner, row, column, scroll,
    ));
}

fn cursor_position(
    editor: &Editor,
    title_area: Rect,
    body_inner: Rect,
    row: usize,
    column: usize,
    scroll: usize,
) -> (u16, u16) {
    match editor.focus {
        Focus::Title => {
            let inner = title_area.inner(Margin::new(1, 1));
            let column = editor
                .title_cursor
                .min(usize::from(inner.width.saturating_sub(1)));
            (inner.x + column as u16, inner.y)
        }
        Focus::Body => {
            let column = column.min(usize::from(body_inner.width.saturating_sub(1)));
            (
                body_inner.x + column as u16,
                body_inner.y + (row - scroll) as u16,
            )
        }
    }
}

fn row_column(chars: &[char], cursor: usize) -> (usize, usize) {
    let mut row = 0;
    let mut column = 0;

    for &c in &chars[..cursor.min(chars.len())] {
        if c == '\n' {
            row += 1;
            column = 0;
        } else {
            column += 1;
        }
    }

    (row, column)
}

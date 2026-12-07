//! Centered confirmation popups.

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    widgets::{Block, Clear, Paragraph},
};

use crate::{app::App, mode::ConfirmKind};

/// Renders the confirmation popup for the current mode.
pub fn render_confirm(frame: &mut Frame, app: &App, kind: ConfirmKind) {
    match kind {
        ConfirmKind::DeleteNote => render_delete_note(frame, app),
    }
}

fn render_delete_note(frame: &mut Frame, app: &App) {
    let area = centered(frame.area(), 52, 5);
    frame.render_widget(Clear, area);

    let title = app
        .current_note()
        .map(|note| note.title.as_str())
        .unwrap_or("");
    let text = format!("Delete \"{title}\"? (y/n)");
    let popup = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::bordered().title("Confirm"));
    frame.render_widget(popup, area);
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

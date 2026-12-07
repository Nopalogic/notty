//! Bottom row: mode badge and static key hints.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

/// Renders the status bar.
pub fn render(frame: &mut Frame, area: Rect) {
    let line = Line::from(vec![
        Span::styled(" NORMAL ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(" | j/k:move  q:quit"),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

//! Bottom row: mode badge and contextual key hints.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{app::App, mode::Mode};

/// Renders the status bar.
pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let (badge, hints) = match app.mode {
        Mode::Normal => (
            " NORMAL ",
            " | j/k:move  Tab:focus  n:new  e:edit  d:delete  q:quit",
        ),
        Mode::EditNote => (" EDIT ", " | Tab:field  Esc/Ctrl+S:save"),
        Mode::Confirm(_) => (" CONFIRM ", " | y:delete  n/esc:cancel"),
    };

    let line = Line::from(vec![
        Span::styled(badge, Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(hints),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

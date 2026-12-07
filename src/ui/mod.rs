//! Rendering. Pure functions that read `&App` and draw a frame.

mod note_detail;
mod note_list;
mod status_bar;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    widgets::Paragraph,
};

use crate::app::App;

const MIN_WIDTH: u16 = 40;
const MIN_HEIGHT: u16 = 10;

/// Draws the whole UI.
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_too_small(frame, area);
        return;
    }

    let [main_area, status_area] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(area);
    let [list_area, detail_area] =
        Layout::horizontal([Constraint::Percentage(30), Constraint::Percentage(70)])
            .areas(main_area);
    let [body_area, todos_area] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(detail_area);

    note_list::render(frame, app, list_area);
    note_detail::render(frame, app, body_area, todos_area);
    status_bar::render(frame, status_area);
}

fn render_too_small(frame: &mut Frame, area: Rect) {
    let message = Paragraph::new(format!(
        "Terminal too small (need {MIN_WIDTH}x{MIN_HEIGHT})"
    ))
    .alignment(Alignment::Center);
    frame.render_widget(message, area);
}

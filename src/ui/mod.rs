//! Rendering. Pure functions that read `&App` and draw a frame.

mod note_detail;
mod note_editor;
mod note_list;
mod popups;
mod status_bar;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style},
    widgets::Paragraph,
};

use crate::{app::App, mode::Mode};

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

    note_list::render(frame, app, list_area);

    match app.mode {
        Mode::EditNote => {
            if let Some(editor) = &app.editor {
                note_editor::render(frame, editor, detail_area);
            }
        }
        Mode::Normal | Mode::Confirm(_) => {
            let [body_area, todos_area] =
                Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .areas(detail_area);
            note_detail::render(frame, app, body_area, todos_area);
        }
    }

    status_bar::render(frame, app, status_area);

    if let Mode::Confirm(kind) = app.mode {
        popups::render_confirm(frame, app, kind);
    }
}

/// Border style for a pane: bold when focused, dim otherwise.
pub(crate) fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}

fn render_too_small(frame: &mut Frame, area: Rect) {
    let message = Paragraph::new(format!(
        "Terminal too small (need {MIN_WIDTH}x{MIN_HEIGHT})"
    ))
    .alignment(Alignment::Center);
    frame.render_widget(message, area);
}

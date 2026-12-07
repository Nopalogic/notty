mod app;
mod model;
mod ui;

use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::{
    app::App,
    model::{Note, Todo},
};

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = App::new(sample_notes());

    loop {
        terminal.draw(|frame| ui::draw(frame, &app))?;

        if event::poll(Duration::from_millis(250))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('j') | KeyCode::Down => app.select_next(),
                KeyCode::Char('k') | KeyCode::Up => app.select_previous(),
                _ => {}
            }
        }
    }
}

fn sample_notes() -> Vec<Note> {
    vec![
        Note {
            title: "Shopping list".to_string(),
            body: "Things to pick up this weekend. Check the market before noon.".to_string(),
            todos: vec![
                Todo {
                    text: "Eggs".to_string(),
                    done: true,
                },
                Todo {
                    text: "Rice".to_string(),
                    done: true,
                },
                Todo {
                    text: "Coffee beans".to_string(),
                    done: false,
                },
                Todo {
                    text: "Soap".to_string(),
                    done: false,
                },
                Todo {
                    text: "Batteries".to_string(),
                    done: false,
                },
            ],
        },
        Note {
            title: "Project ideas".to_string(),
            body: "Sketch a few weekend projects and pick one to start.".to_string(),
            todos: vec![
                Todo {
                    text: "Terminal note app".to_string(),
                    done: false,
                },
                Todo {
                    text: "Rust reading list".to_string(),
                    done: false,
                },
                Todo {
                    text: "Home server cleanup".to_string(),
                    done: false,
                },
            ],
        },
        Note {
            title: "Meeting notes".to_string(),
            body: "No action items from this meeting yet.".to_string(),
            todos: Vec::new(),
        },
    ]
}

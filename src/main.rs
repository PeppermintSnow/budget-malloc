use color_eyre::eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{app::App, db::connection::connect, event::{Event, EventHandler}, tui::Tui, update::update};

pub mod app;
pub mod event;
pub mod ui;
pub mod tui;
pub mod update;
pub mod screens;
pub mod widgets;
pub mod db;
pub mod models;
pub mod repositories;

fn main() -> Result<()> {
    color_eyre::install()?;

    let connection = connect()?;
    let mut app = App::new(connection)?;

    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);
    tui.enter()?;

    while !app.should_quit {
        tui.draw(&mut app)?;

        match tui.events.next()? {
            Event::Tick => {}
            Event::Key(key_event) => update(&mut app, key_event)?,
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
        }
    }

    tui.exit()?;
    Ok(())
}

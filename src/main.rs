use color_eyre::eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::core::{
    app::{App, Screen}, 
    db::connection::connect, 
    event::{
        Event,
        EventHandler
    },
    tui::Tui,
    update::update
};

pub mod core;
pub mod features;

fn main() -> Result<()> {
    color_eyre::install()?;

    let connection = connect()?;
    let mut app = App::new(connection)?;

    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);
    tui.enter()?;

    // init dashboard state
    app.navigate(Screen::Dashboard)?;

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

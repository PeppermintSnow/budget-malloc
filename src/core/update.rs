use color_eyre::eyre::Result;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    core::app::{App, Screen},
    features::dashboard::update::update as dashboard_update,
    features::categories::update::update as categories_update
};

pub fn update(app: &mut App, key_event: KeyEvent) -> Result<()> {
    let handled = match app.current_screen {
        Screen::Dashboard => dashboard_update(app, key_event)?,
        Screen::Categories => categories_update(app, key_event)?,
        _ => false
    };

    if handled {
        return Ok(())
    }

    match key_event.code {
        // Nav
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') 
            if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Char('1') => app.navigate(Screen::Dashboard)?,
        KeyCode::Char('2') => app.navigate(Screen::Buffers)?,
        KeyCode::Char('3') => app.navigate(Screen::PaymentSources)?,
        KeyCode::Char('4') => app.navigate(Screen::Categories)?,
        KeyCode::Char('5') => app.navigate(Screen::Items)?,
        KeyCode::Char('6') => app.navigate(Screen::Vendors)?,

        _ => {}
    };

    Ok(())
}

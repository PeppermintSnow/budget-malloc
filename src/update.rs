use color_eyre::eyre::Result;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, Screen};

pub fn update(app: &mut App, key_event: KeyEvent) -> Result<()> {
    match key_event.code {
        // Nav
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Char('1') => app.navigate(Screen::Dashboard)?,
        KeyCode::Char('2') => app.navigate(Screen::Transactions)?,
        KeyCode::Char('3') => app.navigate(Screen::Categories)?,
        KeyCode::Char('4') => app.navigate(Screen::Buffers)?,
        KeyCode::Char('5') => app.navigate(Screen::PaymentSources)?,

        _ => {}
    };

    Ok(())
}

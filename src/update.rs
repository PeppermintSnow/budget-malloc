use color_eyre::eyre::Result;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, Screen};

pub fn update(app: &mut App, key_event: KeyEvent) -> Result<()> {
    match key_event.code {
        // Nav
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Char('1') => app.navigate(Screen::Dashboard)?,
        KeyCode::Char('2') => app.navigate(Screen::Buffers)?,
        KeyCode::Char('3') => app.navigate(Screen::PaymentSources)?,
        KeyCode::Char('4') => app.navigate(Screen::Categories)?,
        KeyCode::Char('5') => app.navigate(Screen::Items)?,
        KeyCode::Char('6') => app.navigate(Screen::Vendors)?,

        KeyCode::Char('n') | KeyCode::Char('N') => {
            match app.current_screen {
                Screen::Categories => app.categories_screen_state.form_state.is_open = true,
                _ => {}
            }
        }

        KeyCode::Char('j') | KeyCode::Down => {
            match app.current_screen {
                Screen::Categories => app.categories_screen_state.table_state.select_next(),
                _ => {}
            }
        }

        KeyCode::Char('k') | KeyCode::Up => {
            match app.current_screen {
                Screen::Categories => app.categories_screen_state.table_state.select_previous(),
                _ => {}
            }
        }

        KeyCode::Char(' ') | KeyCode::Enter => {
            match app.current_screen {
                Screen::Categories => {
                    let state = &mut app.categories_screen_state;
                    let idx = state.table_state.selected().unwrap_or_default();
                    state.selected_category = state.categories[idx].clone();
                },
                _ => {}
            }
        }

        _ => {}
    };

    Ok(())
}

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};

use crate::{core::app::App, features::categories::actions};

pub fn update(app: &mut App, key_event: KeyEvent) -> Result<bool> {
    let data = &app.categories_state.categories;
    let t_state = &mut app.categories_state.table_state;
    let f_state = &mut app.categories_state.form_state;

    if f_state.is_open {
        match key_event.code {
            KeyCode::Esc => f_state.is_open = false,
            KeyCode::Tab => f_state.next_field(),
            KeyCode::Char(c) => f_state.input_char(c),
            KeyCode::Backspace => f_state.backspace(),
            KeyCode::Enter => actions::save(app)?,
            _ => return Ok(false),
        };
    } else {
        match key_event.code {
            KeyCode::Char('j') => t_state.select_next(),
            KeyCode::Char('k') => t_state.select_previous(),
            KeyCode::Char('n') => f_state.create(),
            KeyCode::Char(' ') | KeyCode::Enter => 
                f_state.edit(t_state.selected(), data),
            KeyCode::Backspace => actions::delete(app)?,
            _ => return Ok(false),
        };
    }

    Ok(true)
}

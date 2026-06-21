use color_eyre::eyre::Result;
use crossterm::event::KeyEvent;

use crate::core::app::App;

pub fn update(app: &mut App, key_event: KeyEvent) -> Result<bool> {
    match key_event {
        _ => return Ok(false),
    };

    Ok(true)
}

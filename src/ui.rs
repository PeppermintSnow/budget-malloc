use ratatui::{Frame};

use crate::{app::{App, Screen}, screens};

pub fn render(app: &App, frame: &mut Frame) {
    match app.current_screen {
        Screen::Dashboard => {
            screens::dashboard::render(app, frame);
        }
        _ => {}
    }
}

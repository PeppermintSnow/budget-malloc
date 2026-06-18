use ratatui::{Frame, layout::{Constraint, Layout}};

use crate::{app::{App, Screen}, screens, widgets::header::render_header};

pub fn render(app: &App, frame: &mut Frame) {
    let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ]).split(frame.area());

    render_header(app, frame, chunks[0]);

    match app.current_screen {
        Screen::Dashboard => screens::dashboard::render(app, frame, chunks[1], chunks[2]),
        Screen::Buffers => {}
        Screen::Categories => {}
        Screen::Transactions => {}
        Screen::PaymentSources => {}
    }
}

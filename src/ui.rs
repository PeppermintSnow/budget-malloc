use ratatui::{Frame, layout::{Constraint, Layout}};

use crate::{app::{App, Screen}, screens, widgets::{footer::render_footer, header::render_header}};

pub fn render(app: &mut App, frame: &mut Frame) {
    let [header, content, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ]).areas(frame.area());

    render_header(app, frame, header);
    render_footer(app, frame, footer);

    match app.current_screen {
        Screen::Dashboard => screens::dashboard::render(app, frame, content),
        Screen::Buffers => {}
        Screen::Categories => screens::categories::render(app, frame, content),
        Screen::PaymentSources => {}
        Screen::Items => {}
        Screen::Vendors => {}
    }
}

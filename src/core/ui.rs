use ratatui::{Frame, layout::{Constraint, Layout}};

use crate::{
    core::{
        app::{App, Screen},
        widgets::{
            footer::render_footer,
            header::render_header
        }
    },
    features::{
        dashboard::render::render as dashboard_render,
        categories::render::render as categories_render
    }
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let [header, content, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ]).areas(frame.area());

    render_header(app, frame, header);
    render_footer(app, frame, footer);

    match app.current_screen {
        Screen::Dashboard => dashboard_render(app, frame, content),
        Screen::Buffers => {}
        Screen::Categories => categories_render(app, frame, content),
        Screen::PaymentSources => {}
        Screen::Items => {}
        Screen::Vendors => {}
    }
}

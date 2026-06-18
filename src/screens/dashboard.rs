use ratatui::{Frame, layout::Rect, widgets::{Block, Borders}};

use crate::{app::App};

pub fn render(app: &App, frame: &mut Frame, content_area: Rect, footer_area: Rect) {
    let content = Block::default()
        .borders(Borders::ALL);
    frame.render_widget(content, content_area);
}

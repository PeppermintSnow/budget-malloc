use ratatui::{
    Frame, 
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders}
};

use crate::core::app::{App, Screen};

pub fn render_header(app: &App, frame: &mut Frame, area: Rect) {
    let nav_items = [
        (Screen::Dashboard, "[1] Dashboard"),
        (Screen::Buffers, "[2] Buffers"),
        (Screen::PaymentSources, "[3] Wallets"),
        (Screen::Categories, "[4] Categories"),
        (Screen::Items, "[5] Items"),
        (Screen::Vendors, "[6] Vendors")
    ];

    let header_block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from("budget_malloc").centered());
    frame.render_widget(&header_block, area);

    let header_inner = header_block.inner(area);
    let header_chunks = Layout::horizontal(
        vec![Constraint::Fill(1); nav_items.len()]
    ).split(header_inner);

    for (chunk, item) in header_chunks.iter().zip(nav_items.iter()) {
        let active = app.current_screen == item.0;
        let text = Line::from(item.1).centered();
        frame.render_widget(if active { text.bold() } else { text }, *chunk);
    }
}

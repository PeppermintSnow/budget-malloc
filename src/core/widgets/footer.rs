use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Borders}
};

use crate::core::app::{App, Screen};

pub fn render_footer(app: &App, frame: &mut Frame, area: Rect) {
    let footer_block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from("Navigation").centered());
    frame.render_widget(&footer_block, area);

    let mut controls = vec![
        "[hjkl/←↑↓→] Navigate",
        "[q] Exit"
    ];

    match app.current_screen {
        Screen::Dashboard => {
            controls.push("[n] New Transaction");
        }
        Screen::Categories => {
            controls.push("[Space/Enter] Select")
        }
        _ => {}
    }

    let footer_inner = footer_block.inner(area);
    let footer_chunks = Layout::horizontal(
        vec![Constraint::Fill(1); controls.len()]
    ).split(footer_inner);

    for (chunk, item) in footer_chunks.iter().zip(controls.iter()) {
        frame.render_widget(Line::from(*item).centered(), *chunk);
    }
}

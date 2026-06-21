use chrono::DateTime;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::Style,
    text::Line,
    widgets::{Block, Borders, Row, Table}
};

use crate::core::app::App;

pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
    let header = Row::new(["Name", "Date Created"]).bottom_margin(1)
        .style(Style::new().bold());

    let rows = app.categories_state.categories.iter().map(|r| {
        let date = DateTime::from_timestamp(r.created_at, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();
        Row::new([r.name.clone(), date])
    });

    let widths = [
        Constraint::Percentage(75),
        Constraint::Percentage(25)
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .highlight_symbol("> ")
        .block(Block::default().borders(Borders::ALL)
            .title(Line::from("Categories").centered())
        );
    
    frame.render_stateful_widget(
        table,
        area,
        &mut app.categories_state.table_state
    );
}

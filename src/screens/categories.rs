use chrono::DateTime;
use color_eyre::eyre::Result;
use ratatui::{Frame, layout::{Constraint, Rect}, style::Style, text::Line, widgets::{Block, Borders, Row, Table}};

use crate::{app::App, repositories::category_repository::find_all};

pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
    let header = Row::new(["Name", "Date Created"]).bottom_margin(1)
        .style(Style::new().bold());

    let rows = app.categories_screen_state.categories.iter().map(|r| {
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
    
    frame.render_stateful_widget(table, area, &mut app.categories_screen_state.table_state);

    render_form(app, frame);
}

pub fn render_form(app: &mut App, frame: &mut Frame) {
    if !app.categories_screen_state.form_state.is_open {
        return;
    }

    let area = frame.area().centered(
        Constraint::Percentage(50), 
        Constraint::Percentage(50)
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from("New Category").centered());

    frame.render_widget(block, area);
}

pub fn load(app: &mut App) -> Result<()> {
    app.categories_screen_state.categories = find_all(&app.conn)?;
    Ok(())
}

use chrono::DateTime;
use ratatui::{
    Frame,
    layout::{Constraint, Margin, Rect},
    style::Style,
    text::Line,
    widgets::{Block, Borders, Clear, Row, Table}
};

use crate::{
    core::{
        app::App, 
        layouts::centered_rect::centered_rect,
        widgets::forms::input_field::input_field
    }, 
    features::categories::state::Fields
};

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

    if app.categories_state.form_state.is_open {
        render_form(app, frame);
    }
}

pub fn render_form(app: &mut App, frame: &mut Frame) {
    let state = &mut app.categories_state.form_state;

    let area = centered_rect(50, 5, frame.area());
    frame.render_widget(Clear, area);

    let title = if state.is_editing { "Edit Category" } else { "Add Category" };

    let form_block = Block::default().borders(Borders::ALL)
        .title(Line::from(title).centered());
    frame.render_widget(form_block, area);

    let inner_area = area.inner(
        Margin {
            vertical: 1,
            horizontal: 1
        }
    );

    frame.render_widget(
        input_field(
            matches!(state.selected_field, Fields::Name),
            "Name", 
            &state.entity.name
        ), 
        inner_area
    );
}

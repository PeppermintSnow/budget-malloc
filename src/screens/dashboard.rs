use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::Style, text::Line, widgets::{Block, Borders, Padding, Paragraph, Row, Table}};

use crate::app::App;

pub fn render(_app: &App, frame: &mut Frame, area: Rect) {
    let [cards_area, table_area] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1)
    ]).areas(area);

    render_summary_cards(frame, cards_area);

    render_transactions_table(frame, table_area);
}

fn render_summary_cards(frame: &mut Frame, area: Rect) {
    let cards = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1)
    ]).split(area);

    let summary_cards = [
        ("Current Balance", "10,000.00"),
        ("Monthly Expense", "1,234.00"),
        ("Remaining Buffer", "8,766.00")
    ];

    for (item, card_area) in summary_cards.iter().zip(cards.iter()) {
        let card = Paragraph::new(item.1).centered()
            .block(Block::default().title(Line::from(item.0).centered())
                .borders(Borders::ALL)
                .padding(Padding::vertical(1))
            );
        frame.render_widget(card, *card_area);
    }
}

fn render_transactions_table(frame: &mut Frame, area: Rect) {
    let header = Row::new(["Date", "Time", "Name", "Price"]).bottom_margin(1)
        .style(Style::new().bold());

    let rows = [
        Row::new(["2026-05-03", "9:17:00 AM", "Breakfast", "50.00"]),
        Row::new(["2026-05-03", "12:22:00 PM", "Lunch", "100.00"]),
        Row::new(["2026-05-03", "8:29:00 PM", "Dinner", "90.00"]),
        Row::new(["2026-05-03", "9:17:00 AM", "Breakfast", "50.00"]),
        Row::new(["2026-05-03", "9:17:00 AM", "Breakfast", "50.00"]),
        Row::new(["2026-05-03", "9:17:00 AM", "Breakfast", "50.00"]),
        Row::new(["2026-05-03", "9:17:00 AM", "Breakfast", "50.00"]),
        Row::new(["2026-05-03", "12:22:00 PM", "Lunch", "100.00"]),
        Row::new(["2026-05-03", "8:29:00 PM", "Dinner", "90.00"]),
        Row::new(["2026-05-03", "12:22:00 PM", "Lunch", "100.00"]),
        Row::new(["2026-05-03", "8:29:00 PM", "Dinner", "90.00"]),
        Row::new(["2026-05-03", "12:22:00 PM", "Lunch", "100.00"]),
        Row::new(["2026-05-03", "8:29:00 PM", "Dinner", "90.00"]),
        Row::new(["2026-05-03", "12:22:00 PM", "Lunch", "100.00"]),
        Row::new(["2026-05-03", "8:29:00 PM", "Dinner", "90.00"]),
    ];

    let widths = [
        Constraint::Percentage(15),
        Constraint::Percentage(15),
        Constraint::Percentage(40),
        Constraint::Percentage(30)
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .block(Block::default().borders(Borders::ALL)
            .title(Line::from("Latest Transactions").centered())
        );
    
    frame.render_widget(table, area);
}

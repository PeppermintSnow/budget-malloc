use chrono::DateTime;
use color_eyre::eyre::Result;
use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::Style, text::Line, widgets::{Block, Borders, Padding, Paragraph, Row, Table}};

use crate::{app::{App, DashboardScreenState}, models::transaction::Transaction, repositories::transaction_repository};

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let [cards_area, table_area] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1)
    ]).areas(area);

    render_summary_cards(&app.dashboard_screen_state, frame, cards_area);

    render_transactions_table(&app.dashboard_screen_state.transactions, frame, table_area);
}

fn render_summary_cards(data: &DashboardScreenState, frame: &mut Frame, area: Rect) {
    let cards = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1)
    ]).split(area);

    let summary_cards = [
        ("Current Balance", "10,000.00"),
        ("Monthly Expense", &format!("{:.2}", data.monthly_expenses)),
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

fn render_transactions_table(transactions: &Vec<Transaction>, frame: &mut Frame, area: Rect) {
    let header = Row::new(["Date", "Time", "Name", "Price"]).bottom_margin(1)
        .style(Style::new().bold());

    let rows = transactions.iter().map(|r| {
        let timestamp = DateTime::from_timestamp(r.transaction_at, 0)
            .unwrap();

        let date = timestamp.format("%Y-%m-%d").to_string();
        let time = timestamp.format("%H:%M:%S").to_string();

        let total = format!("{:.2}", r.total as f64 / 100.0);

        Row::new([date, time, r.name.clone(), total])
    });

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

pub fn load(app: &mut App) -> Result<()> {
    app.dashboard_screen_state.transactions = transaction_repository::find_recent_with_totals(&app.conn)?;
    Ok(())
}

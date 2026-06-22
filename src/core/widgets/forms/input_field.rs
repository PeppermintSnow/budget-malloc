use ratatui::{text::Line, widgets::{Block, Borders, Paragraph}};

pub fn input_field<'a>(
    is_selected: bool,
    label: &'a str,
    value: &'a str
) -> Paragraph<'a> {
    let prefix = if is_selected { "> " } else { "" };
    Paragraph::new(Line::from(value))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("{}{}", prefix, label))
        )
}

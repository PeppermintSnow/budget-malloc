use ratatui::layout::{Constraint, Layout, Rect};

pub fn centered_rect(
    width: u16,
    height: u16,
    area: Rect,
) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ]);

    let [_, middle, _] = vertical.areas(area);

    let horizontal = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ]);

    let [_, center, _] = horizontal.areas(middle);

    center
}

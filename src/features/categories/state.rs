use ratatui::widgets::TableState;

use crate::features::categories::model::Category;

#[derive(Debug, Default)]
pub struct FormState {
    pub is_open: bool
}

#[derive(Debug, Default)]
pub struct ScreenState {
    pub categories: Vec<Category>,
    pub selected_category: Category,
    pub table_state: TableState,
    pub form_state: FormState
}

use color_eyre::eyre::Result;
use ratatui::widgets::TableState;

use crate::{core::app::App, features::categories::{actions, model::Category}};

#[derive(Debug, Default)]
pub enum Fields {
    #[default]
    Name
}

#[derive(Debug, Default)]
pub struct FormState {
    pub is_open: bool,
    pub is_editing: bool,
    pub selected_field: Fields,
    pub entity: Category
}

#[derive(Debug, Default)]
pub struct ScreenState {
    pub categories: Vec<Category>,
    pub table_state: TableState,
    pub form_state: FormState
}

impl FormState {
    pub fn input_char(&mut self, c: char) {
        match self.selected_field {
            Fields::Name => self.entity.name.push(c),
        }
    }

    pub fn backspace(&mut self) {
        match self.selected_field {
            Fields::Name => {
                self.entity.name.pop();
            }
        }
    }

    pub fn next_field(&mut self) {
        self.selected_field =
            match self.selected_field {
                Fields::Name => Fields::Name,
            };
    }

    pub fn create(&mut self) {
        self.selected_field = Fields::Name;
        self.entity = Category::default();
        self.is_editing = false;
        self.is_open = true;
    }

    pub fn edit(&mut self, idx: Option<usize>, data: &Vec<Category>) {
        if let Some(selected) = idx.and_then(|i| data.get(i)) {
            self.entity = selected.clone();
            self.selected_field = Fields::Name;
            self.is_editing = true;
            self.is_open = true;
        }
    }
}

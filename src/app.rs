use color_eyre::eyre::Result;
use ratatui::widgets::TableState;
use rusqlite::{Connection};

use crate::{
    repositories::transaction_repository,
    screens,
    models::{
        transaction::Transaction, 
        category::Category
    }, 
};

#[derive(Debug, Default, PartialEq)]
pub enum Screen {
    #[default]
    Dashboard,
    Categories,
    Buffers,
    PaymentSources,
    Items,
    Vendors
}

#[derive(Debug, Default)]
pub struct DashboardScreenState {
    pub transactions: Vec<Transaction>,
    pub monthly_expenses: f64
}

#[derive(Debug, Default)]
pub struct CategoriesFormState {
    pub is_open: bool
}

#[derive(Debug, Default)]
pub struct CategoriesScreenState {
    pub categories: Vec<Category>,
    pub selected_category: Category,
    pub table_state: TableState,
    pub form_state: CategoriesFormState
}

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,

    pub dashboard_screen_state: DashboardScreenState,
    pub categories_screen_state: CategoriesScreenState,

    pub conn: Connection
}

impl App {
    pub fn new(conn: Connection) -> Result<Self> {
        Ok(
            Self {
                should_quit: false,
                current_screen: Screen::Dashboard,

                dashboard_screen_state: DashboardScreenState { 
                    transactions: transaction_repository::find_recent_with_totals(&conn)?,
                    monthly_expenses: transaction_repository::find_monthly_expense(&conn)? as f64 / 100.0
                },
                categories_screen_state: CategoriesScreenState::default(),

                conn
            }
        )
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn navigate(&mut self, screen: Screen) -> Result<()> {
        self.current_screen = screen;

        match self.current_screen {
            Screen::Dashboard => screens::dashboard::load(self)?,
            Screen::Categories => screens::categories::load(self)?,
            _ => {}
        };
        
        Ok(())
    }
}

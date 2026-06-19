use color_eyre::eyre::Result;
use rusqlite::{Connection};

use crate::{models::transaction::Transaction, repositories::transaction_repository, screens::dashboard::load};

#[derive(Debug, Default, PartialEq)]
pub enum Screen {
    #[default]
    Dashboard,
    Transactions,
    Categories,
    Buffers,
    PaymentSources
}

#[derive(Debug, Default)]
pub struct DashboardState {
    pub transactions: Vec<Transaction>,
    pub monthly_expenses: f64
}

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,

    pub dashboard: DashboardState,

    pub conn: Connection
}

impl App {
    pub fn new(conn: Connection) -> Result<Self> {
        Ok(
            Self {
                should_quit: false,
                current_screen: Screen::Dashboard,

                dashboard: DashboardState { 
                    transactions: transaction_repository::find_recent_with_totals(&conn)?,
                    monthly_expenses: transaction_repository::find_monthly_expense(&conn)? as f64 / 100.0
                },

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
            Screen::Dashboard => load(self)?,
            _ => {}
        };
        
        Ok(())
    }
}

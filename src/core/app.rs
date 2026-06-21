use color_eyre::eyre::Result;
use rusqlite::{Connection};

use crate::features::{
    categories,
    dashboard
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

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,

    pub dashboard_state: dashboard::state::ScreenState,
    pub categories_state: categories::state::ScreenState,

    pub conn: Connection
}

impl App {
    pub fn new(conn: Connection) -> Result<Self> {
        Ok(
            Self {
                should_quit: false,
                current_screen: Screen::Dashboard,

                dashboard_state: dashboard::state::ScreenState::default(),
                categories_state: categories::state::ScreenState::default(),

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
            Screen::Dashboard => dashboard::actions::load(self)?,
            Screen::Categories => categories::actions::load(self)?,
            _ => {}
        };
        
        Ok(())
    }
}

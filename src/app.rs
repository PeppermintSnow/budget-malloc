use rusqlite::{Connection};

#[derive(Debug, Default, PartialEq)]
pub enum Screen {
    #[default]
    Dashboard,
    Transactions,
    Categories,
    Buffers,
    PaymentSources
}

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,
    pub connection: Connection
}

impl App {
    pub fn new(connection: Connection) -> Self {
        Self {
            should_quit: false,
            current_screen: Screen::Dashboard,
            connection
        }
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn navigate(&mut self, screen: Screen) {
        self.current_screen = screen;
    }
}

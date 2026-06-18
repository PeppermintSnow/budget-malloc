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
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}

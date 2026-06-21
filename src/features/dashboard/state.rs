use crate::features::transactions::model::Transaction;

#[derive(Debug, Default)]
pub struct ScreenState {
    pub transactions: Vec<Transaction>,
    pub monthly_expenses: i64
}

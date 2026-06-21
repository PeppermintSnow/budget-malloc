#[derive(Debug)]
pub struct Transaction {
    pub id: i64,
    pub payment_source_id: i64,
    pub name: String,
    pub location_id: i64,
    pub transaction_at: i64,
    pub description: Option<String>,
    pub total: i64,
    pub created_at: i64
}

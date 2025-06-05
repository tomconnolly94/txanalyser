use rust_decimal::Decimal;

#[derive(serde::Serialize)]
#[derive(Debug)]
pub struct Transaction {
    pub date: String,
    pub description: String,
    pub value: Decimal
}
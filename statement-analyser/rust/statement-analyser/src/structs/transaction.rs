use rust_decimal::Decimal;

#[derive(Clone, serde::Serialize, Debug)]
pub struct Transaction {
    pub date: String,
    pub description: String,
    pub value: Decimal,
}

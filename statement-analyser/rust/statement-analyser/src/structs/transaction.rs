#[derive(serde::Serialize)]
#[derive(Debug)]
pub struct Transaction {
    pub date: String,
    pub description: String,
    pub value: f32
}
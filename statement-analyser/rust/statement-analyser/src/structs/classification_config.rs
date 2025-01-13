
use serde::Deserialize;
use get_fields::GetFields;


#[derive(GetFields)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ClassificationConfig {
    pub tesco: Vec<String>,
    pub lidl: Vec<String>,
    #[serde(rename = "Other Supermarkets")]
    pub other_supermarkets: Vec<String>,
    pub transport: Vec<String>,
    pub tickets: Vec<String>,
    pub other: Vec<String>,
    #[serde(rename = "Food delivery/fast food")]
    pub food_delivery: Vec<String>,
    #[serde(rename = "Shopping delivery")]
    pub shopping_delivery: Vec<String>,
    pub clothes: Vec<String>,
    pub homeware: Vec<String>,
    pub coffee: Vec<String>,
    #[serde(rename = "Credit cards")]
    pub credit_cards: Vec<String>,
    pub income: Vec<String>,
    #[serde(rename = "Savings/Investments")]
    pub savings_investments: Vec<String>,
    #[serde(rename = "My other accounts")]
    pub my_other_accounts: Vec<String>,
    pub restaurants: Vec<String>,
    pub travel: Vec<String>,
    #[serde(rename = "Friends/Family")]
    pub friends_family: Vec<String>,
    #[serde(rename = "Debt repayment")]
    pub debt_repayment: Vec<String>,
    pub subscriptions: Vec<String>,
    pub bills: Vec<String>,
    #[serde(rename = "Online transactions")]
    pub online_transactions: Vec<String>,
    pub pubs: Vec<String>,
}
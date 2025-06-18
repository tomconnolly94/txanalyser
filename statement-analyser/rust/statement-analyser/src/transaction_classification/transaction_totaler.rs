use crate::structs::transaction::Transaction;
use rust_decimal::{dec, Decimal};
use std::{collections::HashMap, error::Error};

pub fn total_transactions(
    classified_transactions: &HashMap<String, Vec<Transaction>>,
) -> Result<HashMap<String, Decimal>, Box<dyn Error>> {
    let mut category_totals: HashMap<String, Decimal> = HashMap::new();

    for (category, transactions) in classified_transactions.into_iter() {
        if transactions.len() == 0 {
            category_totals.insert(category.to_string(), dec!(0));
        }

        for transaction in transactions {
            if transaction.value <= dec!(0.0) {
                continue;
            }

            let category_total: &mut Decimal = category_totals.entry(category.to_string()).or_insert(dec!(0.0));
            *category_total += &transaction.value;
        }
    }
    Ok(category_totals)
}

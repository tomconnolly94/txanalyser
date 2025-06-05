use std::{collections::HashMap, error::Error};
use log;
use crate::structs::transaction::Transaction;
use rust_decimal::{dec, Decimal};


pub fn total_transactions(classified_transactions: &HashMap<String, Vec<Transaction>>) -> Result<HashMap<String, Decimal>, Box<dyn Error>> {

    let mut category_totals: HashMap<String, Decimal> = HashMap::new();

    for (category, transactions) in classified_transactions.into_iter() {

        for transaction in transactions {

            if transaction.value <= dec!(0.0) {
                // log::error!("transaction value={transaction_value} is less than 0 for transaction={transaction_description}", transaction_value=transaction.value, transaction_description=transaction.description);
                continue;
            }

            log::debug!("category={category} value={value}", category=category, value=transaction.value);
            let category_total: &mut Decimal = category_totals.entry(category.clone()).or_insert(dec!(0.0));
            *category_total += &transaction.value;

            // if category == "Other" {
            // log::info!("category='{category}' transaction='{transaction_description}' of value='{value}' on date='{date}' category_total={category_total}", category=category, transaction_description=transaction.description, value=transaction.value, date=transaction.date, category_total=category_total);
            // }
        }
    }
    
    Ok(category_totals)
}

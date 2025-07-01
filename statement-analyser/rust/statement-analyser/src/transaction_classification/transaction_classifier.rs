use crate::structs::transaction::Transaction;
use log;
use rust_decimal::dec;
use std::{collections::HashMap, error::Error};

fn classify_transaction(
    transaction: &Transaction,
    classification_config: &HashMap<String, Vec<String>>,
) -> Result<String, Box<dyn Error>> {
    if transaction.value <= dec!(0.0) {
        return Err(format!("skipped because the value is less than 0").into());
    }

    for (key, value) in classification_config {
        for keyword in value {
            if transaction.description.to_lowercase().contains(&keyword.to_lowercase()) {
                if key == "Credit cards" {
                    return Err(format!("skipped because it looks like a credit card payment").into());
                }
                return Ok(key.to_string());
            }
        }
    }
    return Ok(String::from("Other"));
}

pub fn classify_transactions(
    transactions: Vec<Transaction>,
    classification_config: HashMap<String, Vec<String>>,
) -> Result<HashMap<String, Vec<Transaction>>, Box<dyn Error>> {
    let mut classified_transactions: HashMap<String, Vec<Transaction>> = HashMap::new();

    // prep classified_transactions with categories and empty lists
    for category in classification_config.keys() {
        if category.to_lowercase() == "credit cards" {
            continue;
        }
        classified_transactions.insert(category.to_string(), Vec::new());
    }

    for transaction in transactions {
        match classify_transaction(&transaction, &classification_config) {
            Ok(category) => {
                let mut transaction_list_for_category: Vec<Transaction> =
                    match classified_transactions.remove(&category) {
                        Some(transaction_list_for_category) => transaction_list_for_category,
                        None => Vec::new(),
                    };

                log::info!(
                    "Classified transaction: category='{category}' description='{tx_description}' value='{tx_value}' date='{date}'",
                    category = category,
                    tx_description = transaction.description,
                    tx_value = transaction.value,
                    date = transaction.date
                );

                transaction_list_for_category.push(transaction);
                classified_transactions.insert(category, transaction_list_for_category);
            }
            Err(error) => {
                log::error!(
                    "Failed to classify transaction, {error}, description='{tx_description}' date='{tx_date}' value='{tx_value}'",
                    error = error,
                    tx_description = transaction.description,
                    tx_date = transaction.date,
                    tx_value = transaction.value
                );
            }
        }
    }

    // sort each transaction list by date
    for (_category, transactions) in classified_transactions.iter_mut() {
        transactions.sort();
    }

    Ok(classified_transactions)
}

pub fn count_classified_transactions(transactions: &HashMap<String, Vec<Transaction>>) -> usize {
    let mut tx_count: usize = 0;

    for (_, transaction_list) in transactions.into_iter() {
        tx_count += transaction_list.len();
    }

    tx_count
}

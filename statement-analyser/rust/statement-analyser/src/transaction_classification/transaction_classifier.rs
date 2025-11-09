use crate::structs::transaction::Transaction;
use log;
use rust_decimal::dec;
use std::{collections::HashMap, error::Error};

// classification_config keys must be used in a specific order, Pubs for example is a very broad category
// that produces false positives. Other more specific categories should be attempted first
fn sort_config_keys(classification_config: &HashMap<String, Vec<String>>) -> Result<Vec<String>, Box<dyn Error>> {
    let mut config_keys: Vec<String> = classification_config.keys().cloned().collect();
    config_keys.sort(); // sort so we get a repeatable order

    let index = match config_keys.iter().position(|key| key == "Pubs") {
        None => return Err(format!("Could not find the index for the classification_config field 'Pubs'.",).into()),
        Some(index) => index,
    };
    // remove the Pubs category and re-add it at the end of the list
    config_keys.remove(index);
    config_keys.push(String::from("Pubs"));
    return Ok(config_keys);
}

fn classify_transaction(
    transaction: &Transaction,
    classification_config: &HashMap<String, Vec<String>>,
    ordered_classification_config_keys: &Vec<String>,
) -> Result<String, Box<dyn Error>> {
    if transaction.value <= dec!(0.0) {
        return Err(format!("skipped because the value is less than 0").into());
    }

    for key in ordered_classification_config_keys {
        let value = &classification_config[key];
        for keyword in value {
            log::debug!(
                "Checking if txDescription={description} contains configKeyword={keyword}",
                description = transaction.description.to_lowercase(),
                keyword = &keyword.to_lowercase()
            );

            if transaction.description.to_lowercase().contains(&keyword.to_lowercase()) {
                if key == "Credit cards" {
                    return Err(format!("skipped because it looks like a credit card payment").into());
                }
                log::info!(
                    "Classified transaction: category='{category}' description='{tx_description}' value='{tx_value}' date='{date}' based on rule='{keyword}'",
                    category = key,
                    tx_description = transaction.description,
                    tx_value = transaction.value,
                    date = transaction.date,
                    keyword = keyword
                );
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

    let ordered_classification_config_keys = match sort_config_keys(&classification_config) {
        Ok(keys) => keys,
        Err(error) => return Err(error),
    };

    log::info!("ordered_classification_config_keys:");
    for key in &ordered_classification_config_keys {
        log::info!("CC key={key}", key = key);
    }

    for transaction in transactions {
        match classify_transaction(
            &transaction,
            &classification_config,
            &ordered_classification_config_keys,
        ) {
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

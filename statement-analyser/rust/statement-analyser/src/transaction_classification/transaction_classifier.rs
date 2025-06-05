use std::{collections::HashMap, error::Error, fmt};
use log;
use rust_decimal::dec;
use crate::structs::transaction::Transaction;


#[derive(Debug)]
struct ClassificationError(String);

impl fmt::Display for ClassificationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "There is an error: {}", self.0)
    }
}

impl Error for ClassificationError {}


fn classify_transaction(transaction: &Transaction, classification_config: &HashMap<String, Vec<String>>) -> Result<String, Box<dyn Error>> {

    for (key, value) in classification_config {
        for keyword in value { // unwrap should be safe as we just took it from the hashmap
            if transaction.description.to_lowercase().contains(&keyword.to_lowercase()){

            }
            if transaction.description.to_lowercase().contains(&keyword.to_lowercase()){
                if key == "Credit cards"{
                    return Err(Box::new(ClassificationError("".into())));
                }
                return Ok(key.clone());
            }
        }
    }
    return Ok(String::from("Other"));
}


pub fn classify_transactions(transactions: Vec<Transaction>, classification_config: HashMap<String, Vec<String>>) -> Result<HashMap<String, Vec<Transaction>>, Box<dyn Error>> {

    let mut classified_transactions: HashMap<String, Vec<Transaction>> = HashMap::new();

    for transaction in transactions{

        if transaction.value <= dec!(0.0) {
            // log::error!("transaction value={transaction_value} is less than 0 for transaction={transaction_description}", transaction_value=transaction.value, transaction_description=transaction.description);
            continue;
        }

        match classify_transaction(&transaction, &classification_config) {
            Ok(category) => {
                log::debug!("category={category} value={value}", category=category, value=transaction.value);

                let mut category_list: Vec<Transaction> = match classified_transactions.remove(&category) {
                    Some(transaction_list) => transaction_list,
                    None => Vec::new(),
                };
                
                // if category == "Other" {
                    log::info!("category='{category}' transaction='{transaction_description}' of value='{value}' on date='{date}'", category=category, transaction_description=transaction.description, value=transaction.value, date=transaction.date);
                // }
                category_list.push(transaction);
                classified_transactions.insert(category, category_list);
            },
            Err(error) => {
                log::error!("{error} Failed to classify transaction={transaction} date={date}", error=error, transaction=transaction.description, date=transaction.date);
            }
        }
    }
    
    Ok(classified_transactions)
}

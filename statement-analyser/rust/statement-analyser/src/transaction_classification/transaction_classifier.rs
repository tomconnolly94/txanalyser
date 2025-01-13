use std::{collections::HashMap, error::Error, fmt};
use log;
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


pub fn classify_transactions(transactions: Vec<Transaction>, classification_config: HashMap<String, Vec<String>>) -> Result<HashMap<String, f32>, Box<dyn Error>> {

    let mut category_totals: HashMap<String, f32> = HashMap::new();

    for transaction in &transactions{

        if transaction.value <= 0.0 {
            // log::error!("transaction value={transaction_value} is less than 0 for transaction={transaction_description}", transaction_value=transaction.value, transaction_description=transaction.description);
            continue;
        }

        match classify_transaction(&transaction, &classification_config) {
            Ok(category) => {
                log::debug!("category={category} value={value}", category=category, value=transaction.value);
                let category_total: &mut f32 = category_totals.entry(category.clone()).or_insert(0.0);
                *category_total += &transaction.value;

                if category == "Other" {
                    log::info!("'Other' transaction='{transaction_description}' of value='{value}' on date='{date}' category_total={category_total}", transaction_description=transaction.description, value=transaction.value, date=transaction.date, category_total=category_total);
                }
                // log::info!("transaction='{transaction_description}' of value='{value}' on date='{date}' is classified as category='{category}' category_running_total='{category_total}'", transaction_description=transaction.description, value=transaction.value, date=transaction.date, category=category, category_total=category_total);
            },
            Err(error) => {
                log::error!("{error} Failed to classify transaction={transaction} date={date}", error=error, transaction=transaction.description, date=transaction.date);
            }
        }
    }
    
    Ok(category_totals)
}

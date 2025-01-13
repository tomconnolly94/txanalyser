use std::{collections::HashMap, error::Error};
use log;
use crate::structs::{classification_config::{self, ClassificationConfig}, transaction::Transaction};


fn classify_transaction(transaction: &Transaction, classification_config: &ClassificationConfig) -> Result<String, Box<dyn Error>> {


    let classification_config_fields: Vec<&str> = ClassificationConfig::get_fields.to_vec();

    for field in classification_config_fields {
        // TODO: using ClassificationConfig probably wont work here as we need to loop its fields. probably need to parse the json
        // into a hashmap instead
        let classification_keywords = classification_config[field];
    }

    Ok("tesco".to_string())
}


pub fn classify_transactions(transactions: Vec<Transaction>, classification_config: ClassificationConfig) -> Result<HashMap<String, f32>, Box<dyn Error>> {

    let mut category_totals: HashMap<String, f32> = HashMap::new();

    log::info!("{:?}", category_totals);
    for transaction in transactions{

        match classify_transaction(&transaction, &classification_config) {
            Ok(category) => {
                log::info!("category={category} value={value}", category=category, value=transaction.value);
                let category_total: &mut f32 = category_totals.entry(category.clone()).or_insert(0.0);
                *category_total += &transaction.value;
                

                log::info!("category_total={category_total} category_totals.entry(category)={value}", category_total=category_total, value="non");
            },
            Err(error) => {
                log::error!("Error {error} when classifying transaction={transaction} date={date}", error=error, transaction=transaction.description, date=transaction.date);
            },
        }
    }
    
    Ok(category_totals)
}
use std::{collections::HashMap, error::Error};
use std::fs;

use crate::parsing::csv_reading::read_csv;


pub fn load_config() -> Result<HashMap<String, Vec<String>>, Box<dyn Error>> {

    let config_file_name = "src/transaction_classification/classification_config.json";
    let pubs_file_name = "src/transaction_classification/open_pubs.csv";
    let config_file_content: String = fs::read_to_string(config_file_name)?;

    let classification_config = match serde_json::from_str::<HashMap<String, Vec<String>>>(&config_file_content) {
        Ok(mut classification_config) => {
            let mut pub_names: Vec<String> = match read_csv(&pubs_file_name) {
                Ok(pubs_records) => {
                    pubs_records.iter().map(|pub_record| pub_record[1].to_string()).collect::<Vec<String>>()
                },
                Err(error) => {
                    log::error!("Error when loading pub names with read_csv error={error}", error=error);
                    Vec::new()
                },
            };

            // unwrap here risks crashing if the field does not exist
            classification_config.get_mut("Pubs").unwrap().append(&mut pub_names);
            classification_config
        },
        Err(error) => {
            log::error!("Fatal problem encountered when loading config from file error={error}", error=error);
            HashMap::new()
        },
    };
    Ok(classification_config)
}
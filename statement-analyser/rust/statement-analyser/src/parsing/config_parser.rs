use std::{collections::HashMap, error::Error};
use std::{fmt, fs};

use crate::parsing::csv_reading::read_csv;



#[derive(Debug)]
struct ConfigLoadError(String);

impl fmt::Display for ConfigLoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "There is an error: {}", self.0)
    }
}

impl Error for ConfigLoadError {}


pub fn load_config() -> Result<HashMap<String, Vec<String>>, Box<dyn Error>> {

    let config_file_name = "src/transaction_classification/classification_config.json";
    let pubs_file_name = "src/transaction_classification/open_pubs.csv";
    let config_file_content: String = fs::read_to_string(config_file_name)?;

    match serde_json::from_str::<HashMap<String, Vec<String>>>(&config_file_content) {
        Ok(mut classification_config) => {
            match read_csv(&pubs_file_name) {
                Ok(pubs_records) => {
                    let mut pub_names = pubs_records.iter().map(|pub_record| pub_record[1].to_string()).collect::<Vec<String>>();
                    
                     // unwrap here risks crashing if the field does not exist
                    classification_config.get_mut("Pubs").unwrap().append(&mut pub_names);
                    Ok(classification_config)
                },
                Err(error) => {
                    log::error!("Failure reading csv error={:?}.", error);
                    Err(Box::new(ConfigLoadError(String::from("Fatal problem encountered when loading config from file"))))
                },
            }
        },
        Err(error) => {
            log::error!("Failure reading json error={:?}.", error);
            Err(Box::new(ConfigLoadError("Fatal problem encountered when loading config from file".into())))
        },
    }
}
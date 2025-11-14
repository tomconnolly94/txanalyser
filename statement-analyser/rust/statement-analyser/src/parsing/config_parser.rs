use chrono::NaiveDate;
use std::{collections::HashMap, error::Error};
use std::{env, fs};

use crate::parsing::file_reading::read_file;

fn get_config_dir() -> String {
    match env::var("ANALYSIS_CONFIG_DIR") {
        Ok(value) => value,
        Err(_err) => "./config".to_string(), // backup output directory
    }
}

pub fn load_config() -> Result<HashMap<String, Vec<String>>, Box<dyn Error>> {
    let config_directory = get_config_dir();
    let config_file = format!("{config_directory}/classification_config.json");
    let config_file_content: String = fs::read_to_string(config_file)?;

    return parse_config(&config_file_content, &read_file);
}

fn parse_config(
    config_file_content: &String,
    read_file: &dyn Fn(&String) -> Result<Vec<Vec<String>>, Box<dyn Error>>,
) -> Result<HashMap<String, Vec<String>>, Box<dyn Error>> {
    // hard coded because its not changed often and does not need to persist dynamic changes
    let pubs_file_name = "config/open_pubs.csv".to_string();

    let classification_config: HashMap<String, Vec<String>> = match serde_json::from_str::<HashMap<String, Vec<String>>>(
        &config_file_content,
    ) {
        Ok(mut classification_config) => {
            if classification_config.is_empty() {
                return Err(
                    format!("Error, empty json parsed from string when trying to load classification_config").into(),
                );
            }

            let mut pub_names: Vec<String> = match read_file(&pubs_file_name) {
                Ok(pubs_records) => {
                    if pubs_records.is_empty() {
                        return Err(format!(
                            "Error when loading pub names with read_csv pub_records is empty file={pubs_file_name}",
                            pubs_file_name = &pubs_file_name
                        )
                        .into());
                    }
                    pubs_records
                        .iter()
                        .map(|pub_record| pub_record[1].to_string())
                        .collect::<Vec<String>>()
                }
                Err(error) => {
                    return Err(format!(
                        "Error loading pub names with read_csv file={pubs_file_name} error={error}",
                        pubs_file_name = pubs_file_name,
                        error = error
                    )
                    .into());
                }
            };

            if !classification_config.contains_key("Pubs") {
                log::warn!("classification_config does not contain a 'Pubs' field, adding one now to load {pubs_file_name} into", pubs_file_name=&pubs_file_name);
                classification_config.insert(String::from("Pubs"), Vec::new());
            }

            classification_config.get_mut("Pubs").unwrap().append(&mut pub_names);
            classification_config
        }
        Err(error) => {
            return Err(format!(
                "Error when parsing json config from string error='{error}'",
                error = error
            )
            .into());
        }
    };

    Ok(classification_config)
}

pub fn parse_transaction_date(raw_date: &String) -> Result<String, String> {
    // TODO: also defined in controllers/date_extraction_controllers.rs, should this be defined somewhere global?
    let date_format = "%d/%m/%Y";
    let date = raw_date.to_string();

    match NaiveDate::parse_from_str(&date, date_format) {
        Ok(_) => Ok(date),
        Err(error) => Err(format!(
            "Failed to parse transaction date='{date}' error='{error}'",
            date = &date,
            error = &error
        )
        .into()),
    }
}

/***** Unit tests *****/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_config_valid() {
        // define test inputs
        let config_file_content = "{\"config_group_1\": [\"val1\", \"val2\"], \"Pubs\": []}".to_string();

        let fake_read_csv: fn(&String) -> Result<Vec<Vec<String>>, Box<dyn Error>> = |_in_str: &String| {
            Ok(vec![
                vec![String::from("detail about pub1"), String::from("pub1")],
                vec![String::from("detail about pub2"), String::from("pub2")],
            ])
        };

        // run testable function
        let config: HashMap<String, Vec<String>> = parse_config(&config_file_content, &fake_read_csv).unwrap();

        // asserts
        let value_1: &Vec<String> = config.get("config_group_1").unwrap();
        assert_eq!("val1", value_1.get(0).unwrap());
        assert_eq!("val2", value_1.get(1).unwrap());

        let value_2: &Vec<String> = config.get("Pubs").unwrap();
        assert_eq!("pub1", value_2.get(0).unwrap());
        assert_eq!("pub2", value_2.get(1).unwrap());
    }

    #[test]
    fn test_parse_config_missing_pubs_field() {
        // define test inputs
        let config_file_content = "{\"config_group_1\": [\"val1\", \"val2\"]}".to_string();

        let fake_read_csv: fn(&String) -> Result<Vec<Vec<String>>, Box<dyn Error>> = |_in_str: &String| {
            Ok(vec![
                vec![String::from("detail about pub1"), String::from("pub1")],
                vec![String::from("detail about pub2"), String::from("pub2")],
            ])
        };

        // run testable function
        let result: HashMap<String, Vec<String>> = parse_config(&config_file_content, &fake_read_csv).unwrap();

        // asserts
        let value_2: &Vec<String> = result.get("Pubs").unwrap();
        assert_eq!("pub1", value_2.get(0).unwrap());
        assert_eq!("pub2", value_2.get(1).unwrap());
    }

    #[test]
    fn test_parse_config_read_csv_fail() {
        // define test inputs
        let config_file_content = "{\"config_group_1\": [\"val1\", \"val2\"]}".to_string();

        let fake_read_csv: fn(&String) -> Result<Vec<Vec<String>>, Box<dyn Error>> =
            |_in_str: &String| Err("read_csv failed.".into());

        // run testable function
        let result = parse_config(&config_file_content, &fake_read_csv);

        // asserts
        assert!(result.is_err());
    }
}

/***** Unit tests *****/

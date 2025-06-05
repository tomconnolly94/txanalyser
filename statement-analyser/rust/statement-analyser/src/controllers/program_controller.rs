use std::collections::HashMap;
use std::error::Error;
use rust_decimal::Decimal;

use crate::structs::transaction::Transaction;
use crate::transaction_classification::transaction_classifier::classify_transactions;
use crate::transaction_classification::transaction_totaler::total_transactions;
use crate::parsing::config_parser::load_config;
use crate::parsing::transaction_parser::get_transactions;
use crate::file_writing::json_writer::write_output_to_json_file;
use crate::controllers::date_extraction_controller::extract_earliest_and_latest_dates_from_transactions;


const SUPPORTED_BANKS: [&str; 2] = ["starling", "amex"];

pub fn execute_program(statement_filenames: Vec<String>) -> Result<(), Box<dyn Error>> {

    let transactions: Vec<Transaction> = match get_transactions(&statement_filenames) {
        Ok(transactions) => transactions,
        Err(error) => {
            log::error!("Error during get_transactions() error={error}", error=error);
            Vec::new()
        },
    };
    
    if transactions.is_empty() {
        return Err(format!("Failed to parse any transactions").into());
    }
    log::info!("Successfully parsed {tx_count} transactions from {file_count} files.", tx_count=transactions.len(), file_count=statement_filenames.len());

    let classification_config: HashMap<String, Vec<String>> = match load_config() {
        Ok(classification_config) => classification_config,
        Err(error) => {
            log::error!("Error during load_config() error={error}", error=error);
            HashMap::new()
        },
    };

    if classification_config.is_empty() {
        return Err(format!("Failed to parse csv").into());
    }

    // extract earliest and latest dates of transactions
    let (earliest_date, latest_date) = match extract_earliest_and_latest_dates_from_transactions(&transactions) {
        Ok(dates) => dates,
        Err(error) => {
            log::error!("Error during extract_earliest_and_latest_dates_from_transactions() error={error}", error=error);
            (String::new(), String::new())
        },
    };

    let classified_transactions: HashMap<String, Vec<Transaction>> = match classify_transactions(transactions, classification_config) {
        Ok(classified_transactions) => classified_transactions,
        Err(error) => {
            log::error!("Error during classify_transactions() error={error}", error=error);
            HashMap::new()
        },
    };


    let transaction_category_totals: HashMap<String, Decimal> = match total_transactions(&classified_transactions) {
        Ok(classified_transactions) => classified_transactions,
        Err(error) => {
            log::error!("Error during classify_transactions() error={error}", error=error);
            HashMap::new()
        },
    };

    // include bank names and dates in filename 
    let mut filename: String = "analysis".to_string();

    for statement_filename in statement_filenames{
        for bank in SUPPORTED_BANKS{
            if statement_filename.contains(bank){
                filename = format!("{filename}_{bank}", filename=filename, bank=bank);
            }
        }
    }

    // add dates to filename
    filename = format!("{filename}_{earliest_date}_{latest_date}", filename=filename, earliest_date=earliest_date, latest_date=latest_date);
    
    // should this return anything? 
    let _ = write_output_to_json_file(&filename, classified_transactions, transaction_category_totals);

    Ok(())
}
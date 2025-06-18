use rust_decimal::Decimal;
use std::collections::HashMap;
use std::error::Error;

use crate::controllers::date_extraction_controller::extract_earliest_and_latest_dates_from_transactions;
use crate::file_writing::json_writer::write_output_to_json_file;
use crate::parsing::config_parser::load_config;
use crate::parsing::transaction_parser::get_transactions;
use crate::structs::transaction::Transaction;
use crate::transaction_classification::transaction_classifier::{classify_transactions, count_classified_transactions};
use crate::transaction_classification::transaction_totaler::total_transactions;

const SUPPORTED_BANKS: [&str; 2] = ["starling", "amex"];

fn generate_file_name(statement_filenames: &Vec<String>, earliest_date: &String, latest_date: &String) -> String {
    // include bank names and dates in filename
    let mut filename: String = "analysis".to_string();

    for statement_filename in statement_filenames {
        for bank in SUPPORTED_BANKS {
            if statement_filename.contains(bank) {
                filename = format!("{filename}_{bank}", filename = filename, bank = bank);
            }
        }
    }

    // add dates to filename
    format!(
        "{filename}_{earliest_date}_{latest_date}",
        filename = filename,
        earliest_date = earliest_date,
        latest_date = latest_date
    )
}

pub fn execute_program(mut statement_filenames: Vec<String>) -> Result<String, Box<dyn Error>> {
    // sort statement_filenames so the order of treatement is consistent, especially important for the json filename
    statement_filenames.sort();

    let transactions: Vec<Transaction> = match get_transactions(&statement_filenames) {
        Ok(transactions) => transactions,
        Err(error) => {
            return Err(format!(
                "Error during parsing::transaction_parser::get_transactions() error='{error}'",
                error = error
            )
            .into());
        }
    };

    if transactions.is_empty() {
        return Err(format!("Successfully parsed statement files but failed to find any transactions, statement_filenames={statement_filenames}", 
            statement_filenames=stringify!(statement_filenames)).into());
    }

    let tx_count = transactions.len();
    let num_statements = statement_filenames.len();

    log::info!(
        "Successfully parsed {tx_count} transactions from {file_count} files.",
        tx_count = tx_count,
        file_count = num_statements
    );

    let classification_config: HashMap<String, Vec<String>> = match load_config() {
        Ok(classification_config) => classification_config,
        Err(error) => {
            return Err(format!(
                "Error during parsing::config_parser::load_config() error={error}",
                error = error
            )
            .into());
        }
    };

    let (earliest_date, latest_date) = match extract_earliest_and_latest_dates_from_transactions(&transactions) {
        Ok(dates) => dates,
        Err(error) => {
            return Err(format!("Error during controllers::date_extraction_controller::extract_earliest_and_latest_dates_from_transactions() error={error}", error=error).into());
        }
    };

    let classified_transactions: HashMap<String, Vec<Transaction>> = match classify_transactions(
        transactions,
        classification_config,
    ) {
        Ok(classified_transactions) => classified_transactions,
        Err(error) => {
            return Err(format!("Error during transaction_classification::transaction_classifier::classify_transactions() error={error}", error=error).into());
        }
    };

    let transaction_category_totals: HashMap<String, Decimal> = match total_transactions(&classified_transactions) {
        Ok(classified_transactions) => classified_transactions,
        Err(error) => {
            return Err(format!(
                "Error during transaction_classification::transaction_totaler::total_transactions() error={error}",
                error = error
            )
            .into());
        }
    };

    let filename = generate_file_name(&statement_filenames, &earliest_date, &latest_date);
    let num_classified_transactions = count_classified_transactions(&classified_transactions);

    // should this return anything?
    match write_output_to_json_file(&filename, classified_transactions, transaction_category_totals) {
        Ok(file_write_summary) => {
            log::info!("{}", file_write_summary);
        }
        Err(error) => {
            return Err(format!(
                "Error during file_writing::json_writer::write_output_to_json_file() error={error}",
                error = error
            )
            .into());
        }
    }

    Ok(format!(
        "Successfully categorised {tx_count} transactions from {file_count} files.",
        tx_count = num_classified_transactions,
        file_count = num_statements
    ))
}

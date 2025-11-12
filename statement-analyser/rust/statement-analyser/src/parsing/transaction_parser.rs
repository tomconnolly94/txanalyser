use crate::parsing::amex_transaction_parser::parse_amex_string_records_to_transactions;
use crate::parsing::csv_reading::read_csv;
use crate::parsing::lloyds_transaction_parser::parse_lloyds_string_records_to_transactions;
use crate::parsing::santander_transaction_parser::parse_santander_string_records_to_transactions;
use crate::parsing::starling_transaction_parser::parse_starling_string_records_to_transactions;
use crate::structs::transaction::Transaction;
use csv::StringRecord;
use log;
use std::error::Error;

fn handle_record_parsing(
    parse: &dyn Fn(&Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>>,
    raw_file_transactions: Vec<StringRecord>,
    all_transactions: &mut Vec<Transaction>,
) -> Result<(), Box<dyn Error>> {
    match parse(&raw_file_transactions) {
        Ok(mut transactions) => {
            let transaction_count = transactions.len();
            all_transactions.append(&mut transactions);
            log::info!(
                "Successfully parsed {transaction_count} transactions.",
                transaction_count = transaction_count
            );
            return Ok(());
        }
        Err(error) => {
            return Err(format!("Error parsing raw data to transactions error={error}", error = error).into());
        }
    }
}

pub fn get_transactions(statement_files: &Vec<String>) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let mut all_transactions = Vec::new();

    for statement_file in statement_files {
        log::info!("Reading {statement_file}.");

        match read_csv(&statement_file) {
            Ok(file_records) => {
                if statement_file.to_lowercase().contains("amex") {
                    if let Err(error) = handle_record_parsing(
                        &parse_amex_string_records_to_transactions,
                        file_records,
                        &mut all_transactions,
                    ) {
                        return Err(error);
                    }
                } else if statement_file.to_lowercase().contains("starling") {
                    if let Err(error) = handle_record_parsing(
                        &parse_starling_string_records_to_transactions,
                        file_records,
                        &mut all_transactions,
                    ) {
                        return Err(error);
                    }
                } else if statement_file.to_lowercase().contains("lloyds") {
                    if let Err(error) = handle_record_parsing(
                        &parse_lloyds_string_records_to_transactions,
                        file_records,
                        &mut all_transactions,
                    ) {
                        return Err(error);
                    }
                } else if statement_file.to_lowercase().contains("santander") {
                    if let Err(error) = handle_record_parsing(
                        &parse_santander_string_records_to_transactions,
                        file_records,
                        &mut all_transactions,
                    ) {
                        return Err(error);
                    }
                } else {
                    return Err(
                        format!("No transaction parser found for statement_file: {:?}.", statement_file).into(),
                    );
                }

                log::info!("Finished reading file={filename}", filename = statement_file);
            }
            Err(error) => {
                return Err(format!(
                    "Failure when attempting to read file={filename} error={error}.",
                    filename = statement_file,
                    error = error
                )
                .into());
            }
        };
    }
    Ok(all_transactions)
}

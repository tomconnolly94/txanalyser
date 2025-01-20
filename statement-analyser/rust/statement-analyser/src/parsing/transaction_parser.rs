use std::error::Error;
use log;
use csv::StringRecord;
use crate::structs::transaction::Transaction;
use crate::parsing::amex_transaction_parser::parse_amex_string_records_to_transactions;
use crate::parsing::starling_transaction_parser::parse_starling_string_records_to_transactions;
use crate::parsing::csv_reading::read_csv;

fn handle_record_parsing(parse: &dyn Fn(&Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>>, 
    file_transactions: Vec<StringRecord>, 
    all_transactions: &mut Vec<Transaction>) {

    match parse(&file_transactions) {
        Ok(mut amex_transactions) => {
            let transaction_count = amex_transactions.len();
            all_transactions.append(&mut amex_transactions);
            log::info!("Successfully added {transaction_count} transactions.", transaction_count=transaction_count);
        },
        Err(error) => {
            log::error!("Error {error} when parsing string records to transactions", error=error);
        },
    }
}

pub fn get_transactions(statement_files: &Vec<String>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut all_transactions = Vec::new();

    for statement_file in statement_files {

        log::info!("Reading {statement_file}.");

        match read_csv(&statement_file) {
            Ok(file_records) => { 
                if statement_file.contains("amex") {
                    handle_record_parsing(&parse_amex_string_records_to_transactions, file_records, &mut all_transactions);
                }
                else if statement_file.contains("starling") {
                    handle_record_parsing(&parse_starling_string_records_to_transactions, file_records, &mut all_transactions);
                }
                else{
                    log::info!("No transaction parser found for statement_file: {:?}.", statement_file);
                }

                log::info!("Finished reading file={filename}", filename=statement_file);
            },
            Err(error) => {
                log::error!("Failure reading error: {:?}.", error);
            },
        }
    }
    Ok(all_transactions)
}



use std::error::Error;
use std::fs::File;
use std::path::Path;
use csv::StringRecord;
use csv::Reader;
use log;

use crate::structs::transaction::Transaction;

fn read_csv<P: AsRef<Path>>(filename: P) -> Result<Vec<StringRecord>, Box<dyn Error>> {
    let file = File::open(filename)?;
    let mut rdr = Reader::from_reader(file);
    let mut statement_lines = Vec::new();

    for result in rdr.records() {
        let record = result?;
        statement_lines.push(record);
    }

    Ok(statement_lines)
}

fn parse_amex_string_records_to_transactions(string_records: Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut transactions = Vec::new();
    
    for string_record in string_records {
        let tx_value: f32 = string_record[2].parse::<f32>().unwrap();

        let transaction = Transaction {
            date: string_record[0].to_string(),
            description: string_record[1].to_string(),
            value: tx_value
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}

fn parse_starling_string_records_to_transactions(string_records: Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut transactions = Vec::new();

    for string_record in string_records {

        let mut tx_value: f32 = string_record[4].parse::<f32>().unwrap();
        tx_value = tx_value * -1.0;

        let transaction = Transaction {
            date: string_record[0].to_string(),
            description: string_record[1].to_string(),
            value: tx_value
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}

pub fn get_transactions(statement_files: Vec<String>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut all_transactions = Vec::new();

    for statement_file in statement_files {

        log::info!("Reading {statement_file}.");

        match read_csv(&statement_file) {
            Ok(file_transactions) => { 
                
                if statement_file.contains("amex") {
                    match parse_amex_string_records_to_transactions(file_transactions) {
                        Ok(mut amex_transactions) => { 
                            all_transactions.append(&mut amex_transactions);
                        },
                        Err(error) => {
                            log::info!("Error: {:?}.", error);
                        },
                    }
                }
                else if statement_file.contains("starling") {
                    match parse_starling_string_records_to_transactions(file_transactions) {
                        Ok(mut starling_transactions) => { 
                            all_transactions.append(&mut starling_transactions);
                        },
                        Err(error) => {
                            log::error!("Error: {:?}.", error);
                        },
                    }
                }
                else{
                    log::info!("No transaction parser found for statement_file: {:?}.", statement_file);
                }

            },
            Err(error) => {
                log::error!("Failure reading error: {:?}.", error);
            },
        }
    }
    Ok(all_transactions)
}
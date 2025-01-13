use std::collections::HashMap;
use std::error::Error;
use std::env;
use env_logger::Builder;
use log::LevelFilter;
use structs::transaction::Transaction;
use transaction_classification::transaction_classifier::classify_transactions;
use std::io::Write;
mod parsing;
mod structs;
mod transaction_classification;
use parsing::config_parser::load_config;
use parsing::transaction_parser::get_transactions;

fn config_logging() {

    let mut builder = Builder::new();
    builder.format(|buf, record| {
        writeln!(buf, "{}: {}: {}", buf.timestamp(), record.level(), record.args())
    }).filter_level(LevelFilter::Info).init();
}

fn main() -> Result<(), Box<dyn Error>> {

    config_logging();

    log::info!("statement-analyser started.");
    let args: Vec<String> = env::args().collect();
    
    let transactions: Vec<Transaction>;

    match get_transactions(args[1..].to_vec()) {
        Ok(returned_transactions) => {
            log::info!("Successfully parsed {tx_count} transactions from {file_count} files.", tx_count=returned_transactions.len(), file_count=args.len() - 1);
            transactions = returned_transactions;
        },
        Err(error) => {
            log::error!("Error: {:?}.", error);
            std::process::exit(1);
        },
    };

    let classification_config: HashMap<String, Vec<String>>;

    match load_config() {
        Ok(returned_classification_config) => {
            // log::info!("returned_classification_config={:?}", returned_classification_config);
            classification_config = returned_classification_config;
        },
        Err(error) => {
            log::error!("Error {error} when parsing string records to transactions", error=error);
            std::process::exit(2);
        },
    };

    let classified_transactions = classify_transactions(transactions, classification_config);

    log::info!("{:?}", classified_transactions);

    log::info!("statement-analyser finished.");
    Ok(())
}
use std::error::Error;
use std::env;
use env_logger::Builder;
use log::LevelFilter;
use std::io::Write;
mod parsing;
mod structs;
use parsing::transaction_parser::get_transactions;

fn main() -> Result<(), Box<dyn Error>> {

    let mut builder = Builder::new();
    builder.format(|buf, record| {
        writeln!(buf, "{}: {}: {}", buf.timestamp(), record.level(), record.args())
    }).filter_level(LevelFilter::Debug).init();


    log::info!("statement-analyser started.");
    
    // types of log levels
    // log::error!("This is an error message.");
    // log::warn!("This is a warning message.");
    // log::info!("This is an info message.");
    // log::debug!("This is a debug message.");
    // log::trace!("This is a trace message.");

    let args: Vec<String> = env::args().collect();

    match get_transactions(args[1..].to_vec()) {
        Ok(transactions) => { 
            // for transaction in transactions {
            //     log::info!("{:?}", transaction);
            // }

            log::info!("Successfully parsed {tx_count} transactions from {file_count} files.", tx_count=transactions.len(), file_count=args.len() - 1);
        },
        Err(error) => {
            log::error!("Error: {:?}.", error);
        },
    }

    log::info!("statement-analyser finished.");

    Ok(())
}
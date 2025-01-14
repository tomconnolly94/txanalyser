use std::error::Error;
use env_logger::Builder;
use log::LevelFilter;
use std::io::Write;
mod parsing;
mod structs;
mod file_writing;
mod transaction_classification;
mod controllers;
use controllers::program_controller::execute_program;
use std::env;

fn config_logging() {

    let mut builder = Builder::new();
    builder.format(|buf, record| {
        writeln!(buf, "{}: {}: {}", buf.timestamp(), record.level(), record.args())
    }).filter_level(LevelFilter::Info).init();
}

fn main() -> Result<(), Box<dyn Error>> {

    let args: Vec<String> = env::args().collect();
    config_logging();

    log::info!("statement-analyser started.");

    match execute_program(args[1..].to_vec()) {
        Ok(()) => {
            
            log::info!("statement-analyser finished successfully.");
            std::process::exit(0);
        },
        Err(error) => {
            log::error!("statement-analyser finished with error={error}", error=error);
            std::process::exit(1);
        },
    };
}
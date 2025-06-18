use chrono::Utc;
use env_logger::Builder;
use log::LevelFilter;
use statement_analyser_lib::controllers::program_controller::execute_program;
use std::env;
use std::io::Write;
use std::{
    error::Error,
    fs::{self, File},
};

fn config_logging() {
    let mut builder = Builder::new();
    let program_env = match env::var("ENVIRONMENT") {
        Ok(value) => value,
        Err(_err) => "".to_string(),
    };

    builder
        .format(|buf, record| writeln!(buf, "{}: {}: {}", buf.timestamp(), record.level(), record.args()))
        .filter_level(LevelFilter::Info);

    if program_env == "Production" {
        log::info!("program_env is Production.");
        let log_file_name = format!("tx-analyser-{time_now}.log", time_now = Utc::now()).replace(" ", "-");
        let log_file_directory = String::from("/var/log/txanalyser");
        let _ = fs::create_dir_all(&log_file_directory);
        let log_file_path = format!(
            "{log_file_directory}/{log_file_name}",
            log_file_directory = log_file_directory,
            log_file_name = log_file_name
        );
        let file = File::create(log_file_path).unwrap();
        builder.target(env_logger::Target::Pipe(Box::new(file)));
    }
    builder.init();
    log::info!("config_logging done.");
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    config_logging();
    let prog_name = "statement_analyser";

    log::info!("{prog_name} started.", prog_name = prog_name);

    match execute_program(args[1..].to_vec()) {
        Ok(run_summary) => {
            log::info!("{prog_name} finished successfully.", prog_name = prog_name);
            log::info!("{}", run_summary);
            std::process::exit(0);
        }
        Err(error) => {
            log::error!(
                "{prog_name} finished with error={error}",
                error = error,
                prog_name = prog_name
            );
            std::process::exit(1);
        }
    };
}

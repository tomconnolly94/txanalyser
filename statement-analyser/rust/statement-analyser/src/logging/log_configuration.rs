use chrono::Utc;
use env_logger::Builder;
use log::LevelFilter;
use std::env;
use std::fs::{self, File};
use std::io::Write;

pub fn config_logging() {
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

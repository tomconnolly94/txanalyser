use statement_analyser_lib::controllers::statment_analyser_program_controller::execute_program;
use statement_analyser_lib::logging::log_configuration::config_logging;
use std::env;
use std::error::Error;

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

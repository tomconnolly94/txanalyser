use statement_analyser_lib::controllers::analysis_migrator_program_controller::execute_program;
use statement_analyser_lib::logging::log_configuration::config_logging;
use std::env;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    config_logging();
    let prog_name = "analysis_migrator";
    let expected_prog_arg_num = 2;

    log::info!("{prog_name} started.", prog_name = prog_name);

    // validate args length
    if args.len() != expected_prog_arg_num + 1 {
        log::error!(
            "{prog_name} requires {expected_prog_arg_num} arguments but it was provided with {argsNum}",
            expected_prog_arg_num = expected_prog_arg_num,
            argsNum = args.len() - 1
        );
        std::process::exit(1);
    }

    let analysis_for_migration_filename = Path::new(&args[1]);
    let analysis_directory = Path::new(&args[2]);

    if !analysis_for_migration_filename.exists() {
        log::error!(
            "argument 1 analysis_for_migration_filename={analysis_for_migration_filename} does not exist",
            analysis_for_migration_filename = analysis_for_migration_filename.display()
        );
        std::process::exit(2);
    }
    if !analysis_directory.exists() {
        log::error!(
            "argument 2 analysis_directory={analysis_directory} does not exist",
            analysis_directory = analysis_directory.display()
        );
        std::process::exit(3);
    }

    match execute_program(&analysis_for_migration_filename, analysis_directory) {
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
            std::process::exit(4);
        }
    };
}

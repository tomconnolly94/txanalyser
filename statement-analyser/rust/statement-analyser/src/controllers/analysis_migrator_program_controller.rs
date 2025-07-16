use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::{self, File},
    path::{Path, PathBuf},
};

use serde_json::Value;

use crate::{
    file_writing::json_writer::write_str_to_file,
    parsing::json_parser::{get_top_level_keys_from_json_string, parse_json_to_hashmap},
};

fn get_file_list(directory: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    match fs::read_dir(&directory) {
        Ok(dir_items) => {
            let dir_vec: Vec<std::path::PathBuf> =
                dir_items.filter_map(|e| e.ok()).map(|e| e.path()).collect::<Vec<_>>();

            return Ok(dir_vec
                .into_iter()
                .filter(|item| !item.is_dir())
                .collect::<Vec<PathBuf>>());
        }
        Err(error) => {
            return Err(format!(
                "analysis_directory={directory} cannot be listed error={error}",
                directory = directory.display(),
                error = error
            )
            .into());
        }
    };
}

fn overwrite_analysis_file_with_new_content(
    analysis_for_migration_filename: &Path,
    analysis_content: HashMap<String, Value>,
) -> Result<(), Box<dyn Error>> {
    let mut output_file = File::options()
        .read(true)
        .write(true)
        .truncate(true)
        .open(analysis_for_migration_filename)
        .unwrap();

    // let mut output_file: File = fs::File::open(analysis_for_migration_filename).unwrap();
    let str_output = serde_json::to_string(&analysis_content).unwrap();

    match write_str_to_file(&mut output_file, str_output) {
        Ok(file_write_summary) => {
            log::info!("{}", file_write_summary);
            return Ok(());
        }
        Err(error) => {
            return Err(format!("Error when writing json to file error={error}", error = error).into());
        }
    }
}

pub fn execute_program(
    analysis_for_migration_filename: &Path,
    analysis_directory: &Path,
) -> Result<String, Box<dyn Error>> {
    // 1. list files in directory
    let paths = fs::read_dir(&analysis_directory);

    if let Err(error) = paths {
        let error_string = format!(
            "analysis_directory={analysis_directory} cannot be listed error={error}",
            analysis_directory = analysis_directory.display(),
            error = error
        );
        return Err(error_string.into());
    }

    let files = match get_file_list(analysis_directory) {
        Ok(files) => files,
        Err(error) => return Err(format!("Error={error}").into()),
    };

    // 2. read each file and gather all top level json keys
    let mut all_unique_keys = HashSet::new();

    for file in files {
        match get_top_level_keys_from_json_string(fs::read_to_string(&file).unwrap()) {
            Ok(keys) => {
                for key in keys {
                    all_unique_keys.insert(key);
                }
            }
            Err(error) => {
                return Err(format!(
                    "Cannot get keys from file={file} error={error}",
                    file = file.display(),
                    error = error
                )
                .into());
            }
        }
    }

    // 3. read in analysis_for_migration_filename json
    let mut analysis_content: HashMap<String, Value> =
        match parse_json_to_hashmap(fs::read_to_string(&analysis_for_migration_filename).unwrap()) {
            Ok(hashmap) => hashmap,
            Err(error) => {
                return Err(format!(
                    "Failed to parse analysis_for_migration={analysis_for_migration_filename} error={error}",
                    analysis_for_migration_filename = analysis_for_migration_filename.display(),
                    error = error
                )
                .into())
            }
        };

    //remove deprecated "totals" field if it exists
    if analysis_content.contains_key("totals") {
        analysis_content.remove("totals");
    }

    log::info!("all_unique_keys.len()={key_length}", key_length = all_unique_keys.len());

    // 4. ensure that each top level json key from stage 2 is present in analysis_for_migration_filename
    for key in all_unique_keys {
        if !analysis_content.contains_key(&key) {
            log::info!("Adding key={key}", key = key);
            analysis_content.insert(key, serde_json::Value::Array(Vec::new()));
        }
    }

    match overwrite_analysis_file_with_new_content(analysis_for_migration_filename, analysis_content) {
        Ok(()) => {
            return Ok("Successfully migrated file to latest schema.".into());
        }
        Err(error) => {
            return Err(error);
        }
    }
}

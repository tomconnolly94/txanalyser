use csv::{Reader, StringRecord};
use std::error::Error;
use std::fs::{read, read_to_string, File};
use std::path::Path;

fn read_csv(filename: &String) -> Result<Vec<String>, Box<dyn Error>> {
    let file_path = Path::new(filename);

    match File::open(&file_path) {
        Ok(file) => {
            let mut reader: Reader<File> = Reader::from_reader(file);
            let mut statement_lines: Vec<String> = Vec::new();

            for result in reader.records() {
                let record: StringRecord = match result {
                    Ok(record) => record,
                    Err(error) => {
                        return Err(
                            format!("Failed to parse string record from csv error={error}", error = error).into(),
                        );
                    }
                };
                statement_lines.push(record.as_slice().to_string());
            }

            Ok(statement_lines)
        }
        Err(error) => {
            return Err(format!(
                "Failed to open csv file={filename} error={error}",
                filename = file_path.to_string_lossy(),
                error = error
            )
            .into())
        }
    }
}

fn read_file(filename: &String) -> Result<Vec<String>, Box<dyn Error>> {
    let file_path = Path::new(filename);

    match File::open(&file_path) {
        Ok(_file) => {
            let mut statement_lines: Vec<String> = Vec::new();
            for line in read_to_string(filename).unwrap().lines() {
                statement_lines.push(line.to_string());
            }

            Ok(statement_lines)
        }
        Err(error) => {
            return Err(format!(
                "Failed to open csv file={filename} error={error}",
                filename = file_path.to_string_lossy(),
                error = error
            )
            .into())
        }
    }
}

pub fn read_statement_file(filename: &String) -> Result<Vec<String>, Box<dyn Error>> {
    if filename.ends_with(".csv") {
        return read_csv(filename);
    } else if filename.ends_with(".txt") {
        return read_file(filename);
    } else {
        return Err(format!("Cannot read this filetype file={filename}", filename = filename).into());
    }
}

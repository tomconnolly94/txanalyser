use csv::{Reader, StringRecord};
use encoding_rs::WINDOWS_1252;
use encoding_rs_io::DecodeReaderBytesBuilder;
use std::error::Error;
use std::fs::{read_to_string, File};
use std::io::{BufRead, BufReader};
use std::path::Path;

fn read_csv(filename: &String) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    let file_path = Path::new(filename);

    match File::open(&file_path) {
        Ok(file) => {
            let mut reader: Reader<File> = Reader::from_reader(file);
            let mut statement_lines: Vec<Vec<String>> = Vec::new();

            for result in reader.records() {
                let record: StringRecord = match result {
                    Ok(record) => record,
                    Err(error) => {
                        return Err(
                            format!("Failed to parse string record from csv error={error}", error = error).into(),
                        );
                    }
                };
                let vals: Vec<String> = record.iter().map(|s| s.to_string()).collect();
                statement_lines.push(vals);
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

pub fn read_iso_txt_file(filename: &String) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(DecodeReaderBytesBuilder::new().encoding(Some(WINDOWS_1252)).build(file));
    let mut lines: Vec<Vec<String>> = Vec::new();
    for line in reader.lines() {
        println!("{:?}", line);
        lines.push(vec![line.unwrap()]);
    }
    return Ok(lines);
}

pub fn read_utf8_txt_file(filename: &String) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    let file_path = Path::new(filename);

    match File::open(&file_path) {
        Ok(_file) => {
            let mut statement_lines: Vec<Vec<String>> = Vec::new();

            let content = match read_to_string(filename) {
                Ok(content) => content,
                Err(error) => return Err(format!("Error={error}").into()),
            };

            for line in content.lines() {
                statement_lines.push(vec![line.to_string()]);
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

pub fn read_file(filename: &String) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    if filename.ends_with(".csv") {
        return read_csv(filename);
    } else if filename.ends_with(".txt") {
        let result: Result<Vec<Vec<String>>, Box<dyn Error>> = read_utf8_txt_file(filename);

        if result.is_ok() {
            return result;
        }
        return read_iso_txt_file(filename);
    } else {
        return Err(format!("Cannot read this filetype file={filename}", filename = filename).into());
    }
}

/***** Unit tests *****/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_iso_txt_file() {
        let filename = String::from(
            "/home/tom/projects/txanalyser/statement-analyser/rust/statement-analyser/testFiles/santander.txt",
        );
        let lines: Vec<Vec<String>> = read_iso_txt_file(&filename).unwrap();

        assert_eq!(String::from("From: 03/11/2025 to 08/11/2025"), lines[0][0]);
    }
}

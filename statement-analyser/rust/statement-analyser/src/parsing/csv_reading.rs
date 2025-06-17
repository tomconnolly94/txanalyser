use std::error::Error;
use csv::{Reader, StringRecord};
use std::path::Path;
use std::fs::File;


pub fn read_csv(filename: &String) -> Result<Vec<StringRecord>, Box<dyn Error>> {
    let file_path = Path::new(filename);

    match File::open(&file_path) {
        Ok(file) => {
            
            let mut reader: Reader<File> = Reader::from_reader(file);
            let mut statement_lines: Vec<StringRecord> = Vec::new();

            for result in reader.records() {
                let record: StringRecord = match result {
                    Ok(record) => record,
                    Err(error) => {
                        return Err(format!("Failed to parse string record from csv error={error}", error=error).into());
                    }
                };
                statement_lines.push(record);
            }

            Ok(statement_lines)
        }
        Err(error) => {
            return Err(format!("Failed to open csv file={filename} error={error}", filename=file_path.to_string_lossy(), error=error).into())
        }
    }
}

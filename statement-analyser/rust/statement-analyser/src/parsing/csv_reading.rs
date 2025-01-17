use std::error::Error;
use csv::{Reader, StringRecord};
use std::path::Path;
use std::fs::File;


pub fn read_csv(filename: &String) -> Result<Vec<StringRecord>, Box<dyn Error>> {
    let file_path = Path::new(filename);
    let file = File::open(file_path)?;
    let mut rdr = Reader::from_reader(file);
    let mut statement_lines:Vec<StringRecord> = Vec::new();

    for result in rdr.records() {
        let record: StringRecord = result.unwrap();
        statement_lines.push(record);
    }

    Ok(statement_lines)
}

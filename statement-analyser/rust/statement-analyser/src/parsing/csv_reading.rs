use std::error::Error;
use csv::Reader;
use csv::StringRecord;
use std::path::Path;
use std::fs::File;


pub fn read_csv<P: AsRef<Path>>(filename: P) -> Result<Vec<StringRecord>, Box<dyn Error>> {
    let file = File::open(filename)?;
    let mut rdr = Reader::from_reader(file);
    let mut statement_lines = Vec::new();

    for result in rdr.records() {
        let record = result?;
        statement_lines.push(record);
    }

    Ok(statement_lines)
}

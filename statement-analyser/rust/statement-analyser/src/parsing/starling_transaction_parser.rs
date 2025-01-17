use std::error::Error;
use crate::structs::transaction::Transaction;
use csv::StringRecord;


pub fn parse_starling_string_records_to_transactions(string_records: &Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut transactions = Vec::new();

    for string_record in string_records {

        let mut tx_value: f32 = string_record[4].parse::<f32>().unwrap();
        tx_value = tx_value * -1.0;
        let description = format!("{description1} - {description2}", description1=string_record[1].to_string(), description2=string_record[2].to_string());

        let transaction = Transaction {
            date: string_record[0].to_string(),
            description: description,
            value: tx_value
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}

use std::{error::Error, str::FromStr};
use crate::structs::transaction::Transaction;
use csv::StringRecord;
use rust_decimal::Decimal;
use rust_decimal::dec;

use super::config_parser::parse_transaction_date;


pub fn parse_starling_string_records_to_transactions(string_records: &Vec<StringRecord>) -> Result<Vec<Transaction>, Box<dyn Error>> {

    let mut transactions = Vec::new();

    for string_record in string_records {

        let raw_tx_value: String = string_record[4].to_string();
        let tx_value_result: Result<Decimal, rust_decimal::Error> = Decimal::from_str(raw_tx_value.as_str());
        let tx_description = string_record[1].to_string();

        if let Err(_err) = tx_value_result {
            return Err(format!("Failed to parse transaction value from transaction=`{tx_description}` value=`{raw_tx_value}`", tx_description=&tx_description, raw_tx_value=raw_tx_value).into());
        }

        let date = match parse_transaction_date(&string_record[0].to_string()){
            Ok(date) => date,
            Err(_err) => String::from("")
        };

        if date == ""{
            return Err(format!("Failed to parse transaction date from transaction=`{tx_description}` date=`{date}`", tx_description=&tx_description, date=&date).into());
        }

        let tx_value: Decimal = tx_value_result.unwrap().round_dp(2) * dec!(-1); // safe to unwrap because of Err check above;
        let description = format!("{description1} - {description2}", description1=string_record[1].to_string(), description2=string_record[2].to_string());

        let transaction = Transaction {
            date: string_record[0].to_string(),
            description,
            value: tx_value
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}





/***** Unit tests *****/

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn test_parse_starling_string_records_to_transactions_valid() {
        
        // define test inputs
        let mut string_records: Vec<StringRecord> = Vec::new();
        string_records.push(StringRecord::from(vec!["10/01/2025","merchant1","tx description 1","tx type","-1.50","1828.57","INCOME"]));
        string_records.push(StringRecord::from(vec!["12/01/2025","merchant2","tx description 2","tx type","-22.80","19.40","INCOME"]));
        string_records.push(StringRecord::from(vec!["15/01/2025","merchant3","tx description 3","tx type","-30.50","2000","INCOME"]));

        // run testable function
        let transactions: Vec<Transaction> = parse_starling_string_records_to_transactions(&string_records).unwrap();

        // asserts
        let transaction1 = transactions.get(0).unwrap();
        assert_eq!("merchant1 - tx description 1", transaction1.description);
        assert_eq!("10/01/2025", transaction1.date);
        assert_eq!(dec!(1.5), transaction1.value);
        let transaction2 = transactions.get(1).unwrap();
        assert_eq!("merchant2 - tx description 2", transaction2.description);
        assert_eq!("12/01/2025", transaction2.date);
        assert_eq!(dec!(22.80), transaction2.value);
        let transaction3 = transactions.get(2).unwrap();
        assert_eq!("merchant3 - tx description 3", transaction3.description);
        assert_eq!("15/01/2025", transaction3.date);
        assert_eq!(dec!(30.50), transaction3.value);
    }

    #[test]
    fn test_parse_starling_string_records_to_transactions_invalid_record() {
        
        // define test inputs
        let mut string_records_1: Vec<StringRecord> = Vec::new();
        let mut string_records_2: Vec<StringRecord> = Vec::new();
        string_records_1.push(StringRecord::from(vec!["not-a-date","merchant1","tx description 1","tx type","1.50","1828.57","INCOME"]));
        string_records_2.push(StringRecord::from(vec!["10/01/2025","merchant1","tx description 1","tx type","not a number","1828.57","INCOME"]));

        // run testable function
        let result1 = parse_starling_string_records_to_transactions(&string_records_1);
        let result2 = parse_starling_string_records_to_transactions(&string_records_2);

        // asserts
        assert!(result1.is_err());
        assert!(result2.is_err());
    }
}

/***** Unit tests *****/
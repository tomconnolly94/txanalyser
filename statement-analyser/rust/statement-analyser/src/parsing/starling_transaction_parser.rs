use crate::structs::transaction::Transaction;
use rust_decimal::dec;
use rust_decimal::Decimal;
use std::{error::Error, str::FromStr};

use super::config_parser::parse_transaction_date;

pub fn parse_starling_string_records_to_transactions(
    string_records: Vec<Vec<String>>,
) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let mut transactions = Vec::new();

    for string_record in string_records {
        let raw_tx_date = string_record[0].to_string();
        let raw_tx_description = format!(
            "{description1} - {description2}",
            description1 = string_record[1].to_string(),
            description2 = string_record[2].to_string()
        );
        let raw_tx_value: String = string_record[4].to_string();

        let tx_value = match Decimal::from_str(raw_tx_value.as_str()) {
            Ok(tx_value) => tx_value.round_dp(2) * dec!(-1),
            Err(error) => {
                return Err(format!("Failed to parse transaction value from transaction='{tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        let tx_date = match parse_transaction_date(&raw_tx_date) {
            Ok(tx_date) => tx_date,
            Err(error) => {
                return Err(format!("Failed to parse transaction date from transaction='{tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        let transaction = Transaction {
            date: tx_date,
            description: raw_tx_description,
            value: tx_value,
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
        let mut string_records: Vec<Vec<String>> = Vec::new();
        string_records.push(vec![
            String::from("10/01/2025"),
            String::from("merchant1"),
            String::from("tx description 1"),
            String::from("tx type"),
            String::from("-1.50"),
            String::from("1828.57"),
            String::from("INCOME"),
        ]);
        string_records.push(vec![
            String::from("12/01/2025"),
            String::from("merchant2"),
            String::from("tx description 2"),
            String::from("tx type"),
            String::from("-22.80"),
            String::from("19.40"),
            String::from("INCOME"),
        ]);
        string_records.push(vec![
            String::from("15/01/2025"),
            String::from("merchant3"),
            String::from("tx description 3"),
            String::from("tx type"),
            String::from("-30.50"),
            String::from("2000"),
            String::from("INCOME"),
        ]);

        // run testable function
        let transactions: Vec<Transaction> = parse_starling_string_records_to_transactions(string_records).unwrap();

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
        let mut string_records_1: Vec<Vec<String>> = Vec::new();
        let mut string_records_2: Vec<Vec<String>> = Vec::new();
        string_records_1.push(vec![
            String::from("not-a-date"),
            String::from("merchant1"),
            String::from("tx description 1"),
            String::from("tx type"),
            String::from("1.50"),
            String::from("1828.57"),
            String::from("INCOME"),
        ]);
        string_records_2.push(vec![
            String::from("10/01/2025"),
            String::from("merchant1"),
            String::from("tx description 1"),
            String::from("tx type"),
            String::from("not a number"),
            String::from("1828.57"),
            String::from("INCOME"),
        ]);

        // run testable function
        let result1 = parse_starling_string_records_to_transactions(string_records_1);
        let result2 = parse_starling_string_records_to_transactions(string_records_2);

        // asserts
        assert!(result1.is_err());
        assert!(result2.is_err());
    }
}

/***** Unit tests *****/

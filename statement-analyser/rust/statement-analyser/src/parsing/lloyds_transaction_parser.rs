use super::config_parser::parse_transaction_date;
use crate::structs::transaction::Transaction;
use rust_decimal::Decimal;
use std::{error::Error, str::FromStr};

pub fn parse_lloyds_string_records_to_transactions(
    mut string_records: Vec<Vec<String>>,
) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let mut transactions = Vec::new();

    let string_records_length: usize = string_records.len();

    // for string_record in string_records {
    for _string_record_index in 1..string_records_length {
        let string_record = string_records.remove(1);
        let raw_tx_date = string_record[0].to_string();
        let raw_tx_description = string_record[3].to_string();
        let raw_tx_value: String = string_record[4].to_string();

        let tx_value = match Decimal::from_str(raw_tx_value.as_str()) {
            Ok(tx_value) => tx_value.round_dp(2),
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
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_parse_lloyds_string_records_to_transactions_valid() {
        // define test inputs
        let mut string_records: Vec<Vec<String>> = Vec::new();
        string_records.push(vec![
            String::from("tx_date"),
            String::from("cleared_date"),
            String::from("type"),
            String::from("description"),
            String::from("amount"),
        ]);
        string_records.push(vec![
            String::from("10/01/2025"),
            String::from("11/01/2025"),
            String::from("DIRECT DEBIT PAYMENT"),
            String::from("merchant1      location1"),
            String::from("1.50"),
        ]);
        string_records.push(vec![
            String::from("12/01/2025"),
            String::from("13/01/2025"),
            String::from("Not Available"),
            String::from("merchant2      location1"),
            String::from("22.80"),
        ]);
        string_records.push(vec![
            String::from("15/01/2025"),
            String::from("16/01/2025"),
            String::from("Not Available"),
            String::from("merchant3      location2"),
            String::from("30.50"),
        ]);

        // run testable function
        let transactions: Vec<Transaction> = parse_lloyds_string_records_to_transactions(string_records).unwrap();

        // asserts
        let transaction1 = transactions.get(0).unwrap();
        assert_eq!("merchant1      location1", transaction1.description);
        assert_eq!("10/01/2025", transaction1.date);
        assert_eq!(dec!(1.5), transaction1.value);
        let transaction2 = transactions.get(1).unwrap();
        assert_eq!("merchant2      location1", transaction2.description);
        assert_eq!("12/01/2025", transaction2.date);
        assert_eq!(dec!(22.80), transaction2.value);
        let transaction3 = transactions.get(2).unwrap();
        assert_eq!("merchant3      location2", transaction3.description);
        assert_eq!("15/01/2025", transaction3.date);
        assert_eq!(dec!(30.50), transaction3.value);
    }

    #[test]
    fn test_parse_lloyds_string_records_to_transactions_invalid_record() {
        // define test inputs
        let mut string_records_1: Vec<Vec<String>> = Vec::new();
        let mut string_records_2: Vec<Vec<String>> = Vec::new();
        string_records_1.push(vec![
            String::from("tx_date"),
            String::from("cleared_date"),
            String::from("type"),
            String::from("description"),
            String::from("amount"),
        ]);
        string_records_1.push(vec![
            String::from("not-a-date"),
            String::from("13/01/2025"),
            String::from("Not Available"),
            String::from("merchant1      location1"),
            String::from("1.50"),
        ]);
        string_records_2.push(vec![
            String::from("tx_date"),
            String::from("cleared_date"),
            String::from("type"),
            String::from("description"),
            String::from("amount"),
        ]);
        string_records_2.push(vec![
            String::from("10/01/2025"),
            String::from("13/01/2025"),
            String::from("Not Available"),
            String::from("merchant2      location1"),
            String::from("not a number"),
        ]);

        // run testable function
        let result1 = parse_lloyds_string_records_to_transactions(string_records_1);
        let result2 = parse_lloyds_string_records_to_transactions(string_records_2);

        // asserts
        assert!(result1.is_err());
        assert!(result2.is_err());
    }
}

/***** Unit tests *****/

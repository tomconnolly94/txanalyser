use super::config_parser::parse_transaction_date;
use crate::structs::transaction::Transaction;
use rust_decimal::Decimal;
use std::{error::Error, str::FromStr};

pub fn parse_santander_string_records_to_transactions(
    mut string_records: Vec<Vec<String>>,
) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let mut transactions = Vec::new();
    let negative_multiplier = Decimal::new(-1, 0);

    for string_record_index in (4..string_records.len()).step_by(5) {
        let mut raw_tx_date: String = string_records[string_record_index].remove(0);
        let raw_tx_description: String = string_records[string_record_index + 1].remove(0);
        let mut raw_tx_value: String = string_records[string_record_index + 2].remove(0);

        raw_tx_value = raw_tx_value.split(":").collect::<Vec<&str>>()[1].trim().to_string();

        let tx_value = match Decimal::from_str(raw_tx_value.as_str()) {
            Ok(tx_value) => tx_value.round_dp(2) * negative_multiplier,
            Err(error) => {
                return Err(format!("Failed to parse transaction value from transaction='{raw_tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", raw_tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        raw_tx_date = String::from(raw_tx_date.split(":").collect::<Vec<&str>>()[1].trim().to_string());

        let tx_date = match parse_transaction_date(&raw_tx_date) {
            Ok(tx_date) => tx_date,
            Err(error) => {
                return Err(format!("Failed to parse transaction date from transaction='{raw_tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", raw_tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        let tx_description = String::from(
            raw_tx_description.split(":").collect::<Vec<&str>>()[1]
                .trim()
                .to_string(),
        );

        let transaction = Transaction {
            date: tx_date,
            description: tx_description,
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
    fn test_parse_santander_string_records_to_transactions_valid() {
        // define test inputs
        let mut string_records: Vec<Vec<String>> = Vec::new();
        string_records.push(vec![String::from("From: 03/11/2025 to 08/11/2025")]);
        string_records.push(vec![String::from(" ")]);
        string_records.push(vec![String::from("Account: XXXX XXXX XXXX 0939")]);
        string_records.push(vec![String::from(" ")]);
        string_records.push(vec![String::from("Date: 10/01/2025")]);
        string_records.push(vec![String::from("Description: merchant1      location1")]);
        string_records.push(vec![String::from("Amount: -1.50   ")]);
        string_records.push(vec![String::from("Balance: 998.50 ")]);
        string_records.push(vec![String::from(" ")]);

        string_records.push(vec![String::from("Date: 08/11/2025")]);
        string_records.push(vec![String::from("Description: merchant2      location1")]);
        string_records.push(vec![String::from("Amount: -22.80 ")]);
        string_records.push(vec![String::from("Balance: 975.70 ")]);
        string_records.push(vec![String::from(" ")]);

        string_records.push(vec![String::from("Date: 15/01/2025")]);
        string_records.push(vec![String::from("Description: merchant3      location2")]);
        string_records.push(vec![String::from("Amount: -30.50 ")]);
        string_records.push(vec![String::from("Balance: 945.20 ")]);
        string_records.push(vec![String::from(" ")]);

        // run testable function
        let transactions: Vec<Transaction> = parse_santander_string_records_to_transactions(string_records).unwrap();

        // asserts
        let transaction1 = transactions.get(0).unwrap();
        assert_eq!("merchant1      location1", transaction1.description);
        assert_eq!("10/01/2025", transaction1.date);
        assert_eq!(dec!(1.5), transaction1.value);
        let transaction2 = transactions.get(1).unwrap();
        assert_eq!("merchant2      location1", transaction2.description);
        assert_eq!("08/11/2025", transaction2.date);
        assert_eq!(dec!(22.80), transaction2.value);
        let transaction3 = transactions.get(2).unwrap();
        assert_eq!("merchant3      location2", transaction3.description);
        assert_eq!("15/01/2025", transaction3.date);
        assert_eq!(dec!(30.50), transaction3.value);
    }

    #[test]
    fn test_parse_santander_string_records_to_transactions_invalid_record() {
        // define test inputs
        let mut string_records_1: Vec<Vec<String>> = Vec::new();
        string_records_1.push(vec![String::from("From: 03/11/2025 to 08/11/2025")]);
        string_records_1.push(vec![String::from(" ")]);
        string_records_1.push(vec![String::from("Account: XXXX XXXX XXXX 0939")]);
        string_records_1.push(vec![String::from(" ")]);
        string_records_1.push(vec![String::from("Date: not-a-date")]);
        string_records_1.push(vec![String::from("Description: merchant1      location1")]);
        string_records_1.push(vec![String::from("Amount: -1.50 ")]);
        string_records_1.push(vec![String::from("Balance: 998.50 ")]);
        string_records_1.push(vec![String::from(" ")]);

        let mut string_records_2: Vec<Vec<String>> = Vec::new();

        string_records_2.push(vec![String::from("From: 03/11/2025 to 08/11/2025")]);
        string_records_2.push(vec![String::from(" ")]);
        string_records_2.push(vec![String::from("Account: XXXX XXXX XXXX 0939")]);
        string_records_2.push(vec![String::from(" ")]);
        string_records_2.push(vec![String::from("Date: 10/01/2025")]);
        string_records_2.push(vec![String::from("Description: merchant2      location1")]);
        string_records_2.push(vec![String::from("Amount: not a number ")]);
        string_records_2.push(vec![String::from("Balance: 998.50 ")]);
        string_records_2.push(vec![String::from(" ")]);

        // run testable function
        let result1 = parse_santander_string_records_to_transactions(string_records_1);
        let result2 = parse_santander_string_records_to_transactions(string_records_2);

        // asserts
        assert!(result1.is_err());
        assert!(result2.is_err());
    }
}

/***** Unit tests *****/

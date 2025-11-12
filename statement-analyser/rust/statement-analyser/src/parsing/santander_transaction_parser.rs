use super::config_parser::parse_transaction_date;
use crate::structs::transaction::Transaction;
use csv::StringRecord;
use rust_decimal::Decimal;
use std::{error::Error, str::FromStr};

pub fn parse_santander_string_records_to_transactions(
    string_records: &Vec<StringRecord>,
) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let mut transactions = Vec::new();
    let negative_multiplier = Decimal::new(-1, 0);

    // for string_record in string_records {
    for string_record_index in (4..string_records.len()).step_by(5) {
        // for mut string_record_index in 4..=string_records.len() {
        let mut raw_tx_date = string_records[string_record_index].as_slice().to_string();
        let raw_tx_description = string_records[string_record_index + 1].as_slice().to_string();
        let mut raw_tx_value: String = string_records[string_record_index + 2].as_slice().to_string();
        raw_tx_value = String::from(raw_tx_value.split(":").collect::<Vec<&str>>()[1]);

        // remove weird first and last chars: �
        raw_tx_value.remove(0);
        raw_tx_value.pop();

        let tx_value = match Decimal::from_str(raw_tx_value.as_str()) {
            Ok(tx_value) => tx_value.round_dp(2) * negative_multiplier,
            Err(error) => {
                return Err(format!("Failed to parse transaction value from transaction='{raw_tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", raw_tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        raw_tx_date = String::from(raw_tx_date.split(":").collect::<Vec<&str>>()[1]);
        raw_tx_date.remove(0);

        let tx_date = match parse_transaction_date(&raw_tx_date) {
            Ok(tx_date) => tx_date,
            Err(error) => {
                return Err(format!("Failed to parse transaction date from transaction='{raw_tx_description}' date={raw_tx_date} value='{raw_tx_value}' error={error}", raw_tx_description=&raw_tx_description, raw_tx_value=raw_tx_value, error=&error).into());
            }
        };

        let mut tx_description = String::from(raw_tx_description.split(":").collect::<Vec<&str>>()[1]);
        tx_description.remove(0);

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
        let mut string_records: Vec<StringRecord> = Vec::new();
        string_records.push(StringRecord::from(vec!["From:�03/11/2025�to�08/11/2025"]));
        string_records.push(StringRecord::from(vec![" "]));
        string_records.push(StringRecord::from(vec!["Account:�XXXX XXXX XXXX 0939"]));
        string_records.push(StringRecord::from(vec![" "]));
        string_records.push(StringRecord::from(vec!["Date:�10/01/2025"]));
        string_records.push(StringRecord::from(vec!["Description:�merchant1      location1"]));
        string_records.push(StringRecord::from(vec!["Amount:�-1.50�"]));
        string_records.push(StringRecord::from(vec!["Balance:�998.50�"]));
        string_records.push(StringRecord::from(vec![" "]));

        string_records.push(StringRecord::from(vec!["Date:�08/11/2025"]));
        string_records.push(StringRecord::from(vec!["Description:�merchant2      location1"]));
        string_records.push(StringRecord::from(vec!["Amount:�-22.80�"]));
        string_records.push(StringRecord::from(vec!["Balance:�975.70�"]));
        string_records.push(StringRecord::from(vec![" "]));

        string_records.push(StringRecord::from(vec!["Date:�15/01/2025"]));
        string_records.push(StringRecord::from(vec!["Description:�merchant3      location2"]));
        string_records.push(StringRecord::from(vec!["Amount:�-30.50�"]));
        string_records.push(StringRecord::from(vec!["Balance:�945.20�"]));
        string_records.push(StringRecord::from(vec![" "]));

        // run testable function
        let transactions: Vec<Transaction> = parse_santander_string_records_to_transactions(&string_records).unwrap();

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
        let mut string_records_1: Vec<StringRecord> = Vec::new();
        string_records_1.push(StringRecord::from(vec!["From:�03/11/2025�to�08/11/2025"]));
        string_records_1.push(StringRecord::from(vec![" "]));
        string_records_1.push(StringRecord::from(vec!["Account:�XXXX XXXX XXXX 0939"]));
        string_records_1.push(StringRecord::from(vec![" "]));
        string_records_1.push(StringRecord::from(vec!["Date:�not-a-date"]));
        string_records_1.push(StringRecord::from(vec!["Description:�merchant1      location1"]));
        string_records_1.push(StringRecord::from(vec!["Amount:�-1.50�"]));
        string_records_1.push(StringRecord::from(vec!["Balance:�998.50�"]));
        string_records_1.push(StringRecord::from(vec![" "]));

        let mut string_records_2: Vec<StringRecord> = Vec::new();

        string_records_2.push(StringRecord::from(vec!["From:�03/11/2025�to�08/11/2025"]));
        string_records_2.push(StringRecord::from(vec![" "]));
        string_records_2.push(StringRecord::from(vec!["Account:�XXXX XXXX XXXX 0939"]));
        string_records_2.push(StringRecord::from(vec![" "]));
        string_records_2.push(StringRecord::from(vec!["Date:�10/01/2025"]));
        string_records_2.push(StringRecord::from(vec!["Description:�merchant2      location1"]));
        string_records_2.push(StringRecord::from(vec!["Amount:�not a number�"]));
        string_records_2.push(StringRecord::from(vec!["Balance:�998.50�"]));
        string_records_2.push(StringRecord::from(vec![" "]));

        // run testable function
        let result1 = parse_santander_string_records_to_transactions(&string_records_1);
        let result2 = parse_santander_string_records_to_transactions(&string_records_2);

        // asserts
        assert!(result1.is_err());
        assert!(result2.is_err());
    }
}

/***** Unit tests *****/

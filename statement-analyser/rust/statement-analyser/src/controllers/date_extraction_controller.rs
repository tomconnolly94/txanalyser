use std::error::Error;
use chrono::NaiveDate;

use crate::structs::transaction::Transaction;

pub fn extract_earliest_and_latest_dates_from_transactions(transactions: &Vec<Transaction>) -> Result<(String, String), Box<dyn Error>> {

    if transactions.len() < 1 {
        return Err("The transactions vec passed into `extract_earliest_and_latest_dates_from_transactions()` did not contain any elements.".into());
    }

    let date_format = "%d/%m/%Y";
    let date = &transactions.get(0).unwrap().date;
    let date_parse_result: Result<NaiveDate, chrono::ParseError> = NaiveDate::parse_from_str(&date, date_format);

    if let Err(_err) = date_parse_result {
        return Err(format!("Failed to parse date from `{date}` using format `{date_format}`", date=&date, date_format=date_format).into());
    }

    let first_transaction_date = date_parse_result.unwrap();

    let mut  earliest_date: NaiveDate = first_transaction_date;
    let mut latest_date: NaiveDate = first_transaction_date;

    for transaction in transactions{
        let transaction_date = NaiveDate::parse_from_str(&transaction.date, "%d/%m/%Y")?;

        log::debug!("{tx} - date={date}", tx=transaction.description, date=transaction.date);
        log::debug!("earliest_date={earliest_date} latest_date={latest_date}", earliest_date=earliest_date, latest_date=latest_date);
        log::debug!("");

        if transaction_date < earliest_date {
            earliest_date = transaction_date;
        }
        if transaction_date > latest_date {
            latest_date = transaction_date;
        }

    }
    Ok((earliest_date.format("%d-%m-%Y").to_string(), latest_date.format("%d-%m-%Y").to_string()))
}



/***** Unit tests *****/

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn test_extract_earliest_and_latest_dates_from_transactions_success() {
        
        // define test inputs
        let early_date_string = "01/01/2024";
        let late_date_string = "20/01/2024";
        let transactions:Vec<Transaction> = vec![
            Transaction{
                date: early_date_string.to_string(),
                description: "fake transaction 1".to_string(),
                value: dec!(1.5)
            }, 
            Transaction{
                date: late_date_string.to_string(),
                description: "fake transaction 2".to_string(),
                value: dec!(1.5)
            }
        ];

        // run testable function
        let (earliest_date, latest_date) = extract_earliest_and_latest_dates_from_transactions(&transactions).unwrap();

        // define expected values
        let expected_earliest_date_string = "01-01-2024";
        let expected_latest_date_string = "20-01-2024";

        // asserts
        assert_eq!(expected_earliest_date_string, earliest_date);
        assert_eq!(expected_latest_date_string, latest_date);
    }


    #[test]
    fn test_extract_earliest_and_latest_dates_from_transactions_unparsable_date() {
        
        // define test inputs
        let bad_early_date_string = "baddate";
        let late_date_string = "20/01/2024";
        let transactions:Vec<Transaction> = vec![
            Transaction{
                date: bad_early_date_string.to_string(),
                description: "fake transaction 1".to_string(),
                value: dec!(1.5)
            }, 
            Transaction{
                date: late_date_string.to_string(),
                description: "fake transaction 2".to_string(),
                value: dec!(1.5)
            }
        ];

        // run testable function
        let result = extract_earliest_and_latest_dates_from_transactions(&transactions);
        
        // asserts
        assert!(result.is_err());
    }


    #[test]
    fn test_extract_earliest_and_latest_dates_from_transactions_empty_transactions() {
        
        // define test inputs
        let transactions:Vec<Transaction> = Vec::new();

        // run testable function
        let result = extract_earliest_and_latest_dates_from_transactions(&transactions);

        // asserts
        assert!(result.is_err());
    }
}

/***** Unit tests *****/
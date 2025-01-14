use std::error::Error;
use chrono::NaiveDate;

use crate::structs::transaction::Transaction;


pub fn extract_earliest_and_latest_dates_from_transactions(transactions: &Vec<Transaction>) -> Result<(String, String), Box<dyn Error>> {

    let first_transaction_date: NaiveDate = NaiveDate::parse_from_str(&transactions.get(0).unwrap().date, "%d/%m/%Y")?;
    let mut  earliest_date: NaiveDate = first_transaction_date;
    let mut latest_date: NaiveDate = first_transaction_date;

    for transaction in transactions{
        let transaction_date = NaiveDate::parse_from_str(&transaction.date, "%d/%m/%Y")?;

        log::info!("{tx} - date={date}", tx=transaction.description, date=transaction.date);
        log::info!("earliest_date={earliest_date} latest_date={latest_date}", earliest_date=earliest_date, latest_date=latest_date);
        log::info!("");

        if transaction_date < earliest_date {
            earliest_date = transaction_date;
        }
        if transaction_date > latest_date {
            latest_date = transaction_date;
        }

    }
    Ok((earliest_date.format("%d-%m-%Y").to_string(), latest_date.format("%d-%m-%Y").to_string()))
}
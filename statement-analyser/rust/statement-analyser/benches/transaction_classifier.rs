use rust_decimal::dec;
use statement_analyser_lib::{
    structs::transaction::Transaction,
    transaction_classification::transaction_classifier::count_classified_transactions,
};
use std::collections::HashMap;

fn main() {
    divan::main();
}

#[divan::bench()]
fn bench_count_classified_transactions() {
    let mut categorised_transactions: HashMap<String, Vec<Transaction>> = HashMap::new();
    let transactions = vec![
        Transaction {
            date: String::from("fakedate1"),
            description: String::from("fakedescription1"),
            value: dec!(1.5),
        },
        Transaction {
            date: String::from("fakedate2"),
            description: String::from("fakedescription2"),
            value: dec!(1.5),
        },
        Transaction {
            date: String::from("fakedate3"),
            description: String::from("fakedescription3"),
            value: dec!(1.5),
        },
        Transaction {
            date: String::from("fakedate4"),
            description: String::from("fakedescription4"),
            value: dec!(1.5),
        },
        Transaction {
            date: String::from("fakedate5"),
            description: String::from("fakedescription5"),
            value: dec!(1.5),
        },
    ];

    categorised_transactions.insert(String::from("cat1"), transactions.clone());
    categorised_transactions.insert(String::from("cat2"), transactions.clone());
    categorised_transactions.insert(String::from("cat3"), transactions.clone());
    categorised_transactions.insert(String::from("cat4"), transactions.clone());
    categorised_transactions.insert(String::from("cat5"), transactions.clone());
    categorised_transactions.insert(String::from("cat6"), transactions.clone());
    categorised_transactions.insert(String::from("cat7"), transactions.clone());

    let _ = count_classified_transactions(&categorised_transactions);
}

use rust_decimal::Decimal;
use serde_json::Value;
use std::{collections::HashMap, env, error::Error, fs::File, io::Write};

use crate::structs::transaction::Transaction;

fn get_output_dir() -> String {
    match env::var("ANALYSIS_OUTPUT_DIR") {
        Ok(value) => value,
        Err(_err) => "./outputFiles".to_string(), // backup output directory
    }
}

fn merge(a: &mut Value, b: Value) {
    match (a, b) {
        (a @ &mut Value::Object(_), Value::Object(b)) => {
            let a = a.as_object_mut().unwrap();
            for (k, v) in b {
                merge(a.entry(k).or_insert(Value::Null), v);
            }
        }
        (a, b) => *a = b,
    }
}

pub fn write_analysis_to_json_file(
    filename: &str,
    classified_transactions: HashMap<String, Vec<Transaction>>,
    category_totals: HashMap<String, Decimal>,
) -> Result<String, Box<dyn Error>> {
    let category_totals_json = serde_json::json!({"totals": category_totals});
    let classified_transactions_json = serde_json::json!(classified_transactions);
    let mut combination_hashmap = serde_json::json!(null);
    merge(&mut combination_hashmap, category_totals_json);
    merge(&mut combination_hashmap, classified_transactions_json);

    let json = serde_json::to_string(&combination_hashmap).unwrap();
    let file_with_path = format!(
        "{json_directory}/{filename}.json",
        json_directory = get_output_dir(),
        filename = filename
    );

    // create and write json file
    match File::create(&file_with_path) {
        Ok(mut file) => write_str_to_file(&mut file, json),
        Err(error) => {
            return Err(format!(
                "Failed to create file={filename} error={error}",
                filename = &file_with_path,
                error = error
            )
            .into())
        }
    }
}

pub fn write_str_to_file(file: &mut File, content: String) -> Result<String, Box<dyn Error>> {
    match file.write_all(content.as_bytes()) {
        Ok(()) => {
            return Ok(format!("Successfully wrote to file"));
        }
        Err(error) => {
            return Err(format!("Failed to write to file error={error}", error = error).into());
        }
    }
}

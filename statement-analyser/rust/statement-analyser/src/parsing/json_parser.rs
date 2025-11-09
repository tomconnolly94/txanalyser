use std::{collections::HashMap, error::Error};

use serde_json::Value;

pub fn get_top_level_keys_from_json_string(json: String) -> Result<Vec<String>, Box<dyn Error>> {
    match serde_json::from_str::<HashMap<String, Value>>(&json) {
        Ok(json_map) => {
            return Ok(json_map.keys().cloned().collect());
        }
        Err(error) => {
            return Err(format!("json string could not be parsed for keys error={error}", error = error).into());
        }
    }
}

pub fn parse_json_to_hashmap(json: String) -> Result<HashMap<String, Value>, Box<dyn Error>> {
    match serde_json::from_str::<HashMap<String, Value>>(&json) {
        Ok(json_map) => Ok(json_map),
        Err(error) => {
            return Err(format!("json string could not be parsed error={error}", error = error).into());
        }
    }
}

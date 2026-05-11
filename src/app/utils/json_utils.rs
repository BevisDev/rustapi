#![allow(dead_code)]

use serde_json::Value;

pub fn string_to_json(input: &str) -> Result<Value, serde_json::Error> {
    serde_json::from_str::<Value>(input)
}

pub fn json_to_string(value: &Value) -> Result<String, serde_json::Error> {
    serde_json::to_string(value)
}

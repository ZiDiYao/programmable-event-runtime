use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Event {
    kind: String,
    payload: Value,
}
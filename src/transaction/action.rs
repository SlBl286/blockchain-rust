use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Action {
    Transfer { object_id: String, to: String },
    MintCoin { amount: u64,owner: String },
    Burn { object_id: String },
    CustomCall { function: String, args: serde_json::Value },
}
use serde::{Deserialize, Serialize};

use crate::transaction::object::Object;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TransactionEffect {
    pub created: Vec<Object>,
    pub mutated: Vec<Object>,
    pub deleted: Vec<String>,
}

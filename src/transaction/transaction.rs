use serde::{Deserialize, Serialize};

use crate::transaction::{
    action::Action,
    object::{Object, ObjectRef},
};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Transaction {
    pub sender: String,
    pub actions: Vec<Action>,         // hành động: transfer, mint, call...
    pub signature: Option<String>,
    pub nonce: u64,
}

impl Transaction {
    pub fn new(
        sender: String,
        actions: Vec<Action>,
        signature: Option<String>,
        nonce: u64,
    ) -> Self {
        let tran = Transaction {
            sender,
            nonce,
            actions,
            signature,
        };

        tran
    }
}

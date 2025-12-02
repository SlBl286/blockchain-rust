use std::collections::HashMap;

use crate::{crypto::key_helper::verify_signature, transaction::{
    action::Action,
    object::{Object, ObjectType},
    transaction::Transaction,
    transaction_effect::TransactionEffect,
}};
#[derive(Debug, Default)]
pub struct StateStore {
    pub objects: HashMap<String, Object>,
    pub nonces: HashMap<String, u64>,
}

impl StateStore {
    pub fn get_object(&self, id: &str) ->  Result<&Object, String>{
        self.objects.get(id)
            .ok_or_else(|| format!("Object {} not found", id))
    }
    pub fn execute_transaction(&mut self, tx: &Transaction) -> Result<TransactionEffect, String> {
        let mut created = vec![];
        let mut mutated = vec![];

        let mut deleted = vec![];

        for action in &tx.actions {
            match action {
                Action::Transfer { object_id, to } => {
                    let mut obj = self
                        .objects
                        .get(object_id)
                        .ok_or(format!("Object {} not exist", object_id))?
                        .clone();

                    obj.owner = to.clone();
                    obj.version += 1;

                    mutated.push(obj);
                }

                Action::MintCoin { amount, owner } => {
                    let id = uuid::Uuid::max().to_string();
                    created.push(Object {
                        id,
                        owner: owner.to_string(),
                        version: 0,
                        kind: ObjectType::Coin,
                        data: serde_json::json!({
                            "type": "coin",
                            "balance": amount,
                        }),
                    });
                }

                Action::Burn { object_id } => {
                    deleted.push(object_id.clone());
                }

                Action::CustomCall { function, args } => {
                    self.handle_custom_call(function, args,tx)?;
                }
            }
        }

        Ok(TransactionEffect {
            created,
            mutated,
            deleted,
        })
    }
    pub fn apply_effects(&mut self, effects: TransactionEffect) {
        for obj in effects.created {
            self.objects.insert(obj.id.clone(), obj);
        }
         for obj in effects.mutated {
            self.objects.insert(obj.id.clone(), obj);
        }

        for id in effects.deleted {
            self.objects.remove(&id);
        }
    }

   fn handle_custom_call(
        &mut self,
        function: &String,
        args: &serde_json::Value,
        tx: &Transaction,
    ) -> Result<TransactionEffect, String> {

        match function.as_str() {
            "increase_balance" => {
                let object_id = args["object_id"].as_str().unwrap();
                let amount = args["amount"].as_u64().unwrap();

                let mut obj = self.get_object(object_id)?.clone();
                obj.data["balance"] = serde_json::json!(obj.data["balance"].as_u64().unwrap() + amount);
                obj.version += 1;

                Ok(TransactionEffect {
                    created: vec![],
                    mutated: vec![obj],
                    deleted: vec![],
                })
            }

            _ => Err("Unknown function".into()),
        }
    }

       // core verify
    pub fn verify_transaction(&self, tx: &Transaction, account_store: &AccountStore) -> Result<(), String> {
        // 1. check signature
        // sender field is hex(pubkey); so we use it as pubkey
        if !verify_signature(tx, &tx.sender)? {
            return Err("Invalid signature".into());
        }

        // 2. check nonce
        let expected = account_store.get_nonce(&tx.sender) + 1;
        if tx.nonce != expected {
            return Err(format!("Invalid nonce: expected {}, got {}", expected, tx.nonce));
        }

        // 3. basic action-level checks: for transfer/burn, ensure sender owns object
        for action in &tx.actions {
            match action {
                Action::Transfer { object_id, to: _ } => {
                    let obj = self.get_object(object_id)?;
                    if obj.owner != tx.sender {
                        return Err(format!("Sender {} is not owner of object {}", tx.sender, object_id));
                    }
                }
                Action::Burn { object_id } => {
                    let obj = self.get_object(object_id)?;
                    if obj.owner != tx.sender {
                        return Err(format!("Sender {} is not owner of object {}", tx.sender, object_id));
                    }
                }
                Action::MintCoin { .. } => {
                    // có thể yêu cầu authority role; tạm cho phép sender mint cho chính nó
                }
                Action::CustomCall { function: _, args: _ } => {
                    // có thể add rules tùy function
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct AccountStore {
    pub nonces: HashMap<String, u64>, // address -> last nonce applied
}
impl AccountStore {
    pub fn get_nonce(&self, addr: &str) -> u64 {
        *self.nonces.get(addr).unwrap_or(&0u64)
    }

    pub fn check_and_increment_nonce(&mut self, addr: &str, tx_nonce: u64) -> Result<(), String> {
        let current = self.get_nonce(addr);
        if tx_nonce != current + 1 {
            return Err(format!("Invalid nonce: expected {}, got {}", current + 1, tx_nonce));
        }
        self.nonces.insert(addr.to_string(), tx_nonce);
        Ok(())
    }
}
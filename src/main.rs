use blockchain_rust::{
    blockchain::chain::Blockchain,
    crypto::key_helper::{address_from_pubkey, generate_signing_key, sign_transaction},
    state::store::{AccountStore, StateStore},
    transaction::{action::Action, object::Object, transaction::Transaction},
};
fn main() {
    let mut blockchain = Blockchain::new();

    blockchain.add_block(vec![], "miner1".to_string());
    blockchain.add_block(vec![], "miner2".to_string());
    println!("{:#?}", blockchain);
    println!("Valid: {}", blockchain.is_valid());

    let kp = generate_signing_key();
    let addr = address_from_pubkey(&kp.verifying_key());
    let mut state = StateStore::default();
    let mut account_store = AccountStore::default();

    state.objects.insert(
        "obj1".into(),
        Object {
            id: "obj1".into(),
            version: 0,
            owner: addr.clone(),
            kind: blockchain_rust::transaction::object::ObjectType::Coin,
            data: serde_json::json!({"type":"coin","balance":100}),
        },
    );

    let mut tx = Transaction {
        sender: addr.clone(),
        actions: vec![Action::Transfer {
            object_id: "obj1".into(),
            to: "bob_address".into(),
        }],
        signature: None,
        nonce: 1,
    };
    sign_transaction(&mut tx, &kp).unwrap();

    // process
    let _ = state.verify_transaction(&tx, &account_store);

    // 2 - execute to obtain effects

    let effects = state.execute_transaction(&tx).unwrap(); // như bạn đã có
    // 3 - apply effects

    state.apply_effects(effects);

    // 4 - commit nonce (increment)
    let _ = account_store.check_and_increment_nonce(&tx.sender, tx.nonce);
}

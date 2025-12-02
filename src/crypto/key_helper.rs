use ed25519_dalek::{
    PUBLIC_KEY_LENGTH, SECRET_KEY_LENGTH, Signature, Signer, SigningKey, Verifier, VerifyingKey,
};
use hex;
use rand::{TryRngCore, rngs::OsRng};

use crate::transaction::transaction::Transaction;

pub fn generate_signing_key() -> SigningKey {
    let mut secret_bytes = [0u8; SECRET_KEY_LENGTH];
    OsRng.try_fill_bytes(&mut secret_bytes).unwrap();
    SigningKey::from_bytes(&secret_bytes)
}

pub fn address_from_pubkey(pk: &VerifyingKey) -> String {
    hex::encode(pk.to_bytes())
}

// Chuẩn hóa bytes để ký: serialize TX *without* signature field
pub fn tx_bytes_to_sign(tx: &Transaction) -> Result<Vec<u8>, serde_json::Error> {
    // tạo một clone với signature = None để serialize in canonical form
    let mut tx_clone = tx.clone();
    tx_clone.signature = None;
    serde_json::to_vec(&tx_clone)
}

pub fn sign_transaction(tx: &mut Transaction, sk: &SigningKey) -> Result<(), String> {
    let to_sign = tx_bytes_to_sign(tx).map_err(|e| e.to_string())?;
    let signature: Signature = sk.sign(&to_sign);
    tx.signature = Some(hex::encode(signature.to_bytes()));
    Ok(())
}

pub fn verify_signature(tx: &Transaction, pubkey_hex: &str) -> Result<bool, String> {
    let sig_hex = tx.signature.as_ref().ok_or("Missing signature")?;
    let sig_bytes = hex::decode(sig_hex).map_err(|e| e.to_string())?;
    let secret: [u8; SECRET_KEY_LENGTH * 2] = sig_bytes.as_slice().try_into().unwrap();

    let signature = Signature::from_bytes(&secret);

    let pk_bytes = hex::decode(pubkey_hex).map_err(|e| e.to_string())?;
    let pk: [u8; PUBLIC_KEY_LENGTH] = pk_bytes.as_slice().try_into().unwrap();

    let pubkey = VerifyingKey::from_bytes(&pk).map_err(|e| e.to_string())?;

    let to_sign = tx_bytes_to_sign(tx).map_err(|e| e.to_string())?;
    match pubkey.verify(&to_sign, &signature) {
        Ok(()) => Ok(true),
        Err(_) => Ok(false),
    }
}

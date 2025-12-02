use serde::{Serialize, Deserialize,};
pub type ObjectID = String;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Object {
    pub id: ObjectID,          // object id (unique)
    pub owner: String,       // public key / address
    pub version: u64,        // tăng mỗi lần vật phẩm được mutate
    pub kind: ObjectType,    // loại object: coin, nft, smart object...
    pub data: serde_json::Value, // payload tùy ứng dụng
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ObjectType {
    Coin,
    NFT,
    Custom(String),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ObjectRef {
    pub id: String,
    pub version: u64,
}
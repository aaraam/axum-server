use serde::{Serialize, Deserialize};
use mongodb::bson::oid::ObjectId;

#[derive(Debug, Serialize, Deserialize)]
pub struct BalanceDocument {
    #[serde(rename = "_id")]
    pub id: Option<ObjectId>,
    pub address: String,
    pub balance_bnb: f64,
}
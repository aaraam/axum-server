use axum::{
    extract::{Path, State},
    Json,
};
use futures::stream::TryStreamExt;
use mongodb::{bson::doc, options::UpdateOptions};
use serde::Serialize;
use std::time::Instant;
use crate::{db::AppState, models::BalanceDocument, services::fetch_bsc_balance};

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub duration_ms: u128,
}

pub async fn get_balance(
    State(state): State<AppState>,
    Path(address): Path<String>,
) -> Json<ApiResponse<BalanceDocument>> {
    let start = Instant::now();

    let addr = if address.starts_with("0x") {
        address.clone()
    } else {
        format!("0x{}", address)
    };

    let balance = fetch_bsc_balance(&addr).await.unwrap_or(0.0);

    let collection = state
        .db
        .collection::<BalanceDocument>("balances");

    let doc = BalanceDocument {
        id: None,
        address: addr.clone(),
        balance_bnb: balance,
    };

    // Upsert: update existing address or insert a new one
    let filter = doc! { "address": &addr };
    let update = doc! {
        "$set": {
            "address": &addr,
            "balance_bnb": balance,
        }
    };

    let options = UpdateOptions::builder().upsert(true).build();
    if let Err(e) = collection.update_one(filter, update, Some(options)).await {
        eprintln!("DB update failed: {}", e);
    }

    let duration_ms = start.elapsed().as_millis();

    Json(ApiResponse {
        data: doc,
        duration_ms,
    })
}

pub async fn get_all_balances(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<BalanceDocument>>> {
    let start = Instant::now();

    let collection = state
        .db
        .collection::<BalanceDocument>("balances");

    let cursor = collection.find(None, None).await.unwrap();
    
    let results: Vec<BalanceDocument> = cursor.try_collect().await.unwrap();

    let duration_ms = start.elapsed().as_millis();

    Json(ApiResponse {
        data: results,
        duration_ms,
    })
}

use axum::{routing::get, Router};
use crate::{controllers::{get_balance, get_all_balances}, db::AppState};

pub fn balance_routes() -> Router<AppState> {
    Router::new()
        .route("/balance/:address", get(get_balance))
        .route("/balances", get(get_all_balances))
}


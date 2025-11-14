mod db;
mod models;
mod controllers;
mod routes;
mod services;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use routes::balance_routes;
use db::{init_db, AppState};

#[tokio::main]
async fn main() {
    let db = init_db().await;
    let state = AppState { db };

    let app = Router::new()
        .route("/", get(root))
        .merge(balance_routes())
        .with_state(state);

    let addr = SocketAddr::from(([127,0,0,1], 7878));
    println!("Listening on http://{addr}");

    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}

async fn root() -> &'static str {
    "Axum + Mongo + BSC 🦀"
}

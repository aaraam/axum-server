use mongodb::{Client, Database};
use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
}

pub async fn init_db() -> Database {
    dotenv().ok();

    let uri = env::var("MONGO_URI")
        .expect("You must set the MONGO_URI environment variable");

    let client = Client::with_uri_str(uri)
        .await
        .expect("Failed to connect to MongoDB");
    
    client.database("rust_axum_example")
}

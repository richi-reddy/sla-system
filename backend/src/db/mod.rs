pub mod state;

use mongodb::{Client, Database};

pub async fn connect_db() -> Database {
    let client = Client::with_uri_str(
        "mongodb://localhost:27017"
    )
    .await
    .unwrap();

    println!("MongoDB Connected");

    client.database("sla_db")
}
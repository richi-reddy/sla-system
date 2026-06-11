mod models;
mod db;
mod routes;

use mongodb::bson::Document;
use mongodb::Cursor;
use db::state::AppState;
use models::sla::Sla;
use axum::extract::State;
use mongodb::bson::doc;

use routes::sla_routes::{
    create_sla,
    get_slas,
};

use axum::{
    routing::{get, post},
    Json,
    Router,
};

use serde::Serialize;

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

async fn root() -> &'static str {
    "Hello SLA Backend"
}

async fn health() -> Json<HealthResponse> {
    Json(
        HealthResponse {
            status: "healthy".to_string(),
        }
    )
}

// ADD IT HERE
// async fn create_sla(
//     State(state): State<AppState>,
//     Json(payload): Json<Sla>,
// ) -> Json<Sla> {

//     let collection =
//         state.db.collection::<mongodb::bson::Document>(
//             "slas"
//         );

//     collection
//         .insert_one(
//             doc! {
//                 "name": &payload.name
//             }
//         )
//         .await
//         .unwrap();

//     println!(
//         "Stored SLA: {:?}",
//         payload
//     );

//     Json(payload)
// }

// async fn get_slas(
//     State(state): State<AppState>,
// ) -> Json<Vec<Sla>> {

//     let collection =
//         state.db.collection::<Document>(
//             "slas"
//         );

//     let mut cursor =
//         collection
//             .find(doc! {})
//             .await
//             .unwrap();

//     let mut slas = Vec::new();

//     while cursor.advance().await.unwrap() {

//         let doc =
//             cursor.deserialize_current().unwrap();

//         let name =
//             doc.get_str("name")
//                .unwrap_or("");

//         slas.push(
//             Sla {
//                 name: name.to_string(),
//             }
//         );
//     }

//     Json(slas)
// }

#[tokio::main]
async fn main() {

    let db =
    db::connect_db()
    .await;

let state = AppState {
    db,
};

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/slas", post(create_sla))
        .route("/slas", get(get_slas))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(
        "0.0.0.0:8080"
    )
    .await
    .unwrap();

    println!("Server running on http://localhost:8080");

    axum::serve(listener, app)
        .await
        .unwrap();
}
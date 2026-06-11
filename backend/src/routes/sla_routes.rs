use axum::{
    extract::State,
    Json,
};

use mongodb::bson::{
    doc,
    Document,
};

use crate::{
    db::state::AppState,
    models::sla::Sla,
};

pub async fn create_sla(
    State(state): State<AppState>,
    Json(payload): Json<Sla>,
) -> Json<Sla> {

    let collection =
        state.db.collection::<Document>(
            "slas"
        );

    collection
        .insert_one(
            doc! {
                "name": &payload.name
            }
        )
        .await
        .unwrap();

    Json(payload)
}

pub async fn get_slas(
    State(state): State<AppState>,
) -> Json<Vec<Sla>> {

    let collection =
        state.db.collection::<Document>(
            "slas"
        );

    let mut cursor =
        collection
            .find(doc! {})
            .await
            .unwrap();

    let mut slas = Vec::new();

    while cursor.advance().await.unwrap() {

        let doc =
            cursor.deserialize_current().unwrap();

        let name =
            doc.get_str("name")
               .unwrap_or("");

        slas.push(
            Sla {
                name: name.to_string(),
            }
        );
    }

    Json(slas)
}
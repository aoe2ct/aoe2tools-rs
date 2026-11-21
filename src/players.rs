use std::io::Cursor;

use axum::{
    Json,
    extract::{Multipart, State},
    http::StatusCode,
};
use csv::ReaderBuilder;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::{entity, internal_error};

pub async fn list_players(
    State(connection): State<DatabaseConnection>,
) -> Result<Json<Vec<entity::players::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Players::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

pub async fn add_players(
    State(connection): State<DatabaseConnection>,
    mut multipart: Multipart,
) -> Result<Json<String>, (StatusCode, String)> {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap().to_string();
        let file_name = field.file_name().unwrap().to_string();
        let content_type = field.content_type().unwrap().to_string();
        let data = field.bytes().await.unwrap();
        println!(
            "Length of `{name}` (`{file_name}`: `{content_type}`) is {} bytes",
            data.len()
        );
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .from_reader(Cursor::new(data));
        for row in reader.records() {
            let player = row.unwrap();
            println!("Row has content: {}", player.get(0).unwrap())
        }
    }
    Ok(Json("Ok".to_string()))
}

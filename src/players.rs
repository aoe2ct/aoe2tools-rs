use std::{collections::HashMap, io::Cursor};

use axum::{
    Json,
    extract::{Multipart, State},
    http::StatusCode,
};
use csv::ReaderBuilder;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde::Deserialize;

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

#[derive(Debug, Deserialize)]
struct PlayerSignup {
    discord: String,
    player_name: String,
    player_profile: String,
    bracket: String,
    id: i32,
    seed: i16,
    group: String,
    #[serde(default)]
    timezone: String,
    #[serde(default)]
    country: String,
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
        let mut new_players: Vec<PlayerSignup> = reader
            .deserialize()
            .filter_map(|player| player.ok())
            .collect();
        new_players.sort_by_key(|p| p.id);
        let player_ids: Vec<i32> = new_players.iter().map(|player| player.id).collect();
        println!("Player IDs: {:?}", player_ids);
        let existing_players: HashMap<i32, entity::players::Model> =
            entity::players::Entity::find()
                .filter(entity::players::Column::RelicId.is_in(player_ids))
                .all(&connection)
                .await
                .unwrap()
                .iter()
                .map(|ep| (ep.relic_id, ep.to_owned()))
                .collect();

        let players_to_add: Vec<entity::players::ActiveModel> = new_players
            .iter()
            .filter(|p| !existing_players.contains_key(&p.id))
            .map(|p| entity::players::ActiveModel {
                relic_id: sea_orm::ActiveValue::Set(p.id),
                discord: sea_orm::ActiveValue::Set(p.discord.to_owned()),
                name: sea_orm::ActiveValue::Set(p.player_name.to_owned()),
                timezone: sea_orm::ActiveValue::Set(p.timezone.to_owned()),
            })
            .collect();
        let res = entity::players::Entity::insert_many(players_to_add)
            .exec(&connection)
            .await;
        match res {
            Ok(res) => println!("Inserted: {}", res.last_insert_id.unwrap_or(-1)),
            Err(e) => println!("{e:?}"),
        }
    }
    Ok(Json("Ok".to_string()))
}

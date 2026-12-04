use axum::{
    Json,
    extract::{Path, State},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use base64::Engine;
use reqwest::StatusCode;
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::Deserialize;

use crate::{
    auth::{DiscordUserProfile, get_discord_profile},
    entity, get_status, internal_error,
};

pub async fn list_tournaments(
    State(connection): State<DatabaseConnection>,
) -> Result<Json<Vec<entity::tournaments::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Tournaments::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

pub async fn get_tournament(
    State(connection): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Option<entity::tournaments::Model>>), (StatusCode, String)> {
    let tournament = entity::prelude::Tournaments::find_by_id(id)
        .one(&connection)
        .await
        .map_err(internal_error)?;
    Ok((get_status(&tournament), Json(tournament)))
}

#[derive(Deserialize, Debug)]
pub struct NewTournament {
    id: String,
    name: String,
    description: Option<String>,
}

pub async fn create_tournament(
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    State(connection): State<DatabaseConnection>,
    Json(new_tournament): Json<NewTournament>,
) -> Result<(StatusCode, Json<entity::tournaments::Model>), (StatusCode, String)> {
    let response = get_discord_profile(bearer.token()).await;
    if response.is_err() {
        return Err((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()));
    }
    let discord_profile: DiscordUserProfile = response.unwrap().json().await.unwrap();

    let tournament = entity::tournaments::ActiveModel {
        id: sea_orm::ActiveValue::Set(new_tournament.id.to_string()),
        name: sea_orm::ActiveValue::Set(new_tournament.name),
        description: sea_orm::ActiveValue::Set(new_tournament.description),
        created_by: sea_orm::ActiveValue::Set(discord_profile.username),
    };

    let res = entity::tournaments::Entity::insert(tournament)
        .exec(&connection)
        .await;
    let created_tournament =
        entity::prelude::Tournaments::find_by_id(new_tournament.id.to_string())
            .one(&connection)
            .await
            .map_err(internal_error)?;
    match res {
        Ok(_) => Ok((StatusCode::OK, Json(created_tournament.unwrap()))),
        Err(e) => {
            if e.sql_err().is_some() {
                Err((
                    StatusCode::BAD_REQUEST,
                    "Tournament already exists".to_owned(),
                ))
            } else {
                eprintln!("{:?}", e);
                Err((StatusCode::BAD_REQUEST, "Unknown error".to_owned()))
            }
        }
    }
}

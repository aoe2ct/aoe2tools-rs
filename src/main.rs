use std::env;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Method, StatusCode, header},
    routing::get,
};
use sea_orm::{Database, DatabaseConnection, EntityTrait};
use tower_http::cors::CorsLayer;

mod entity;

async fn not_found() -> (StatusCode, Json<()>) {
    (StatusCode::NOT_FOUND, Json(()))
}

fn get_status<R>(result: &Option<R>) -> StatusCode {
    match result {
        Some(_) => StatusCode::OK,
        None => StatusCode::NOT_FOUND,
    }
}

async fn list_tournaments(
    State(AppState { connection }): State<AppState>,
) -> Result<Json<Vec<entity::tournaments::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Tournaments::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

async fn get_tournament(
    State(AppState { connection }): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Option<entity::tournaments::Model>>), (StatusCode, String)> {
    let tournament = entity::prelude::Tournaments::find_by_id(id)
        .one(&connection)
        .await
        .map_err(internal_error)?;
    Ok((get_status(&tournament), Json(tournament)))
}

async fn list_players(
    State(AppState { connection }): State<AppState>,
) -> Result<Json<Vec<entity::players::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Players::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

fn internal_error<E>(err: E) -> (StatusCode, String)
where
    E: std::error::Error,
{
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

#[derive(Clone)]
struct AppState {
    connection: DatabaseConnection,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("Missing value for DATABASE_URL");
    let state = AppState {
        connection: Database::connect(db_url)
            .await
            .expect("Could not connect to the database"),
    };

    let origins = [
        "http://localhost:3000".parse().unwrap(),
        "http://localhost:5173".parse().unwrap(),
        "https://replaypacker.zeta-two.com".parse().unwrap(),
        "https://aoe2tools.net".parse().unwrap(),
        "https://www.aoe2tools.net".parse().unwrap(),
    ];

    let app = Router::new()
        .route("/tournaments", get(list_tournaments))
        .route("/tournaments/{id}", get(get_tournament))
        .route("/players", get(list_players))
        .fallback(not_found)
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(origins)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers(vec![header::CONTENT_TYPE]),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    let _ = axum::serve(listener, app).await;
}

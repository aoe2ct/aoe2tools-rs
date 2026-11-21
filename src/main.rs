use axum::{
    Json, Router, debug_handler,
    extract::{FromRef, Path, Query, Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use axum_extra::{
    TypedHeader,
    extract::{CookieJar, cookie::Cookie},
    headers::{
        Authorization, Header,
        authorization::{Bearer, Credentials},
    },
};
use migration::{Migrator, MigratorTrait};
use oauth2::{AuthorizationCode, CsrfToken, Scope, TokenResponse};
use sea_orm::{Database, DatabaseConnection, EntityTrait};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

use crate::oauth::BasicClient;
use crate::{config::Config, oauth::oauth_client};

mod config;
mod entity;
mod oauth;

async fn not_found() -> (StatusCode, Json<()>) {
    (StatusCode::NOT_FOUND, Json(()))
}

fn get_status<R>(result: &Option<R>) -> StatusCode {
    match result {
        Some(_) => StatusCode::OK,
        None => StatusCode::NOT_FOUND,
    }
}

async fn discord_login(State(client): State<BasicClient>, jar: CookieJar) -> (CookieJar, Redirect) {
    let (auth_url, csrf_token) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("identify".to_string()))
        .url();
    (
        jar.add(
            Cookie::build(("csrf_token", csrf_token.secret().clone()))
                .http_only(true)
                .secure(true),
        ),
        Redirect::to(auth_url.as_str()),
    )
}

#[debug_handler]
async fn discord_auth(
    Query(query): Query<AuthRequest>,
    State(client): State<BasicClient>,
    jar: CookieJar,
) -> Result<(StatusCode, CookieJar, Json<AuthResponse>), (StatusCode, CookieJar, String)> {
    if let Some(cookie_csrf) = jar
        .get("csrf_token")
        .map(|cookie| cookie.value().to_owned())
    {
        let csrf_token = CsrfToken::new(cookie_csrf);
        if *csrf_token.secret() != query.state {
            return Err((
                StatusCode::UNAUTHORIZED,
                jar.remove("csrf_token"),
                "Invalid CSRF Token".to_string(),
            ));
        }

        let reqwest_client = reqwest::ClientBuilder::new()
            // Following redirects opens the client up to SSRF vulnerabilities.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("Could not instantiate HTTP Client");
        let http_client = oauth2_reqwest::ReqwestClient::from(reqwest_client);

        let token = client
            .exchange_code(AuthorizationCode::new(query.code.clone()))
            .request_async(&http_client)
            .await;
        match token {
            Ok(token) => Ok((
                StatusCode::OK,
                jar.remove("csrf_token"),
                Json(AuthResponse {
                    access_token: token.access_token().secret().to_string(),
                }),
            )),
            Err(_) => Err((
                StatusCode::UNAUTHORIZED,
                jar.remove("csrf_token"),
                "Could not exchange code".to_string(),
            )),
        }
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            jar.remove("csrf_token"),
            "Missing CSRF Token".to_string(),
        ))
    }
}

#[derive(Serialize, Deserialize)]
struct DiscordUserProfile {
    id: String,
    username: String,
    #[serde(rename(serialize = "display_name"))]
    global_name: String,
}

async fn get_user_profile(
    TypedHeader(token): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DiscordUserProfile>, StatusCode> {
    let mut headers = HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(format!("Bearer {}", token.token()).as_str())
            .unwrap(),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap();
    let response = client.get("https://discord.com/api/users/@me").send().await;
    match response {
        Ok(r) => {
            if r.status() != reqwest::StatusCode::OK {
                Err(StatusCode::UNAUTHORIZED)
            } else {
                let user: DiscordUserProfile = r.json().await.unwrap();
                Ok(Json(user))
            }
        }
        _ => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn list_tournaments(
    State(connection): State<DatabaseConnection>,
) -> Result<Json<Vec<entity::tournaments::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Tournaments::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

async fn get_tournament(
    State(connection): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Option<entity::tournaments::Model>>), (StatusCode, String)> {
    let tournament = entity::prelude::Tournaments::find_by_id(id)
        .one(&connection)
        .await
        .map_err(internal_error)?;
    Ok((get_status(&tournament), Json(tournament)))
}

async fn list_players(
    State(connection): State<DatabaseConnection>,
) -> Result<Json<Vec<entity::players::Model>>, (StatusCode, String)> {
    let list = entity::prelude::Players::find()
        .all(&connection)
        .await
        .map_err(internal_error)?;
    Ok(Json(list))
}

async fn auth(
    bearer: Option<TypedHeader<Authorization<Bearer>>>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    match bearer {
        Some(_) => {
            let response = next.run(request).await;
            Ok(response)
        }
        None => Err(StatusCode::UNAUTHORIZED),
    }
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
    oauth_client: BasicClient,
}

impl FromRef<AppState> for DatabaseConnection {
    fn from_ref(state: &AppState) -> Self {
        state.connection.clone()
    }
}

impl FromRef<AppState> for BasicClient {
    fn from_ref(state: &AppState) -> Self {
        state.oauth_client.clone()
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let config = Config::load();
    let state = AppState {
        connection: Database::connect(config.db_url)
            .await
            .expect("Could not connect to the database"),
        oauth_client: oauth_client().unwrap(),
    };

    Migrator::up(&state.connection, None)
        .await
        .expect("Could not run migrations");

    let origins = [
        "http://localhost:3000".parse().unwrap(),
        "http://localhost:5173".parse().unwrap(),
        "https://replaypacker.zeta-two.com".parse().unwrap(),
        "https://aoe2tools.net".parse().unwrap(),
        "https://www.aoe2tools.net".parse().unwrap(),
    ];

    let private_routes = Router::new()
        .route("/users/me", get(get_user_profile))
        .route_layer(middleware::from_fn(auth));
    let app = Router::new()
        .route("/login", get(discord_login))
        .route("/auth", get(discord_auth))
        .route("/tournaments", get(list_tournaments))
        .route("/tournaments/{id}", get(get_tournament))
        .route("/players", get(list_players))
        .merge(private_routes)
        .fallback(not_found)
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(origins)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers(vec![header::CONTENT_TYPE, header::AUTHORIZATION])
                .allow_credentials(true),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    let _ = axum::serve(listener, app).await;
}

#[derive(Debug, Deserialize)]
struct AuthRequest {
    code: String,
    state: String,
}

#[derive(Debug, Serialize)]
struct AuthResponse {
    access_token: String,
}

#[derive(Debug)]
struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, "Unexpected error").into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

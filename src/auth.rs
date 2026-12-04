use axum::{Json, extract::Request, http::HeaderMap, middleware::Next, response::Response};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct DiscordUserProfile {
    pub id: String,
    pub username: String,
    #[serde(rename(serialize = "display_name"))]
    pub global_name: String,
}

pub async fn get_user_profile(
    TypedHeader(Authorization(token)): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<DiscordUserProfile>, StatusCode> {
    let response = get_discord_profile(token.token()).await;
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

pub async fn get_discord_profile(token: &str) -> Result<reqwest::Response, reqwest::Error> {
    let mut headers = HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(format!("Bearer {}", token).as_str()).unwrap(),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap();
    client.get("https://discord.com/api/users/@me").send().await
}

pub async fn auth(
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

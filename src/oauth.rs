use anyhow::Context;
use oauth2::{AuthUrl, ClientId, ClientSecret, EndpointNotSet, EndpointSet, RedirectUrl, TokenUrl};

use crate::{AppError, config::Config};

pub type BasicClient = oauth2::basic::BasicClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;
pub fn oauth_client() -> Result<BasicClient, AppError> {
    let config = Config::load();

    let auth_url = "https://discord.com/api/oauth2/authorize?response_type=code".to_string();

    let token_url = "https://discord.com/api/oauth2/token".to_string();

    Ok(
        oauth2::basic::BasicClient::new(ClientId::new(config.client_id))
            .set_client_secret(ClientSecret::new(config.client_secret))
            .set_auth_uri(
                AuthUrl::new(auth_url).context("failed to create new authorization server URL")?,
            )
            .set_token_uri(
                TokenUrl::new(token_url).context("failed to create new token endpoint URL")?,
            )
            .set_redirect_uri(
                RedirectUrl::new(config.redirect_url)
                    .context("failed to create new redirection URL")?,
            ),
    )
}

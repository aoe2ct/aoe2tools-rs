use std::env;

pub struct Config {
    pub db_url: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_url: String,
}

impl Config {
    pub fn load() -> Config {
        Config {
            db_url: env::var("DATABASE_URL").expect("Missing value for DATABASE_URL"),
            client_id: env::var("CLIENT_ID").expect("Missing CLIENT_ID!"),
            client_secret: env::var("CLIENT_SECRET").expect("Missing CLIENT_SECRET!"),
            redirect_url: env::var("REDIRECT_URL").expect("Missing REDIRECT_URL!"),
        }
    }
}

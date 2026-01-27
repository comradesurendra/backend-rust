use std::env;
use config::ConfigError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub database: DatabaseSettings,
    // pub mongo: MongoSettings,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
    pub pool_size: u32,
}

// #[derive(Debug, Deserialize)]
// pub struct MongoSettings {
//     pub uri: String,
//     pub db_name: String,
// }

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let env = env::var("APP_ENV").unwrap_or_else(|_| "development".into());

        config::Config::builder()
            .add_source(
                config::Environment::with_prefix("APP")
                    .separator("__")
                    .prefix_separator("_")
            )
            .build()?
            .try_deserialize()
    }
}

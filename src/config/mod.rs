pub mod database;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub mongo: MongoSettings,
}

impl Settings {
    pub fn new() -> Result<Self, config::ConfigError> {
        let s = config::Config::builder()
            // .add_source(config::Environment::with_prefix("APP"))
            .set_default("database.url", "mysql://user:password@localhost/db")?
            .set_default("mongo.uri", "mongodb://localhost:27017")?
            .build()?;
        s.try_deserialize()
    }
}

#[derive(Debug, Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct MongoSettings {
    pub uri: String,
}

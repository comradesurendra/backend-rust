use serde::Deserialize;
use std::env;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub mongo: MongoSettings,
}

#[derive(Deserialize, Clone)]
pub struct DatabaseSettings {
    pub url: String,
}

#[derive(Deserialize, Clone)]
pub struct MongoSettings {
    pub uri: String,
}

impl Settings {
    pub fn new() -> Result<Self, config::ConfigError> {
        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "mysql://localhost/test".to_string());
        let mongo_uri = env::var("MONGO_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());

        Ok(Settings {
            database: DatabaseSettings { url: database_url },
            mongo: MongoSettings { uri: mongo_uri },
        })
    }

    pub fn database(&self) -> &DatabaseSettings {
        &self.database
    }

    pub fn mongo(&self) -> &MongoSettings {
        &self.mongo
    }
}

pub mod database;

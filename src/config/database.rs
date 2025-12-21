use diesel::r2d2::{ConnectionManager, Pool};
use diesel::mysql::MysqlConnection;
use mongodb::{Client, options::ClientOptions, Database};
use crate::errors::AppError;
use crate::config::{DatabaseSettings, MongoSettings};

pub type MysqlPool = Pool<ConnectionManager<MysqlConnection>>;

pub fn mysql_pool(settings: &DatabaseSettings) -> Result<MysqlPool, AppError> {
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder()
        .max_size(settings.pool_size)
        .build(manager)
        .map_err(|e| AppError::Config(e.to_string()))
}

pub async fn mongo_db(settings: &MongoSettings) -> Result<Database, AppError> {
    // In mongodb crate (async), with_uri_str returns a future.
    let client = Client::with_uri_str(&settings.uri)
        .await
        .map_err(|e| AppError::Config(e.to_string()))?;

    Ok(client.database(&settings.db_name))
}

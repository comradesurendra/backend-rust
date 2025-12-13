use diesel::r2d2::{ConnectionManager, Pool};
use diesel::mysql::MysqlConnection;
use mongodb::{Client, Database};
use crate::config::{DatabaseSettings, MongoSettings};
use crate::errors::AppError;

pub type MysqlPool = Pool<ConnectionManager<MysqlConnection>>;

pub fn mysql_pool(settings: &DatabaseSettings) -> Result<MysqlPool, AppError> {
    // Assuming settings.url is the full connection string "mysql://user:pass@host:port/db"
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder()
        .max_size(settings.pool_size)
        .build(manager)
        .map_err(|e| AppError::Database(e.to_string()))
}

pub async fn mongo_db(settings: &MongoSettings) -> Result<Database, AppError> {
    let client = Client::with_uri_str(&settings.uri)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(client.database(&settings.db_name))
}

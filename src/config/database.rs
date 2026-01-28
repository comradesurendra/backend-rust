use crate::config::settings::{DatabaseSettings, MongoSettings};
use crate::errors::AppError;
use diesel::mysql::MysqlConnection;
use diesel::r2d2::{ConnectionManager, Pool};
use mongodb::{Client, Database};

// MySQL
pub type MysqlPool = Pool<ConnectionManager<MysqlConnection>>;

pub fn mysql_pool(settings: &DatabaseSettings) -> Result<MysqlPool, AppError> {
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder()
        .max_size(settings.pool_size)
        .build(manager)
        .map_err(|e| AppError::Database(e.to_string()))
}

// MongoDB
pub async fn mongo_db(settings: &MongoSettings) -> Result<Database, AppError> {
    let client = Client::with_uri_str(&settings.uri)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;
    Ok(client.database(&settings.db_name))
}

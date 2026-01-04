use diesel::r2d2::{Pool, ConnectionManager};
use diesel::mysql::MysqlConnection;
use mongodb::{Client, options::ClientOptions};
use super::{DatabaseSettings, MongoSettings};

pub fn mysql_pool(settings: &DatabaseSettings) -> Result<Pool<ConnectionManager<MysqlConnection>>, diesel::r2d2::PoolError> {
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder().build(manager)
}

pub async fn mongo_db(settings: &MongoSettings) -> Result<mongodb::Database, mongodb::error::Error> {
    let client = Client::with_uri_str(&settings.url).await?;
    Ok(client.database("test"))
}

use diesel::r2d2::{ConnectionManager, Pool};
use diesel::mysql::MysqlConnection;
use mongodb::{Client, options::ClientOptions};
use crate::config::{DatabaseSettings, MongoSettings};

pub type MysqlPool = Pool<ConnectionManager<MysqlConnection>>;

pub fn mysql_pool(settings: &DatabaseSettings) -> Result<MysqlPool, r2d2::Error> {
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder()
        .build(manager)
}

pub async fn mongo_db(settings: &MongoSettings) -> Result<mongodb::Database, mongodb::error::Error> {
    let client_options = ClientOptions::parse(&settings.uri).await?;
    let client = Client::with_options(client_options)?;
    Ok(client.database("my_db"))
}

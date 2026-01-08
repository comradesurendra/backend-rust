use mongodb::Client;
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::MysqlConnection;

pub fn mysql_pool(
    settings: &crate::config::DatabaseSettings,
) -> Result<Pool<ConnectionManager<MysqlConnection>>, diesel::r2d2::PoolError> {
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.url);
    Pool::builder().build(manager)
}

pub async fn mongo_db(
    settings: &crate::config::MongoSettings,
) -> Result<mongodb::Database, mongodb::error::Error> {
    let client = Client::with_uri_str(&settings.uri).await?;
    Ok(client.database("test"))
}

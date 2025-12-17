mod config;
mod models;
mod handlers;
mod services;
mod errors;
mod schema;

use actix_web::{web, App, HttpServer};
use config::Settings;
use handlers::{mysql_handlers, mongo_handlers};
use log::info;
use diesel::r2d2::{self, ConnectionManager};
use diesel::mysql::MysqlConnection;
use mongodb::{Client, options::ClientOptions};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    info!("Starting server");

    let settings = Settings::new().expect("Failed to load configuration");

    // MySQL Pool
    let manager = ConnectionManager::<MysqlConnection>::new(&settings.database.url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    // MongoDB Client
    let client_options = ClientOptions::parse(&settings.mongo.uri).await.unwrap();
    let client = Client::with_options(client_options).unwrap();
    let db = client.database(&settings.mongo.db_name);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(db.clone()))
            .configure(mysql_handlers::config)
            .configure(mongo_handlers::config)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

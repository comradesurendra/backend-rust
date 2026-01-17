use actix_web::{web, App, HttpServer};
use config::{Settings, DatabaseSettings, MongoSettings};
use config::database::{mysql_pool, mongo_db};
// use handlers::{mysql_handlers, mongo_handlers};
use handlers::{mysql_handlers, mongo_handlers};
use std::env;

mod config;
mod models;
mod handlers;
mod services;
mod errors;
mod schema;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let settings = Settings::new().expect("Failed to load configuration");

    // Initialize databases
    let mysql_pool = mysql_pool(&settings.database)
        .expect("Failed to create MySQL pool");
    let mongo_db = mongo_db(&settings.mongo)
        .await
        .expect("Failed to connect to MongoDB");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(mysql_pool.clone()))
            .app_data(web::Data::new(mongo_db.clone()))
            .service(
                web::scope("/api")
                    .configure(mysql_handlers::config)
                    .configure(mongo_handlers::config)
            )
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

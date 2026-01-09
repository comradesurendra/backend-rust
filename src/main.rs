use actix_web::{web, App, HttpServer};
use config::database::{mongo_db, mysql_pool};
use config::{DatabaseSettings, MongoSettings, Settings};
use handlers::{mongo_handlers, mysql_handlers};
use std::env;

mod config;
mod errors;
mod handlers;
mod models;
mod schema;
mod services;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let settings = Settings::new().expect("Failed to load configuration");

    // Initialize databases
    let mysql_pool = mysql_pool(&settings.database).expect("Failed to create MySQL pool");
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
                    .configure(mongo_handlers::config),
            )
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

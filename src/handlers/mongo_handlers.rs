use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::errors::AppError;
use crate::services::mongo_services;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo/data")
            .route(web::get().to(get_data))
    );
}

// Async handler using async mongodb client
pub async fn get_data(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    // Reuse service logic
    let results = mongo_services::get_data(&db, "my_collection").await?;

    Ok(HttpResponse::Ok().json(results))
}

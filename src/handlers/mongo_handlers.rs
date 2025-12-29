use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::services::mongo_services;
use crate::errors::AppError;

pub async fn get_mongo_data(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let results = mongo_services::get_mongo_data(&db, "test_collection").await?;
    Ok(HttpResponse::Ok().json(results))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data")
            .route(web::get().to(get_mongo_data))
    );
}

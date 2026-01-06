use actix_web::{web, HttpResponse};
use crate::services::mongo_services;
use mongodb::Database;
use crate::errors::AppError;

pub async fn get_data(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let result = mongo_services::get_mongo_data(&db, "test_collection").await?;
    Ok(HttpResponse::Ok().json(result))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo")
            .route(web::get().to(get_data))
    );
}
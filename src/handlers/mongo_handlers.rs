use actix_web::{web, HttpResponse};
use crate::services::mongo_services;
use crate::errors::AppError;
use mongodb::Database;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo")
            .route(web::get().to(get_mongo_data))
    );
}

async fn get_mongo_data(
    db: web::Data<Database>
) -> Result<HttpResponse, AppError> {
    let data = mongo_services::get_mongo_data(&db, "test_collection").await?;
    Ok(HttpResponse::Ok().json(data))
}
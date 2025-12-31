use actix_web::{web, HttpResponse};
use crate::{services::mongo_services, errors::AppError};
use mongodb::Database;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data")
            .route(web::get().to(get_data))
    );
}

async fn get_data(
    db: web::Data<Database>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let data = mongo_services::get_mongo_data(
        &db,
        "my_collection",
        query.page,
        query.per_page
    ).await?;

    Ok(HttpResponse::Ok().json(data))
}

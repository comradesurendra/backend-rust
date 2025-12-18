use actix_web::{web, HttpResponse};
use serde::Deserialize;
use crate::services::mongo_services;
use crate::errors::AppError;
use mongodb::Database;

#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<u64>,
    pub limit: Option<i64>,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data")
            .route(web::get().to(get_mongo_data))
    );
}

async fn get_mongo_data(
    db: web::Data<Database>,
    info: web::Query<PaginationParams>
) -> Result<HttpResponse, AppError> {
    let page = info.page.unwrap_or(1);
    let limit = info.limit.unwrap_or(10);

    // Cap the limit to 100 to prevent performance issues
    let limit = if limit > 100 { 100 } else { limit };
    // Ensure page is at least 1
    let page = if page < 1 { 1 } else { page };

    let data = mongo_services::get_mongo_data(&db, "test_collection", page, limit).await?;
    Ok(HttpResponse::Ok().json(data))
}

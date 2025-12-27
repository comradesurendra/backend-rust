use actix_web::{web, HttpResponse};
use crate::{services::mongo_services, errors::AppError};
use mongodb::Database;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct QueryInfo {
    limit: Option<i64>,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data/{collection_name}")
            .route(web::get().to(get_mongo_data))
    );
}

async fn get_mongo_data(
    db: web::Data<Database>,
    path: web::Path<String>,
    query: web::Query<QueryInfo>,
) -> Result<HttpResponse, AppError> {
    let collection_name = path.into_inner();
    let data = mongo_services::get_mongo_data(&db, &collection_name, query.limit).await?;
    Ok(HttpResponse::Ok().json(data))
}

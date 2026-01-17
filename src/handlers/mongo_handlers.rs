use actix_web::{web, HttpResponse};
use crate::{services::mongo_services, errors::AppError};
use mongodb::Database;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data")
            .route(web::get().to(get_mongo_data))
    );
}

async fn get_mongo_data(
    db: web::Data<Database>
) -> Result<HttpResponse, AppError> {
    // Assuming "items" collection for demonstration
    let results = mongo_services::get_mongo_data(&db, "items").await?;
    Ok(HttpResponse::Ok().json(results))
}

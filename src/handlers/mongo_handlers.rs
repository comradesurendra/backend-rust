use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::{services::mongo_services, errors::AppError};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_data")
            .route(web::get().to(get_data))
    );
}

async fn get_data(
    db: web::Data<Database>
) -> Result<HttpResponse, AppError> {
    // Assuming "items" collection for demonstration
    let data = mongo_services::get_mongo_data(&db, "items").await?;
    Ok(HttpResponse::Ok().json(data))
}

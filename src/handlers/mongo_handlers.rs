use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::{services::mongo_services, errors::AppError};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo/{collection}")
            .route(web::get().to(get_data))
    );
}

async fn get_data(
    db: web::Data<Database>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let collection_name = path.into_inner();
    let data = mongo_services::get_mongo_data(&db, &collection_name).await?;
    Ok(HttpResponse::Ok().json(data))
}

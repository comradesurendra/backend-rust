use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::{services::mongo_services, errors::AppError};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo_users")
            .route(web::get().to(get_mongo_users))
    );
}

async fn get_mongo_users(
    db: web::Data<Database>
) -> Result<HttpResponse, AppError> {
    // Assuming 'users' collection for parity with MySQL
    let users = mongo_services::get_mongo_data(&db, "users").await?;
    Ok(HttpResponse::Ok().json(users))
}

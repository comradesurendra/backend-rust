use actix_web::{web, HttpResponse};
use crate::{models::mysql_models, services::mysql_service, errors::AppError};
use diesel::r2d2::{Pool, ConnectionManager};
use diesel::mysql::MysqlConnection;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/users")
            .route(web::get().to(get_users))
    );
}

async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>
) -> Result<HttpResponse, AppError> {
    let users = web::block(move || {
        let mut conn = pool.get().map_err(|e| AppError::Database(e.to_string()))?;
        mysql_service::get_all_users(&mut conn)
    })
    .await
    .map_err(|e| AppError::Database(e.to_string()))??;

    Ok(HttpResponse::Ok().json(users))
}
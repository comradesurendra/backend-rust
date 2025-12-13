use actix_web::{web, HttpResponse};
use crate::{services::mysql_service, errors::AppError};
use diesel::r2d2::{Pool, ConnectionManager};
use diesel::mysql::MysqlConnection;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/users")
            .route(web::get().to(get_users))
    );
}

async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
    web::Query(params): web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let page = params.page.unwrap_or(1);
    let limit = params.limit.unwrap_or(10);

    // Validate pagination params
    if page < 1 {
        return Ok(HttpResponse::BadRequest().body("Page must be greater than 0"));
    }
    if limit < 1 || limit > 100 {
        return Ok(HttpResponse::BadRequest().body("Limit must be between 1 and 100"));
    }

    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_users(&mut conn, page, limit)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}

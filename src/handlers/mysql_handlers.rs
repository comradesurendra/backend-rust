use actix_web::{web, HttpResponse};
use crate::{models::mysql_models, services::mysql_service, errors::AppError};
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
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let params = query.into_inner();
    let page = std::cmp::max(params.page.unwrap_or(1), 1);
    let limit = std::cmp::max(params.limit.unwrap_or(10), 1);

    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_all_users(&mut conn, page, limit)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}
use actix_web::{web, HttpResponse};
use crate::{models::mysql_models::{PaginationParams}, services::mysql_service, errors::AppError};
use diesel::r2d2::{Pool, ConnectionManager};
use diesel::mysql::MysqlConnection;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/users")
            .route(web::get().to(get_users))
    );
}

async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
    params: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let page = std::cmp::max(params.page.unwrap_or(1), 1);
    let limit = std::cmp::min(std::cmp::max(params.limit.unwrap_or(10), 1), 100);

    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_users(&mut conn, page, limit)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}

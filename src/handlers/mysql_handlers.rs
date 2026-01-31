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
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
    params: web::Query<mysql_models::PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(10).max(1);

    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_users(&mut conn, page, limit)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}
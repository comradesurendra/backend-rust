use crate::{errors::AppError, models::mysql_models::PaginationParams, services::mysql_service};
use actix_web::{web, HttpResponse};
use diesel::mysql::MysqlConnection;
use diesel::r2d2::{ConnectionManager, Pool};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/users").route(web::get().to(get_users)));
}

// ⚡ Bolt: Pagination optimization
// Prevents loading entire dataset into memory.
// Defaults: page=1, limit=10. Max limit=100.
async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
    params: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(10).clamp(1, 100);

    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_all_users(&mut conn, page, limit)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}

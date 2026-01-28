use crate::{errors::AppError, models::mysql_models, services::mysql_service};
use actix_web::{web, HttpResponse};
use diesel::mysql::MysqlConnection;
use diesel::r2d2::{ConnectionManager, Pool};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/users").route(web::get().to(get_users)));
}

async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
    params: web::Query<mysql_models::PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let params = params.into_inner();
    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_users(&mut conn, &params)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}

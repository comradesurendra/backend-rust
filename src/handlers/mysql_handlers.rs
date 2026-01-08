use crate::{errors::AppError, models::mysql_models, services::mysql_service};
use actix_web::{web, HttpResponse};
use diesel::mysql::MysqlConnection;
use diesel::r2d2::{ConnectionManager, Pool};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/users").route(web::get().to(get_users)));
}

async fn get_users(
    pool: web::Data<Pool<ConnectionManager<MysqlConnection>>>,
) -> Result<HttpResponse, AppError> {
    let users = web::block(move || {
        let mut conn = pool.get()?;
        mysql_service::get_all_users(&mut conn)
    })
    .await??;

    Ok(HttpResponse::Ok().json(users))
}

use actix_web::{ResponseError, HttpResponse};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Db(#[from] diesel::result::Error),
    #[error("Pool error: {0}")]
    Pool(#[from] r2d2::Error),
    #[error("MongoDB error: {0}")]
    Mongo(String),
    #[error("Blocking error: {0}")]
    Blocking(#[from] actix_web::error::BlockingError),
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::InternalServerError().json("Internal Server Error")
    }
}

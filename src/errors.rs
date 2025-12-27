use thiserror::Error;
use actix_web::ResponseError;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(String),
    #[error("Mongo error: {0}")]
    Mongo(String),
    #[error("R2D2 error: {0}")]
    R2D2(#[from] r2d2::Error),
    #[error("Blocking error: {0}")]
    Blocking(#[from] actix_web::error::BlockingError),
}

impl ResponseError for AppError {}

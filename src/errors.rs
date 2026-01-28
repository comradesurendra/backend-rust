use actix_web::error::BlockingError;
use actix_web::{HttpResponse, ResponseError};
use r2d2::Error as R2D2Error;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(String),

    #[error("MongoDB error: {0}")]
    Mongo(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Not Found")]
    NotFound,
}

impl From<R2D2Error> for AppError {
    fn from(error: R2D2Error) -> Self {
        AppError::Database(error.to_string())
    }
}

impl From<BlockingError> for AppError {
    fn from(error: BlockingError) -> Self {
        AppError::Database(error.to_string())
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::Database(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::Mongo(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::Config(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::NotFound => HttpResponse::NotFound().body("Resource not found"),
        }
    }
}

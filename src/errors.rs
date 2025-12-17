use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;
use actix_web::error::BlockingError;
use r2d2;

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

    #[error("Pool error: {0}")]
    Pool(String),

    #[error("Blocking error: {0}")]
    Blocking(String),
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::Database(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::Mongo(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::Config(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::NotFound => HttpResponse::NotFound().body("Resource not found"),
            AppError::Pool(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
            AppError::Blocking(msg) => HttpResponse::InternalServerError().body(msg.to_string()),
        }
    }
}

impl From<r2d2::Error> for AppError {
    fn from(error: r2d2::Error) -> AppError {
        AppError::Pool(error.to_string())
    }
}

impl From<BlockingError> for AppError {
    fn from(error: BlockingError) -> AppError {
        AppError::Blocking(error.to_string())
    }
}

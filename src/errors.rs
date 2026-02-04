use actix_web::{HttpResponse, ResponseError};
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

impl From<diesel::r2d2::Error> for AppError {
    fn from(error: diesel::r2d2::Error) -> Self {
        AppError::Database(error.to_string())
    }
}

impl From<r2d2::Error> for AppError {
    fn from(error: r2d2::Error) -> Self {
        AppError::Database(error.to_string())
    }
}

impl From<actix_web::error::BlockingError> for AppError {
    fn from(error: actix_web::error::BlockingError) -> Self {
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

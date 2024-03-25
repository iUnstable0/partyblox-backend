use std::convert::From;

// use actix_web::body::BoxBody;
use actix_web::{error::ResponseError, HttpResponse};
use async_graphql::{Error as GraphQLError, ErrorExtensions};
use serde::Serialize;
use thiserror::Error;

use argon2::password_hash::Error as Argon2HashError;
use jsonwebtoken::errors::Error as JWTError;
use mongodb::error as MongoDBError;

#[derive(Debug, Clone, Error, Serialize)]
pub enum ServiceError {
    #[error("Internal Server Error")]
    InternalServerError,

    #[error("BadRequest: {0}")]
    BadRequest(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,
}

pub fn extract_mongo_error(err: &MongoDBError::Error) -> Option<(i32, String)> {
    match *err.kind {
        MongoDBError::ErrorKind::Write(MongoDBError::WriteFailure::WriteError(ref write_error)) => {
            Some((write_error.code, write_error.message.clone()))
        }
        _ => None,
    }
}

impl ErrorExtensions for ServiceError {
    fn extend(&self) -> GraphQLError {
        match self {
            ServiceError::InternalServerError => GraphQLError::new("Internal Server Error")
                .extend_with(|_, e| e.set("type", "INTERNAL_SERVER_ERROR")),
            ServiceError::BadRequest(s) => {
                GraphQLError::new(s.clone()).extend_with(|_, e| e.set("type", "BAD_REQUEST"))
            }
            ServiceError::Unauthorized => {
                GraphQLError::new("Unauthorized").extend_with(|_, e| e.set("type", "UNAUTHORIZED"))
            }
            ServiceError::Forbidden => {
                GraphQLError::new("Forbidden").extend_with(|_, e| e.set("type", "FORBIDDEN"))
            }
        }
    }
}

impl ResponseError for ServiceError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ServiceError::InternalServerError => {
                HttpResponse::InternalServerError().json("Internal Server Error, Please try later")
            }
            ServiceError::BadRequest(ref message) => HttpResponse::BadRequest().json(message),
            ServiceError::Unauthorized => HttpResponse::Unauthorized().json("Unauthorized"),
            ServiceError::Forbidden => HttpResponse::Forbidden().json("Forbidden"),
        }
    }
}

impl From<Argon2HashError> for ServiceError {
    fn from(_err: Argon2HashError) -> Self {
        ServiceError::InternalServerError
    }
}

impl From<MongoDBError::Error> for ServiceError {
    fn from(_err: MongoDBError::Error) -> Self {
        ServiceError::InternalServerError

        // match *err.kind {
        //     mongodb::error::ErrorKind::Write(mongodb::error::WriteFailure::WriteError(ref write_error)) => {
        //         match write_error.code {
        //             11000 => ServiceError::BadRequest("Duplicate key error".to_string()),
        //             _ => ServiceError::InternalServerError,
        //         }
        //     },
        //     // Match other error kinds if needed or use default branch to fallback to InternalServerError for all other kinds
        //     _ => ServiceError::InternalServerError,
        // }
    }
}

impl From<JWTError> for ServiceError {
    fn from(_err: JWTError) -> Self {
        ServiceError::InternalServerError
    }
}

pub type ServiceResult<V> = std::result::Result<V, crate::errors::ServiceError>;

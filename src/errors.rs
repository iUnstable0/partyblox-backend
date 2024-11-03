use async_graphql::{Error as GraphQLError, ErrorExtensions};
use mongodb::error as MongoDBError;
use once_cell::sync::Lazy;
use serde::Serialize;
use std::collections::HashMap;
use thiserror::Error;
use validator::{ValidationErrors, ValidationErrorsKind};

static ERROR_MESSAGES: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();

    m.insert(
        "password-invalid-length",
        "Password must be between 8 and 200 characters",
    );
    m.insert("password-contains-spaces", "Password cannot contain spaces");
    m.insert(
        "password-uppercase-missing",
        "Password must contain at least one uppercase letter",
    );
    m.insert(
        "password-lowercase-missing",
        "Password must contain at least one lowercase letter",
    );
    m.insert(
        "password-number-missing",
        "Password must contain at least one number",
    );
    m.insert(
        "password-special-missing",
        "Password must contain at least one special character",
    );

    m.insert(
        "username-invalid-length",
        "Username must be between 3 and 20 characters",
    );
    m.insert(
        "username-invalid-characters",
        "Username must only contain letters, numbers, and underscores",
    );
    m.insert(
        "username-underscore-limit",
        "Username cannot contain more than one underscore",
    );
    m.insert(
        "username-underscore-placement",
        "Username cannot start or end with an underscore",
    );

    m.insert("email-invalid", "Invalid email address");

    m
});

#[derive(Debug, Clone, Error, Serialize)]
pub enum ServiceError {
    #[error("Internal Server Error")]
    InternalServerError,

    #[error("{0}")]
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

pub fn extract_validation_error(e: ValidationErrors) -> String {
    // let mut error_messages: Vec<String> = Vec::new();

    // for (_, error) in e.errors() {
    //     match error {
    //         validator::ValidationErrorsKind::Field(validation_errors) => {
    //             for validation_error in validation_errors {
    //                 let code = &validation_error.code;

    //                 error_messages.push(format!("BadRequest: {}", translate_error(code)));
    //             }
    //         }
    //         _ => (),
    //     }
    // }

    // error_messages[0].clone()

    let error_messages = e
        .errors()
        .iter()
        .flat_map(|(_, error)| match error {
            ValidationErrorsKind::Field(validation_errors) => validation_errors
                .iter()
                .map(|validation_error| {
                    format!("BadRequest: {}", translate_error(&validation_error.code))
                })
                .collect::<Vec<String>>(),
            _ => vec![],
        })
        .collect::<Vec<String>>();

    e.errors()
        .iter()
        .flat_map(|(_, error)| match error{
            ValidationErrorsKind::Field(validation_errors) => validation_errors
                .iter()
                .map(|validation_error| {
                    format!("BadRequest: {}", translate_error(&validation_error.code))
                })
                .collect::<Vec<String>>(),
            _ => vec![],
        })
        .collect::<Vec<String>>()

    error_messages
        .first()
        .cloned()
        .unwrap_or_else(|| "Unknown error".to_string())
}

pub fn translate_error(error_code: &str) -> String {
    ERROR_MESSAGES
        .get(error_code)
        .map(|&msg| msg.to_string())
        .unwrap_or_else(|| format!("Unknown error: {}", error_code))
}

impl ErrorExtensions for ServiceError {
    fn extend(&self) -> GraphQLError {
        match self {
            ServiceError::InternalServerError => GraphQLError::new(self.to_string())
                .extend_with(|_, e| e.set("type", "INTERNAL_SERVER_ERROR")),
            ServiceError::BadRequest(s) => {
                GraphQLError::new(s.clone()).extend_with(|_, e| e.set("type", "BAD_REQUEST"))
            }
            ServiceError::Unauthorized => GraphQLError::new(self.to_string())
                .extend_with(|_, e| e.set("type", "UNAUTHORIZED")),
            ServiceError::Forbidden => {
                GraphQLError::new(self.to_string()).extend_with(|_, e| e.set("type", "FORBIDDEN"))
            }
        }
    }
}

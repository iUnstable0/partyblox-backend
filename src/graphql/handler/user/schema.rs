use async_graphql::{InputObject, SimpleObject};
use serde::Deserialize;
use validator::Validate;

// Public user struct for the public facing API (user info)
#[derive(SimpleObject)]
pub struct User {
    pub _id: String,

    pub email: String,
    pub username: String,

    pub partybux: u64,

    pub tier: u8,

    pub email_verified: bool,

    pub email_code_enabled: bool,
    pub authenticator_app_enabled: bool,

    pub created_at: String,

    pub session: String,
    pub password_session: String,
}

// Public create user struct for the public facing API
#[derive(InputObject, Validate, Deserialize)]
pub struct PublicCreateUser {
    pub email: String,

    // Validated on the private struct instead
    pub username: String,

    pub password: String,

    pub key_id: String,
    pub key: String,
}

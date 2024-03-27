use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_graphql::InputObject;
use serde::Deserialize;
use validator::Validate;

use crate::db::models::invite_key::InviteKeyModel;
use crate::db::mongo::MongoDB;
use crate::errors::ServiceResult;

#[derive(InputObject, Validate, Deserialize)]
pub struct PublicCreateInviteKey {
    pub key: String,
    pub created_by: String,
}

// pub async fn invoke(ctx:&MongoDB, input: PublicCreateInviteKey) -> ServiceResult<InviteKey>

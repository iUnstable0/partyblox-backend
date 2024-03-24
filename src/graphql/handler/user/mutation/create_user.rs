use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_graphql::{Context, FieldResult, InputObject, Object};
use uuid::Uuid;

use crate::db::models::user::UserModel;
use crate::db::mongo::MongoDB;

use crate::errors::{extract_mongo_error, ServiceError, ServiceResult};

use crate::graphql::mutation::Mutation;
use crate::graphql::shared_schema::Token;

use crate::jwt::{manager::create_token, model::Payloads, token::UserToken};

#[derive(InputObject)]
pub struct Register {
    pub email: String,
    pub username: String,
    pub password: String,
    pub key: String,
}

#[Object]
impl Mutation {
    pub async fn create_user(&self, ctx: &Context<'_>, input: Register) -> ServiceResult<Token> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();

        let password_hash = argon2
            .hash_password(input.password.as_bytes(), &salt)?
            .to_string();

        let new_user = UserModel {
            _id: None,
            email: input.email,
            username: input.username,
            password: password_hash,
            session: Uuid::new_v4().to_string(),
            password_session: Uuid::new_v4().to_string(),
            tier: 0,
            created_at: chrono::Utc::now(),
        };

        let user_info = match db.user_create(new_user).await {
            Ok(data) => data,
            Err(e) if extract_mongo_error(&e).map_or(false, |(code, _)| code == 11000) => {
                return Err(ServiceError::BadRequest(
                    "Email/username already taken".to_string(),
                ))
            }
            Err(e) => return Err(e.into()),
        };

        create_token(
            Payloads::User(UserToken {
                _id: user_info._id,
                session: user_info.session,
                password_session: user_info.password_session,
            }),
            "account".to_string(),
            3 * 24,
        )
        .map(|token| Token { bearer: token })
        .map_err(|e| e.into())
    }
}

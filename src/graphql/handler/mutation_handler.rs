use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_graphql::{Context, FieldResult, Object};
use uuid::Uuid;

use crate::config::mongo::MongoDB;
use crate::errors::{extract_mongo_error, ServiceError, ServiceResult};
use crate::graphql::schemas::schema::{Register, Token};
use crate::jwt::{manager::create_token, model::Payloads, token::UserToken};
use crate::models::user::UserModel;

pub struct Mutation;

#[Object]
impl Mutation {
    async fn register(&self, ctx: &Context<'_>, input: Register) -> ServiceResult<Token> {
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
        // 
        // let user = db.register(new_user).await;
        // 
        // match user {
        //     Ok(user) => match create_token(
        //         Payloads::User(UserToken {
        //             _id: user._id,
        //             session: user.session,
        //             password_session: user.password_session,
        //         }),
        //         "account".to_string(),
        //         3 * 24,
        //     ) {
        //         Ok(token) => Ok(Token { bearer: token }),
        //         Err(e) => Err(e),
        //     },
        //     Err(e) => {
        //         if let Some((code, _message)) = extract_mongo_error(&e) {
        //             if code == 11000 {
        //                 // println!("Error: {}", _message);
        //                 Err(ServiceError::BadRequest(
        //                     "Email/username already taken".to_string(),
        //                 ))
        //             } else {
        //                 Err(e.into())
        //             }
        //         } else {
        //             Err(e.into())
        //         }
        //     }
        // }
        
        let user = match db.register(new_user).await {
            Ok(user) => user,
            Err(e) if extract_mongo_error(&e).map_or(false, |(code, _)| code == 11000) => {
                return Err(ServiceError::BadRequest("Email/username already taken".to_string()))
            },
            Err(e) => return Err(e.into()),
        };
        
        create_token(
            Payloads::User(UserToken {
                _id: user._id,
                session: user.session,
                password_session: user.password_session,
            }),
            "account".to_string(),
            3 * 24,
        )
            .map(|token| Token { bearer: token })
            .map_err(|e| e.into())
    }
}

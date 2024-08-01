use super::super::schema::PublicCreateUser;
use async_graphql::{Context, Object};
use time::Duration;

use crate::db::models::user::PrivateCreateUser;
use crate::db::mongo::MongoDB;

use crate::errors::{extract_mongo_error, ServiceError, ServiceResult};

use crate::graphql::mutation::Mutation;
use crate::graphql::shared_schema::Token;

use crate::jwt::{
    manager::create_token,
    model::{Payloads, RefreshKeyToken, UserToken},
};

#[Object]
impl Mutation {
    pub async fn register(
        &self,
        ctx: &Context<'_>,
        input: PublicCreateUser,
    ) -> ServiceResult<Token> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let new_user = PrivateCreateUser {
            email: input.email,
            username: input.username,

            partybux: 0,

            tier: 0,

            email_verified: false,

            email_code_enabled: false,

            key_used: input.key_id,

            password: input.password,
        };

        let user_info = match db.user_create(new_user).await {
            Ok(user) => user,
            Err(e) => {
                return if e.starts_with("BadRequest") {
                    Err(ServiceError::BadRequest(e))
                } else {
                    Err(ServiceError::InternalServerError)
                }
            }
        };

        let user_token = create_token(
            Payloads::User(UserToken {
                _id: user_info._id,
                session: user_info.session,
                password_session: user_info.password_session,
            }),
            Duration::days(3),
        )?;

        // FIXME
        match create_token(
            Payloads::RefreshKey(RefreshKeyToken {
                user_token_hash: String::new(),
            }),
            Duration::days(14),
        ) {
            Ok(token) => Ok(Token {
                bearer: token,
                refresh_token: String::new(),
            }),
            Err(e) => Err(e.into()),
        }

        // match create_token(
        //     Payloads::User(UserToken {
        //         _id: user_info._id,
        //         session: user_info.session,
        //         password_session: user_info.password_session,
        //     }),
        //     3 * 24,
        // ) {
        //     Ok(token) => Ok(Token { bearer: token }),
        //     Err(e) => Err(e.into()),
        // }
    }
}

use super::super::schema::PublicCreateUser;
use async_graphql::{Context, Object};
use time::Duration;

use crate::db::models::user::PrivateCreateUser;
use crate::db::mongo::MongoDB;
use crate::errors::ServiceError;
// use crate::errors::{extract_mongo_error, ServiceError, ServiceResult};

use crate::graphql::mutation::Mutation;
use crate::graphql::shared_schema::Token;

use crate::jwt::{manager::encode_token, model::UserToken};

#[Object]
impl Mutation {
    pub async fn register(
        &self,
        ctx: &Context<'_>,
        input: PublicCreateUser,
    ) -> Result<Token, anyhow::Error> {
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

        let user_info = db.user_create(new_user).await.map_err(|e| {
            if e.starts_with("BadRequest") {
                ServiceError::BadRequest(e)
            } else {
                ServiceError::InternalServerError
            }
        })?;

        todo!()
        // let user_token = create_token(
        //     Payloads::User(UserToken {
        //         _id: user_info._id,
        //         session: user_info.session,
        //         password_session: user_info.password_session,
        //     }),
        //     Duration::days(3),
        // )?;

        // // FIXME
        // Ok(create_token(
        //     Payloads::RefreshKey(RefreshKeyToken {
        //         user_token_hash: String::new(),
        //     }),
        //     Duration::days(14),
        // )
        // .map(|token| Token {
        //     bearer: token,
        //     refresh_token: String::new(),
        // })?)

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

use async_graphql::{Context, Object};
use redis::transaction;
use validator::{Validate, ValidationErrorsKind};

use super::super::schema::PublicCreateUser;

use crate::db::models::user::PrivateCreateUser;
use crate::db::mongo::MongoDB;

use crate::errors::{extract_mongo_error, ServiceError, ServiceResult};

use crate::graphql::mutation::Mutation;
use crate::graphql::shared_schema::Token;

use crate::jwt::{manager::create_token, model::Payloads, model::UserToken};

#[Object]
impl Mutation {
    pub async fn register(
        &self,
        ctx: &Context<'_>,
        input: PublicCreateUser,
    ) -> ServiceResult<Token> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let tx_ctx = sentry::TransactionContext::new("Perform Register", "perform_register");
        let transaction = sentry::start_transaction(tx_ctx);

        let new_user = PrivateCreateUser {
            email: input.email,
            username: input.username,

            robux: 0,
            tix: 0,

            tier: 0,

            email_verified: false,

            email_code_enabled: false,

            key_used: input.key_id,

            password: input.password,
        };

        let user_create_span =
            transaction.start_child("user_create", "Insert the user into the database");

        let user_info = match db.user_create(new_user).await {
            Ok(user) => user,
            Err(e) => {
                user_create_span.finish();
                transaction.finish();

                return if e.starts_with("BadRequest") {
                    Err(ServiceError::BadRequest(e))
                } else {
                    Err(ServiceError::InternalServerError)
                };
            }
        };

        user_create_span.finish();

        let create_token_span =
            transaction.start_child("create_token", "Create a token for the user");

        let created_token = create_token(
            Payloads::User(UserToken {
                _id: user_info._id,
                session: user_info.session,
                password_session: user_info.password_session,
            }),
            3 * 24,
        );

        create_token_span.finish();
        transaction.finish();

        return match created_token {
            Ok(token) => Ok(Token { bearer: token }),
            Err(e) => Err(e.into()),
        };
    }
}

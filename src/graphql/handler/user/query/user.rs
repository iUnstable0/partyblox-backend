use async_graphql::{Context, InputObject, Object, SimpleObject};

// use auth_macro::require_auth;

use crate::db::mongo::MongoDB;
use crate::errors::{ServiceResult, ServiceError};
use crate::graphql::query::Query;
use crate::auth_middleware::AuthData;
use crate::graphql::guard::RequireAuth;

#[derive(SimpleObject)]
pub struct User {
    pub _id: String,
    pub email: String,
    pub username: String,
    pub session: String,
    pub password_session: String,
    pub tier: i8,
    pub created_at: String,
}

#[Object]
impl Query {
    #[graphql(guard = "RequireAuth")]
    pub async fn user(&self, ctx: &Context<'_>) -> ServiceResult<User> {
        let db = &ctx.data_unchecked::<MongoDB>();
        let auth_data = &ctx.data_unchecked::<AuthData>();

        match &auth_data.data {
            Some(data) => {
                db.user_get_info(data._id.clone()).await.map_err(Into::into)
            }
            // Should never happen as RequireAuth guard should prevent this
            None => Err(ServiceError::Unauthorized),
        }
    }
}

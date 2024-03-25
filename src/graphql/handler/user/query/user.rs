use async_graphql::{Context, InputObject, Object, SimpleObject};

// use auth_macro::require_auth;

use crate::auth_middleware::AuthData;
use crate::db::mongo::MongoDB;
use crate::errors::{ServiceError, ServiceResult};
use crate::graphql::guard::RequireAuth;
use crate::graphql::query::Query;

#[derive(SimpleObject)]
pub struct User {
    pub _id: String,

    pub email: String,
    pub username: String,

    pub robux: u64,
    pub tix: u64,

    pub tier: u8,

    pub email_verified: bool,

    pub email_code_enabled: bool,
    pub authenticator_app_enabled: bool,

    pub created_at: String,

    pub session: String,
    pub password_session: String,
}

#[Object]
impl Query {
    #[graphql(guard = "RequireAuth")]
    pub async fn user(&self, ctx: &Context<'_>) -> ServiceResult<User> {
        let db = &ctx.data_unchecked::<MongoDB>();
        let auth_data = &ctx.data_unchecked::<AuthData>();

        let data = match &auth_data.data {
            Some(data) => data,
            // Should never happen as RequireAuth guard should prevent this
            None => return Err(ServiceError::Unauthorized),
        };

        match db.user_get_info(data._id.clone()).await {
            Ok(Some(user_info)) => Ok(user_info),
            Ok(_) => Err(ServiceError::Unauthorized),
            Err(e) => Err(ServiceError::from(e)),
        }
    }
}

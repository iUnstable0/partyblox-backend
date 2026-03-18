use anyhow::bail;
use async_graphql::{Context, InputObject, Object, SimpleObject};

// use auth_macro::require_auth;

use crate::db::mongo::MongoDB;
use crate::errors::ServiceError;
// use crate::errors::{ServiceError, ServiceResult};

use crate::graphql::guard::RequireAuth;
use crate::graphql::handler::user::schema::User;
use crate::graphql::query::Query;

#[Object]
impl Query {
    #[graphql(guard = "RequireAuth")]
    pub async fn user(&self, ctx: &Context<'_>) -> Result<User, anyhow::Error> {
        bail!("Not implemented")
        // let db = &ctx.data_unchecked::<MongoDB>();
        // let auth_data = &ctx.data_unchecked::<AuthData>();
        //
        // let data = match &auth_data.data {
        //     Some(data) => data,
        //     // Should never happen as RequireAuth guard should prevent this
        //     None => return Err(ServiceError::Unauthorized),
        // };
        //
        // match db.user_get_info(&data._id).await {
        //     Ok(Some(user_info)) => Ok(user_info),
        //     Ok(_) => Err(ServiceError::Unauthorized),
        //     Err(e) => Err(ServiceError::from(e)),
        // }
    }
}

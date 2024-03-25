use async_graphql::{Context, InputObject, Object, SimpleObject};

// use auth_macro::require_auth;

use crate::db::mongo::MongoDB;
use crate::errors::ServiceResult;
use crate::graphql::query::Query;
use crate::auth_middleware::AuthData;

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

#[derive(InputObject)]
pub struct FetchUserInfo {
    pub _id: String,
}

#[Object]
impl Query {
    // #[graphql(guard = "check_auth")]
    pub async fn user(&self, ctx: &Context<'_>, input: FetchUserInfo) -> ServiceResult<User> {
        let db = &ctx.data_unchecked::<MongoDB>();

        println!("Auth data: {:?}", ctx.data_unchecked::<AuthData>());

        db.user_get_info(input._id).await.map_err(Into::into)
    }
}

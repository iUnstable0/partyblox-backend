use async_graphql::{Context, FieldResult, InputObject, Object, SimpleObject};

// use auth_macro::require_auth;

use crate::db::mongo::MongoDB;
use crate::errors::ServiceResult;
use crate::graphql::query::Query;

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

        db.user_get_info(&input._id).await.map_err(Into::into)
    }
}

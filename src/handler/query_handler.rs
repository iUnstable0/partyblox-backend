use crate::{
    config::mongo::MongoDB,
    models::user::UserModel,
    schemas::schema::{User},
};
use async_graphql::{Context, FieldResult, Object};

pub struct Query;

#[Object]
impl Query {
    async fn user(&self, ctx: &Context<'_>) -> FieldResult<Vec<User>> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let user = db.get_users().await.unwrap();

        Ok(user)
    }
}

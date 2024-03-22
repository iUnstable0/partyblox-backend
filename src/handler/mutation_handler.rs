use crate::{
    config::mongo::MongoDB,
    models::user::UserModel,
    schemas::schema::{User, _Register},
};
use async_graphql::{Context, FieldResult, Object};
use uuid::Uuid;

pub struct Mutation;

#[Object]
impl Mutation {
    async fn register(&self, ctx: &Context<'_>, input: _Register) -> FieldResult<User> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let new_user = UserModel {
            _id: None,
            email: input.email,
            username: input.username,
            password: input.password,
            session: Uuid::new_v4().to_string(),
            password_session: Uuid::new_v4().to_string(),
            tier: 0,
            created_at: chrono::Utc::now(),
        };

        let user = db.register(new_user).await.unwrap();

        Ok(user)
    }
}

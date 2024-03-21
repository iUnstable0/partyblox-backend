use crate::{
    config::mongo::MongoDB,
    models::user_model::User as UserModel,
    schemas::schema::{NewUser, User},
};
use async_graphql::{Context, EmptySubscription, FieldResult, Object, Schema};
use uuid::Uuid;

pub struct Mutation;

#[Object]
impl Mutation {
    async fn register(&self, ctx: &Context<'_>, input: NewUser) -> FieldResult<User> {
        let db = &ctx.data_unchecked::<MongoDB>();

        let new_user = UserModel {
            _id: None,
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

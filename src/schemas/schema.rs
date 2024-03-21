use async_graphql::{InputObject, SimpleObject, EmptySubscription};

use crate::handler::mutation_handler::Mutation;

#[derive(SimpleObject)]
struct Member {
    id: String,
    name: String,
}

#[derive(SimpleObject)]
pub struct User {
    pub _id: String,
    pub username: String,
    pub password: String,
    pub session: String,
    pub password_session: String,
    pub tier: i8,
    pub created_at: String,
}

#[derive(InputObject)]
pub struct NewUser {
    pub username: String,
    pub password: String,
}

pub type Schema = async_graphql::Schema<Query, Mutation, Subscription>;

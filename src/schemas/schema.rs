use async_graphql::{EmptySubscription, InputObject, Schema, SimpleObject};
use std::io::Empty;

use crate::handler::mutation_handler::Mutation;
use crate::handler::query_handler::Query;

#[derive(SimpleObject)]
struct Member {
    id: String,
    name: String,
}

#[derive(SimpleObject)]
pub struct User {
    pub _id: String,
    pub username: String,
    pub tier: i8,
    pub created_at: String,
}

#[derive(InputObject)]
pub struct NewUser {
    pub username: String,
    pub password: String,
}

pub type AppSchema = Schema<Query, Mutation, EmptySubscription>;

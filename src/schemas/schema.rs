use async_graphql::{InputObject, SimpleObject};

#[derive(SimpleObject)]
pub struct User {
    pub _id: String,
    pub email: String,
    pub username: String,
    pub tier: i8,
    pub created_at: String,
}

#[derive(InputObject)]
pub struct _Register {
    pub email: String,
    pub username: String,
    pub password: String,
    pub key: String,
}
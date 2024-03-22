use async_graphql::{InputObject, SimpleObject};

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

#[derive(SimpleObject)]
pub struct Token {
    pub bearer: String,
}

#[derive(InputObject)]
pub struct Register {
    pub email: String,
    pub username: String,
    pub password: String,
    pub key: String,
}

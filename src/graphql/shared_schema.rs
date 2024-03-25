use async_graphql::{SimpleObject};

// JWT Return Token
#[derive(SimpleObject)]
pub struct Token {
    pub bearer: String,
}
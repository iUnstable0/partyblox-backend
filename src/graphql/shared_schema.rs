use async_graphql::{SimpleObject};

// JWT Token Return
#[derive(SimpleObject)]
pub struct Token {
    pub bearer: String,
}
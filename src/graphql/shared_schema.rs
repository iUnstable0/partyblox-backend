use async_graphql::SimpleObject;

// JWT Return Token
#[derive(SimpleObject)]
pub struct Token {
    pub bearer: String,
    pub refresh_token: String,
}

use actix_web::{get};

#[get("/")]
pub async fn ping() -> String {
    "Pong!".to_string()
}
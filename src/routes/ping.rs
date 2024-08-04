use axum::response::{Html, IntoResponse};

pub async fn ping() -> impl IntoResponse {
    Html("Pong!")
}

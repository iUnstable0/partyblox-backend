use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserToken {
    pub _id: String,
    pub session: String,
    pub password_session: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmailVerificationToken {
    pub email: String,
}

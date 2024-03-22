use serde::{Deserialize, Serialize};

use crate::jwt::token::{EmailVerificationToken, UserToken};

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct DecodedToken {
//     pub base: BaseClaims,
//     pub payload: Payloads,
// }

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BaseClaims {
    // Issuer
    pub iss: String,
    // Subject
    pub sub: String,
    // Issued at
    pub iat: i64,
    // Expiry
    pub exp: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserClaims {
    pub base: BaseClaims,
    pub payload: UserToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmailVerificationClaims {
    pub base: BaseClaims,
    pub payload: EmailVerificationToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Claims {
    User(UserClaims),
    EmailVerification(EmailVerificationClaims),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Payloads {
    User(UserToken),
    EmailVerification(EmailVerificationToken),
}

impl Claims {
    pub(crate) fn new(payload: Payloads, sub: String, auth_duration_in_hour: u16) -> Self {
        let iat = chrono::Utc::now();

        let base = BaseClaims {
            iss: "partyblox".to_string(),
            sub,
            iat: iat.timestamp(),
            exp: iat
                .checked_add_signed(chrono::Duration::hours(auth_duration_in_hour as i64))
                .unwrap()
                .timestamp(),
        };

        match payload {
            Payloads::User(payload) => Claims::User(UserClaims { base, payload }),
            Payloads::EmailVerification(payload) => {
                Claims::EmailVerification(EmailVerificationClaims { base, payload })
            }
        }
    }
}

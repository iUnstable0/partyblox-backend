use serde::{Deserialize, Serialize};
use std::ops::Add;
use time::{Duration, OffsetDateTime};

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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RefreshKeyToken {
    pub user_token_hash: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserClaims {
    // Issuer
    pub iss: String,
    // Issued at
    pub iat: i64,
    // Expiry
    pub exp: i64,

    pub payload: UserToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmailVerificationClaims {
    // Issuer
    pub iss: String,
    // Issued at
    pub iat: i64,
    // Expiry
    pub exp: i64,

    pub payload: EmailVerificationToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RefreshKeyClaims {
    // Issuer
    pub iss: String,
    // Issued at
    pub iat: i64,
    // Expiry
    pub exp: i64,

    pub payload: RefreshKeyToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
// #[serde(untagged)]
#[serde(tag = "sub")]
pub enum Claims {
    User(UserClaims),
    EmailVerification(EmailVerificationClaims),
    RefreshKey(RefreshKeyClaims),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Payloads {
    User(UserToken),
    EmailVerification(EmailVerificationToken),
    RefreshKey(RefreshKeyToken),
}

impl Claims {
    pub(crate) fn new(payload: Payloads, expiration: Duration) -> Self {
        let iat = OffsetDateTime::now_utc();

        let iss = "partyblox".to_string();
        let exp = iat.add(expiration).unix_timestamp();

        match payload {
            Payloads::User(payload) => Claims::User(UserClaims {
                iat: iat.unix_timestamp(),
                exp,
                iss,
                payload,
            }),
            Payloads::EmailVerification(payload) => {
                Claims::EmailVerification(EmailVerificationClaims {
                    iat: iat.unix_timestamp(),
                    exp,
                    iss,
                    payload,
                })
            }
            Payloads::RefreshKey(payload) => Claims::RefreshKey(RefreshKeyClaims {
                iat: iat.unix_timestamp(),
                exp,
                iss,
                payload,
            }),
        }
    }
}

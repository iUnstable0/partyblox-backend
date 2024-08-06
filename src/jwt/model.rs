use axum::async_trait;
use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    RequestPartsExt,
};
use axum_extra::extract::CookieJar;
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
pub struct Claims {
    /// Issuer
    pub iss: String,
    /// Issued at
    pub iat: i64,
    /// Expiry
    pub exp: i64,
    pub payload: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PayloadKind {
    User,
    EmailVerification,
    RefreshToken,
}

impl Claims {
    pub(crate) fn new(kind: PayloadKind, expiration: Duration) -> Self {
        let iat = OffsetDateTime::now_utc();

        let iss = "partyblox".to_string();
        let exp = iat.add(expiration).unix_timestamp();

        Claims {
            iss,
            iat: iat.unix_timestamp(),
            exp,
            payload: String::from(""),
        }
    }
}
const JWT_ACCESS_COOKIE_NAME: &str = "jwt-access";
const JWT_REFRESH_COOKIE_NAME: &str = "jwt-refresh";

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar = parts
            .extract::<CookieJar>()
            .await
            .map_err(|err| err.into_response())?;
        let Some(cookie) = jar.get(JWT_ACCESS_COOKIE_NAME) else {
            return Err(StatusCode::FORBIDDEN.into_response());
        };

        // let claims = decode_jwt(cookie.value(), )
        todo!()
    }
}

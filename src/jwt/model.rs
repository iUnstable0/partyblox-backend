use axum::async_trait;
use axum::extract::FromRef;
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

use crate::state::secrets::JwtKeys;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserToken {
    pub _id: String,
    pub session: String,
    pub password_session: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// Issuer
    iss: String,
    /// Issued at
    iat: i64,
    /// Expiry
    exp: i64,
    /// Subject
    sub: u64,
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
            sub: 0,
        }
    }
}
const JWT_ACCESS_COOKIE_NAME: &str = "jwt-access";
const JWT_REFRESH_COOKIE_NAME: &str = "jwt-refresh";

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
    JwtKeys: FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar = parts
            .extract::<CookieJar>()
            .await
            .map_err(|err| err.into_response())?;
        let keys = JwtKeys::from_ref(state);
        let Some(cookie) = jar.get(JWT_ACCESS_COOKIE_NAME) else {
            return Err(StatusCode::FORBIDDEN.into_response());
        };

        let claims = keys
            .decode::<Claims>(cookie.value())
            .map_err(|_| StatusCode::FORBIDDEN.into_response())?;

        Ok(claims)
    }
}

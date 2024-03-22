use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use std::env;

use crate::errors::ServiceError;
use crate::jwt::model::{Claims, Payloads};

pub fn create_token(
    payload: Payloads,
    sub: String,
    auth_duration_in_hour: u16,
) -> Result<String, ServiceError> {
    let claims: Claims = Claims::new(payload, sub, auth_duration_in_hour);

    encode(
        &Header::new(Algorithm::EdDSA),
        &claims,
        &EncodingKey::from_ed_pem(
            env::var("JWT_SECRET")
                .expect("JWT_SECRET must be set")
                .as_bytes(),
        )
        .unwrap(),
    )
    .map_err(|e| ServiceError::BadRequest(e.to_string()))
}

pub fn decode_token(token: &str) -> Result<Claims, ServiceError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_ed_pem(
            env::var("JWT_PUBLIC")
                .expect("JWT_PUBLIC must be set")
                .as_bytes(),
        )
        .unwrap(),
        &Validation::new(Algorithm::EdDSA),
    )
    .map(|data| data.claims)
    .map_err(|e| ServiceError::BadRequest(e.to_string()))
}

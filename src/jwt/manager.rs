use jsonwebtoken::{
    decode, encode, errors::Error as JwtError, Algorithm, DecodingKey, EncodingKey, Header,
    Validation,
};
use std::env;

use crate::jwt::model::{Claims, Payloads};

pub fn create_token(
    payload: Payloads,
    auth_duration_in_hour: u16,
) -> Result<String, JwtError> {
    let private_key = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let encoding_key = EncodingKey::from_ed_pem(private_key.as_bytes()).unwrap();
    
    let claims: Claims = Claims::new(payload, auth_duration_in_hour);

    encode(&Header::new(Algorithm::EdDSA), &claims, &encoding_key)
}

pub fn decode_token(token: &str) -> Result<Claims, JwtError> {
    let public_key = env::var("JWT_PUBLIC").expect("JWT_PUBLIC must be set");
    let decoding_key = DecodingKey::from_ed_pem(public_key.as_bytes()).unwrap();
    
    let token_data = decode::<Claims>(token, &decoding_key, &Validation::new(Algorithm::EdDSA));

    token_data.map(|data| {
        data.claims
    })
}
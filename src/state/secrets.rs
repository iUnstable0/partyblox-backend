use jsonwebtoken::{
    decode, encode, Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use time::Duration;

use std::env;

#[derive(Clone)]
pub struct Secrets {
    jwt: JWTKeys,
}

impl Secrets {
    pub fn new() -> Self {
        Self {
            jwt: JWTKeys::new(),
        }
    }
}

#[derive(Clone)]
pub struct JWTKeys {
    header: Header,
    validation: Validation,
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl JWTKeys {
    fn new() -> Self {
        dotenvy::dotenv().ok();

        let header = Header::new(Algorithm::EdDSA);
        let mut validation = Validation::new(Algorithm::EdDSA);

        let private_key = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let encoding = EncodingKey::from_ed_pem(private_key.as_bytes()).unwrap();

        let public_key = env::var("JWT_PUBLIC").expect("JWT_PUBLIC must be set");
        let decoding = DecodingKey::from_ed_pem(public_key.as_bytes()).unwrap();

        validation.set_issuer(&["partyblox"]);
        validation.set_required_spec_claims(&["exp", "iss"]);

        Self {
            header,
            validation,
            encoding,
            decoding,
        }
    }

    pub fn encode<T: Serialize>(&self, claims: &T) -> jsonwebtoken::errors::Result<String> {
        encode(&self.header, claims, &self.encoding)
    }

    pub fn decode<T: DeserializeOwned>(&self, token: &str) -> jsonwebtoken::errors::Result<T> {
        Ok(decode(token, &self.decoding, &self.validation)?.claims)
    }
}

#[test]
fn pem() {
    let keys = JWTKeys::new();
    let exp =
        jsonwebtoken::get_current_timestamp() + time::Duration::days(60).whole_seconds() as u64;
    let token = keys
        .encode(&json!({ "iss": "partyblox", "exp": exp  }))
        .unwrap();

    let token = keys.decode::<serde_json::Value>(&token).unwrap();

    assert!(token.get("iss").is_some());
    assert!(token.get("exp").is_some())
}

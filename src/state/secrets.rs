use jsonwebtoken::{
    decode, encode, Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use time::Duration;

const PRIVATE_KEY_PATH: &str = "./private_key.pem";
const PUBLIC_KEY_PATH: &str = "./public_key.pem";

#[derive(Clone)]
pub struct Secrets {
    jwt: JwtKeys,
}

impl Secrets {
    pub fn new() -> Self {
        Self {
            jwt: JwtKeys::new(),
        }
    }
}

#[derive(Clone)]
pub struct JwtKeys {
    header: Header,
    validation: Validation,
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl JwtKeys {
    fn new() -> Self {
        let file = std::fs::read(PRIVATE_KEY_PATH).unwrap();
        let encoding = EncodingKey::from_ed_pem(&file).unwrap();
        let file = std::fs::read(PUBLIC_KEY_PATH).unwrap();
        let decoding = DecodingKey::from_ed_pem(&file).unwrap();

        let header = Header::new(Algorithm::EdDSA);
        let mut validation = Validation::new(Algorithm::EdDSA);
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
    let keys = JwtKeys::new();
    let exp =
        jsonwebtoken::get_current_timestamp() + time::Duration::days(60).whole_seconds() as u64;
    let token = keys
        .encode(&json!({ "iss": "partyblox", "exp": exp  }))
        .unwrap();

    let token = keys.decode::<serde_json::Value>(&token).unwrap();
    assert!(token.get("iss").is_some());
    assert!(token.get("exp").is_some())
}

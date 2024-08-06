use jsonwebtoken::{DecodingKey, EncodingKey};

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
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl JwtKeys {
    fn new() -> Self {
        let file = std::fs::read(PRIVATE_KEY_PATH).unwrap();
        let encoding = EncodingKey::from_ed_pem(&file).unwrap();
        let file = std::fs::read(PUBLIC_KEY_PATH).unwrap();
        let decoding = DecodingKey::from_ed_pem(&file).unwrap();
        Self { encoding, decoding }
    }
    pub fn encoding(&self) -> &EncodingKey {
        &self.encoding
    }
    pub fn decoding(&self) -> &DecodingKey {
        &self.decoding
    }
}

#[test]
fn pem() {
    let keys = JwtKeys::new();
}

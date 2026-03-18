use environment::Environment;
use secrets::Secrets;

use crate::db::mongo::MongoDB;

pub mod environment;
pub mod secrets;

#[derive(Clone)]
pub struct AppState {
    mongo_db: MongoDB,
    environment: Environment,
    secrets: Secrets,
}

impl AppState {
    pub fn new(mongo_db: MongoDB, environment: Environment) -> Self {
        let secrets = Secrets::new();
        Self {
            mongo_db,
            environment,
            secrets,
        }
    }
}

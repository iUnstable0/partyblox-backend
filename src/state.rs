use crate::db::mongo::MongoDB;
use std::env;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[derive(Clone)]
pub struct AppState {
    mongo_db: MongoDB,
    environment: Environment,
}

impl AppState {
    pub fn new(mongo_db: MongoDB, environment: Environment) -> Self {
        Self {
            mongo_db,
            environment,
        }
    }
}

#[derive(Clone)]
pub enum Environment {
    Development,
    Production,
}

impl Environment {
    pub fn from_env() -> Self {
        env::var("ENVIRONMENT")
            .inspect_err(|e| warn!("ENVIRONMENT not found, using default"))
            .ok()
            .map(|var| var.parse().unwrap())
            .unwrap_or_default()
    }

    pub fn is_dev(&self) -> bool {
        matches!(self, Self::Development)
    }

    pub fn is_prod(&self) -> bool {
        matches!(self, Self::Production)
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::Development
    }
}

impl Display for Environment {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Environment::Development => "development",
                Environment::Production => "production",
            }
        )
    }
}
impl FromStr for Environment {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "dev" | "development" => Ok(Self::Development),
            "prod" | "production" => Ok(Self::Production),
            other => Err(format!("Cannot parse environment '{other}'")),
        }
    }
}

pub struct Port(u16);

impl Port {
    fn new(port: u16) -> Self {
        Self(port)
    }

    fn from_env() -> Self {
        let port: u16 = env::var("PORT")
            .expect("PORT not found")
            .parse()
            .expect("PORT must be a valid number");
        Self(port)
    }

    fn try_from_env() -> Option<Self> {
        env::var("PORT")
            .ok()
            .map(|v| Self(v.parse().expect("PORT must be a valid number")))
    }

    pub fn get(env: &Environment) -> Self {
        if env.is_dev() {
            return Self::try_from_env().unwrap_or_default();
        }
        Self::from_env()
    }
}

impl Default for Port {
    fn default() -> Self {
        Self(3000)
    }
}

impl From<Port> for u16 {
    fn from(value: Port) -> Self {
        value.0
    }
}

impl Display for Port {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

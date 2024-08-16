use sentry::ClientInitGuard;
use std::env;
use std::fmt::{Display, Formatter};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, FmtSubscriber};

use crate::state::environment::Environment;

pub fn init_tracing_subscriber() {
    FmtSubscriber::builder()
        .pretty()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or(
                format!("{pkg}=info", pkg = env!("CARGO_PKG_NAME").replace("-", "_"))
                    .parse()
                    .unwrap(),
            ),
        )
        .finish()
        .with(sentry::integrations::tracing::layer())
        .init()
}

pub fn init_sentry(environment: &Environment) -> Option<ClientInitGuard> {
    let sentry_dsn = env::var("SENTRY_DSN")
        .inspect_err(|_| warn!("SENTRY_DSN is not set"))
        .ok()?;

    info!("Setting up Sentry");
    Some(sentry::init((
        sentry_dsn,
        sentry::ClientOptions {
            release: sentry::release_name!(),
            environment: Some(environment.to_string().into()),
            traces_sample_rate: if environment.is_dev() { 1.0 } else { 0.2 },
            ..Default::default()
        },
    )))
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

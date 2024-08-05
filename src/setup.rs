use crate::state::Environment;
use sentry::ClientInitGuard;
use std::env;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, FmtSubscriber};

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
        .inspect_err(|e| warn!("SENTRY_DNS is not set"))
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

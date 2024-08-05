use crate::state::Environment;
use sentry::ClientInitGuard;
use std::env;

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

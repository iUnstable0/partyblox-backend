use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig, GraphiQLSource},
    EmptySubscription, Schema,
};
use std::fmt::{Display, Formatter};
use std::time::Duration;
use std::{env, io::Result, str::FromStr};

#[macro_use]
pub extern crate tracing;

mod auth_middleware;
mod db;
mod errors;
mod graphql;
mod jwt;
mod regex;
mod routes;

use async_graphql_axum::{GraphQL, GraphQLRequest, GraphQLResponse};
use auth_middleware::{AuthData, AuthMiddleware};
use axum::extract::Request;
use axum::handler::Handler;
use axum::http::StatusCode;
use axum::{
    debug_handler,
    extract::State,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use db::mongo::MongoDB;
use graphql::{mutation::Mutation, query::Query};
use sentry::integrations::tower::NewSentryLayer;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, FmtSubscriber};

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

#[derive(Clone)]
struct AppState {
    mongo_db: MongoDB,
}

impl AppState {
    pub fn new(mongo_db: MongoDB) -> Self {
        Self { mongo_db }
    }
}

#[debug_handler]
async fn gql(State(schema): State<AppSchema>, req: GraphQLRequest) -> GraphQLResponse {
    // let auth_data = http_req
    //     .extensions()
    //     .get::<AuthData>()
    //     .cloned()
    //     .unwrap_or_default();

    schema.execute(req.into_inner()).await.into()
}

async fn gqlplayground() -> impl IntoResponse {
    Html(playground_source(GraphQLPlaygroundConfig::new("/gql")))
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/gql").finish())
}

enum Environment {
    Development,
    Production,
}

impl Environment {
    fn is_dev(&self) -> bool {
        matches!(self, Self::Development)
    }

    fn is_prod(&self) -> bool {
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

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let environment: Environment = env::var("ENVIRONMENT")
        .ok()
        .map(|var| var.parse().unwrap())
        .unwrap_or_default();

    let sentry_dsn = env::var("SENTRY_DSN").unwrap_or_default();
    let sentry_traces_sample_rate = if environment.is_dev() { 1.0 } else { 0.2 };
    let _guard = sentry::init((
        sentry_dsn,
        sentry::ClientOptions {
            release: sentry::release_name!(),
            environment: Some(environment.to_string().into()),
            traces_sample_rate: sentry_traces_sample_rate,
            ..Default::default()
        },
    ));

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
        .init();

    // tracing_subscriber::registry()
    //     .with(tracing_subscriber::fmt::layer())
    //     .with(sentry::integrations::tracing::layer())
    //     .init();
    info!("Environment: {environment}");
    error!("Main error");
    tracing::error!(
        field = "somethingI", // will become a context field
        tags.custom = "bro",  // will become a tag in Sentry
        "this is an error with a custom tag",
    );
    let sentry_layer = ServiceBuilder::new().layer(NewSentryLayer::<Request>::new_from_top());
    let port = env::var("PORT").expect("PORT not set");
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();

    // let db = MongoDB::init().await;
    let schema = Schema::build(Query, Mutation, EmptySubscription)
        // .data(db.clone())
        .finish();
    let addr = listener.local_addr().unwrap();
    info!("Starting server at http://{}", addr);
    info!("Playground running at http://{addr}/gqli");
    // let state = AppState::new(db);
    let router = Router::new()
        .route(
            "/",
            get(|| async {
                error!("Blah blah");
                return StatusCode::INTERNAL_SERVER_ERROR;
                panic!("Oh no, not again!");
                Html("<h1>Hello bobux</h1>");
            }),
        )
        .route("/gql", get(graphiql).post_service(GraphQL::new(schema)))
        .layer(CorsLayer::permissive())
        .layer(sentry_layer);
    // .with_state(state);

    axum::serve(listener, router).await
}

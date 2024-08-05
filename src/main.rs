use ::sentry::integrations::tower::NewSentryLayer;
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
mod setup;
mod state;

use crate::state::{Environment, Port};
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
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, FmtSubscriber};

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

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

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let environment: Environment = Environment::from_env();

    let _guard = setup::init_sentry(&environment);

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
    let sentry_layer = ServiceBuilder::new().layer(NewSentryLayer::<Request>::new_from_top());
    let port = Port::get(&environment);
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

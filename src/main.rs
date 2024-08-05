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

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

#[debug_handler]
async fn gql(State(schema): State<AppSchema>, req: GraphQLRequest) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

async fn gqlplayground() -> impl IntoResponse {
    Html(playground_source(GraphQLPlaygroundConfig::new("/gqlpg")))
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/gql").finish())
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let environment: Environment = Environment::from_env();
    info!("Environment: {environment}");

    let _guard = setup::init_sentry(&environment);

    setup::init_tracing_subscriber();

    let sentry_layer = ServiceBuilder::new().layer(NewSentryLayer::<Request>::new_from_top());

    let port = Port::get(&environment);
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();

    // let db = MongoDB::init().await;
    let schema = Schema::build(Query, Mutation, EmptySubscription)
        // .data(db.clone())
        .finish();

    info!("Starting server at http://{}", addr);
    info!("Playground running at http://{addr}/gqli");
    // let state = AppState::new(db);
    let router = Router::new()
        .route("/", get(|| async { Html("<h1>Hello bobux</h1>") }))
        .route("/gql", get(graphiql).post_service(GraphQL::new(schema)))
        .route("/gqlpg", get(gqlplayground))
        .layer(CorsLayer::permissive())
        .layer(sentry_layer);
    // .with_state(state);

    axum::serve(listener, router).await
}

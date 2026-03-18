// use std::error::Error;

use ::sentry::integrations::tower::NewSentryLayer;
use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig, GraphiQLSource},
    EmptySubscription, Schema,
};
use async_graphql_axum::{GraphQL, GraphQLRequest, GraphQLResponse};
use axum::{
    debug_handler,
    extract::{Request, State},
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use db::mongo::MongoDB;
use graphql::{mutation::Mutation, query::Query};
use setup::Port;
use state::{environment::Environment, AppState};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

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
mod validators;

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

#[debug_handler]
async fn gql(State(schema): State<AppSchema>, req: GraphQLRequest) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

async fn playground() -> impl IntoResponse {
    Html(playground_source(GraphQLPlaygroundConfig::new("/gqli")))
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/gql").finish())
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    dotenvy::dotenv().ok();

    let environment: Environment = Environment::from_env();

    let _guard = setup::init_sentry(&environment);

    setup::init_tracing_subscriber();

    info!("Environment: {environment}");

    let sentry_layer = ServiceBuilder::new().layer(NewSentryLayer::<Request>::new_from_top());

    let port = Port::get(&environment);
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();

    let db = MongoDB::new().await;
    let schema = Schema::build(Query, Mutation, EmptySubscription)
        .data(db.clone())
        .finish();

    info!("Starting server at http://{}", addr);
    info!("Playground running at http://{addr}/gqli");

    let state = AppState::new(db, environment);
    let router = Router::new()
        .route("/", get(|| async { Html("<h1>Hello bobux</h1>") }))
        .route("/gql", get(graphiql).post_service(GraphQL::new(schema)))
        .route("/gqli", get(playground))
        .layer(CorsLayer::permissive())
        .layer(sentry_layer)
        .with_state(state);

    axum::serve(listener, router).await
}

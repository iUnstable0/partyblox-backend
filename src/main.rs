use std::{env, io::Result};

use actix_cors::Cors;
use actix_web::{
    guard,
    web::{self, Data},
    App, HttpMessage, HttpRequest, HttpResponse, HttpServer,
};

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig, GraphiQLSource},
    EmptySubscription, Schema,
};

mod auth_middleware;
mod db;
mod errors;
mod graphql;
mod jwt;
mod regex;
mod routes;

use async_graphql_axum::{GraphQL, GraphQLRequest, GraphQLResponse};
use auth_middleware::{AuthData, AuthMiddleware};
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
use tower_http::cors::CorsLayer;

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

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let sentry_dsn = env::var("SENTRY_DSN").unwrap_or_else(|_| "".to_string());
    let environment = env::var("ENVIRONMENT").expect("ENVIRONMENT not set");

    let sentry_traces_sample_rate = if environment == "development" {
        1.0
    } else {
        0.2
    };

    let _guard = sentry::init((
        sentry_dsn,
        sentry::ClientOptions {
            release: sentry::release_name!(),
            environment: Some(environment.into()),
            traces_sample_rate: sentry_traces_sample_rate,
            ..Default::default()
        },
    ));

    let port = env::var("PORT").expect("PORT not set");
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();

    let db = MongoDB::init().await;
    let schema = Schema::build(Query, Mutation, EmptySubscription)
        .data(db.clone())
        .finish();

    log::info!("Starting server at http://127.0.0.1:{}", port);
    log::info!("Playground running at http://127.0.0.1:{}/gqli", port);
    let state = AppState::new(db);
    let router = Router::new()
        .route("/gql", get(graphiql).post_service(GraphQL::new(schema)))
        .layer(CorsLayer::permissive())
        .with_state(state);

    axum::serve(listener, router).await
}

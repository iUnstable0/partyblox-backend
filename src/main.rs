extern crate dotenv;

use dotenv::dotenv;
use std::env;

use actix_cors::Cors;
use actix_web::{
    get, guard, middleware, route,
    web::{self, Data},
    App, HttpResponse, HttpServer, Responder,
};
// use actix_web_lab::respond::Html;

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig},
    EmptySubscription, Schema,
};
use async_graphql_actix_web::{GraphQL, GraphQLRequest, GraphQLResponse};

use config::mongo::MongoDB;

use handler::mutation_handler::Mutation;
use handler::query_handler::Query;

use schemas::schema::AppSchema;

// use juniper::http::{graphiql::graphiql_source, GraphQLRequest};

mod config;
mod handler;
mod models;
mod routes;
mod schemas;

// use crate::schemas::schema::{create_schema, Schema};

async fn index(schema: Data<AppSchema>, req: GraphQLRequest) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

async fn graphql_playground() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(playground_source(GraphQLPlaygroundConfig::new("/")))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let db = MongoDB::init().await;
    let schema_data = Schema::build(Query, Mutation, EmptySubscription)
        .data(db)
        .finish();

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    log::info!("Starting server at http://127.0.0.1:{}", port);
    log::info!("Playground running at http://127.0.0.1:{}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(schema_data.clone()))
            .service(web::resource("/").guard(guard::Post()).to(index))
            .service(
                web::resource("/")
                    .guard(guard::Get())
                    .to(graphql_playground),
            )
            .service(routes::ping::ping)
            .wrap(Cors::permissive())
            .wrap(middleware::Logger::default())
    })
    .bind(("127.0.0.1", port.parse().expect("Can't parse port")))?
    .run()
    .await
}

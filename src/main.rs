extern crate dotenv;

use dotenv::dotenv;
use std::env;

use actix_cors::Cors;
use actix_web::{get, guard, middleware, route, web, App, HttpResponse, HttpServer, Responder};
// use actix_web_lab::respond::Html;

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig},
    EmptySubscription, Schema,
};
use async_graphql_actix_web::{GraphQLRequest, GraphQLResponse};

use config::mongo::MongoDB;

use schemas::schema::create_schema;

use handler::mutation_handler::Mutation;
use handler::query_handler::Query;


// use juniper::http::{graphiql::graphiql_source, GraphQLRequest};

mod config;
mod handler;
mod models;
mod routes;
mod schemas;

// use crate::schemas::schema::{create_schema, Schema};

#[get("/graphiql")]
async fn graphql_playground() -> impl Responder {
    Html(graphiql_source("/graphql", None))
}

#[route("/graphql", method = "GET", method = "POST")]
async fn graphql(st: web::Data<Schema>, data: web::Json<GraphQLRequest>) -> impl Responder {
    let user = data.execute(&st, &()).await;
    HttpResponse::Ok().json(user)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let schema = std::sync::Arc::new(create_schema());

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    log::info!("Starting server at http://127.0.0.1:{}", port);
    log::info!("Playground running at http://127.0.0.1:{}/graphiql", port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(schema.clone()))
            .service(graphql)
            .service(graphql_playground)
            .service(routes::ping::ping)
            .wrap(Cors::permissive())
            .wrap(middleware::Logger::default())
    })
    .bind(("127.0.0.1", port.parse().expect("Can't parse port")))?
    .run()
    .await
}

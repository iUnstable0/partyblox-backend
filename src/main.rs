// extern crate proc_macro;

use std::env;

use actix_cors::Cors;
use actix_web::{
    get, guard, middleware, route,
    web::{self, Data},
    App, HttpRequest, HttpResponse, HttpServer, Responder,
};

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig},
    EmptySubscription, Schema,
};
use async_graphql_actix_web::{GraphQL, GraphQLRequest, GraphQLResponse};
// use auth_macro::require_auth;

mod auth_middleware;
mod db;
mod errors;
mod graphql;
mod jwt;
mod routes;

use auth_middleware::{init_auth_data, AuthData, AuthMiddleware};
use db::mongo::MongoDB;
use errors::ServiceError;
use graphql::{mutation::Mutation, query::Query};
use jwt::model::UserToken;

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

async fn gql(
    schema: Data<AppSchema>,
    req: GraphQLRequest,
    auth_data: AuthData,
) -> GraphQLResponse {
    let mut request = req.into_inner();
    request = request.data(auth_data);

    schema.execute(request).await.into()
    // schema.execute(req.into_inner()).await.into()
}

async fn gqli() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(playground_source(GraphQLPlaygroundConfig::new("/gql")))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let db = MongoDB::init().await;
    let schema_data = Schema::build(Query, Mutation, EmptySubscription)
        .data(db)
        .finish();

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    log::info!("Starting server at http://127.0.0.1:{}", port);
    log::info!("Playground running at http://127.0.0.1:{}/gqli", port);

    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(schema_data.clone()))
            .wrap(AuthMiddleware)
            // .service(web::resource("/gql").guard(guard::Post()).to(gql))
            .service(web::resource("/gql").guard(guard::Post()).to(|req: HttpRequest, schema: Data<AppSchema>| async move {
                let auth_data = req.extensions().get::<AuthData>().cloned().unwrap_or_default();
                gql(schema, GraphQLRequest(req.into_innter()), auth_data).await
            }
            .service(web::resource("/gqli").guard(guard::Get()).to(gqli))
            .service(routes::ping::ping)
            .wrap(Cors::permissive())
        // .wrap(middleware::Logger::default())
    })
    .bind(("127.0.0.1", port.parse().expect("Can't parse port")))?
    .run()
    .await
}

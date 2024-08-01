use std::{env, io::Result};

use actix_cors::Cors;
use actix_web::{
    guard,
    web::{self, Data},
    App, HttpMessage, HttpRequest, HttpResponse, HttpServer,
};

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig},
    EmptySubscription, Schema,
};
use async_graphql_actix_web::{GraphQLRequest, GraphQLResponse};

mod auth_middleware;
mod db;
mod errors;
mod graphql;
mod jwt;
mod regex;
mod routes;

use auth_middleware::{AuthData, AuthMiddleware};
use db::mongo::MongoDB;
use graphql::{mutation::Mutation, query::Query};

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

async fn gql(
    schema: Data<AppSchema>,
    req: GraphQLRequest,
    http_req: HttpRequest,
    // auth_data: AuthData,
) -> GraphQLResponse {
    let auth_data = http_req
        .extensions()
        .get::<AuthData>()
        .cloned()
        .unwrap_or_default();

    schema
        .execute(req.into_inner().data(auth_data))
        .await
        .into()
}

async fn gqli() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(playground_source(GraphQLPlaygroundConfig::new("/gql")))
}

fn main() -> Result<()> {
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

    actix_web::rt::System::new().block_on(async {
        let db = MongoDB::init().await;
        let schema_data = Schema::build(Query, Mutation, EmptySubscription)
            .data(db)
            .finish();

        log::info!("Starting server at http://127.0.0.1:{}", port);
        log::info!("Playground running at http://127.0.0.1:{}/gqli", port);

        HttpServer::new(move || {
            App::new()
                .app_data(Data::new(schema_data.clone()))
                .wrap(sentry_actix::Sentry::new())
                .wrap(AuthMiddleware)
                .service(web::resource("/gql").guard(guard::Post()).to(gql))
                .service(web::resource("/gqli").guard(guard::Get()).to(gqli))
                .service(routes::ping::ping)
                .wrap(Cors::permissive())
            // .wrap(middleware::Logger::default())
        })
        .bind(("127.0.0.1", port.parse().expect("Can't parse port")))?
        .run()
        .await
    })?;

    Ok(())
}

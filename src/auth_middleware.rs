//  ________________________________________ 
// / This middleware performs the following \
// | tasks:                                 |
// |                                        |
// | 1. Checks for the presence of an       |
// | Authorization header in the request.   |
// |                                        |
// | 2. If the header is present, it        |
// | attempts to decode the token.          |
// |                                        |
// | 3. If the token is successfully        |
// | decoded, it inserts the decoded user   |
// | data into the request extensions.      |
// |                                        |
// | Note: This middleware only checks and  |
// | decodes the token. It does not         |
// | guarantee authentication.              |
// |                                        |
// | Further verification using a database  |
// | connection is required to ensure the   |
// \ token's validity.                      /
//  ---------------------------------------- 
//         \   ^__^
//          \  (oo)\_______
//             (__)\       )\/\
//                 ||----w |
//                 ||     ||

use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    http::header,
    Error, HttpMessage,
};
use futures::future::{ok, Ready};

use crate::jwt::{manager::decode_token, model::Claims, model::UserToken};

pub struct AuthMiddleware;

#[derive(Debug, Clone)]
pub struct AuthData {
    pub authorization: bool,
    pub data: Option<UserToken>,
}

impl Default for AuthData {
    fn default() -> Self {
        AuthData {
            authorization: false,
            data: None,
        }
    }
}

// pub fn init_auth_data() -> AuthData {
//     AuthData::default()
// }

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareTransform<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(AuthMiddlewareTransform { service })
    }
}

pub struct AuthMiddlewareTransform<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareTransform<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = S::Future;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let token = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| {
                if value.starts_with("Bearer ") {
                    Some(value[7..].to_string())
                } else {
                    None
                }
            });

        let auth_data = match token {
            Some(token) => match decode_token(&token) {
                Ok(claims) => match claims {
                    Claims::User(user_claims) => AuthData {
                        authorization: true,
                        data: Some(user_claims.payload),
                    },
                    _ => AuthData::default(),
                },
                Err(_) => AuthData::default(),
            },
            None => AuthData::default(),
        };

        req.extensions_mut().insert(auth_data);

        self.service.call(req)
    }
}

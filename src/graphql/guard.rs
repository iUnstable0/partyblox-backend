//  _______________________________________
// / This defines the async_graphql guard  \
// | type that you can use to declare a    |
// | resolver as guarded.                  |
// |                                       |
// | Requests will go through the custom   |
// | logic defined below before getting to |
// \ the guarded resolver.                 /
//  ---------------------------------------
//         \   ^__^
//          \  (oo)\_______
//             (__)\       )\/\
//                 ||----w |
//                 ||     ||

use async_graphql::{Context, Error, Guard, Result};

use crate::auth_middleware::AuthData;
use crate::db::mongo::MongoDB;
use crate::errors::ServiceError;

pub struct RequireAuth;

// RequireAuth Guard:
//
// It checks if the middleware has set the authorization flag to true.
// (Which means that the Authorization header is not only present but also valid.)
//
// It then checks if the user's token is suspended.
// Then if the user's session and password session match the ones stored in the database.
//
// If any of these checks fail, it returns an Unauthorized error.
impl Guard for RequireAuth {
    async fn check(&self, ctx: &Context<'_>) -> Result<(), Error> {
        let auth_data = &ctx.data_unchecked::<AuthData>();

        if !auth_data.authorization {
            return Err(ServiceError::Unauthorized.into());
        }

        let db = &ctx.data_unchecked::<MongoDB>();

        let claims = match &auth_data.data {
            Some(data) => data,
            None => return Err(ServiceError::Unauthorized.into()),
        };

        let suspended = db.token_is_suspended(claims._id.clone()).await?;

        if suspended {
            return Err(ServiceError::Unauthorized.into());
        }

        match db.user_get_info(claims._id.clone()).await {
            Ok(Some(user_info)) => {
                if claims.session == user_info.session
                    && claims.password_session == user_info.password_session
                {
                    Ok(())
                } else {
                    Err(ServiceError::Unauthorized.into())
                }
            }
            Ok(_) => Err(ServiceError::Unauthorized.into()),
            Err(e) => Err(e.into()),
        }
    }
}

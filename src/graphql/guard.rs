
use async_graphql::{Result, Error, Guard, Context};

use crate::errors::{ServiceResult, ServiceError};
use crate::auth_middleware::AuthData;
use crate::db::mongo::MongoDB;

pub struct RequireAuth;

// #[async_trait::async_trait]
impl Guard for RequireAuth {
    async fn check(&self, ctx: &Context<'_>) -> Result<(), Error> {
        let auth_data = &ctx.data_unchecked::<AuthData>();

        if !auth_data.authenticated {
            return Err(ServiceError::Unauthorized.into());
        }

        let db = &ctx.data_unchecked::<MongoDB>();

        match &auth_data.data {
            Some(data) => {
                let user_info = db.user_get_info(data._id.clone()).await;

                match user_info {
                    Ok(user_info) => {
                        if data.session == user_info.session && data.password_session == user_info.password_session {
                            Ok(())
                        } else {
                            Err(ServiceError::Unauthorized.into())
                        }
                    }
                    Err(e) => Err(e.into()),
                }
            }
            None => Err(ServiceError::Unauthorized.into()),
        }
    }
}
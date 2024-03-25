use mongodb::error::Error as MongoError;

use crate::db::models::user::UserModel;
use crate::db::mongo::MongoDB;

use crate::graphql::handler::user::query::user::User;

pub async fn invoke(ctx: &MongoDB, new_user: UserModel) -> Result<User, MongoError> {
    // let new_doc = UserModel {
    //     _id: None,
    //     email: new_user.email.clone(),
    //     username: new_user.username.clone(),
    //     password: new_user.password.clone(),
    //     session: new_user.session.clone(),
    //     password_session: new_user.password_session.clone(),
    //     tier: new_user.tier,
    //     created_at: new_user.created_at,
    // };

    match MongoDB::collection::<UserModel>(ctx, "users")
        .await
        .insert_one(&new_user, None)
        .await
    {
        Ok(data) => Ok(User {
            _id: data.inserted_id.as_object_id().unwrap().to_hex(),
            
            email: new_user.email,
            username: new_user.username,
            
            robux: new_user.robux,
            tix: new_user.tix,
            
            tier: new_user.tier,
            
            email_verified: new_user.email_verified,
            
            email_code_enabled: new_user.email_code_enabled,
            authenticator_app_enabled: new_user.authenticator_app_enabled,
            
            created_at: new_user.created_at.to_rfc3339(),
            
            session: new_user.session,
            password_session: new_user.password_session,
        }),
        Err(e) => Err(e),
    }
}

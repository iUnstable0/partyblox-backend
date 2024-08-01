use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;
use validator::{Validate, ValidationErrorsKind};

use crate::db::models::user::{PrivateCreateUser, UserModel};
use crate::db::mongo::MongoDB;

use crate::graphql::handler::user::schema::User;

use crate::errors::extract_mongo_error;

pub async fn invoke(ctx: &MongoDB, input: PrivateCreateUser) -> Result<User, String> {
    match input.validate() {
        Ok(_) => (),
        Err(e) => {
            let mut error_messages: Vec<String> = Vec::new();

            for (_, error) in e.errors() {
                match error {
                    ValidationErrorsKind::Field(validation_errors) => {
                        for validation_error in validation_errors {
                            match &validation_error.message {
                                Some(message) => {
                                    error_messages.push(format!("BadRequest: {}", message))
                                }
                                None => (),
                            }
                        }
                    }
                    _ => (),
                }
            }

            return Err(error_messages[0].clone());

            // return Err(ServiceError::BadRequest(error_messages[0].clone()));
        }
    };

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    // let password_hash = argon2
    //     .hash_password(input.password.as_bytes(), &salt)?
    //     .to_string();

    let password_hash = match argon2.hash_password(input.password.as_bytes(), &salt) {
        Ok(hash) => hash.to_string(),
        Err(e) => return Err(e.to_string()),
    };

    let new_user = UserModel {
        _id: None,

        email: input.email,
        username: input.username,

        partybux: input.partybux,

        tier: input.tier,

        email_verified: input.email_verified,

        email_code_enabled: input.email_code_enabled,
        authenticator_app_enabled: false,
        created_at: OffsetDateTime::now_utc(),

        key_used: input.key_used,

        session: Uuid::new_v4().to_string(),
        password_session: Uuid::new_v4().to_string(),

        password: password_hash,
        authenticator_app_secret: None,
        refresh_tokens: vec![],
    };

    match MongoDB::collection::<UserModel>(&ctx, "users")
        .await
        .insert_one(&new_user, None)
        .await
    {
        Ok(data) => Ok(User {
            _id: data.inserted_id.as_object_id().unwrap().to_hex(),

            email: new_user.email,
            username: new_user.username,

            partybux: new_user.partybux,

            tier: new_user.tier,

            email_verified: new_user.email_verified,

            email_code_enabled: new_user.email_code_enabled,
            authenticator_app_enabled: new_user.authenticator_app_enabled,

            created_at: new_user.created_at.format(&Rfc3339).unwrap(),

            session: new_user.session,
            password_session: new_user.password_session,
        }),
        Err(e) if extract_mongo_error(&e).map_or(false, |(code, _)| code == 11000) => {
            // return Err(ServiceError::BadRequest(
            //     "Email/username already taken".to_string(),
            // ))
            return Err("BadRequest: Field email/username/key_used conflicts".to_string());
        }
        Err(e) => return Err("Unknown error".to_string()),
    }
}

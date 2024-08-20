use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use std::{clone, ptr::hash};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use uuid::Uuid;
use validator::{Validate, ValidationErrorsKind};

use crate::db::models::user::{PrivateCreateUser, UserModel};
use crate::db::mongo::MongoDB;

use crate::errors::{extract_mongo_error, extract_validation_error};

use crate::graphql::handler::user::schema::User;

pub async fn invoke(ctx: &MongoDB, input: PrivateCreateUser) -> Result<User, String> {
    // let res = input.validate();
    //

    input.validate().map_err(|e| extract_validation_error(e))?;

    // input.validate().map_err(|e| {
    //     let mut error_messages: Vec<String> = Vec::new();

    //     for (_, error) in e.errors() {
    //         match error {
    //             ValidationErrorsKind::Field(validation_errors) => {
    //                 for validation_error in validation_errors {
    //                     let code = &validation_error.code;

    //                     error_messages.push(format!("BadRequest: {}", translate_error(code)));
    //                 }
    //             }
    //             _ => (),
    //         }
    //     }

    //     error_messages[0].clone()
    // })?;

    // input.validate().map_err(|e| {
    //     println!("theres an err!");

    //     for (_, error) in e.into_errors() {
    //         println!("{:?}", error)
    //     }

    //     // let mut error_messages: Vec<String> = Vec::new();

    //     // for (_, error) in e.errors() {
    //     //     match error {
    //     //         ValidationErrorsKind::Field(validation_errors) => {
    //     //             for validation_error in validation_errors {
    //     //                 if let Some(message) = &validation_error.message {
    //     //                     error_messages.push(format!("BadRequest: {}", message))
    //     //                 }
    //     //             }
    //     //         }
    //     //         _ => (),
    //     //     }
    //     // }

    //     // error_messages[0].clone()
    // });

    todo!()

    // let salt = SaltString::generate(&mut OsRng);
    // let argon2 = Argon2::default();

    // // let password_hash = argon2
    // //     .hash_password(input.password.as_bytes(), &salt)?
    // //     .to_string();

    // let password_hash = argon2
    //     .hash_password(input.password.as_bytes(), &salt)
    //     .map(|hash| hash.to_string())
    //     .map_err(|e| e.to_string())?;

    // let new_user = UserModel {
    //     _id: None,

    //     email: input.email,
    //     username: input.username,

    //     partybux: input.partybux,

    //     tier: input.tier,

    //     email_verified: input.email_verified,

    //     // Ability to skip email verification
    //     email_code_enabled: input.email_code_enabled,

    //     // Cant do the same here cuz yk what i mean lol
    //     authenticator_app_enabled: false,

    //     created_at: OffsetDateTime::now_utc(),

    //     key_used: input.key_used,

    //     session: Uuid::new_v4().to_string(),
    //     password_session: Uuid::new_v4().to_string(),

    //     refresh_tokens: vec![],

    //     password: password_hash,
    //     authenticator_app_secret: None,
    // };

    // match MongoDB::collection::<UserModel>(&ctx, "users")
    //     .await
    //     .insert_one(&new_user, None)
    //     .await
    // {
    //     Ok(data) => Ok(User {
    //         _id: data.inserted_id.as_object_id().unwrap().to_hex(),

    //         email: new_user.email,
    //         username: new_user.username,

    //         partybux: new_user.partybux,

    //         tier: new_user.tier,

    //         email_verified: new_user.email_verified,

    //         email_code_enabled: new_user.email_code_enabled,
    //         authenticator_app_enabled: new_user.authenticator_app_enabled,

    //         created_at: new_user.created_at.format(&Rfc3339).unwrap(),

    //         session: new_user.session,
    //         password_session: new_user.password_session,
    //     }),
    //     Err(e) if extract_mongo_error(&e).map_or(false, |(code, _)| code == 11000) => {
    //         // return Err(ServiceError::BadRequest(
    //         //     "Email/username already taken".to_string(),
    //         // ))
    //         return Err("BadRequest: Field email/username/key_used conflicts".to_string());
    //     }
    //     Err(e) => return Err("Unknown error".to_string()),
    // }
}

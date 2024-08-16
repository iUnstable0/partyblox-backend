use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

use super::index_creator::IndexCreator;
use mongodb::{
    bson::{doc, oid::ObjectId},
    options::IndexOptions,
    IndexModel,
};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::graphql::handler::user::schema::User;

use crate::regex::{
    PASSWORD_LOWERCASE, PASSWORD_NUMBER, PASSWORD_SPACES, PASSWORD_SPECIAL, PASSWORD_UPPERCASE,
    USERNAME_ALLOWED_CHARACTERS, USERNAME_UNDERSCORE_LIMIT, USERNAME_UNDERSCORE_PLACEMENT,
};

impl UserModel {
    // Sanitize = remove data that's not supposed to be shown to the front user
    // Basically just reconstructing with only necessary fields
    pub fn sanitize(&self) -> User {
        User {
            _id: self
                ._id
                .as_ref()
                .map_or(String::from("None"), |id| id.to_hex()),

            email: self.email.clone(),
            username: self.username.clone(),

            partybux: self.partybux,

            tier: self.tier,

            email_verified: self.email_verified,

            email_code_enabled: self.email_code_enabled,
            authenticator_app_enabled: self.authenticator_app_enabled,

            created_at: self.created_at.format(&Rfc3339).unwrap(),

            session: self.session.clone(),
            password_session: self.password_session.clone(),
        }
    }

    pub fn get_indexes() -> Vec<IndexModel> {
        let options = IndexOptions::builder().unique(true).build();

        vec![
            IndexModel::builder()
                .keys(doc! { "email": 1 })
                .options(options.clone())
                .build(),
            IndexModel::builder()
                .keys(doc! { "username": 1 })
                .options(options.clone())
                .build(),
            IndexModel::builder()
                .keys(doc! { "key_used": 1 })
                .options(options.clone())
                .build(),
        ]
    }
}

// Private create user struct for system use that admins can override some fields
#[derive(Debug, Validate, Deserialize)]
pub struct PrivateCreateUser {
    #[validate(email(message = "Invalid email"))]
    pub email: String,

    #[validate(
        length(
            min = 3,
            max = 20,
            message = "Username must be between 3 and 20 characters"
        ),
        regex(
            path = "USERNAME_ALLOWED_CHARACTERS",
            message = "Username must only contain alphanumeric characters and underscores"
        ),
        regex(
            path = "USERNAME_UNDERSCORE_LIMIT",
            message = "Username must contain no more than 1 underscore"
        ),
        regex(
            path = "USERNAME_UNDERSCORE_PLACEMENT",
            message = "Username must not start or end with an underscore"
        )
    )]
    pub username: String,

    pub partybux: u64,

    pub tier: u8,

    pub email_verified: bool,

    pub email_code_enabled: bool,

    pub key_used: String,

    #[validate(
        length(
            min = 8,
            max = 200,
            message = "Password must be between 8 and 200 characters"
        ),
        regex(path = "PASSWORD_SPACES", message = "Password must not contain spaces"),
        regex(
            path = "PASSWORD_UPPERCASE",
            message = "Password must contain at least one uppercase letter"
        ),
        regex(
            path = "PASSWORD_LOWERCASE",
            message = "Password must contain at least one lowercase letter"
        ),
        regex(
            path = "PASSWORD_NUMBER",
            message = "Password must contain at least one number"
        ),
        regex(
            path = "PASSWORD_SPECIAL",
            message = "Password must contain at least one special character"
        )
    )]
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _id: Option<ObjectId>,

    pub email: String,
    pub username: String,

    pub partybux: u64,

    pub tier: u8,

    pub email_verified: bool,

    pub email_code_enabled: bool,
    pub authenticator_app_enabled: bool,

    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,

    pub key_used: String,

    pub session: String,
    pub password_session: String,

    pub refresh_tokens: Vec<String>,

    pub password: String,
    pub authenticator_app_secret: Option<String>,
}

impl_index_creator!(UserModel);

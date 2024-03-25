use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use mongodb::{
    bson::{doc, oid::ObjectId, serde_helpers::chrono_datetime_as_bson_datetime},
    options::IndexOptions,
    IndexModel,
};

use crate::db::models::index_creator::IndexCreator;

use crate::graphql::handler::user::query::user::User;

impl UserModel {
    pub fn sanitize(&self) -> User {
        User {
            _id: self
                ._id
                .as_ref()
                .map_or(String::from("None"), |id| id.to_hex()),

            email: self.email.clone(),
            username: self.username.clone(),

            robux: self.robux,
            tix: self.tix,

            tier: self.tier,

            email_verified: self.email_verified,

            email_code_enabled: self.email_code_enabled,
            authenticator_app_enabled: self.authenticator_app_enabled,

            created_at: self.created_at.to_rfc3339(),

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
        ]
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _id: Option<ObjectId>,

    pub email: String,
    pub username: String,

    pub robux: u64,
    pub tix: u64,

    pub tier: u8,

    pub email_verified: bool,

    pub email_code_enabled: bool,
    pub authenticator_app_enabled: bool,

    #[serde(with = "chrono_datetime_as_bson_datetime")]
    pub created_at: DateTime<Utc>,

    pub session: String,
    pub password_session: String,

    pub password: String,
    pub authenticator_app_secret: Option<String>,
}

impl_index_creator!(UserModel);

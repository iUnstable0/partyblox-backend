use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use mongodb::bson::oid::ObjectId;
use mongodb::bson::serde_helpers::chrono_datetime_as_bson_datetime;

use crate::schemas::schema::User;

impl UserModel {
    pub fn to_user(&self) -> User {
        User {
            _id: self
                ._id
                .as_ref()
                .map_or(String::from("None"), |id| id.to_hex()),
            username: self.username.clone(),
            tier: self.tier,
            created_at: self.created_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _id: Option<ObjectId>,

    pub username: String,
    pub password: String,
    pub session: String,
    pub password_session: String,
    pub tier: i8,

    #[serde(with = "chrono_datetime_as_bson_datetime")]
    pub created_at: DateTime<Utc>,
}

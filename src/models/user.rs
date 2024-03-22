use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use mongodb::{
    bson::{doc, oid::ObjectId, serde_helpers::chrono_datetime_as_bson_datetime},
    options::IndexOptions,
    Collection, IndexModel,
};

use crate::models::index_creator::IndexCreator;

use crate::graphql::schemas::schema::User;

impl UserModel {
    pub fn sanitize(&self) -> User {
        User {
            _id: self
                ._id
                .as_ref()
                .map_or(String::from("None"), |id| id.to_hex()),
            email: self.email.clone(),
            username: self.username.clone(),
            session: self.session.clone(),
            password_session: self.password_session.clone(),
            tier: self.tier,
            created_at: self.created_at.to_rfc3339(),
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
    pub password: String,
    pub session: String,
    pub password_session: String,
    pub tier: i8,

    #[serde(with = "chrono_datetime_as_bson_datetime")]
    pub created_at: DateTime<Utc>,
}

impl IndexCreator for UserModel {
    async fn create_indexes(collection: &Collection<Self>)
    where
        Self: Sync + Send + Unpin + Sized + 'static,
    {
        let indexes = Self::get_indexes();

        for index in indexes {
            collection.create_index(index, None).await.unwrap();
        }
    }
}

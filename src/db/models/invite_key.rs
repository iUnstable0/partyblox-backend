use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use mongodb::{
    bson::{doc, oid::ObjectId, serde_helpers::chrono_datetime_as_bson_datetime},
    options::IndexOptions,
    IndexModel,
};

use crate::db::models::index_creator::IndexCreator;

impl InviteKeyModel {
    pub fn get_indexes() -> Vec<IndexModel> {
        let options = IndexOptions::builder().unique(true).build();

        vec![IndexModel::builder()
            .keys(doc! {
                "key": 1
            })
            .options(options)
            .build()]
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InviteKeyModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _id: Option<ObjectId>,

    pub key: String,
    pub used: bool,

    #[serde(with = "chrono_datetime_as_bson_datetime")]
    pub created_at: DateTime<Utc>,

    pub created_by: String,
}

impl_index_creator!(InviteKeyModel);

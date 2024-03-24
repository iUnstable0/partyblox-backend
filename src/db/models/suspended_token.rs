use serde::{Deserialize, Serialize};

use mongodb::{
    bson::{doc, oid::ObjectId},
    options::IndexOptions,
    IndexModel,
};

use crate::db::models::index_creator::IndexCreator;

impl SuspendedTokenModel {
    pub fn get_indexes() -> Vec<IndexModel> {
        let options = IndexOptions::builder().unique(true).build();

        vec![IndexModel::builder()
            .keys(doc! { "token": 1 })
            .options(options)
            .build()]
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SuspendedTokenModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _id: Option<ObjectId>,

    pub token: String,
}

impl_index_creator!(SuspendedTokenModel);

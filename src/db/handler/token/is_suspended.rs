use mongodb::{bson::doc, error::Error as MongoError};

use crate::db::models::suspended_token::SuspendedTokenModel;
use crate::db::mongo::MongoDB;

pub async fn invoke(ctx: &MongoDB, token: &String) -> Result<bool, MongoError> {
    let filter = doc! {
        "token": token
    };

    match MongoDB::collection::<SuspendedTokenModel>(&ctx, "suspended_tokens")
        .await
        .find_one(filter, None)
        .await
    {
        Ok(data) => match data {
            Some(_) => Ok(true),
            None => Ok(false),
        },
        Err(e) => Err(e),
    }
}

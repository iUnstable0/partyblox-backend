use mongodb::{bson::doc, error::Error as MongoError};

use crate::db::models::user::UserModel;
use crate::db::mongo::MongoDB;

pub async fn invoke(ctx: &MongoDB, username: &String) -> Result<bool, MongoError> {
    let filter = doc! { "username": username };

    match MongoDB::collection::<UserModel>(&ctx, "users")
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

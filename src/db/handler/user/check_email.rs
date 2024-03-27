use mongodb::{bson::doc, error::Error as MongoError};

use crate::db::models::user::UserModel;
use crate::db::mongo::MongoDB;

pub async fn invoke(ctx: &MongoDB, email: &String) -> Result<bool, MongoError> {
    let filter = doc! { "email": email };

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

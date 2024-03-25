use mongodb::{
    bson::{doc, oid::ObjectId},
    error::Error as MongoError,
};

use crate::db::models::user::UserModel;
use crate::db::mongo::MongoDB;

use crate::graphql::handler::user::query::user::User;

pub async fn invoke(ctx: &MongoDB, id: String) -> Result<Option<User>, MongoError> {
    let filter = doc! {
        "_id": ObjectId::parse_str(id).unwrap()
    };

    match MongoDB::collection::<UserModel>(ctx, "users")
        .await
        .find_one(filter, None)
        .await
    {
        Ok(data) => match data {
            Some(_) => Ok(data.unwrap().sanitize().into()),
            None => Ok(None),
        },
        Err(e) => Err(e),
    }
}

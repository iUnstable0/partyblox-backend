use mongodb::error::Error as MongoError;

use crate::db::models::suspended_token::SuspendedTokenModel;
use crate::db::mongo::MongoDB;

pub async fn invoke(ctx: &MongoDB, token: &String) -> Result<(), MongoError> {
    let new_doc = SuspendedTokenModel {
        _id: None,
        token: token.clone(),
    };

    MongoDB::collection::<SuspendedTokenModel>(ctx, "suspended_tokens")
        .await
        .insert_one(new_doc, None)
        .await
        .expect("Error inserting new suspended token");

    Ok(())
}

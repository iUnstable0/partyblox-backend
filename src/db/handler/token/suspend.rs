use mongodb::error::Error as MongoError;

use crate::db::models::suspended_token::SuspendedTokenModel;
use crate::db::mongo::MongoDB;

pub async fn invoke(
    ctx: &MongoDB,
    new_suspended_token: SuspendedTokenModel,
) -> Result<(), MongoError> {
    match MongoDB::collection::<SuspendedTokenModel>(&ctx, "suspended_tokens")
        .await
        .insert_one(new_suspended_token, None)
        .await
    {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

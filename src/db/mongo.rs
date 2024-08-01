//  _________________________________________
// / Purely for setting up the MongoDB       \
// | connection and handling CRUD operations |
// |                                         |
// | Do not add any other logic here such as |
// \ authentication.                         /
//  -----------------------------------------
//         \   ^__^
//          \  (oo)\_______
//             (__)\       )\/\
//                 ||----w |
//                 ||     ||

use std::env;

use mongodb::{error::Error as MongoError, Client, Collection, Database};

use crate::db::models::{
    index_creator::IndexCreator, suspended_token::SuspendedTokenModel, user::PrivateCreateUser,
};

use crate::graphql::handler::user::schema::User;

use crate::db::handler::{token, user};
use crate::errors::ServiceResult;

#[derive(Debug)]
pub struct MongoDB {
    db: Database,
}

impl MongoDB {
    pub async fn init() -> Self {
        dotenvy::dotenv().ok();

        let uri = match env::var("MONGODB_CONNECTION_STRING") {
            Ok(v) => v.to_string(),
            Err(_) => "Error getting MONGODB_CONNECTION_STRING".to_string(),
        };

        let client = Client::with_uri_str(uri)
            .await
            .expect("Error connecting to MongoDB");

        let db = client.database(
            &env::var("MONGODB_DATABASE")
                .expect("MONGODB_DATABASE not set"),
        );

        MongoDB { db }
    }

    pub async fn collection<T>(data_source: &Self, name: &str) -> Collection<T>
    where
        T: Sync + Send + Unpin + IndexCreator + Sized + 'static,
    {
        let collection = data_source.db.collection(name);

        T::create_indexes(&collection).await;
        collection
    }

    // User
    
    pub async fn user_create(&self, input: PrivateCreateUser) -> Result<User, String> {
        user::create::invoke(self, input).await
    }

    pub async fn user_get_info(&self, id: &String) -> Result<Option<User>, MongoError> {
        user::get_info::invoke(self, id).await
    }

    // Token

    pub async fn token_suspend(
        &self,
        new_suspended_token: SuspendedTokenModel,
    ) -> Result<(), MongoError> {
        token::suspend::invoke(self, new_suspended_token).await
    }

    pub async fn token_is_suspended(&self, token: &String) -> Result<bool, MongoError> {
        token::is_suspended::invoke(self, token).await
    }
}

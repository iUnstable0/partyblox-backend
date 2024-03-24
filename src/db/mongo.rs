//  ________________________________________
// / Purely for setting up the MongoDB      \
// | connection and handling CRUD           |
// | operations                             |
// |                                        |
// | Do not add any other logic             |
// | here such as validation, verification, |
// \ authentication, etc.                   /
//  ----------------------------------------
//         \   ^__^
//          \  (oo)\_______
//             (__)\       )\/\
//                 ||----w |
//                 ||     ||

use std::env;

use mongodb::{
    bson::{doc, oid::ObjectId},
    error::Error as MongoError,
    Client, Collection, Database,
};

use crate::db::models::{
    index_creator::IndexCreator, suspended_token::SuspendedTokenModel, user::UserModel,
};

use crate::graphql::handler::user::query::get_user_info::User;

use crate::db::handler::{
    user, token
};

pub struct MongoDB {
    db: Database,
}

impl MongoDB {
    pub async fn init() -> Self {
        dotenv::dotenv().ok();

        let uri = match env::var("MONGODB_CONNECTION_STRING") {
            Ok(v) => v.to_string(),
            Err(_) => "Error getting MONGODB_CONNECTION_STRING".to_string(),
        };

        let client = Client::with_uri_str(uri)
            .await
            .expect("Error connecting to MongoDB");

        let db = client.database("partyblox");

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

    pub async fn user_create(&self, new_user: UserModel) -> Result<User, MongoError> {
        user::create::invoke(self, new_user).await
    }

    pub async fn user_get_info(&self, id: &String) -> Result<User, MongoError> {
        user::get_info::invoke(self, id).await
    }

    // Token
    
    pub async fn token_suspend(&self, token: &String) -> Result<(), MongoError> {
        token::suspend::invoke(self, token).await
    }
}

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

use dotenv::dotenv;
use futures::TryStreamExt;
use std::{env, io::Error};

use mongodb::{
    bson::{doc, oid::ObjectId},
    Client, Collection, Database,
};

use crate::models::index_creator::IndexCreator;

use crate::models::suspended_token::SuspendedTokenModel;
use crate::models::user::UserModel;

use crate::schemas::schema::User;

pub struct MongoDB {
    db: Database,
}

impl MongoDB {
    pub async fn init() -> Self {
        dotenv().ok();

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

    async fn collection<T>(data_source: &Self, name: &str) -> Collection<T>
    where
        T: Sync + Send + Unpin + IndexCreator + Sized + 'static,
    {
        let collection = data_source.db.collection(name);

        T::create_indexes(&collection).await;
        collection
    }

    pub async fn register(&self, new_user: UserModel) -> Result<User, Error> {
        let new_doc = UserModel {
            _id: None,
            email: new_user.email.clone(),
            username: new_user.username.clone(),
            password: new_user.password.clone(),
            session: new_user.session.clone(),
            password_session: new_user.password_session.clone(),
            tier: new_user.tier,
            created_at: new_user.created_at,
        };

        let data = MongoDB::collection::<UserModel>(self, "users")
            .await
            .insert_one(new_doc, None)
            .await
            .expect("Error inserting new user");

        Ok(User {
            _id: data.inserted_id.as_object_id().unwrap().to_hex(),
            email: new_user.email.clone(),
            username: new_user.username.clone(),
            tier: new_user.tier,
            created_at: new_user.created_at.to_rfc3339(),
        })
    }

    pub async fn suspend_token(
        &self,
        new_suspended_token: SuspendedTokenModel,
    ) -> Result<(), Error> {
        let new_doc = SuspendedTokenModel {
            _id: None,
            token: new_suspended_token.token,
        };

        MongoDB::collection::<SuspendedTokenModel>(self, "suspended_tokens")
            .await
            .insert_one(new_doc, None)
            .await
            .expect("Error inserting new suspended token");

        Ok(())
    }

    pub async fn get_users(&self) -> Result<Vec<User>, Error> {
        let col = MongoDB::collection::<UserModel>(self, "users").await;
        let mut cursors = col
            .find(None, None)
            .await
            .expect("Error getting users from database");
        let mut users: Vec<User> = Vec::new();
        while let Some(user) = cursors
            .try_next()
            .await
            .expect("Error mapping through cursor")
        {
            users.push(user.sanitize());
        }

        Ok(users)
    }
}

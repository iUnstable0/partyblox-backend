use dotenv::dotenv;
use futures::TryStreamExt;
use std::{env, io::Error};

use mongodb::{
    bson::{doc, oid::ObjectId},
    Client, Collection, Database,
};

// use async_graphql::{Context, FieldResult};

use crate::models::user_model::UserModel;
use crate::schemas::schema::{NewUser, User};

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

    fn collection<T>(data_source: &Self, name: &str) -> Collection<T> {
        data_source.db.collection(name)
    }

    pub async fn register(&self, new_user: UserModel) -> Result<User, Error> {
        let new_doc = UserModel {
            _id: None,
            username: new_user.username.clone(),
            password: new_user.password.clone(),
            session: new_user.session.clone(),
            password_session: new_user.password_session.clone(),
            tier: new_user.tier,
            created_at: new_user.created_at,
        };

        let col = MongoDB::collection::<UserModel>(self, "users");
        let data = col
            .insert_one(new_doc, None)
            .await
            .expect("Error inserting new user");

        Ok(User {
            _id: data.inserted_id.as_object_id().unwrap().to_hex(),
            username: new_user.username.clone(),
            tier: new_user.tier,
            created_at: new_user.created_at.to_rfc3339(),
        })
    }

    pub async fn get_users(&self) -> Result<Vec<User>, Error> {
        let col = MongoDB::collection::<UserModel>(self, "users");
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
            users.push(user.to_user());
        }

        Ok(users)
    }
}

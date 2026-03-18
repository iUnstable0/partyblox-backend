use mongodb::Collection;

pub trait IndexCreator {
    async fn create_indexes(collection: &Collection<Self>)
    where
        Self: Sync + Send + Unpin + Sized + 'static;
}

#[macro_export]
macro_rules! impl_index_creator {
    ($type:ty) => {
        impl IndexCreator for $type {
            async fn create_indexes(collection: &mongodb::Collection<Self>)
            where
                Self: Sync + Send + Unpin + Sized + 'static,
            {
                let indexes = Self::get_indexes();

                for index in indexes {
                    collection.create_index(index, None).await.unwrap();
                }
            }
        }
    };
}

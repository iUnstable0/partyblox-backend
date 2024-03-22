use mongodb::Collection;
use futures::stream::StreamExt;

pub trait IndexCreator {
    async fn create_indexes(collection: &Collection<Self>)
    where
        Self: Sync + Send + Unpin + Sized + 'static;
}

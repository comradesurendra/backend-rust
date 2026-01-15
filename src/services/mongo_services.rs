use mongodb::{Database, bson};
use crate::errors::AppError;
use futures::TryStreamExt;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str
) -> Result<Vec<bson::Document>, AppError> {
    let collection: mongodb::Collection<bson::Document> = db.collection(collection_name);
    let cursor = collection.find(None, None)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    let results: Vec<_> = cursor
        .try_collect()
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(results)
}

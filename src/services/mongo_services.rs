use crate::errors::AppError;
use futures::TryStreamExt;
use mongodb::{
    bson::{doc, Document},
    Database,
};

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
) -> Result<Vec<Document>, AppError> {
    let collection = db.collection::<Document>(collection_name);
    let cursor = collection
        .find(None, None)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    let results: Vec<_> = cursor
        .try_collect()
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(results)
}

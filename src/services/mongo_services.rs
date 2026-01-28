use crate::errors::AppError;
use futures::TryStreamExt;
use mongodb::{bson, Database};

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);
    let cursor = collection
        .find(None, None)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    let results: Vec<bson::Document> = cursor
        .try_collect()
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(results)
}

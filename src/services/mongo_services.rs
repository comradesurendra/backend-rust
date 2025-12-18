use mongodb::{Database, bson::doc};
use mongodb::bson;
use futures::TryStreamExt;
use crate::errors::AppError;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
    page: u64,
    limit: i64,
) -> Result<Vec<bson::Document>, AppError> {
    let collection: mongodb::Collection<bson::Document> = db.collection(collection_name);

    let find_options = mongodb::options::FindOptions::builder()
        .skip(Some((page - 1) * (limit as u64)))
        .limit(Some(limit))
        .build();

    let cursor = collection.find(None, find_options)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    let results: Vec<_> = cursor
        .try_collect()
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(results)
}
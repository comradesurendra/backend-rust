use mongodb::{Database, bson, options::FindOptions};
use crate::errors::AppError;
use futures::stream::TryStreamExt;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
    limit: Option<i64>
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);

    // Bolt Optimization: Add default limit to prevent loading entire collection into memory
    // Reduces memory usage and network transfer for large collections
    let limit_val = limit.unwrap_or(100);

    let find_options = FindOptions::builder()
        .limit(limit_val)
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

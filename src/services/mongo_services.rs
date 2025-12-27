use mongodb::{Database, bson};
use crate::errors::AppError;
use futures::TryStreamExt;

/// Fetches documents from a MongoDB collection.
///
/// Optimization: Added a `limit` parameter to prevent fetching the entire collection.
/// If `limit` is not provided, it defaults to 100 documents.
/// This prevents OOM errors and slow responses on large collections.
pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
    limit: Option<i64>
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);

    // Default limit to 100 to avoid fetching millions of records by accident
    let limit_val = limit.unwrap_or(100);

    let find_options = mongodb::options::FindOptions::builder()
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

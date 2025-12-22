use mongodb::{Database, bson, bson::doc, options::FindOptions};
use crate::errors::AppError;
use futures::TryStreamExt;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
    limit: Option<i64>
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);

    // Performance optimization: Limit result set to prevent memory overload
    // Default to 100 if not specified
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
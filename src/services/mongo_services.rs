use mongodb::{Database, bson, options::FindOptions};
use futures::TryStreamExt;
use crate::errors::AppError;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str,
    page: Option<u64>,
    per_page: Option<u64>,
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);

    // Pagination logic
    let limit = per_page.unwrap_or(10).max(1).min(100) as i64;
    let skip = ((page.unwrap_or(1).max(1) - 1) * (limit as u64)) as u64;

    let find_options = FindOptions::builder()
        .limit(limit)
        .skip(skip)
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

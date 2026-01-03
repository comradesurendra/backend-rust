use mongodb::{Database, bson::doc};
use futures::TryStreamExt;
use crate::errors::AppError;

/// ⚡ Bolt Optimization:
/// Switched to async MongoDB driver (tokio-runtime) to prevent blocking the Actix-web thread pool.
/// This significantly improves throughput under load compared to the previous synchronous 'sync' feature.
pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str
) -> Result<Vec<mongodb::bson::Document>, AppError> {
    let collection = db.collection::<mongodb::bson::Document>(collection_name);
    // ⚡ Bolt Optimization: Using async find prevents thread blocking
    let cursor = collection.find(None, None)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    // ⚡ Bolt Optimization: Streaming results asynchronously
    let results: Vec<_> = cursor
        .try_collect()
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    Ok(results)
}

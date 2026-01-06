use mongodb::{Database, bson::doc};
use futures::stream::TryStreamExt;
use crate::errors::AppError;
use mongodb::bson;

pub async fn get_mongo_data(
    db: &Database,
    collection_name: &str
) -> Result<Vec<bson::Document>, AppError> {
    let collection = db.collection::<bson::Document>(collection_name);
    let mut cursor = collection.find(None, None)
        .await
        .map_err(|e| AppError::Mongo(e.to_string()))?;

    let mut results = Vec::new();
    while let Some(doc) = cursor.try_next().await.map_err(|e| AppError::Mongo(e.to_string()))? {
        results.push(doc);
    }

    Ok(results)
}

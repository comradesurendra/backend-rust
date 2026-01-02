use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MongoItem {
    pub id: String,
    pub name: String,
}
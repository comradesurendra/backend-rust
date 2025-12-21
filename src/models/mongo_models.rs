use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MongoDoc {
    pub id: String,
    pub content: String,
}

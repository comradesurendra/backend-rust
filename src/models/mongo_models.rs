use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MongoUser {
    pub name: String,
    pub email: String,
}

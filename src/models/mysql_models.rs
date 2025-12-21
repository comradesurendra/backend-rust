use serde::{Serialize, Deserialize};
use diesel::Queryable;

#[derive(Debug, Serialize, Deserialize, Queryable)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
}

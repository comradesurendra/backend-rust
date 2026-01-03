use diesel::prelude::*;
use crate::schema::users;
use serde::Serialize;

#[derive(Queryable, Serialize, Selectable)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub created_at: chrono::NaiveDateTime,
}

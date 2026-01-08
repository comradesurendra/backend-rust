use diesel::prelude::*;
pub mod mysql_models {
    #[derive(diesel::Queryable, diesel::Selectable, serde::Serialize)]
    #[diesel(table_name = crate::schema::users)]
    #[diesel(check_for_backend(diesel::mysql::Mysql))]
    pub struct User {
        pub id: i32,
        pub name: String,
    }
}

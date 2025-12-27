// Placeholder for schema.rs, since it is used in mysql_service.rs
pub mod users {
    pub mod dsl {
        use diesel::table;
        table! {
            users (id) {
                id -> Integer,
                name -> Varchar,
                email -> Varchar,
            }
        }
        pub use self::users::dsl::*;
    }
}

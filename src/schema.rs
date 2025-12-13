use diesel::prelude::*;

// Diesel schema.rs is usually auto-generated
diesel::table! {
    users (id) {
        id -> Integer,
        name -> Varchar,
        email -> Varchar,
    }
}

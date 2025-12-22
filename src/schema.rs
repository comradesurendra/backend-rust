pub mod users {
    diesel::table! {
        users (id) {
            id -> Integer,
            name -> Varchar,
            email -> Varchar,
        }
    }
}

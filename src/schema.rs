use diesel::table;

table! {
    users (id) {
        id -> Integer,
        name -> Varchar,
        email -> Varchar,
    }
}

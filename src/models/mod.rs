pub mod mysql_models {
    use diesel::prelude::*;
    use serde::{Serialize, Deserialize};

    #[derive(Debug, Clone, Serialize, Deserialize, Queryable)]
    pub struct User {
        pub id: i32,
        pub name: String,
        pub email: String,
    }
}

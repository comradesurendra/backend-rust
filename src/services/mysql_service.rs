use crate::{errors::AppError, models::mysql_models::User};
use diesel::mysql::MysqlConnection;
use diesel::prelude::*;

pub fn get_all_users(conn: &mut MysqlConnection) -> Result<Vec<User>, AppError> {
    use crate::schema::users::dsl::*;

    users
        .load::<User>(conn)
        .map_err(|e| AppError::Database(e.to_string()))
}

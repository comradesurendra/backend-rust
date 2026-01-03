use crate::{models::mysql_models::User, errors::AppError};
use diesel::prelude::*;
use diesel::mysql::MysqlConnection;

pub fn get_all_users(
    conn: &mut MysqlConnection
) -> Result<Vec<User>, AppError> {
    use crate::schema::users::dsl::*;

    users
        .select(User::as_select())
        .load::<User>(conn)
        .map_err(|e| AppError::Database(e.to_string()))
}

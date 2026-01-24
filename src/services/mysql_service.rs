use crate::{models::mysql_models::User, errors::AppError};
use diesel::prelude::*;
use diesel::mysql::MysqlConnection;

pub fn get_all_users(
    conn: &mut MysqlConnection,
    page: i64,
    limit: i64,
) -> Result<Vec<User>, AppError> {
    use crate::schema::users::dsl::*;

    // Pagination optimization: prevents loading all users into memory
    let offset = (page - 1) * limit;

    users
        .limit(limit)
        .offset(offset)
        .load::<User>(conn)
        .map_err(|e| AppError::Database(e.to_string()))
}
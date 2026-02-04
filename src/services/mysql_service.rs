use crate::{errors::AppError, models::mysql_models::User};
use diesel::mysql::MysqlConnection;
use diesel::prelude::*;

pub fn get_all_users(
    conn: &mut MysqlConnection,
    page: i64,
    limit: i64,
) -> Result<Vec<User>, AppError> {
    use crate::schema::users::dsl::*;

    let offset = (page - 1) * limit;

    users
        .limit(limit)
        .offset(offset)
        .load::<User>(conn)
        .map_err(|e| AppError::Database(e.to_string()))
}

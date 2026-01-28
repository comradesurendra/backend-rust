use crate::{models::mysql_models::{User, PaginationParams}, errors::AppError};
use diesel::prelude::*;
use diesel::mysql::MysqlConnection;

pub fn get_users(
    conn: &mut MysqlConnection,
    params: &PaginationParams,
) -> Result<Vec<User>, AppError> {
    use crate::schema::users::dsl::*;

    let mut query = users.into_boxed();

    if let Some(p_limit) = params.limit {
        let limit_val = p_limit.clamp(1, 100);
        query = query.limit(limit_val);

        if let Some(p_page) = params.page {
            let page_val = p_page.max(1);
            let offset = (page_val - 1) * limit_val;
            query = query.offset(offset);
        }
    } else if let Some(p_page) = params.page {
        let limit_val = 10;
        let page_val = p_page.max(1);
        let offset = (page_val - 1) * limit_val;
        query = query.limit(limit_val).offset(offset);
    }

    query
        .load::<User>(conn)
        .map_err(|e| AppError::Database(e.to_string()))
}

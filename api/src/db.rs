use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::err::ApiResult;

pub async fn create_pool(database_url: &str) -> ApiResult<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    Ok(pool)
}
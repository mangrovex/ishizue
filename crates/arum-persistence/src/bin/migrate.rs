#![forbid(unsafe_code)]
use sqlx::postgres::PgPoolOptions;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url=arum_security::secrets::read("ARUM_MIGRATOR_URL")?;
    let pool=PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let role:String=sqlx::query_scalar("SELECT current_user::text").fetch_one(&pool).await?;
    if role!="arum_migrator" { return Err("Migration requires arum_migrator".into()); }
    sqlx::migrate!("./migrations").run(&pool).await?;
    pool.close().await;
    println!("Migrations completed");
    Ok(())
}

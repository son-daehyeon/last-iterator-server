use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DbErr};

#[tokio::main]
async fn main() -> Result<(), DbErr> {
    dotenv::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");

    println!("Connecting to database: {}", db_url);
    let db = Database::connect(&db_url).await?;

    println!("Running migrations...");
    Migrator::up(&db, None).await?;

    println!("Migrations completed successfully!");

    Ok(())
}

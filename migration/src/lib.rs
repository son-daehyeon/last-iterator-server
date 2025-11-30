pub use sea_orm_migration::prelude::*;

mod m20240101_000001_create_users_table;
mod m20240101_000002_create_matches_table;
mod m20240101_000003_create_match_players_table;
mod m20240101_000004_create_kill_events_table;
mod m20240101_000005_add_nickname_to_users;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20240101_000001_create_users_table::Migration),
            Box::new(m20240101_000002_create_matches_table::Migration),
            Box::new(m20240101_000003_create_match_players_table::Migration),
            Box::new(m20240101_000004_create_kill_events_table::Migration),
            Box::new(m20240101_000005_add_nickname_to_users::Migration),
        ]
    }
}

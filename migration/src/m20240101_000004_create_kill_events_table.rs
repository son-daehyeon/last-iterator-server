use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(KillEvents::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(KillEvents::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(KillEvents::MatchId).uuid().not_null())
                    .col(ColumnDef::new(KillEvents::Killer).uuid().not_null())
                    .col(ColumnDef::new(KillEvents::Victim).uuid().not_null())
                    .col(
                        ColumnDef::new(KillEvents::Timestamp)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(KillEvents::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_kill_events_match")
                            .from(KillEvents::Table, KillEvents::MatchId)
                            .to(Matches::Table, Matches::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_kill_events_killer")
                            .from(KillEvents::Table, KillEvents::Killer)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_kill_events_victim")
                            .from(KillEvents::Table, KillEvents::Victim)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_kill_events_match_id")
                    .table(KillEvents::Table)
                    .col(KillEvents::MatchId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_kill_events_killer")
                    .table(KillEvents::Table)
                    .col(KillEvents::Killer)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_kill_events_victim")
                    .table(KillEvents::Table)
                    .col(KillEvents::Victim)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(KillEvents::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum KillEvents {
    Table,
    Id,
    MatchId,
    Killer,
    Victim,
    Timestamp,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Matches {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
}

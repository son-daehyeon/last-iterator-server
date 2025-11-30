use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(MatchPlayers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(MatchPlayers::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(MatchPlayers::MatchId).uuid().not_null())
                    .col(ColumnDef::new(MatchPlayers::User).uuid().not_null())
                    .col(ColumnDef::new(MatchPlayers::Kills).integer().not_null().default(0))
                    .col(ColumnDef::new(MatchPlayers::Deaths).integer().not_null().default(0))
                    .col(ColumnDef::new(MatchPlayers::Rank).integer().not_null())
                    .col(
                        ColumnDef::new(MatchPlayers::JoinedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(MatchPlayers::LeftAt).timestamp_with_time_zone())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_match_players_match")
                            .from(MatchPlayers::Table, MatchPlayers::MatchId)
                            .to(Matches::Table, Matches::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_match_players_user")
                            .from(MatchPlayers::Table, MatchPlayers::User)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_match_players_match_id")
                    .table(MatchPlayers::Table)
                    .col(MatchPlayers::MatchId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_match_players_user")
                    .table(MatchPlayers::Table)
                    .col(MatchPlayers::User)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(MatchPlayers::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum MatchPlayers {
    Table,
    Id,
    MatchId,
    User,
    Kills,
    Deaths,
    Rank,
    JoinedAt,
    LeftAt,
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

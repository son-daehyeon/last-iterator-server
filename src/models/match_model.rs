use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "matches")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    pub room_name: String,

    pub started_at: DateTimeUtc,

    pub ended_at: DateTimeUtc,

    pub winner: Option<Uuid>,

    pub created_at: DateTimeUtc,

    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::match_player::Entity")]
    MatchPlayers,

    #[sea_orm(has_many = "super::kill_event::Entity")]
    KillEvents,
}

impl Related<super::match_player::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::MatchPlayers.def()
    }
}

impl Related<super::kill_event::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::KillEvents.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

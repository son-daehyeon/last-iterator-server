use axum::{extract::{Path, State}, Extension, Json};
use chrono::{DateTime, Utc};
use sea_orm::{ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, TransactionTrait};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, Result},
    middleware::auth::AuthenticatedUser,
    models::{kill_event, match_model, match_player},
    response::{ApiResponse, Created},
};

#[derive(Clone)]
pub struct MatchState {
    pub db: DatabaseConnection,
}

#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
pub struct PlayerData {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub user: Uuid,
}

#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
pub struct KillEventData {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub killer: Uuid,

    #[schema(example = "550e8400-e29b-41d4-a716-446655440001")]
    pub victim: Uuid,

    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct EndMatchRequest {
    #[validate(length(min = 1, max = 255))]
    #[schema(example = "Room_12345")]
    pub room_name: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: DateTime<Utc>,

    #[validate(length(min = 1))]
    pub players: Vec<PlayerData>,

    pub kill_events: Vec<KillEventData>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EndMatchResponse {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub match_id: Uuid,

    #[schema(example = "Room_12345")]
    pub room_name: String,

    #[schema(example = 5)]
    pub players_count: usize,

    #[schema(example = 42)]
    pub total_kills: usize,
}

#[utoipa::path(
    post,
    path = "/matches/end",
    request_body = EndMatchRequest,
    responses(
        (status = 201, description = "매치 데이터 저장 성공", body = EndMatchResponse),
        (status = 400, description = "입력 값 검증 실패", body = ErrorResponse),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "매치"
)]
pub async fn end_match(
    State(state): State<MatchState>,
    Json(payload): Json<EndMatchRequest>,
) -> Result<Created<EndMatchResponse>> {
    payload.validate()?;

    let match_id = Uuid::new_v4();

    use std::collections::HashMap;
    let mut player_stats: HashMap<Uuid, (i32, i32)> = HashMap::new();

    for player in &payload.players {
        player_stats.insert(player.user, (0, 0));
    }

    for event in &payload.kill_events {
        if let Some(stats) = player_stats.get_mut(&event.killer) {
            stats.0 += 1;
        }
        if let Some(stats) = player_stats.get_mut(&event.victim) {
            stats.1 += 1;
        }
    }

    let mut player_rankings: Vec<(Uuid, i32, i32, i32)> = player_stats
        .iter()
        .map(|(user_id, (kills, deaths))| {
            let kd_diff = kills - deaths;
            (*user_id, *kills, *deaths, kd_diff)
        })
        .collect();

    player_rankings.sort_by(|a, b| {
        b.3.cmp(&a.3)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let winner = player_rankings.first().map(|(user_id, _, _, _)| *user_id);

    let txn = state.db.begin().await?;

    let match_model = match_model::ActiveModel {
        id: ActiveValue::Set(match_id),
        room_name: ActiveValue::Set(payload.room_name.clone()),
        started_at: ActiveValue::Set(payload.started_at.into()),
        ended_at: ActiveValue::Set(payload.ended_at.into()),
        winner: ActiveValue::Set(winner),
        created_at: ActiveValue::Set(Utc::now().into()),
        updated_at: ActiveValue::Set(Utc::now().into()),
    };
    match_model.insert(&txn).await?;

    for (rank, (user_id, kills, deaths, _)) in player_rankings.iter().enumerate() {
        let player_model = match_player::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            match_id: ActiveValue::Set(match_id),
            user: ActiveValue::Set(*user_id),
            kills: ActiveValue::Set(*kills),
            deaths: ActiveValue::Set(*deaths),
            rank: ActiveValue::Set((rank + 1) as i32),
            joined_at: ActiveValue::Set(payload.started_at.into()),
            left_at: ActiveValue::Set(Some(payload.ended_at.into())),
        };
        player_model.insert(&txn).await?;
    }

    for event in &payload.kill_events {
        let kill_model = kill_event::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            match_id: ActiveValue::Set(match_id),
            killer: ActiveValue::Set(event.killer),
            victim: ActiveValue::Set(event.victim),
            timestamp: ActiveValue::Set(event.timestamp.into()),
            created_at: ActiveValue::Set(Utc::now().into()),
        };
        kill_model.insert(&txn).await?;
    }

    txn.commit().await?;

    Ok(Created(EndMatchResponse {
        match_id,
        room_name: payload.room_name,
        players_count: payload.players.len(),
        total_kills: payload.kill_events.len(),
    }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MatchListItem {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub match_id: Uuid,

    #[schema(example = "Room_12345")]
    pub room_name: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: DateTime<Utc>,

    #[schema(example = 5)]
    pub my_kills: i32,

    #[schema(example = 3)]
    pub my_deaths: i32,

    #[schema(example = 1)]
    pub my_rank: i32,

    #[schema(example = 8)]
    pub total_players: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PlayerStats {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub user_id: Uuid,

    #[schema(example = "player@test.com")]
    pub email: String,

    #[schema(example = 15)]
    pub kills: i32,

    #[schema(example = 3)]
    pub deaths: i32,

    #[schema(example = 1)]
    pub rank: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct KillEventDetail {
    #[schema(example = "killer@test.com")]
    pub killer_email: String,

    #[schema(example = "victim@test.com")]
    pub victim_email: String,

    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MatchDetailResponse {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub match_id: Uuid,

    #[schema(example = "Room_12345")]
    pub room_name: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: DateTime<Utc>,

    pub winner: Option<PlayerStats>,

    pub players: Vec<PlayerStats>,

    pub kill_events: Vec<KillEventDetail>,
}

#[utoipa::path(
    get,
    path = "/users/me/matches",
    responses(
        (status = 200, description = "내 매치 목록 조회 성공", body = Vec<MatchListItem>),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "매치"
)]
pub async fn get_my_matches(
    State(state): State<MatchState>,
    Extension(authenticated_user): Extension<AuthenticatedUser>,
) -> Result<ApiResponse<Vec<MatchListItem>>> {
    let player_records = match_player::Entity::find()
        .filter(match_player::Column::User.eq(authenticated_user.user_id))
        .all(&state.db)
        .await?;

    let mut result = Vec::new();

    for player in player_records {
        let m = match_model::Entity::find_by_id(player.match_id)
            .one(&state.db)
            .await?;

        if let Some(match_data) = m {
            let total_players = match_player::Entity::find()
                .filter(match_player::Column::MatchId.eq(match_data.id))
                .count(&state.db)
                .await?;

            result.push(MatchListItem {
                match_id: match_data.id,
                room_name: match_data.room_name,
                started_at: match_data.started_at.into(),
                ended_at: match_data.ended_at.into(),
                my_kills: player.kills,
                my_deaths: player.deaths,
                my_rank: player.rank,
                total_players: total_players as i64,
            });
        }
    }

    result.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));

    Ok(ApiResponse::success(result))
}

#[utoipa::path(
    get,
    path = "/matches/{match_id}",
    params(
        ("match_id" = Uuid, Path, description = "매치 ID")
    ),
    responses(
        (status = 200, description = "매치 상세 조회 성공", body = MatchDetailResponse),
        (status = 404, description = "매치를 찾을 수 없음", body = ErrorResponse),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "매치"
)]
pub async fn get_match_detail(
    State(state): State<MatchState>,
    Path(match_id): Path<Uuid>,
) -> Result<ApiResponse<MatchDetailResponse>> {
    use crate::models::user;

    let match_data = match_model::Entity::find_by_id(match_id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let players_data = match_player::Entity::find()
        .filter(match_player::Column::MatchId.eq(match_id))
        .order_by_asc(match_player::Column::Rank)
        .all(&state.db)
        .await?;

    let mut players = Vec::new();
    let mut winner_stats = None;

    for player in players_data {
        let user = user::Entity::find_by_id(player.user)
            .one(&state.db)
            .await?
            .ok_or(AppError::NotFound)?;

        let stats = PlayerStats {
            user_id: user.id,
            email: user.email,
            kills: player.kills,
            deaths: player.deaths,
            rank: player.rank,
        };

        if player.rank == 1 {
            winner_stats = Some(stats.clone());
        }

        players.push(stats);
    }

    let kill_events_data = kill_event::Entity::find()
        .filter(kill_event::Column::MatchId.eq(match_id))
        .order_by_asc(kill_event::Column::Timestamp)
        .all(&state.db)
        .await?;

    let mut kill_events = Vec::new();

    for event in kill_events_data {
        let killer = user::Entity::find_by_id(event.killer)
            .one(&state.db)
            .await?
            .ok_or(AppError::NotFound)?;

        let victim = user::Entity::find_by_id(event.victim)
            .one(&state.db)
            .await?
            .ok_or(AppError::NotFound)?;

        kill_events.push(KillEventDetail {
            killer_email: killer.email,
            victim_email: victim.email,
            timestamp: event.timestamp.into(),
        });
    }

    Ok(ApiResponse::success(MatchDetailResponse {
        match_id: match_data.id,
        room_name: match_data.room_name,
        started_at: match_data.started_at.into(),
        ended_at: match_data.ended_at.into(),
        winner: winner_stats,
        players,
        kill_events,
    }))
}

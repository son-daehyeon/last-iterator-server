use axum::{
    extract::{Request, State},
    Json,
};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, Result},
    middleware::auth::AuthenticatedUser,
    models::{user, User},
    response::{ApiResponse, Created},
    utils::{password::PasswordHasher, session::SessionManager},
};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub session_manager: SessionManager,
    pub password_hasher: PasswordHasher,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct RegisterRequest {
    #[validate(email(message = "Invalid email format"))]
    #[schema(example = "user@example.com")]
    pub email: String,

    #[validate(length(min = 2, max = 20, message = "Nickname must be between 2 and 20 characters"))]
    #[schema(example = "player123")]
    pub nickname: String,

    #[validate(length(min = 8, message = "Password must be at least 8 characters"))]
    #[schema(example = "password123")]
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RegisterResponse {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub user_id: Uuid,
    #[schema(example = "user@example.com")]
    pub email: String,
    #[schema(example = "player123")]
    pub nickname: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(email(message = "Invalid email format"))]
    #[schema(example = "user@example.com")]
    pub email: String,

    #[schema(example = "password123")]
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    #[schema(example = "a1b2c3d4-e5f6-4a5b-8c9d-0e1f2a3b4c5d")]
    pub session_id: String,
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub user_id: Uuid,
    #[schema(example = "user@example.com")]
    pub email: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LogoutResponse {
    #[schema(example = "로그아웃 되었습니다")]
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MeResponse {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub user_id: Uuid,
    #[schema(example = "user@example.com")]
    pub email: String,
    #[schema(example = "player123")]
    pub nickname: String,
}

#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "사용자 등록 성공", body = RegisterResponse),
        (status = 409, description = "이미 존재하는 이메일", body = ErrorResponse),
        (status = 400, description = "입력 값 검증 실패", body = ErrorResponse)
    ),
    tag = "인증"
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Created<RegisterResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let existing_user = User::find()
        .filter(user::Column::Email.eq(&payload.email))
        .one(&state.db)
        .await?;

    if existing_user.is_some() {
        return Err(AppError::UserAlreadyExists);
    }

    let existing_nickname = User::find()
        .filter(user::Column::Nickname.eq(&payload.nickname))
        .one(&state.db)
        .await?;

    if existing_nickname.is_some() {
        return Err(AppError::NicknameAlreadyExists);
    }

    let password_hash = state.password_hasher.hash_password(&payload.password)?;

    let new_user = user::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(payload.email.clone()),
        nickname: Set(payload.nickname.clone()),
        password_hash: Set(password_hash),
        ..Default::default()
    };

    let user = new_user.insert(&state.db).await?;

    Ok(Created(RegisterResponse {
        user_id: user.id,
        email: user.email,
        nickname: user.nickname,
    }))
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "로그인 성공", body = LoginResponse),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    tag = "인증"
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<ApiResponse<LoginResponse>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let user = User::find()
        .filter(user::Column::Email.eq(&payload.email))
        .one(&state.db)
        .await?
        .ok_or(AppError::InvalidCredentials)?;

    let is_valid = state
        .password_hasher
        .verify_password(&payload.password, &user.password_hash)?;

    if !is_valid {
        return Err(AppError::InvalidCredentials);
    }

    let session_id = state.session_manager.create_session(user.id).await?;

    Ok(ApiResponse::success(LoginResponse {
        session_id,
        user_id: user.id,
        email: user.email,
    }))
}

#[utoipa::path(
    post,
    path = "/auth/logout",
    responses(
        (status = 200, description = "로그아웃 성공", body = LogoutResponse),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "인증"
)]
pub async fn logout(
    State(state): State<AppState>,
    request: Request,
) -> Result<ApiResponse<LogoutResponse>> {
    let headers = request.headers();
    let session_id = headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?;

    state.session_manager.delete_session(session_id).await?;

    Ok(ApiResponse::success(LogoutResponse {
        message: "로그아웃 되었습니다".to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/auth/me",
    responses(
        (status = 200, description = "사용자 정보 조회 성공", body = MeResponse),
        (status = 401, description = "인증 실패", body = ErrorResponse)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "인증"
)]
pub async fn me(
    State(state): State<AppState>,
    request: Request,
) -> Result<ApiResponse<MeResponse>> {
    let auth_user = request
        .extensions()
        .get::<AuthenticatedUser>()
        .ok_or(AppError::Unauthorized)?;

    let user = User::find_by_id(auth_user.user_id)
        .one(&state.db)
        .await?
        .ok_or(AppError::Unauthorized)?;

    Ok(ApiResponse::success(MeResponse {
        user_id: user.id,
        email: user.email,
        nickname: user.nickname,
    }))
}

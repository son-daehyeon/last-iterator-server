use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use validator::ValidationErrors;

use crate::response::ErrorResponse;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("User already exists")]
    UserAlreadyExists,

    #[error("Nickname already exists")]
    NicknameAlreadyExists,

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Internal server error")]
    Internal,

    #[error("Session not found")]
    SessionNotFound,

    #[error("Not found")]
    NotFound,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) => "DB-001",
            AppError::Redis(_) => "CACHE-001",
            AppError::InvalidCredentials => "AUTH-001",
            AppError::UserAlreadyExists => "AUTH-002",
            AppError::NicknameAlreadyExists => "AUTH-005",
            AppError::Unauthorized => "AUTH-003",
            AppError::Validation(_) => "VALIDATION-001",
            AppError::Internal => "INTERNAL-001",
            AppError::SessionNotFound => "AUTH-004",
            AppError::NotFound => "GLOBAL-001",
        }
    }

    pub fn message(&self) -> String {
        match self {
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                "데이터베이스 오류가 발생했습니다".to_string()
            }
            AppError::Redis(err) => {
                tracing::error!("Redis error: {:?}", err);
                "세션 처리 중 오류가 발생했습니다".to_string()
            }
            AppError::InvalidCredentials => "이메일 또는 비밀번호가 올바르지 않습니다".to_string(),
            AppError::UserAlreadyExists => "이미 존재하는 이메일입니다".to_string(),
            AppError::NicknameAlreadyExists => "이미 존재하는 닉네임입니다".to_string(),
            AppError::Unauthorized => "인증에 실패했습니다".to_string(),
            AppError::Validation(msg) => format!("입력 값이 올바르지 않습니다: {}", msg),
            AppError::Internal => "내부 서버 오류가 발생했습니다".to_string(),
            AppError::SessionNotFound => "세션이 만료되었거나 존재하지 않습니다".to_string(),
            AppError::NotFound => "페이지를 찾을 수 없습니다".to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let error_response = ErrorResponse::new(self.code(), self.message());

        (StatusCode::OK, Json(error_response)).into_response()
    }
}

impl From<ValidationErrors> for AppError {
    fn from(err: ValidationErrors) -> Self {
        let message = err
            .field_errors()
            .iter()
            .map(|(field, errors)| {
                format!(
                    "{}: {}",
                    field,
                    errors
                        .iter()
                        .filter_map(|e| e.message.as_ref().map(|m| m.to_string()))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        AppError::Validation(message)
    }
}

pub type Result<T> = std::result::Result<T, AppError>;

use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{
    errors::{AppError, Result},
    utils::session::SessionManager,
};

#[derive(Clone, Debug)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
}

pub async fn auth_middleware(
    State(session_manager): State<SessionManager>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    let session_id = headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .or_else(|| {
            headers
                .get("Cookie")
                .and_then(|value| value.to_str().ok())
                .and_then(|cookies| {
                    cookies
                        .split(';')
                        .find_map(|cookie| {
                            let parts: Vec<&str> = cookie.trim().splitn(2, '=').collect();
                            if parts.len() == 2 && parts[0] == "session_id" {
                                Some(parts[1])
                            } else {
                                None
                            }
                        })
                })
        })
        .ok_or(AppError::Unauthorized)?;

    let user_id = session_manager.get_user_id(session_id).await?;

    session_manager.refresh_session(session_id).await?;

    request.extensions_mut().insert(AuthenticatedUser { user_id });

    Ok(next.run(request).await)
}

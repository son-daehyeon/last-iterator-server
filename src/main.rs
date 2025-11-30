mod config;
mod errors;
mod handlers;
mod middleware;
mod models;
mod response;
mod utils;

use axum::{
    middleware::from_fn_with_state,
    routing::{get, post},
    Router,
};
use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::{openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme}, Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    config::Config,
    errors::AppError,
    handlers::auth::{login, logout, me, register, AppState,
        RegisterRequest, RegisterResponse, LoginRequest, LoginResponse,
        LogoutResponse, MeResponse},
    handlers::matches::{end_match, get_my_matches, get_match_detail, MatchState,
        EndMatchRequest, EndMatchResponse, PlayerData, KillEventData,
        MatchListItem, MatchDetailResponse, PlayerStats, KillEventDetail},
    middleware::auth::auth_middleware,
    response::ErrorResponse,
    utils::{password::PasswordHasher, session::SessionManager},
};

async fn handle_404() -> AppError {
    AppError::NotFound
}

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("session_id")
                        .build()
                ),
            )
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::auth::register,
        handlers::auth::login,
        handlers::auth::logout,
        handlers::auth::me,
        handlers::matches::end_match,
        handlers::matches::get_my_matches,
        handlers::matches::get_match_detail,
    ),
    components(
        schemas(
            RegisterRequest, RegisterResponse,
            LoginRequest, LoginResponse,
            LogoutResponse, MeResponse,
            EndMatchRequest, EndMatchResponse,
            PlayerData, KillEventData,
            MatchListItem, MatchDetailResponse,
            PlayerStats, KillEventDetail,
            ErrorResponse,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "인증", description = "인증 관련 API"),
        (name = "매치", description = "게임 매치 관련 API")
    ),
    info(
        title = "Last Iteration API",
        version = "1.0.0",
        description = "Rust로 구현된 현대적이고 안전한 서버 API",
        contact(
            name = "API Support",
            email = "support@example.com"
        )
    ),
    servers(
        (url = "http://127.0.0.1:3000", description = "로컬 개발 서버")
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    tracing::info!("Configuration loaded");

    let db: DatabaseConnection = Database::connect(&config.database_url)
        .await
        .expect("Failed to connect to database");
    tracing::info!("Connected to database");

    Migrator::up(&db, None)
        .await
        .expect("Failed to run migrations");
    tracing::info!("Migrations completed");

    let session_manager = SessionManager::new(&config.redis_url, config.session_expiry_seconds)
        .expect("Failed to initialize session manager");
    tracing::info!("Session manager initialized");

    let password_hasher = PasswordHasher::new();
    tracing::info!("Password hasher initialized");

    let state = AppState {
        db: db.clone(),
        session_manager: session_manager.clone(),
        password_hasher,
    };

    let match_state = MatchState {
        db: db.clone(),
    };

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route(
            "/auth/me",
            get(me).layer(from_fn_with_state(session_manager.clone(), auth_middleware)),
        )
        .with_state(state)
        .route(
            "/matches/end",
            post(end_match)
                .layer(from_fn_with_state(session_manager.clone(), auth_middleware))
                .with_state(match_state.clone()),
        )
        .route(
            "/users/me/matches",
            get(get_my_matches)
                .layer(from_fn_with_state(session_manager.clone(), auth_middleware))
                .with_state(match_state.clone()),
        )
        .route(
            "/matches/:match_id",
            get(get_match_detail)
                .layer(from_fn_with_state(session_manager.clone(), auth_middleware))
                .with_state(match_state),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .fallback(handle_404);

    let listener = tokio::net::TcpListener::bind(&config.server_address())
        .await
        .expect("Failed to bind to address");

    tracing::info!("Server listening on {}", config.server_address());
    tracing::info!("Swagger UI available at http://{}/swagger-ui", config.server_address());

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}

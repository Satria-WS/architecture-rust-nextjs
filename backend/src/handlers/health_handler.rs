use axum::{Json, extract::State, http::StatusCode};

use crate::{AppState, error::ApiResponse};

/// Readiness probe used by Render/Fly.io and by Neon cold-start wakeups.
///
/// `SELECT 1` is the lightest possible round trip. A failure means the process
/// is alive but cannot serve real traffic, so we return 503 instead of 200.
pub async fn health_check(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<ApiResponse<()>>), crate::error::AppError> {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => Ok((
            StatusCode::OK,
            Json(ApiResponse::success("Service healthy", None)),
        )),
        Err(error) => {
            tracing::error!(error = %error, "database readiness check failed");
            Err(crate::error::AppError::ServiceUnavailable(
                "Service is starting up. Please try again shortly.".to_string(),
            ))
        }
    }
}

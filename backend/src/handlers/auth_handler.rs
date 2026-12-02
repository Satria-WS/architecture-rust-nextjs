use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderValue, StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiResponse, AppError},
    middleware::auth_guard::{AUTH_COOKIE_NAME, AuthUser},
    models::user::{LoginRequest, RegisterRequest, User, UserResponse},
    utils::{
        jwt::{JWT_TTL_SECONDS, create_jwt_token},
        password::{hash_password, verify_password},
    },
};

/// `POST /auth/register`
///
/// Request lifecycle:
///   1. Parse & validate input.
///   2. Enforce the case-insensitive email uniqueness rule.
///   3. Hash the password off the async runtime, then insert the row.
///   4. Sign a session token and return the standardized response.
pub async fn register(
    State(state): State<AppState>,
    payload: Result<Json<RegisterRequest>, JsonRejection>,
) -> Result<impl IntoResponse, AppError> {
    // 1. Parse & validate input.
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return Err(AppError::BadRequest(format!(
                "Invalid request body: {rejection}"
            )));
        }
    };
    let validated = request.validate()?;

    // 2. Case-insensitive uniqueness check. The functional unique index is
    //    still the final authority; this check gives a friendlier error.
    let existing_user_id =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE LOWER(email) = $1")
            .bind(&validated.email)
            .fetch_optional(&state.pool)
            .await?;

    if existing_user_id.is_some() {
        return Err(AppError::Conflict(
            "An account with this email already exists.".to_string(),
        ));
    }

    // 3. Hash the password (blocking pool) and insert the user.
    let password_hash = hash_password(&validated.password).await?;

    let insert_result = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, name, email, password_hash, role, created_at, updated_at",
    )
    .bind(&validated.name)
    .bind(&validated.email)
    .bind(&password_hash)
    .fetch_one(&state.pool)
    .await;

    let user = match insert_result {
        Ok(user) => user,
        Err(sqlx::Error::Database(database_error))
            if database_error.code().as_deref() == Some("23505") =>
        {
            // PostgreSQL unique_violation. This also covers a race where two
            // requests pass the uniqueness check at the same time.
            return Err(AppError::Conflict(
                "An account with this email already exists.".to_string(),
            ));
        }
        Err(error) => return Err(error.into()),
    };

    // 4. Establish a session immediately so the frontend can redirect straight
    //    to the dashboard after a successful registration.
    let token = create_jwt_token(user.id, &state.config.jwt_secret)?;
    let cookie_header = build_auth_cookie_header(&token, state.config.is_production())?;

    tracing::info!(user_id = %user.id, "user registered");

    Ok((
        StatusCode::CREATED,
        [(SET_COOKIE, cookie_header)],
        Json(ApiResponse::success(
            "Account created successfully.",
            Some(UserResponse::from(user)),
        )),
    ))
}

/// `POST /auth/login`
///
/// Every credential failure returns the same 401 message, whether the email
/// does not exist or the password is wrong. This prevents user enumeration.
pub async fn login(
    State(state): State<AppState>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<impl IntoResponse, AppError> {
    // 1. Parse & validate input.
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return Err(AppError::BadRequest(format!(
                "Invalid request body: {rejection}"
            )));
        }
    };
    let (email, password) = request.validate()?;

    // 2. Look up the user by normalized email.
    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, email, password_hash, role, created_at, updated_at
         FROM users
         WHERE LOWER(email) = $1",
    )
    .bind(&email)
    .fetch_optional(&state.pool)
    .await?;

    let user = match user {
        Some(user) => user,
        None => {
            return Err(AppError::Unauthorized(
                "Invalid email or password.".to_string(),
            ));
        }
    };

    // 3. Verify the password off the async runtime.
    let password_is_valid = verify_password(&password, &user.password_hash).await?;
    if !password_is_valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password.".to_string(),
        ));
    }

    // 4. Sign a fresh JWT and return it in an HttpOnly cookie.
    let token = create_jwt_token(user.id, &state.config.jwt_secret)?;
    let cookie_header = build_auth_cookie_header(&token, state.config.is_production())?;

    tracing::info!(user_id = %user.id, "user logged in");

    Ok((
        StatusCode::OK,
        [(SET_COOKIE, cookie_header)],
        Json(ApiResponse::success(
            "Welcome back.",
            Some(UserResponse::from(user)),
        )),
    ))
}

/// `POST /auth/logout`
///
/// Expire the cookie in the browser. The token itself remains valid until its
/// `exp` claim, but without the HttpOnly cookie the client can no longer use
/// it. (Stateless JWTs have no server-side session list to revoke.)
pub async fn logout(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let cookie_header = build_clear_auth_cookie_header(state.config.is_production())?;

    Ok((
        StatusCode::OK,
        [(SET_COOKIE, cookie_header)],
        Json(ApiResponse::<()>::success("Logged out successfully.", None)),
    ))
}

/// `GET /auth/me` (protected)
///
/// `AuthUser` validates the JWT before this function runs. We then read a fresh
/// row so name/role changes are reflected without re-issuing the token.
pub async fn get_current_user(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, email, password_hash, role, created_at, updated_at
         FROM users
         WHERE id = $1",
    )
    .bind(auth_user.id)
    .fetch_optional(&state.pool)
    .await?;

    let user = match user {
        Some(user) => user,
        None => {
            return Err(AppError::Unauthorized(
                "Your session is no longer valid. Please sign in again.".to_string(),
            ));
        }
    };

    Ok(Json(ApiResponse::success(
        "Session is valid.",
        Some(UserResponse::from(user)),
    )))
}

/// Build the `Set-Cookie` value for a new session.
///
/// `HttpOnly` blocks JavaScript access (XSS mitigation), `SameSite=Lax` stops
/// the cookie from being sent on most cross-site requests (CSRF mitigation),
/// and `Secure` is enabled automatically in production so the token only
/// travels over HTTPS.
fn build_auth_cookie_header(token: &str, is_production: bool) -> Result<HeaderValue, AppError> {
    let secure_attribute = if is_production { "; Secure" } else { "" };
    let cookie_value = format!(
        "{AUTH_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={JWT_TTL_SECONDS}{secure_attribute}"
    );

    HeaderValue::from_str(&cookie_value)
        .map_err(|error| AppError::Internal(format!("could not build auth cookie: {error}")))
}

/// Build the `Set-Cookie` value that deletes the session cookie.
fn build_clear_auth_cookie_header(is_production: bool) -> Result<HeaderValue, AppError> {
    let secure_attribute = if is_production { "; Secure" } else { "" };
    let cookie_value = format!(
        "{AUTH_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT{secure_attribute}"
    );

    HeaderValue::from_str(&cookie_value)
        .map_err(|error| AppError::Internal(format!("could not build logout cookie: {error}")))
}

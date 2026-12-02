use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use crate::{
    AppState,
    error::AppError,
    utils::jwt::{parse_user_id_from_claims, verify_jwt_token},
};

/// Name of the HttpOnly cookie that carries the JWT.
///
/// JavaScript cannot read this cookie, so an XSS bug cannot simply steal the
/// token the way it could with `localStorage`. The browser still sends it
/// automatically with same-origin requests, including through the Next.js
/// rewrite proxy.
pub const AUTH_COOKIE_NAME: &str = "auth_token";

/// Extractor that turns a valid session cookie into the authenticated user ID.
///
/// Any handler that asks for `AuthUser` is protected automatically: Axum runs
/// this extraction before the handler body and rejects the request with 401
/// when the cookie is missing, tampered with, or expired.
#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub id: Uuid,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let cookie_jar = CookieJar::from_headers(&parts.headers);

        let session_cookie = cookie_jar
            .get(AUTH_COOKIE_NAME)
            .ok_or_else(|| AppError::Unauthorized("Please sign in to continue.".to_string()))?;

        let claims = verify_jwt_token(session_cookie.value(), &state.config.jwt_secret)?;
        let user_id = parse_user_id_from_claims(&claims)?;

        Ok(AuthUser { id: user_id })
    }
}

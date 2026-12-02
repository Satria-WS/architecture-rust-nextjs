use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// JWT lifetime in seconds. The same value is used for the cookie `Max-Age`
/// so the browser and the token expire together.
pub const JWT_TTL_SECONDS: i64 = 60 * 60 * 24 * 7;

/// Registered JWT claims we care about.
///
/// `sub` identifies the user, `iat` records when the token was issued, and
/// `exp` lets the verifier reject expired sessions automatically.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

/// Sign a short-lived HS256 token for a user.
pub fn create_jwt_token(user_id: Uuid, jwt_secret: &str) -> Result<String, AppError> {
    let now = Utc::now();
    let expires_at = now + Duration::seconds(JWT_TTL_SECONDS);

    let claims = Claims {
        sub: user_id.to_string(),
        iat: now.timestamp() as usize,
        exp: expires_at.timestamp() as usize,
    };

    let encoding_key = EncodingKey::from_secret(jwt_secret.as_bytes())
        .map_err(|error| AppError::Internal(format!("invalid JWT secret: {error}")))?;

    encode(&Header::new(Algorithm::HS256), &claims, &encoding_key)
        .map_err(|error| AppError::Internal(format!("could not sign JWT: {error}")))
}

/// Verify the signature and expiration, then return the claims.
///
/// Any failure is reported as `401 Unauthorized` with one uniform message.
/// The client does not need to know whether a token was expired, malformed,
/// or signed with the wrong key.
pub fn verify_jwt_token(token: &str, jwt_secret: &str) -> Result<Claims, AppError> {
    let decoding_key = DecodingKey::from_secret(jwt_secret.as_bytes())
        .map_err(|error| AppError::Internal(format!("invalid JWT secret: {error}")))?;

    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    // Allow a small clock-skew window between the server and the client.
    validation.leeway = 30;

    match decode::<Claims>(token, &decoding_key, &validation) {
        Ok(token_data) => Ok(token_data.claims),
        Err(_) => Err(AppError::Unauthorized(
            "Your session is invalid or has expired. Please sign in again.".to_string(),
        )),
    }
}

/// Convert the `sub` claim back into a strongly typed UUID.
pub fn parse_user_id_from_claims(claims: &Claims) -> Result<Uuid, AppError> {
    Uuid::parse_str(&claims.sub).map_err(|_| {
        AppError::Unauthorized("Your session is invalid. Please sign in again.".to_string())
    })
}

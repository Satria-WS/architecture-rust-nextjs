use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::error::AppError;
use crate::utils::password::validate_password_length;

/// Row returned by SQLx when reading the `users` table.
///
/// This struct intentionally does not derive `Serialize`: `password_hash` must
/// never be part of an API response. `UserResponse` is the only public shape.
#[derive(FromRow)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Public user representation sent to the browser.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
            created_at: user.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Input after trimming and normalizing. Handlers work with this instead of
/// the raw request so validation cannot be accidentally skipped later.
#[derive(Debug)]
pub struct ValidatedRegistration {
    pub name: String,
    pub email: String,
    pub password: String,
}

impl RegisterRequest {
    /// Validate every field and normalize the values stored in PostgreSQL.
    pub fn validate(self) -> Result<ValidatedRegistration, AppError> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err(AppError::BadRequest("Name is required.".to_string()));
        }
        if name.chars().count() > 100 {
            return Err(AppError::BadRequest(
                "Name must be at most 100 characters.".to_string(),
            ));
        }

        let email = normalize_email(&self.email)?;
        validate_password_length(&self.password)?;

        Ok(ValidatedRegistration {
            name,
            email,
            password: self.password,
        })
    }
}

impl LoginRequest {
    /// Login accepts any non-empty password up to the hashing limit. The
    /// minimum length rule belongs to registration; enforcing it here would
    /// reveal whether an account exists.
    pub fn validate(self) -> Result<(String, String), AppError> {
        let email = normalize_email(&self.email)?;

        if self.password.is_empty() {
            return Err(AppError::BadRequest("Password is required.".to_string()));
        }
        if self.password.len() > 72 {
            return Err(AppError::BadRequest(
                "Password must be at most 72 characters.".to_string(),
            ));
        }

        Ok((email, self.password))
    }
}

/// Normalize email once, at the boundary, so every database lookup uses the
/// exact same lowercase value as the unique `LOWER(email)` index.
pub fn normalize_email(email: &str) -> Result<String, AppError> {
    let normalized = email.trim().to_lowercase();

    if normalized.is_empty() {
        return Err(AppError::BadRequest("Email is required.".to_string()));
    }
    if normalized.len() > 255 {
        return Err(AppError::BadRequest(
            "Email must be at most 255 characters.".to_string(),
        ));
    }

    let mut parts = normalized.split('@');
    let local_part = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();
    let has_extra_at_sign = parts.next().is_some();

    if local_part.is_empty() || domain.is_empty() || has_extra_at_sign || !domain.contains('.') {
        return Err(AppError::BadRequest(
            "Enter a valid email address.".to_string(),
        ));
    }

    Ok(normalized)
}

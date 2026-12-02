use argon2::{
    Argon2, PasswordHasher, PasswordVerifier,
    password_hash::{Error as PasswordHashError, phc::PasswordHash},
};

use crate::error::AppError;

pub const MIN_PASSWORD_LENGTH: usize = 8;
pub const MAX_PASSWORD_LENGTH: usize = 72;

/// Reject passwords outside the supported range *before* hashing.
///
/// Argon2 is deliberately memory- and CPU-expensive. Capping input length at
/// the boundary prevents an attacker from making the server hash megabytes of
/// data per request. We check both character count and UTF-8 byte length: the
/// user-facing rule is 8-72 characters, while the byte check keeps the actual
/// hashing work bounded for multi-byte input.
pub fn validate_password_length(password: &str) -> Result<(), AppError> {
    let character_count = password.chars().count();

    if character_count < MIN_PASSWORD_LENGTH {
        return Err(AppError::BadRequest(format!(
            "Password must be at least {MIN_PASSWORD_LENGTH} characters."
        )));
    }

    if character_count > MAX_PASSWORD_LENGTH || password.len() > MAX_PASSWORD_LENGTH {
        return Err(AppError::BadRequest(format!(
            "Password must be at most {MAX_PASSWORD_LENGTH} characters."
        )));
    }

    Ok(())
}

/// Hash a password with Argon2id.
///
/// Argon2 is CPU-bound and blocks the current thread. Running it inside
/// `spawn_blocking` moves the work to Tokio's blocking pool so the async
/// runtime stays free to serve other requests. The function takes `&str` and
/// clones it into the closure because the blocking task must own its data
/// (`'static`); this is the classic Rust ownership boundary for spawned work.
pub async fn hash_password(password: &str) -> Result<String, AppError> {
    validate_password_length(password)?;

    let password = password.to_string();

    let blocking_result = tokio::task::spawn_blocking(move || {
        let argon2 = Argon2::default();
        argon2
            .hash_password(password.as_bytes())
            .map(|password_hash| password_hash.to_string())
    })
    .await
    .map_err(|join_error| {
        AppError::Internal(format!("password hashing task failed: {join_error}"))
    })?;

    blocking_result.map_err(|error| AppError::Internal(format!("password hashing failed: {error}")))
}

/// Verify a plaintext password against a stored Argon2 PHC string.
///
/// A wrong password is a normal business outcome (`Ok(false)`), not a server
/// error. Only malformed stored hashes or internal crypto failures become
/// `AppError::Internal`.
pub async fn verify_password(password: &str, stored_hash: &str) -> Result<bool, AppError> {
    if password.is_empty() || password.len() > MAX_PASSWORD_LENGTH {
        return Ok(false);
    }

    let password = password.to_string();
    let stored_hash = stored_hash.to_string();

    let blocking_result = tokio::task::spawn_blocking(move || {
        let parsed_hash = match PasswordHash::new(&stored_hash) {
            Ok(parsed_hash) => parsed_hash,
            Err(error) => {
                return Err(format!("stored password hash is invalid: {error}"));
            }
        };

        let argon2 = Argon2::default();
        match argon2.verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(PasswordHashError::PasswordInvalid) => Ok(false),
            Err(error) => Err(format!("password verification failed: {error}")),
        }
    })
    .await
    .map_err(|join_error| {
        AppError::Internal(format!("password verification task failed: {join_error}"))
    })?;

    blocking_result.map_err(AppError::Internal)
}

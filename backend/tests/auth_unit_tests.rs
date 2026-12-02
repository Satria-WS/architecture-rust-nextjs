use backend::{
    error::AppError,
    models::user::{LoginRequest, RegisterRequest},
    utils::{
        jwt::{create_jwt_token, parse_user_id_from_claims, verify_jwt_token},
        password::{hash_password, validate_password_length, verify_password},
    },
};
use uuid::Uuid;

const TEST_JWT_SECRET: &str = "test-secret-that-is-at-least-32-characters-long";

// ---------------------------------------------------------------------------
// Password validation
// ---------------------------------------------------------------------------

#[test]
fn rejects_passwords_shorter_than_eight_characters() {
    let result = validate_password_length("1234567");

    assert!(matches!(result, Err(AppError::BadRequest(_))));
}

#[test]
fn rejects_passwords_longer_than_seventy_two_characters() {
    let long_password = "a".repeat(73);

    let result = validate_password_length(&long_password);

    assert!(matches!(result, Err(AppError::BadRequest(_))));
}

#[test]
fn accepts_passwords_at_the_boundaries() {
    assert!(validate_password_length("12345678").is_ok());
    assert!(validate_password_length(&"a".repeat(72)).is_ok());
}

// ---------------------------------------------------------------------------
// Argon2 hashing
// ---------------------------------------------------------------------------

#[tokio::test]
async fn hashes_and_verifies_a_password() {
    let password = "correct horse battery staple";

    let password_hash = hash_password(password)
        .await
        .expect("hashing should succeed");

    assert!(password_hash.starts_with("$argon2"));
    assert!(
        verify_password(password, &password_hash)
            .await
            .expect("verification should succeed")
    );
}

#[tokio::test]
async fn rejects_the_wrong_password() {
    let password_hash = hash_password("correct horse battery staple")
        .await
        .expect("hashing should succeed");

    let is_valid = verify_password("wrong password", &password_hash)
        .await
        .expect("verification should not error");

    assert!(!is_valid);
}

// ---------------------------------------------------------------------------
// JWT creation and verification
// ---------------------------------------------------------------------------

#[test]
fn creates_and_verifies_a_jwt_round_trip() {
    let user_id = Uuid::new_v4();

    let token = create_jwt_token(user_id, TEST_JWT_SECRET).expect("token creation should succeed");
    let claims = verify_jwt_token(&token, TEST_JWT_SECRET).expect("token should verify");
    let parsed_user_id = parse_user_id_from_claims(&claims).expect("subject should contain a UUID");

    assert_eq!(parsed_user_id, user_id);
    assert!(claims.exp > claims.iat);
}

#[test]
fn rejects_a_jwt_signed_with_another_secret() {
    let token =
        create_jwt_token(Uuid::new_v4(), TEST_JWT_SECRET).expect("token creation should succeed");

    let result = verify_jwt_token(&token, "a-different-secret-that-is-also-32-characters-long");

    assert!(matches!(result, Err(AppError::Unauthorized(_))));
}

#[test]
fn rejects_a_malformed_jwt() {
    let result = verify_jwt_token("this.is.not-a-real-token", TEST_JWT_SECRET);

    assert!(matches!(result, Err(AppError::Unauthorized(_))));
}

// ---------------------------------------------------------------------------
// Request validation / normalization
// ---------------------------------------------------------------------------

#[test]
fn registration_trims_name_and_normalizes_email() {
    let request = RegisterRequest {
        name: "  Alice Example  ".to_string(),
        email: "  ALICE@Example.COM  ".to_string(),
        password: "password123".to_string(),
    };

    let validated = request.validate().expect("request should be valid");

    assert_eq!(validated.name, "Alice Example");
    assert_eq!(validated.email, "alice@example.com");
}

#[test]
fn registration_rejects_an_invalid_email() {
    let request = RegisterRequest {
        name: "Alice".to_string(),
        email: "not-an-email".to_string(),
        password: "password123".to_string(),
    };

    let result = request.validate();

    assert!(matches!(result, Err(AppError::BadRequest(_))));
}

#[test]
fn login_normalizes_email_but_keeps_password_untouched() {
    let request = LoginRequest {
        email: "  USER@Example.COM ".to_string(),
        password: "MySecretPassword".to_string(),
    };

    let (email, password) = request.validate().expect("request should be valid");

    assert_eq!(email, "user@example.com");
    assert_eq!(password, "MySecretPassword");
}

#[test]
fn login_rejects_passwords_over_the_hashing_limit() {
    let request = LoginRequest {
        email: "user@example.com".to_string(),
        password: "a".repeat(73),
    };

    let result = request.validate();

    assert!(matches!(result, Err(AppError::BadRequest(_))));
}

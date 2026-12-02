pub mod config;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod utils;

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    http::{
        HeaderValue, Method,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    },
    middleware as axum_middleware,
    routing::{get, post},
};
use sqlx::PgPool;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::{
    config::Config,
    handlers::{auth_handler, health_handler},
    middleware::rate_limit::{RateLimiter, rate_limit_middleware},
};

/// Shared state passed to every route through Axum's `State` extractor.
///
/// `PgPool` is already an `Arc` internally, so cloning `AppState` per request
/// is cheap. `Config` is put behind an `Arc` for the same reason.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub rate_limiter: RateLimiter,
}

impl AppState {
    pub fn new(pool: PgPool, config: Arc<Config>) -> Self {
        // 10 auth attempts per minute per IP is generous for humans and
        // restrictive enough to slow down credential-stuffing scripts.
        let rate_limiter = RateLimiter::new(10, Duration::from_secs(60));

        Self {
            pool,
            config,
            rate_limiter,
        }
    }
}

/// Compose the complete Axum router.
///
/// Keeping route assembly in the library crate lets `main.rs` stay focused on
/// process startup and lets integration tests build the same router later.
pub fn build_router(state: AppState) -> Result<Router, String> {
    let allowed_origin = HeaderValue::from_str(&state.config.frontend_origin).map_err(|_| {
        "FRONTEND_ORIGIN must be a valid origin such as http://localhost:3000".to_string()
    })?;

    let cors_layer = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(allowed_origin))
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([CONTENT_TYPE, ACCEPT, AUTHORIZATION]);

    let rate_limited_routes = Router::new()
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/login", post(auth_handler::login))
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ));

    let router = Router::new()
        .route("/health", get(health_handler::health_check))
        .route("/auth/logout", post(auth_handler::logout))
        .route("/auth/me", get(auth_handler::get_current_user))
        .merge(rate_limited_routes)
        .layer(cors_layer)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    Ok(router)
}

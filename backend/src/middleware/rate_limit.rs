use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderValue, header::RETRY_AFTER},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{AppState, error::AppError};

/// A tiny in-memory sliding-window rate limiter.
///
/// Each IP address keeps the timestamps of its recent requests. On every call
/// we drop timestamps older than the window and reject the request if the
/// remaining count has reached the limit. This is intentionally simple: it is
/// enough for a single Render/Fly instance, and it has no external dependency.
/// A multi-instance deployment should move this state to Redis.
#[derive(Clone)]
pub struct RateLimiter {
    requests_by_ip: Arc<Mutex<HashMap<IpAddr, VecDeque<Instant>>>>,
    max_requests: usize,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            requests_by_ip: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window,
        }
    }

    pub fn window_seconds(&self) -> u64 {
        self.window.as_secs()
    }

    /// Returns `true` when the request is allowed.
    pub fn check_and_record(&self, ip: IpAddr) -> bool {
        let now = Instant::now();

        // A poisoned lock only means another thread panicked while holding it;
        // the map itself is still usable, so recover instead of crashing.
        let mut requests_by_ip = self
            .requests_by_ip
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // Prevent unbounded memory growth from many distinct IPs. This only
        // runs once the map gets large, so it stays cheap in normal use.
        if requests_by_ip.len() > 10_000 {
            requests_by_ip.retain(|_, timestamps| {
                timestamps
                    .back()
                    .is_some_and(|latest| now.duration_since(*latest) < self.window)
            });
        }

        let timestamps = requests_by_ip.entry(ip).or_default();

        while let Some(oldest) = timestamps.front() {
            if now.duration_since(*oldest) >= self.window {
                timestamps.pop_front();
            } else {
                break;
            }
        }

        if timestamps.len() >= self.max_requests {
            return false;
        }

        timestamps.push_back(now);
        true
    }
}

/// Axum middleware applied only to the register and login routes.
pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let client_ip = resolve_client_ip(&request);

    if !state.rate_limiter.check_and_record(client_ip) {
        tracing::warn!(%client_ip, "rate limit exceeded");
        let mut response = AppError::TooManyRequests(
            "Too many attempts. Please wait a moment and try again.".to_string(),
        )
        .into_response();
        response.headers_mut().insert(
            RETRY_AFTER,
            HeaderValue::from_str(&state.rate_limiter.window_seconds().to_string())
                .unwrap_or_else(|_| HeaderValue::from_static("60")),
        );
        return response;
    }

    next.run(request).await
}

/// Render and Fly.io terminate TLS at their proxy and forward the real client
/// address in `X-Forwarded-For`. We fall back to the socket address for local
/// development. We take the LAST hop because a client can spoof earlier values
/// by sending its own `X-Forwarded-For`; the platform proxy appends the address
/// it actually observed at the end of the list.
fn resolve_client_ip(request: &Request) -> IpAddr {
    if let Some(forwarded_for) = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
    {
        let last_ip = forwarded_for.split(',').next_back();

        if let Some(last_ip) = last_ip {
            match last_ip.trim().parse::<IpAddr>() {
                Ok(ip) => return ip,
                Err(_) => {
                    // Fall through to the socket address below.
                }
            }
        }
    }

    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|connect_info| connect_info.0.ip())
        .unwrap_or(IpAddr::from([127, 0, 0, 1]))
}

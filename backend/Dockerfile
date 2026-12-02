# ---------------------------------------------------------------------------
# Build stage
# ---------------------------------------------------------------------------
FROM rust:1-slim-bookworm AS builder

WORKDIR /app

# SQLx uses rustls, so no OpenSSL headers are needed. pkg-config is useful for
# transitive crates that probe native libraries during build.
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Copy dependency manifests first so Docker can cache the expensive dependency
# build when only application source changes.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
COPY migrations ./migrations

# Touch main.rs so Cargo rebuilds the application (the dependency cache above
# stays warm). `sqlx::migrate!` embeds the SQL files from `migrations/`.
RUN touch src/main.rs && cargo build --release --locked

# ---------------------------------------------------------------------------
# Runtime stage
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

# ca-certificates is required for the TLS connection to Neon.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home appuser

WORKDIR /app

COPY --from=builder /app/target/release/backend ./backend

USER appuser

ENV APP_ENV=production
ENV PORT=3001
EXPOSE 3001

CMD ["./backend"]

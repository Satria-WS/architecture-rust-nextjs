/// Application configuration read once at startup.
///
/// Validating configuration here means the server refuses to boot with weak
/// secrets or a misconfigured database URL instead of failing later on a
/// request. `Config` is wrapped in an `Arc` by `AppState`, so cloning it per
/// request is cheap.
#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub app_env: String,
    pub frontend_origin: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url = read_required_env("DATABASE_URL")?;

        if !database_url.starts_with("postgres://") && !database_url.starts_with("postgresql://") {
            return Err("DATABASE_URL must start with postgres:// or postgresql://".to_string());
        }

        let is_local_database = database_url.contains("localhost")
            || database_url.contains("127.0.0.1")
            || database_url.contains("::1");

        // Neon requires TLS. Rejecting a remote URL without `sslmode=require`
        // catches a common copy/paste mistake before any credentials travel.
        if !is_local_database && !database_url.to_lowercase().contains("sslmode=require") {
            return Err(
                "DATABASE_URL must include sslmode=require when connecting to Neon".to_string(),
            );
        }

        let jwt_secret = read_required_env("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            return Err(
                "JWT_SECRET must be at least 32 characters long. Generate one with: openssl rand -base64 48"
                    .to_string(),
            );
        }

        let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        let port = match std::env::var("PORT") {
            Ok(raw_port) => raw_port
                .parse::<u16>()
                .map_err(|_| "PORT must be a number between 1 and 65535".to_string())?,
            Err(_) => 3001,
        };

        let frontend_origin = std::env::var("FRONTEND_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:3000".to_string());

        Ok(Self {
            database_url,
            jwt_secret,
            port,
            app_env,
            frontend_origin,
        })
    }

    /// The production flag controls the `Secure` cookie attribute. Local
    /// development runs over plain HTTP, where a `Secure` cookie would be
    /// rejected by the browser.
    pub fn is_production(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("production")
    }
}

fn read_required_env(key: &str) -> Result<String, String> {
    match std::env::var(key) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        Ok(_) => Err(format!("{key} must not be empty")),
        Err(_) => Err(format!(
            "{key} is missing. Copy .env.example to .env and fill it in."
        )),
    }
}

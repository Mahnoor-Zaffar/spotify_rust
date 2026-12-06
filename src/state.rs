//! Server-only application state: database pool, JWT secret, Leptos options.

use leptos::prelude::LeptosOptions;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;

/// Router state, also provided as Leptos context so server functions can reach
/// the pool (`expect_context::<AppState>()`).
#[derive(Clone, Debug)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub db: PgPool,
    pub jwt_secret: Arc<[u8]>,
}

impl axum::extract::FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}

impl AppState {
    /// Connects, runs migrations, and returns the state. Panics with a readable
    /// message when Postgres is missing — `docker compose up -d` is the fix.
    pub async fn init(leptos_options: LeptosOptions) -> Self {
        let url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://spotify:spotify@localhost:5433/spotify".into());

        let db = PgPoolOptions::new()
            .max_connections(5)
            .connect(&url)
            .await
            .unwrap_or_else(|e| {
                panic!("cannot reach Postgres at {url}: {e}. Run `docker compose up -d`.")
            });

        sqlx::migrate!("./migrations")
            .run(&db)
            .await
            .expect("database migrations failed");

        let jwt_secret: Arc<[u8]> = match std::env::var("JWT_SECRET") {
            Ok(secret) => secret.into_bytes().into(),
            Err(_) => {
                leptos::logging::warn!(
                    "JWT_SECRET is unset: using the development secret. Set it before deploying."
                );
                b"dev-only-insecure-secret".to_vec().into()
            }
        };

        Self {
            leptos_options,
            db,
            jwt_secret,
        }
    }
}

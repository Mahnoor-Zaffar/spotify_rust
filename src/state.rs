//! Server-only application state: database pool, JWT secret, Leptos options.

use leptos::prelude::LeptosOptions;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;

use crate::storage::Storage;

/// Router state, also provided as Leptos context so server functions can reach
/// the pool (`expect_context::<AppState>()`).
#[derive(Clone, Debug)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub db: PgPool,
    pub jwt_secret: Arc<[u8]>,
    pub storage: Storage,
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

        let storage = Storage::connect().await;
        seed_audio(&db, &storage).await;

        Self {
            leptos_options,
            db,
            jwt_secret,
            storage,
        }
    }
}

/// Uploads a placeholder tone for every seeded track that has no object yet, so
/// playback works straight after `docker compose up -d`. Failures only warn:
/// browsing and auth do not depend on RustFS.
async fn seed_audio(db: &PgPool, storage: &Storage) {
    if let Err(e) = storage.ensure_bucket().await {
        leptos::logging::warn!("RustFS unavailable ({e}); audio seeding skipped.");
        return;
    }

    let keys: Vec<(String,)> = match sqlx::query_as("select audio_key from tracks order by id")
        .fetch_all(db)
        .await
    {
        Ok(keys) => keys,
        Err(e) => return leptos::logging::warn!("audio seed query failed: {e}"),
    };

    let mut uploaded = 0;
    for (index, (key,)) in keys.iter().enumerate() {
        if storage.head(key).await.is_ok() {
            continue;
        }
        let hz = 220.0 + (index % 12) as f64 * 20.0;
        if let Err(e) = storage
            .put(key, crate::storage::tone_wav(20, hz), "audio/wav")
            .await
        {
            return leptos::logging::warn!("audio seed upload failed for {key}: {e}");
        }
        uploaded += 1;
    }

    if uploaded > 0 {
        leptos::logging::log!("seeded {uploaded} placeholder audio objects");
    }
}

//! Background jobs (M6). Discover Weekly is rebuilt on startup and then weekly:
//! the catalog is small, so a full recompute is cheaper than tracking deltas.

use sqlx::PgPool;
use std::time::Duration;

const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);

pub fn spawn(db: PgPool) {
    tokio::spawn(async move {
        loop {
            match crate::queries::refresh_discover(&db).await {
                Ok(users) => {
                    leptos::logging::log!("discover weekly refreshed for {users} users");
                }
                Err(e) => leptos::logging::warn!("discover weekly refresh failed: {e}"),
            }
            tokio::time::sleep(WEEK).await;
        }
    });
}

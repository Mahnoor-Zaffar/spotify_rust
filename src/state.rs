//! Server-only application state: database pool, JWT secret, Leptos options.

use leptos::prelude::LeptosOptions;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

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

#[cfg(test)]
impl AppState {
    /// Router tests only: a lazy pool that never dials, and a storage client
    /// that never signs a request. Nothing behind it is reachable.
    pub(crate) async fn for_tests(leptos_options: LeptosOptions) -> Self {
        Self {
            leptos_options,
            db: PgPoolOptions::new()
                .connect_lazy("postgres://test:test@localhost/test")
                .expect("lazy pool"),
            jwt_secret: b"test".to_vec().into(),
            storage: Storage::connect().await,
        }
    }

    /// Router tests that need SQL and S3. `None` when `DATABASE_URL` is unset,
    /// so a plain `cargo test` skips them instead of failing. CI sets it.
    pub(crate) async fn for_integration(leptos_options: LeptosOptions) -> Option<Self> {
        let url = std::env::var("DATABASE_URL").ok()?;
        let db = PgPoolOptions::new()
            .max_connections(5)
            .connect(&url)
            .await
            .ok()?;
        sqlx::migrate!("./migrations").run(&db).await.ok()?;
        Some(Self {
            leptos_options,
            db,
            jwt_secret: b"test-only-secret".to_vec().into(),
            storage: Storage::connect().await,
        })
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
        seed_lyrics(&db).await;
        seed_demo(&db).await;

        Self {
            leptos_options,
            db,
            jwt_secret,
            storage,
        }
    }
}

/// Uploads generated audio for every seeded track that has none, so playback
/// works straight after `docker compose up -d`. Each object lasts the track's
/// announced duration; a size mismatch (the old 20s tones) regenerates it.
/// Failures only warn: browsing and auth do not depend on RustFS.
async fn seed_audio(db: &PgPool, storage: &Storage) {
    if let Err(e) = storage.ensure_bucket().await {
        leptos::logging::warn!("RustFS unavailable ({e}); audio seeding skipped.");
        return;
    }

    let tracks: Vec<(String, i32)> =
        match sqlx::query_as("select audio_key, duration_ms from tracks order by id")
            .fetch_all(db)
            .await
        {
            Ok(tracks) => tracks,
            Err(e) => return leptos::logging::warn!("audio seed query failed: {e}"),
        };

    let mut uploaded = 0;
    for (key, duration_ms) in &tracks {
        let expected = 44 + 8_000u64 * (*duration_ms).max(1) as u64 / 1000;
        if let Ok(head) = storage.head(key).await {
            if head.len == expected {
                continue;
            }
        }
        if let Err(e) = storage
            .put(
                key,
                crate::storage::track_wav(*duration_ms, seed_of(key)),
                "audio/wav",
            )
            .await
        {
            return leptos::logging::warn!("audio seed upload failed for {key}: {e}");
        }
        uploaded += 1;
    }

    if uploaded > 0 {
        leptos::logging::log!("seeded {uploaded} generated audio objects");
    }
}

/// Stable per-track pitch: the same key always produces the same melody.
fn seed_of(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// Fills lyrics for any track that has none. The text is generated, not
/// licensed, like the audio.
async fn seed_lyrics(db: &PgPool) {
    let rows: Vec<(Uuid, String, String)> = match sqlx::query_as(
        "select t.id, t.title, ar.name
         from tracks t
         join artists ar on ar.id = t.artist_id
         where t.lyrics is null",
    )
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(e) => return leptos::logging::warn!("lyrics seed query failed: {e}"),
    };

    for (id, title, artist) in &rows {
        let text = placeholder_lyrics(title, artist);
        if let Err(e) = sqlx::query("update tracks set lyrics = $2 where id = $1")
            .bind(id)
            .bind(&text)
            .execute(db)
            .await
        {
            return leptos::logging::warn!("lyrics seed failed for {title}: {e}");
        }
    }

    if !rows.is_empty() {
        leptos::logging::log!("seeded lyrics for {} tracks", rows.len());
    }
}

/// Deterministic, so the seed is idempotent and testable.
fn placeholder_lyrics(title: &str, artist: &str) -> String {
    format!(
        "[Verse 1]\n\
         {title}, and the room goes quiet\n\
         {artist} on a borrowed night\n\
         Every window holds a little light\n\
         \n\
         [Chorus]\n\
         Sing it back until the morning finds us\n\
         {title}, {title}\n\
         \n\
         [Outro]\n\
         (placeholder lyrics for the demo catalog)"
    )
}

const DEMO_EMAIL: &str = "demo@example.com";
const OTHER_EMAIL: &str = "rita@example.com";
const DEMO_PASSWORD: &str = "hunter2hunter2";

/// Two accounts with a little collection each, so a fresh clone opens with a
/// library, a feed and a Discover Weekly instead of blank pages. Idempotent: an
/// account that already has playlists is left alone.
async fn seed_demo(db: &PgPool) {
    let Some(demo) = ensure_user(db, DEMO_EMAIL, "Demo Listener").await else {
        return;
    };
    let Some(other) = ensure_user(db, OTHER_EMAIL, "Rita Okafor").await else {
        return;
    };

    let tracks: Vec<Uuid> =
        match sqlx::query_as::<_, (Uuid,)>("select id from tracks order by title limit 6")
            .fetch_all(db)
            .await
        {
            Ok(rows) if rows.len() == 6 => rows.into_iter().map(|(id,)| id).collect(),
            _ => return leptos::logging::warn!("demo seed skipped: catalog is empty"),
        };
    let albums: Vec<(Uuid,)> = match sqlx::query_as("select id from albums order by title limit 1")
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return leptos::logging::warn!("demo seed album lookup failed: {e}"),
    };
    let artists: Vec<(Uuid,)> = match sqlx::query_as("select id from artists order by name limit 1")
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return leptos::logging::warn!("demo seed artist lookup failed: {e}"),
    };

    let seeded = crate::queries::playlists(db, demo)
        .await
        .map(|list| !list.is_empty())
        .unwrap_or(false);

    if !seeded {
        match crate::queries::create_playlist(db, demo, "Late night").await {
            Ok(playlist) => {
                for track in &tracks[..5] {
                    let _ = crate::queries::add_to_playlist(db, demo, playlist.id, *track).await;
                }
            }
            Err(e) => leptos::logging::warn!("demo playlist seed failed: {e}"),
        }

        for track in &tracks[..3] {
            let _ = crate::queries::set_liked(db, demo, *track, true).await;
        }
        if let Some((album,)) = albums.first() {
            let _ = crate::queries::set_album_saved(db, demo, *album, true).await;
        }
        if let Some((artist,)) = artists.first() {
            let _ = crate::queries::set_artist_followed(db, demo, *artist, true).await;
        }

        // The other account publishes something, so the feed has an item.
        if let Ok(playlist) = crate::queries::create_playlist(db, other, "Rita radio").await {
            let _ = crate::queries::add_to_playlist(db, other, playlist.id, tracks[1]).await;
            let _ = crate::queries::set_playlist_public(db, other, playlist.id, true).await;
        }
        let _ = crate::queries::set_liked(db, other, tracks[1], true).await;
        let _ = crate::queries::set_user_followed(db, demo, other, true).await;

        leptos::logging::log!("seeded demo accounts ({DEMO_EMAIL} / {OTHER_EMAIL})");
    }
}

async fn ensure_user(db: &PgPool, email: &str, display_name: &str) -> Option<Uuid> {
    match crate::queries::user_by_email(db, email).await {
        Ok(Some((user, _))) => Some(user.id),
        Ok(None) => {
            let hash = crate::auth::hash_password(DEMO_PASSWORD).ok()?;
            crate::queries::create_user(db, email, display_name, &hash)
                .await
                .ok()
                .map(|user| user.id)
        }
        Err(e) => {
            leptos::logging::warn!("demo seed user lookup failed: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::placeholder_lyrics;

    #[test]
    fn placeholder_lyrics_name_the_track_and_artist() {
        let text = placeholder_lyrics("Counterweight", "Atlas in Reverse");
        assert!(text.contains("Counterweight"));
        assert!(text.contains("Atlas in Reverse"));
        assert!(text.starts_with("[Verse 1]"));
        // deterministic: same inputs, same stanza
        assert_eq!(
            text,
            placeholder_lyrics("Counterweight", "Atlas in Reverse")
        );
    }
}

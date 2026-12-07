//! Catalog and user queries. Server-only: plain runtime-checked sqlx queries, so
//! `cargo test`/CI never needs a live database (see D-013).

use crate::models::{Album, CurrentUser, Track};
use sqlx::{PgPool, Result};
use uuid::Uuid;

fn to_track((id, title, artist, album, duration_ms): (Uuid, String, String, String, i32)) -> Track {
    Track {
        id,
        title,
        artist,
        album,
        duration_ms,
    }
}

pub async fn albums(db: &PgPool) -> Result<Vec<Album>> {
    let rows: Vec<(Uuid, String, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.name, al.released_year
         from albums al
         join artists ar on ar.id = al.artist_id
         order by al.title",
    )
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, title, artist, released_year)| Album {
            id,
            title,
            artist,
            released_year,
        })
        .collect())
}

pub async fn tracks(db: &PgPool) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from tracks t
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         order by ar.name, al.released_year, t.track_no",
    )
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn search_tracks(db: &PgPool, needle: &str) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from tracks t
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         where t.title ilike $1 or ar.name ilike $1 or al.title ilike $1
         order by t.title
         limit 50",
    )
    .bind(format!("%{needle}%"))
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn create_user(
    db: &PgPool,
    email: &str,
    display_name: &str,
    password_hash: &str,
) -> Result<CurrentUser> {
    let row: (Uuid, String, String) = sqlx::query_as(
        "insert into users (email, display_name, password_hash)
         values ($1, $2, $3)
         returning id, email, display_name",
    )
    .bind(email)
    .bind(display_name)
    .bind(password_hash)
    .fetch_one(db)
    .await?;

    Ok(user_from_row(row))
}

/// Returns the stored hash too: login needs it, nothing else does.
pub async fn user_by_email(db: &PgPool, email: &str) -> Result<Option<(CurrentUser, String)>> {
    let row: Option<(Uuid, String, String, String)> =
        sqlx::query_as("select id, email, display_name, password_hash from users where email = $1")
            .bind(email)
            .fetch_optional(db)
            .await?;

    Ok(row.map(|(id, email, display_name, hash)| {
        (
            CurrentUser {
                id,
                email,
                display_name,
            },
            hash,
        )
    }))
}

pub async fn user_by_id(db: &PgPool, id: Uuid) -> Result<Option<CurrentUser>> {
    let row: Option<(Uuid, String, String)> =
        sqlx::query_as("select id, email, display_name from users where id = $1")
            .bind(id)
            .fetch_optional(db)
            .await?;

    Ok(row.map(user_from_row))
}

/// The RustFS object key for playback. `None` when the track does not exist.
pub async fn track_audio(db: &PgPool, id: Uuid) -> Result<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("select audio_key from tracks where id = $1")
        .bind(id)
        .fetch_optional(db)
        .await?;

    Ok(row.map(|(key,)| key))
}

fn user_from_row((id, email, display_name): (Uuid, String, String)) -> CurrentUser {
    CurrentUser {
        id,
        email,
        display_name,
    }
}

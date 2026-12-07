//! Catalog and user queries. Server-only: plain runtime-checked sqlx queries, so
//! `cargo test`/CI never needs a live database (see D-013).

use crate::models::{Album, Artist, CurrentUser, Playlist, PlaylistDetail, Track};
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

fn to_album(
    (id, title, artist_id, artist, released_year): (Uuid, String, Uuid, String, i32),
) -> Album {
    Album {
        id,
        title,
        artist_id,
        artist,
        released_year,
    }
}

pub async fn albums(db: &PgPool) -> Result<Vec<Album>> {
    let rows: Vec<(Uuid, String, Uuid, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.id, ar.name, al.released_year
         from albums al
         join artists ar on ar.id = al.artist_id
         order by al.title",
    )
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_album).collect())
}

/// One page of the whole catalog, in a stable order so offsets do not repeat rows.
pub async fn tracks_page(db: &PgPool, offset: i64, limit: i64) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from tracks t
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         order by ar.name, al.released_year, al.title, t.track_no
         limit $1 offset $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn artist(db: &PgPool, id: Uuid) -> Result<Option<Artist>> {
    let row: Option<(Uuid, String)> = sqlx::query_as("select id, name from artists where id = $1")
        .bind(id)
        .fetch_optional(db)
        .await?;

    Ok(row.map(|(id, name)| Artist { id, name }))
}

pub async fn albums_by_artist(db: &PgPool, artist: Uuid) -> Result<Vec<Album>> {
    let rows: Vec<(Uuid, String, Uuid, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.id, ar.name, al.released_year
         from albums al
         join artists ar on ar.id = al.artist_id
         where al.artist_id = $1
         order by al.released_year, al.title",
    )
    .bind(artist)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_album).collect())
}

pub async fn tracks_by_artist(db: &PgPool, artist: Uuid) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from tracks t
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         where t.artist_id = $1
         order by al.released_year, al.title, t.track_no",
    )
    .bind(artist)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn album(db: &PgPool, id: Uuid) -> Result<Option<Album>> {
    let row: Option<(Uuid, String, Uuid, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.id, ar.name, al.released_year
         from albums al
         join artists ar on ar.id = al.artist_id
         where al.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(to_album))
}

pub async fn tracks_by_album(db: &PgPool, album: Uuid) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from tracks t
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         where t.album_id = $1
         order by t.track_no",
    )
    .bind(album)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn search_artists(db: &PgPool, needle: &str) -> Result<Vec<Artist>> {
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("select id, name from artists where name ilike $1 order by name limit 10")
            .bind(format!("%{needle}%"))
            .fetch_all(db)
            .await?;

    Ok(rows
        .into_iter()
        .map(|(id, name)| Artist { id, name })
        .collect())
}

pub async fn search_albums(db: &PgPool, needle: &str) -> Result<Vec<Album>> {
    let pattern = format!("%{needle}%");
    let rows: Vec<(Uuid, String, Uuid, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.id, ar.name, al.released_year
         from albums al
         join artists ar on ar.id = al.artist_id
         where al.title ilike $1 or ar.name ilike $1
         order by al.title
         limit 10",
    )
    .bind(pattern)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_album).collect())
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

// --- Collections (M4) -------------------------------------------------------
// Every statement filters on `user_id`, so a foreign id behaves like a missing one.

pub async fn playlists(db: &PgPool, user: Uuid) -> Result<Vec<Playlist>> {
    let rows: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "select p.id, p.title, count(pt.track_id)
         from playlists p
         left join playlist_tracks pt on pt.playlist_id = p.id
         where p.user_id = $1
         group by p.id
         order by p.created_at desc",
    )
    .bind(user)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, title, track_count)| Playlist {
            id,
            title,
            track_count,
        })
        .collect())
}

pub async fn playlist(db: &PgPool, user: Uuid, id: Uuid) -> Result<Option<PlaylistDetail>> {
    let title: Option<(String,)> =
        sqlx::query_as("select title from playlists where id = $1 and user_id = $2")
            .bind(id)
            .bind(user)
            .fetch_optional(db)
            .await?;

    let Some((title,)) = title else {
        return Ok(None);
    };

    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from playlist_tracks pt
         join tracks t on t.id = pt.track_id
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         where pt.playlist_id = $1
         order by pt.position",
    )
    .bind(id)
    .fetch_all(db)
    .await?;

    Ok(Some(PlaylistDetail {
        id,
        title,
        tracks: rows.into_iter().map(to_track).collect(),
    }))
}

pub async fn create_playlist(db: &PgPool, user: Uuid, title: &str) -> Result<Playlist> {
    let (id,): (Uuid,) =
        sqlx::query_as("insert into playlists (user_id, title) values ($1, $2) returning id")
            .bind(user)
            .bind(title)
            .fetch_one(db)
            .await?;

    Ok(Playlist {
        id,
        title: title.to_string(),
        track_count: 0,
    })
}

/// `false` when the playlist is not the caller's.
pub async fn rename_playlist(db: &PgPool, user: Uuid, id: Uuid, title: &str) -> Result<bool> {
    let done = sqlx::query("update playlists set title = $3 where id = $1 and user_id = $2")
        .bind(id)
        .bind(user)
        .bind(title)
        .execute(db)
        .await?
        .rows_affected();

    Ok(done > 0)
}

pub async fn delete_playlist(db: &PgPool, user: Uuid, id: Uuid) -> Result<bool> {
    let done = sqlx::query("delete from playlists where id = $1 and user_id = $2")
        .bind(id)
        .bind(user)
        .execute(db)
        .await?
        .rows_affected();

    Ok(done > 0)
}

/// Appends at the end; a track already in the playlist stays where it is.
pub async fn add_to_playlist(db: &PgPool, user: Uuid, playlist: Uuid, track: Uuid) -> Result<bool> {
    let done = sqlx::query(
        "insert into playlist_tracks (playlist_id, track_id, position)
         select p.id, $3, coalesce(
             (select max(pt.position) + 1 from playlist_tracks pt where pt.playlist_id = p.id), 0)
         from playlists p
         where p.id = $1 and p.user_id = $2 and exists (select 1 from tracks where id = $3)
         on conflict do nothing",
    )
    .bind(playlist)
    .bind(user)
    .bind(track)
    .execute(db)
    .await?
    .rows_affected();

    Ok(done > 0)
}

pub async fn remove_from_playlist(
    db: &PgPool,
    user: Uuid,
    playlist: Uuid,
    track: Uuid,
) -> Result<bool> {
    let done = sqlx::query(
        "delete from playlist_tracks pt
         using playlists p
         where pt.playlist_id = $1 and pt.track_id = $3
           and p.id = pt.playlist_id and p.user_id = $2",
    )
    .bind(playlist)
    .bind(user)
    .bind(track)
    .execute(db)
    .await?
    .rows_affected();

    Ok(done > 0)
}

/// Rewrites `position` to the client's order, which is what a drag produces.
pub async fn reorder_playlist(
    db: &PgPool,
    user: Uuid,
    playlist: Uuid,
    order: &[Uuid],
) -> Result<()> {
    let owned: Option<(Uuid,)> =
        sqlx::query_as("select id from playlists where id = $1 and user_id = $2")
            .bind(playlist)
            .bind(user)
            .fetch_optional(db)
            .await?;

    if owned.is_none() {
        return Ok(());
    }

    let mut tx = db.begin().await?;
    for (position, track) in order.iter().enumerate() {
        sqlx::query(
            "update playlist_tracks set position = $3
             where playlist_id = $1 and track_id = $2",
        )
        .bind(playlist)
        .bind(track)
        .bind(position as i32)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

pub async fn liked_tracks(db: &PgPool, user: Uuid) -> Result<Vec<Track>> {
    let rows: Vec<(Uuid, String, String, String, i32)> = sqlx::query_as(
        "select t.id, t.title, ar.name, al.title, t.duration_ms
         from liked_tracks l
         join tracks t on t.id = l.track_id
         join artists ar on ar.id = t.artist_id
         join albums al on al.id = t.album_id
         where l.user_id = $1
         order by l.liked_at desc",
    )
    .bind(user)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_track).collect())
}

pub async fn liked_ids(db: &PgPool, user: Uuid) -> Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as("select track_id from liked_tracks where user_id = $1")
        .bind(user)
        .fetch_all(db)
        .await?;

    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn set_liked(db: &PgPool, user: Uuid, track: Uuid, liked: bool) -> Result<()> {
    if liked {
        sqlx::query(
            "insert into liked_tracks (user_id, track_id) values ($1, $2)
             on conflict do nothing",
        )
        .bind(user)
        .bind(track)
        .execute(db)
        .await?;
    } else {
        sqlx::query("delete from liked_tracks where user_id = $1 and track_id = $2")
            .bind(user)
            .bind(track)
            .execute(db)
            .await?;
    }
    Ok(())
}

pub async fn saved_albums(db: &PgPool, user: Uuid) -> Result<Vec<Album>> {
    let rows: Vec<(Uuid, String, Uuid, String, i32)> = sqlx::query_as(
        "select al.id, al.title, ar.id, ar.name, al.released_year
         from saved_albums s
         join albums al on al.id = s.album_id
         join artists ar on ar.id = al.artist_id
         where s.user_id = $1
         order by s.saved_at desc",
    )
    .bind(user)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(to_album).collect())
}

pub async fn saved_album_ids(db: &PgPool, user: Uuid) -> Result<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as("select album_id from saved_albums where user_id = $1")
        .bind(user)
        .fetch_all(db)
        .await?;

    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn set_album_saved(db: &PgPool, user: Uuid, album: Uuid, saved: bool) -> Result<()> {
    if saved {
        sqlx::query(
            "insert into saved_albums (user_id, album_id) values ($1, $2)
             on conflict do nothing",
        )
        .bind(user)
        .bind(album)
        .execute(db)
        .await?;
    } else {
        sqlx::query("delete from saved_albums where user_id = $1 and album_id = $2")
            .bind(user)
            .bind(album)
            .execute(db)
            .await?;
    }
    Ok(())
}

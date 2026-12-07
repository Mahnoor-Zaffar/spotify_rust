//! Server functions: the only RPC surface between the WASM client and the
//! server. Each one runs inline during SSR and over `POST /api` in the browser.

// `library`, `playlist` and `personal` generate structs of those names, so the
// model types stay path-qualified here.
// Server fn names generate structs with the same name (`artist_detail` →
// `ArtistDetail`), so the two detail models stay path-qualified.
use crate::models::{Album, CurrentUser, PlaylistDetail, SearchResults, Track};
use leptos::prelude::*;
use uuid::Uuid;

#[cfg(feature = "ssr")]
const MIN_PASSWORD: usize = 8;

#[server]
pub async fn albums() -> Result<Vec<Album>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::queries::albums(&state.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

/// One page of the catalog; the browse page fetches these as it scrolls.
#[server]
pub async fn tracks_page(offset: i64, limit: i64) -> Result<Vec<Track>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::queries::tracks_page(&state.db, offset.max(0), limit.clamp(1, 100))
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn artist_detail(id: Uuid) -> Result<Option<crate::models::ArtistDetail>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let artist = crate::queries::artist(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    let Some(artist) = artist else {
        return Ok(None);
    };
    let albums = crate::queries::albums_by_artist(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    let tracks = crate::queries::tracks_by_artist(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(Some(crate::models::ArtistDetail {
        artist,
        albums,
        tracks,
    }))
}

#[server]
pub async fn album_detail(id: Uuid) -> Result<Option<crate::models::AlbumDetail>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let album = crate::queries::album(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    let Some(album) = album else {
        return Ok(None);
    };
    let tracks = crate::queries::tracks_by_album(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(Some(crate::models::AlbumDetail { album, tracks }))
}

/// Artists, albums and songs for one query, each capped by its query.
#[server]
pub async fn search(query: String) -> Result<SearchResults, ServerFnError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(SearchResults::default());
    }
    let state = expect_context::<crate::state::AppState>();
    let db = &state.db;
    let fail = |e: sqlx::Error| ServerFnError::new(e.to_string());
    Ok(SearchResults {
        artists: crate::queries::search_artists(db, query)
            .await
            .map_err(fail)?,
        albums: crate::queries::search_albums(db, query)
            .await
            .map_err(fail)?,
        tracks: crate::queries::search_tracks(db, query)
            .await
            .map_err(fail)?,
    })
}

#[server]
pub async fn search_tracks(query: String) -> Result<Vec<Track>, ServerFnError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let state = expect_context::<crate::state::AppState>();
    crate::queries::search_tracks(&state.db, query)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn signup(
    email: String,
    display_name: String,
    password: String,
) -> Result<CurrentUser, ServerFnError> {
    let email = email.trim().to_lowercase();
    let display_name = display_name.trim().to_string();

    if !valid_email(&email) {
        return Err(ServerFnError::new("Enter a valid email address."));
    }
    if display_name.is_empty() || display_name.chars().count() > 40 {
        return Err(ServerFnError::new("Display name must be 1–40 characters."));
    }
    if password.chars().count() < MIN_PASSWORD {
        return Err(ServerFnError::new(format!(
            "Password needs at least {MIN_PASSWORD} characters."
        )));
    }

    let state = expect_context::<crate::state::AppState>();
    let hash = crate::auth::hash_password(&password).map_err(ServerFnError::new)?;

    let user = match crate::queries::create_user(&state.db, &email, &display_name, &hash).await {
        Ok(user) => user,
        Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("23505") => {
            return Err(ServerFnError::new("That email is already registered."))
        }
        Err(e) => return Err(ServerFnError::new(e.to_string())),
    };

    start_session(&state, user.id)?;
    Ok(user)
}

#[server]
pub async fn login(email: String, password: String) -> Result<CurrentUser, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let email = email.trim().to_lowercase();

    let found = crate::queries::user_by_email(&state.db, &email)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // Same message for unknown email and wrong password: don't leak which one.
    let (user, hash) = found.ok_or_else(|| ServerFnError::new("Invalid email or password."))?;

    if !crate::auth::verify_password(&password, &hash) {
        return Err(ServerFnError::new("Invalid email or password."));
    }

    start_session(&state, user.id)?;
    Ok(user)
}

#[server]
pub async fn logout() -> Result<(), ServerFnError> {
    let header = axum::http::HeaderValue::from_str(&crate::auth::clear_session_header())
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    expect_context::<leptos_axum::ResponseOptions>()
        .insert_header(axum::http::header::SET_COOKIE, header);
    Ok(())
}

#[server]
pub async fn session_user() -> Result<Option<CurrentUser>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(id) = current_user(&state).await else {
        return Ok(None);
    };

    crate::queries::user_by_id(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn library() -> Result<Option<crate::models::Library>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(None);
    };

    let playlists = db(crate::queries::playlists(&state.db, user)).await?;
    let albums = db(crate::queries::saved_albums(&state.db, user)).await?;
    let artists = db(crate::queries::followed_artists(&state.db, user)).await?;
    Ok(Some(crate::models::Library {
        playlists,
        albums,
        artists,
    }))
}

#[server]
pub async fn playlist(id: Uuid) -> Result<Option<PlaylistDetail>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(None);
    };

    db(crate::queries::playlist(&state.db, user, id)).await
}

#[server]
pub async fn liked_tracks() -> Result<Option<Vec<Track>>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(None);
    };

    db(crate::queries::liked_tracks(&state.db, user))
        .await
        .map(Some)
}

/// Likes and saved albums for the signed-in user, empty when signed out.
#[server]
pub async fn personal() -> Result<crate::models::Personal, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(crate::models::Personal::default());
    };

    Ok(crate::models::Personal {
        liked: db(crate::queries::liked_ids(&state.db, user)).await?,
        saved_albums: db(crate::queries::saved_album_ids(&state.db, user)).await?,
        followed_artists: db(crate::queries::artist_followed_ids(&state.db, user)).await?,
    })
}

#[server]
pub async fn create_playlist(title: String) -> Result<crate::models::Playlist, ServerFnError> {
    let title = clean_title(&title)?;
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;

    db(crate::queries::create_playlist(&state.db, user, &title)).await
}

#[server]
pub async fn rename_playlist(id: Uuid, title: String) -> Result<(), ServerFnError> {
    let title = clean_title(&title)?;
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;

    let ok = db(crate::queries::rename_playlist(&state.db, user, id, &title)).await?;
    if ok {
        Ok(())
    } else {
        Err(ServerFnError::new("Playlist not found."))
    }
}

#[server]
pub async fn delete_playlist(id: Uuid) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::delete_playlist(&state.db, user, id)).await?;
    Ok(())
}

#[server]
pub async fn add_to_playlist(playlist: Uuid, track: Uuid) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::add_to_playlist(
        &state.db, user, playlist, track,
    ))
    .await?;
    Ok(())
}

#[server]
pub async fn remove_from_playlist(playlist: Uuid, track: Uuid) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::remove_from_playlist(
        &state.db, user, playlist, track,
    ))
    .await?;
    Ok(())
}

// JSON input: url-encoding cannot carry a `Vec<Uuid>`.
#[server(input = leptos::server_fn::codec::Json)]
pub async fn reorder_playlist(playlist: Uuid, tracks: Vec<Uuid>) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::reorder_playlist(
        &state.db, user, playlist, &tracks,
    ))
    .await
}

#[server]
pub async fn set_liked(track: Uuid, liked: bool) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::set_liked(&state.db, user, track, liked)).await
}

#[server]
pub async fn set_album_saved(album: Uuid, saved: bool) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::set_album_saved(
        &state.db, user, album, saved,
    ))
    .await
}

#[cfg(feature = "ssr")]
/// The caller's id, when the session cookie is present and valid.
async fn current_user(state: &crate::state::AppState) -> Option<Uuid> {
    let headers = leptos_axum::extract::<axum::http::HeaderMap>().await.ok()?;
    let token = crate::auth::session_cookie(&headers)?;
    crate::auth::user_from_token(token, &state.jwt_secret, crate::auth::now_secs())
}

#[cfg(feature = "ssr")]
async fn require_user(state: &crate::state::AppState) -> Result<Uuid, ServerFnError> {
    current_user(state)
        .await
        .ok_or_else(|| ServerFnError::new("Sign in to use your library."))
}

#[cfg(feature = "ssr")]
async fn db<T>(
    query: impl std::future::Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, ServerFnError> {
    query.await.map_err(|e| ServerFnError::new(e.to_string()))
}

#[cfg(feature = "ssr")]
fn clean_title(title: &str) -> Result<String, ServerFnError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(ServerFnError::new("Give the playlist a name."));
    }
    if title.chars().count() > 120 {
        return Err(ServerFnError::new(
            "Playlist names are limited to 120 characters.",
        ));
    }
    Ok(title.to_string())
}

#[cfg(feature = "ssr")]
fn valid_email(email: &str) -> bool {
    let (local, domain) = match email.split_once('@') {
        Some(parts) => parts,
        None => return false,
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && email.len() <= 254
        && !email.contains(char::is_whitespace)
}

#[cfg(feature = "ssr")]
fn start_session(state: &crate::state::AppState, user_id: Uuid) -> Result<(), ServerFnError> {
    let token = crate::auth::issue_token(user_id, &state.jwt_secret, crate::auth::now_secs())
        .ok_or_else(|| ServerFnError::new("Could not start a session."))?;

    let header = axum::http::HeaderValue::from_str(&crate::auth::session_header(&token))
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    expect_context::<leptos_axum::ResponseOptions>()
        .insert_header(axum::http::header::SET_COOKIE, header);
    Ok(())
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::valid_email;

    #[test]
    fn email_validation() {
        assert!(valid_email("a@b.co"));
        assert!(valid_email("first.last+tag@example.com"));
        assert!(!valid_email("nope"));
        assert!(!valid_email("nope@"));
        assert!(!valid_email("@example.com"));
        assert!(!valid_email("a@b"));
        assert!(!valid_email("a b@example.com"));
        assert!(!valid_email(&format!("{}@example.com", "x".repeat(250))));
    }
}

// --- Social + recs (M6) -----------------------------------------------------

#[server]
pub async fn set_artist_followed(artist: Uuid, followed: bool) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    db(crate::queries::set_artist_followed(
        &state.db, user, artist, followed,
    ))
    .await?;
    Ok(())
}

#[server]
pub async fn set_user_followed(user: Uuid, followed: bool) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let me = require_user(&state).await?;
    if user == me {
        return Err(ServerFnError::new("You cannot follow yourself."));
    }
    db(crate::queries::set_user_followed(
        &state.db, me, user, followed,
    ))
    .await?;
    Ok(())
}

#[server]
pub async fn set_playlist_public(id: Uuid, public: bool) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let user = require_user(&state).await?;
    let ok = db(crate::queries::set_playlist_public(
        &state.db, user, id, public,
    ))
    .await?;
    if ok {
        Ok(())
    } else {
        Err(ServerFnError::new("Playlist not found."))
    }
}

/// A public playlist is readable signed out; a private one reads as missing.
#[server]
pub async fn public_playlist(id: Uuid) -> Result<Option<PlaylistDetail>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    db(crate::queries::public_playlist(&state.db, id)).await
}

#[server]
pub async fn feed() -> Result<Option<crate::models::Feed>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(None);
    };

    Ok(Some(crate::models::Feed {
        people: db(crate::queries::people(&state.db, user)).await?,
        items: db(crate::queries::feed(&state.db, user)).await?,
    }))
}

#[server]
pub async fn discover_weekly() -> Result<Option<Vec<Track>>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let Some(user) = current_user(&state).await else {
        return Ok(None);
    };

    db(crate::queries::discover_weekly(&state.db, user))
        .await
        .map(Some)
}

/// Public: the catalog is browseable signed out, so are its lyrics.
#[server]
pub async fn lyrics(track: Uuid) -> Result<Option<String>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    db(crate::queries::lyrics(&state.db, track)).await
}

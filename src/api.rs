//! Server functions: the only RPC surface between the WASM client and the
//! server. Each one runs inline during SSR and over `POST /api` in the browser.

use crate::models::{Album, CurrentUser, Track};
use leptos::prelude::*;
#[cfg(feature = "ssr")]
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

#[server]
pub async fn tracks() -> Result<Vec<Track>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::queries::tracks(&state.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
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
    let headers = leptos_axum::extract::<axum::http::HeaderMap>().await?;

    let Some(token) = crate::auth::session_cookie(&headers) else {
        return Ok(None);
    };
    let Some(id) = crate::auth::user_from_token(token, &state.jwt_secret, crate::auth::now_secs())
    else {
        return Ok(None);
    };

    crate::queries::user_by_id(&state.db, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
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

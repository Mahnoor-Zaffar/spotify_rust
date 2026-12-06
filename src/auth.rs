//! Password hashing and the HttpOnly session cookie. Server-only.

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::http::HeaderMap;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const COOKIE: &str = "session";
pub const SESSION_SECS: u64 = 7 * 24 * 60 * 60;

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

pub fn hash_password(password: &str) -> Result<String, String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn issue_token(user_id: Uuid, secret: &[u8], now: u64) -> Option<String> {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: now + SESSION_SECS,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret).ok()?,
    )
    .ok()
}

/// `None` for a missing, tampered with, or expired token.
pub fn user_from_token(token: &str, secret: &[u8], now: u64) -> Option<Uuid> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret).ok()?,
        &Validation::new(Algorithm::HS256),
    )
    .ok()?;
    (data.claims.exp > now)
        .then(|| data.claims.sub.parse().ok())
        .flatten()
}

/// `session=…` out of the `Cookie` header. Hand-rolled to avoid a cookie crate
/// for one header: values are base64url JWTs, so no quoting or commas.
pub fn session_cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|pair| pair.trim().strip_prefix("session="))
        .next()
}

pub fn session_header(token: &str) -> String {
    format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_SECS}")
}

pub fn clear_session_header() -> String {
    format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"test-secret";

    #[test]
    fn password_round_trip() {
        let hash = hash_password("correct horse battery staple").unwrap();
        assert!(verify_password("correct horse battery staple", &hash));
        assert!(!verify_password("wrong password", &hash));
        assert!(!verify_password(
            "correct horse battery staple",
            "not a hash"
        ));
    }

    #[test]
    fn token_round_trip_and_expiry() {
        // Use real time: jsonwebtoken itself rejects a token whose `exp` is in
        // the past, so a made-up timestamp would fail before our own check.
        let now = now_secs();
        let id = Uuid::new_v4();
        let token = issue_token(id, SECRET, now).unwrap();
        assert_eq!(user_from_token(&token, SECRET, now), Some(id));
        assert_eq!(
            user_from_token(&token, SECRET, now + SESSION_SECS + 1),
            None
        );
        assert_eq!(user_from_token(&token, b"other-secret", now), None);
        assert_eq!(user_from_token("garbage", SECRET, now), None);
    }

    #[test]
    fn reads_session_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::COOKIE,
            "theme=dark; session=abc.def.ghi; other=1".parse().unwrap(),
        );
        assert_eq!(session_cookie(&headers), Some("abc.def.ghi"));

        headers.remove(axum::http::header::COOKIE);
        assert_eq!(session_cookie(&headers), None);
    }
}

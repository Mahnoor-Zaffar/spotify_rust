//! The HTTP surface that is not a Leptos server function: an OpenAPI 3.1
//! document and a self-contained HTML view, both built from one table so the
//! two cannot drift.

use axum::http::header;
use axum::response::{Html, IntoResponse};

struct Endpoint {
    method: &'static str,
    path: &'static str,
    summary: &'static str,
}

const ENDPOINTS: &[Endpoint] = &[
    Endpoint {
        method: "get",
        path: "/health",
        summary: "Liveness probe; 200 ok.",
    },
    Endpoint {
        method: "get",
        path: "/api/stream/{id}",
        summary: "Range-aware audio proxy: 200, 206 with Content-Range, or 404.",
    },
    Endpoint {
        method: "get",
        path: "/api/cover/{id}",
        summary: "Deterministic SVG artwork for an album, artist or track id.",
    },
    Endpoint {
        method: "get",
        path: "/api/openapi.json",
        summary: "This document.",
    },
];

/// Leptos server functions, invoked as `POST /api/albums14928250617292686457`.
/// The hash is per build, so the spec documents the family, not each URL.
const SERVER_FNS: &str = "albums, tracks_page, search, artist_detail, album_detail, lyrics, \
signup, login, logout, session_user, library, playlist, public_playlist, liked_tracks, personal, \
create_playlist, rename_playlist, delete_playlist, add_to_playlist, remove_from_playlist, \
reorder_playlist, set_liked, set_album_saved, set_artist_followed, set_user_followed, \
set_playlist_public, feed, discover_weekly";

pub async fn spec() -> impl IntoResponse {
    let paths = ENDPOINTS
        .iter()
        .map(|endpoint| {
            format!(
                r#""{}": {{ "{}": {{ "summary": "{}", "responses": {{ "200": {{ "description": "OK" }} }} }} }}"#,
                endpoint.path, endpoint.method, endpoint.summary
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    let body = format!(
        r#"{{"openapi":"3.1.0","info":{{"title":"spotify_rust","version":"0.1.0","description":"Server functions are POSTed to /api/<function><build-hash> with a url-encoded body (JSON for reorder_playlist) and reply with JSON. Functions: {}."}},"paths":{{{}}}}}"#,
        SERVER_FNS, paths
    );
    ([(header::CONTENT_TYPE, "application/json")], body)
}

pub async fn html() -> Html<String> {
    let rows = ENDPOINTS
        .iter()
        .map(|endpoint| {
            format!(
                "<tr><td><code>{}</code></td><td><code>{}</code></td><td>{}</td></tr>",
                endpoint.method.to_uppercase(),
                endpoint.path,
                endpoint.summary
            )
        })
        .collect::<Vec<_>>()
        .join("");

    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8"/>
    <meta name="viewport" content="width=device-width, initial-scale=1"/>
    <title>API · spotify_rust</title>
    <link rel="icon" href="/icon.svg" type="image/svg+xml"/>
    <style>
      body {{ margin: 0 auto; max-width: 820px; padding: 32px 20px 64px;
             background: #121212; color: #eee;
             font: 16px/1.6 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }}
      a {{ color: #1db954; }}
      code {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 0.92em; }}
      h1 {{ font-size: 1.9rem; margin: 0 0 4px; }}
      p {{ color: #b3b3b3; }}
      table {{ width: 100%; border-collapse: collapse; margin: 20px 0; }}
      th, td {{ padding: 10px 12px; text-align: left; border-bottom: 1px solid #2a2a2a;
                vertical-align: top; }}
      th {{ color: #b3b3b3; font-size: 0.8rem; letter-spacing: 0.08em; text-transform: uppercase; }}
      td:first-child {{ white-space: nowrap; }}
    </style>
  </head>
  <body>
    <h1>spotify_rust API</h1>
    <p>
      <a href="/">Back to the app</a> ·
      <a href="/api/openapi.json">openapi.json</a>
    </p>
    <table>
      <thead><tr><th>Method</th><th>Path</th><th>Summary</th></tr></thead>
      <tbody>{rows}</tbody>
    </table>
    <h2>Server functions</h2>
    <p>
      The UI talks to Leptos server functions: <code>POST /api/&lt;function&gt;&lt;build-hash&gt;</code>
      with a url-encoded body (<code>reorder_playlist</code> takes JSON) and a JSON reply.
      The hash changes per build, so the client discovers it from the WASM bundle; the
      functions are listed in <code>src/api.rs</code>: <code>{SERVER_FNS}</code>.
    </p>
  </body>
</html>"#
    ))
}

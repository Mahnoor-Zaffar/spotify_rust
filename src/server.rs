//! Router assembly, kept out of `main` so tests can drive the real routes.
//! Server-only.

use axum::{routing::get, Router};
use leptos_axum::{generate_route_list, LeptosRoutes};

use crate::app::{shell, App};
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let routes = generate_route_list(App);

    Router::new()
        .route("/health", get(health))
        .route("/api/openapi.json", get(crate::openapi::spec))
        .route("/docs", get(crate::openapi::html))
        .route("/api/stream/{id}", get(crate::stream::audio))
        .route("/api/cover/{id}", get(crate::cover::cover))
        .leptos_routes_with_context(&state, routes, || {}, {
            let options = state.leptos_options.clone();
            move || shell(options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
        .with_state(state)
}

pub async fn health() -> &'static str {
    "ok"
}

#[cfg(test)]
mod tests {
    use super::router;
    use crate::state::AppState;
    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use http_body_util::BodyExt;
    use leptos::prelude::get_configuration;
    use tower::ServiceExt;

    /// The state routes need, without Postgres or RustFS: the pool is lazy
    /// (`connect_lazy` never dials) and `Storage::connect` only builds a client.
    async fn state() -> AppState {
        let options = get_configuration(None).unwrap().leptos_options;
        AppState::for_tests(options).await
    }

    async fn get(uri: &str) -> (StatusCode, header::HeaderMap, String) {
        let app = router(state().await);
        let response = app
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8_lossy(&body).into_owned())
    }

    #[tokio::test]
    async fn health_is_ok() {
        let (status, _, body) = get("/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "ok");
    }

    #[tokio::test]
    async fn openapi_documents_the_real_routes() {
        let (status, headers, body) = get("/api/openapi.json").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "application/json");
        for path in ["/health", "/api/stream/{id}", "/api/cover/{id}"] {
            assert!(body.contains(path), "spec should list {path}");
        }
        assert!(body.contains("openapi"));
    }

    #[tokio::test]
    async fn docs_page_renders_the_endpoint_table() {
        let (status, headers, body) = get("/docs").await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html"));
        assert!(body.contains("/api/cover/{id}"));
    }

    #[tokio::test]
    async fn cover_is_svg_and_rejects_odd_ids() {
        let (status, headers, body) = get("/api/cover/62203d59-4a07-460a-8a16-6d028b14a1db").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "image/svg+xml");
        assert_eq!(
            headers[header::CACHE_CONTROL],
            "public, max-age=31536000, immutable"
        );
        assert!(body.starts_with("<svg"));
        assert!(body.ends_with("</svg>\n"));

        // Same id, same picture: the response is cacheable forever.
        assert_eq!(
            body,
            get("/api/cover/62203d59-4a07-460a-8a16-6d028b14a1db")
                .await
                .2
        );
        assert_eq!(get("/api/cover/..%2Fetc").await.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn stream_requires_a_uuid() {
        // Extraction fails before any database or object-storage call.
        assert_eq!(get("/api/stream/nope").await.0, StatusCode::BAD_REQUEST);
    }
}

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
    use axum::http::{header, HeaderMap, Request, StatusCode};
    use axum::Router;
    use http_body_util::BodyExt;
    use leptos::prelude::get_configuration;
    use leptos::server_fn::ServerFn;
    use tower::ServiceExt;
    use uuid::Uuid;

    /// Routes need state, but not a database: the pool is lazy (`connect_lazy`
    /// never dials) and `Storage::connect` only builds a client.
    async fn state() -> AppState {
        AppState::for_tests(options()).await
    }

    fn options() -> leptos::prelude::LeptosOptions {
        get_configuration(None).unwrap().leptos_options
    }

    async fn send(app: Router, request: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, headers, body.to_vec())
    }

    async fn get(uri: &str) -> (StatusCode, HeaderMap, String) {
        let (status, headers, body) = send(
            router(state().await),
            Request::builder().uri(uri).body(Body::empty()).unwrap(),
        )
        .await;
        (status, headers, String::from_utf8_lossy(&body).into_owned())
    }

    /// A server-function POST: `serde_qs` on the way in, JSON on the way out.
    async fn post(
        app: Router,
        path: &str,
        body: &str,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, String) {
        let mut builder = Request::builder()
            .method("POST")
            .uri(path)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(cookie) = cookie {
            builder = builder.header(header::COOKIE, cookie);
        }
        let (status, headers, body) =
            send(app, builder.body(Body::from(body.to_string())).unwrap()).await;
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
        assert!(body.trim_end().ends_with("</svg>"));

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

    /// A fresh connection pool and S3 client per test. They must not be shared:
    /// each `#[tokio::test]` has its own runtime, and an SDK client captured by
    /// the first test fails on the second ("Tokio context is being shutdown").
    /// Migrations hold a Postgres advisory lock, so running them concurrently is
    /// safe.
    async fn integration() -> Option<AppState> {
        AppState::for_integration(options()).await
    }

    macro_rules! skip_without_db {
        () => {
            match integration().await {
                Some(state) => state,
                None => {
                    eprintln!("skipping: DATABASE_URL is unset");
                    return;
                }
            }
        };
    }

    #[tokio::test]
    async fn login_sets_a_cookie_and_session_user_reads_it() {
        let state = skip_without_db!();
        let db = state.db.clone();

        let email = format!("ci-{}@example.com", Uuid::new_v4().simple());
        let user = crate::queries::create_user(
            &db,
            &email,
            "CI Tester",
            &crate::auth::hash_password("hunter2hunter2").unwrap(),
        )
        .await
        .unwrap();

        let body = format!("email={email}&password=hunter2hunter2");
        let (status, headers, replied) =
            post(router(state.clone()), crate::api::Login::PATH, &body, None).await;
        assert_eq!(status, StatusCode::OK);
        let cookie = headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        assert!(cookie.starts_with("session="), "cookie should be a session");
        assert!(replied.contains(&email));

        // No cookie: signed out, not an error.
        let (status, _, nobody) = post(
            router(state.clone()),
            crate::api::SessionUser::PATH,
            "",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(nobody.trim(), "null");

        // With the cookie: the same account comes back.
        let (status, _, me) = post(
            router(state.clone()),
            crate::api::SessionUser::PATH,
            "",
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(me.contains(&email) && me.contains("CI Tester"));

        // Wrong password is rejected by the same endpoint.
        let (status, _, _) = post(
            router(state.clone()),
            crate::api::Login::PATH,
            &format!("email={email}&password=wrong-password"),
            None,
        )
        .await;
        assert!(status.is_server_error() || status.is_client_error());

        sqlx::query("delete from users where id = $1")
            .bind(user.id)
            .execute(&db)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn stream_serves_ranges_from_object_storage() {
        let state = skip_without_db!();
        let db = state.db.clone();
        let storage = state.storage.clone();
        let key = format!("ci/range-{}.wav", Uuid::new_v4().simple());

        // RustFS may still be starting in CI; the bucket call is the readiness probe.
        let mut ready = false;
        for _ in 0..30 {
            if storage.ensure_bucket().await.is_ok() {
                ready = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
        assert!(ready, "object storage did not become ready");

        let wav = crate::storage::track_wav(1_000, 7);
        storage.put(&key, wav.clone(), "audio/wav").await.unwrap();

        let (id,): (Uuid,) = sqlx::query_as(
            "insert into tracks (album_id, artist_id, title, duration_ms, track_no, audio_key)
             select id, artist_id, 'CI range track', 1000, 999, $1 from albums limit 1
             returning id",
        )
        .bind(&key)
        .fetch_one(&db)
        .await
        .unwrap();

        let path = format!("/api/stream/{id}");
        let (status, headers, body) = send(
            router(state.clone()),
            Request::builder()
                .uri(&path)
                .header(header::RANGE, "bytes=100-199")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::PARTIAL_CONTENT);
        assert_eq!(headers[header::CONTENT_TYPE], "audio/wav");
        assert_eq!(
            headers[header::CONTENT_RANGE],
            format!("bytes 100-199/{}", wav.len())
        );
        assert_eq!(body, &wav[100..200]);

        let (status, _, whole) = send(
            router(state.clone()),
            Request::builder().uri(&path).body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(whole, wav);

        let (status, _, _) = send(
            router(state.clone()),
            Request::builder()
                .uri(format!("/api/stream/{}", Uuid::new_v4()))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        sqlx::query("delete from tracks where id = $1")
            .bind(id)
            .execute(&db)
            .await
            .unwrap();
    }
}

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{routing::get, Router};
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use spotify_rust::app::*;
    use spotify_rust::state::AppState;

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let routes = generate_route_list(App);
    let state = AppState::init(conf.leptos_options).await;
    spotify_rust::worker::spawn(state.db.clone());

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/openapi.json", get(spotify_rust::openapi::spec))
        .route("/docs", get(spotify_rust::openapi::html))
        .route("/api/stream/{id}", get(spotify_rust::stream::audio))
        .route("/api/cover/{id}", get(spotify_rust::cover::cover))
        .leptos_routes_with_context(&state, routes, || {}, {
            let options = state.leptos_options.clone();
            move || shell(options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
        .with_state(state);

    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[cfg(feature = "ssr")]
async fn health() -> &'static str {
    "ok"
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // Client-side entry point is `hydrate` in lib.rs.
}

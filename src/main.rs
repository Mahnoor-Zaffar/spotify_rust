#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use leptos::logging::log;
    use leptos::prelude::*;
    use spotify_rust::state::AppState;

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let state = AppState::init(conf.leptos_options).await;
    spotify_rust::worker::spawn(state.db.clone());

    let app = spotify_rust::server::router(state);
    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // Client-side entry point is `hydrate` in lib.rs.
}

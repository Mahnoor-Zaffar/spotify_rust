use crate::api;
use crate::models::{clock, Track};
use crate::player::{Player, PlayerBar};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::hooks::use_navigate;
use leptos_router::StaticSegment;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(Player::new());

    view! {
        <Stylesheet id="leptos" href="/pkg/spotify_rust.css"/>
        <Title text="spotify_rust"/>

        <Router>
            <header class="topbar">
                <span class="brand">
                    <A href="/">"spotify_rust"</A>
                </span>
                <nav class="nav">
                    <A href="/">"Browse"</A>
                    <A href="/search">"Search"</A>
                    <A href="/me">"Account"</A>
                </nav>
            </header>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=HomePage/>
                    <Route path=StaticSegment("search") view=SearchPage/>
                    <Route path=StaticSegment("login") view=LoginPage/>
                    <Route path=StaticSegment("signup") view=SignupPage/>
                    <Route path=StaticSegment("me") view=AccountPage/>
                </Routes>
            </main>
            <PlayerBar/>
        </Router>
    }
}

fn loading() -> impl IntoView {
    view! { <p class="muted">"Loading…"</p> }
}

fn failure(error: impl std::fmt::Display) -> impl IntoView {
    view! { <p class="error">{error.to_string()}</p> }
}

/// Server-fn errors arrive as `error running server function: <our message>`;
/// surfacing the prefix to a user reads like a crash.
fn humanize(error: ServerFnError) -> String {
    let text = error.to_string();
    text.strip_prefix("error running server function: ")
        .unwrap_or(&text)
        .to_string()
}

fn track_list(tracks: Vec<Track>) -> impl IntoView {
    let player = expect_context::<Player>();
    let queue = tracks.clone();

    view! {
        <ol class="tracks">
            {tracks
                .into_iter()
                .enumerate()
                .map(|(index, track)| {
                    let id = track.id;
                    let queue = queue.clone();
                    view! {
                        <li>
                            <button
                                class=move || {
                                    if player.is_current(id) { "track-row playing" } else { "track-row" }
                                }
                                on:click=move |_| player.play_list(queue.clone(), index)
                            >
                                <span class="track-title">{track.title}</span>
                                <span class="track-meta">
                                    {track.artist}" — "{track.album}
                                </span>
                                <span class="track-time">{clock(track.duration_ms)}</span>
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let albums = Resource::new(|| (), |_| api::albums());
    let tracks = Resource::new(|| (), |_| api::tracks());

    view! {
        <Title text="Browse · spotify_rust"/>
        <h1>"Browse"</h1>

        <section>
            <h2>"Albums"</h2>
            <Suspense fallback=loading>
                {move || match albums.get() {
                    Some(Ok(list)) => (
                        view! {
                            <ul class="albums">
                                {list
                                    .into_iter()
                                    .map(|album| {
                                        view! {
                                            <li>
                                                <span class="album-title">{album.title}</span>
                                                <span class="album-meta">
                                                    {album.artist}" · "{album.released_year}
                                                </span>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                    )
                        .into_any(),
                    Some(Err(e)) => failure(e).into_any(),
                    None => ().into_any(),
                }}
            </Suspense>
        </section>

        <section>
            <h2>"Tracks"</h2>
            <Suspense fallback=loading>
                {move || match tracks.get() {
                    Some(Ok(list)) => track_list(list).into_any(),
                    Some(Err(e)) => failure(e).into_any(),
                    None => ().into_any(),
                }}
            </Suspense>
        </section>
    }
}

#[component]
fn SearchPage() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let results = Resource::new(move || query.get(), api::search_tracks);

    view! {
        <Title text="Search · spotify_rust"/>
        <h1>"Search"</h1>
        <input
            class="search-input"
            type="search"
            placeholder="Songs, artists, albums"
            autofocus=true
            prop:value=move || query.get()
            on:input=move |ev| set_query.set(event_target_value(&ev))
        />

        <Suspense fallback=loading>
            {move || {
                if query.get().trim().is_empty() {
                    view! { <p class="muted">"Start typing to search the catalog."</p> }
                        .into_any()
                } else {
                    match results.get() {
                        Some(Ok(list)) if list.is_empty() => {
                            view! { <p class="muted">"No matches."</p> }.into_any()
                        }
                        Some(Ok(list)) => track_list(list).into_any(),
                        Some(Err(e)) => failure(e).into_any(),
                        None => ().into_any(),
                    }
                }
            }}
        </Suspense>
    }
}

#[component]
fn LoginPage() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (error, set_error) = signal(None::<String>);
    let navigate = use_navigate();

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let (email, password) = (email.get_untracked(), password.get_untracked());
        let navigate = navigate.clone();
        set_error.set(None);
        leptos::task::spawn_local(async move {
            match api::login(email, password).await {
                Ok(_) => navigate("/me", Default::default()),
                Err(e) => set_error.set(Some(humanize(e))),
            }
        });
    };

    view! {
        <Title text="Sign in · spotify_rust"/>
        <h1>"Sign in"</h1>
        <form class="auth" on:submit=submit>
            <label>
                "Email"
                <input
                    type="email"
                    required=true
                    autocomplete="email"
                    on:input=move |ev| set_email.set(event_target_value(&ev))
                />
            </label>
            <label>
                "Password"
                <input
                    type="password"
                    required=true
                    autocomplete="current-password"
                    on:input=move |ev| set_password.set(event_target_value(&ev))
                />
            </label>
            <button type="submit">"Sign in"</button>
            {move || error.get().map(|message| view! { <p class="error">{message}</p> })}
        </form>
        <p class="muted">
            "No account yet? "<a href="/signup">"Create one"</a>
        </p>
    }
}

#[component]
fn SignupPage() -> impl IntoView {
    let (display_name, set_display_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (error, set_error) = signal(None::<String>);
    let navigate = use_navigate();

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let (name, email, password) = (
            display_name.get_untracked(),
            email.get_untracked(),
            password.get_untracked(),
        );
        let navigate = navigate.clone();
        set_error.set(None);
        leptos::task::spawn_local(async move {
            match api::signup(email, name, password).await {
                Ok(_) => navigate("/me", Default::default()),
                Err(e) => set_error.set(Some(humanize(e))),
            }
        });
    };

    view! {
        <Title text="Create account · spotify_rust"/>
        <h1>"Create account"</h1>
        <form class="auth" on:submit=submit>
            <label>
                "Display name"
                <input
                    type="text"
                    required=true
                    maxlength="40"
                    autocomplete="nickname"
                    on:input=move |ev| set_display_name.set(event_target_value(&ev))
                />
            </label>
            <label>
                "Email"
                <input
                    type="email"
                    required=true
                    autocomplete="email"
                    on:input=move |ev| set_email.set(event_target_value(&ev))
                />
            </label>
            <label>
                "Password"
                <input
                    type="password"
                    required=true
                    minlength="8"
                    autocomplete="new-password"
                    on:input=move |ev| set_password.set(event_target_value(&ev))
                />
            </label>
            <button type="submit">"Create account"</button>
            {move || error.get().map(|message| view! { <p class="error">{message}</p> })}
        </form>
        <p class="muted">
            "Already registered? "<a href="/login">"Sign in"</a>
        </p>
    }
}

#[component]
fn AccountPage() -> impl IntoView {
    let user = Resource::new(|| (), |_| api::session_user());
    let navigate = use_navigate();

    view! {
        <Title text="Account · spotify_rust"/>
        <h1>"Account"</h1>
        <Suspense fallback=loading>
            {move || match user.get() {
                Some(Ok(Some(me))) => {
                    let nav = navigate.clone();
                    view! {
                        <dl class="account">
                            <dt>"Name"</dt>
                            <dd>{me.display_name}</dd>
                            <dt>"Email"</dt>
                            <dd>{me.email}</dd>
                        </dl>
                        <button class="secondary" on:click=move |_| {
                            let nav = nav.clone();
                            leptos::task::spawn_local(async move {
                                let _ = api::logout().await;
                                nav("/", Default::default());
                            });
                        }>"Sign out"</button>
                    }
                    .into_any()
                }
                Some(Ok(None)) => (
                    view! {
                        <p>"You are not signed in."</p>
                        <p>
                            <a href="/login">"Sign in"</a>" or "
                            <a href="/signup">"create an account"</a>"."
                        </p>
                    }
                )
                    .into_any(),
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

use crate::api;
use crate::models::{clock, Album, Track};
use crate::player::{Player, PlayerBar};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use leptos_router::{ParamSegment, StaticSegment};
use std::collections::HashSet;
use uuid::Uuid;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="theme-color" content="#121212"/>
                <link rel="manifest" href="/manifest.webmanifest"/>
                <link rel="icon" href="/icon.svg" type="image/svg+xml"/>
                <script src="/pwa.js" defer></script>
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
    provide_context(RwSignal::new(None::<String>));

    view! {
        <Stylesheet id="leptos" href="/pkg/spotify_rust.css"/>
        <Title text="spotify_rust"/>

        <Router>
            <Notice/>
            <header class="topbar">
                <span class="brand">
                    <A href="/">"spotify_rust"</A>
                </span>
                <nav class="nav">
                    <A href="/">"Browse"</A>
                    <A href="/search">"Search"</A>
                    <A href="/library">"Your library"</A>
                    <A href="/feed">"Feed"</A>
                    <A href="/me">"Account"</A>
                    <a href="/docs">"API"</a>
                </nav>
            </header>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=HomePage/>
                    <Route path=StaticSegment("search") view=SearchPage/>
                    <Route path=(StaticSegment("artists"), ParamSegment("id")) view=ArtistPage/>
                    <Route path=(StaticSegment("playlists"), ParamSegment("id")) view=PublicPlaylistPage/>
                    <Route path=StaticSegment("feed") view=FeedPage/>
                    <Route path=StaticSegment("discover") view=DiscoverPage/>
                    <Route path=(StaticSegment("albums"), ParamSegment("id")) view=AlbumPage/>
                    <Route path=StaticSegment("library") view=LibraryPage/>
                    <Route path=(StaticSegment("library"), StaticSegment("liked")) view=LikedPage/>
                    <Route
                        path=(StaticSegment("library"), StaticSegment("playlists"), ParamSegment("id"))
                        view=PlaylistPage
                    />
                    <Route path=StaticSegment("login") view=LoginPage/>
                    <Route path=StaticSegment("signup") view=SignupPage/>
                    <Route path=StaticSegment("me") view=AccountPage/>
                </Routes>
            </main>
            <PlayerBar/>
        </Router>
    }
}

/// One-line feedback strip (a failed save, an expired session).
#[component]
fn Notice() -> impl IntoView {
    let notice = notice();
    view! {
        {move || {
            notice
                .get()
                .map(|message| {
                    view! {
                        <div class="notice" role="status">
                            <span>{message}</span>
                            <button on:click=move |_| notice.set(None)>"Dismiss"</button>
                        </div>
                    }
                })
        }}
    }
}

fn notice() -> RwSignal<Option<String>> {
    expect_context::<RwSignal<Option<String>>>()
}

fn notify(message: impl Into<String>) {
    notice().set(Some(message.into()));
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

type PersonalSets = (
    RwSignal<HashSet<Uuid>>,
    RwSignal<HashSet<Uuid>>,
    RwSignal<HashSet<Uuid>>,
);

/// Like / saved-album / followed-artist ids for the signed-in user, kept as sets
/// so a row can ask "is this mine?" synchronously.
fn personal_sets() -> PersonalSets {
    let liked = RwSignal::new(HashSet::<Uuid>::new());
    let saved = RwSignal::new(HashSet::<Uuid>::new());
    let artists = RwSignal::new(HashSet::<Uuid>::new());
    let personal = Resource::new(|| (), |_| api::personal());

    Effect::new(move |_| {
        if let Some(Ok(personal)) = personal.get() {
            liked.set(personal.liked.into_iter().collect());
            saved.set(personal.saved_albums.into_iter().collect());
            artists.set(personal.followed_artists.into_iter().collect());
        }
    });

    (liked, saved, artists)
}

fn toggle_like(likes: RwSignal<HashSet<Uuid>>, id: Uuid) {
    let now = !likes.with_untracked(|set| set.contains(&id));
    set_member(likes, id, now);
    leptos::task::spawn_local(async move {
        if let Err(e) = api::set_liked(id, now).await {
            set_member(likes, id, !now);
            notify(humanize(e));
        }
    });
}

fn toggle_follow(artists: RwSignal<HashSet<Uuid>>, id: Uuid) {
    let now = !artists.with_untracked(|set| set.contains(&id));
    set_member(artists, id, now);
    leptos::task::spawn_local(async move {
        if let Err(e) = api::set_artist_followed(id, now).await {
            set_member(artists, id, !now);
            notify(humanize(e));
        }
    });
}

fn toggle_saved(albums: RwSignal<HashSet<Uuid>>, id: Uuid) {
    let now = !albums.with_untracked(|set| set.contains(&id));
    set_member(albums, id, now);
    leptos::task::spawn_local(async move {
        if let Err(e) = api::set_album_saved(id, now).await {
            set_member(albums, id, !now);
            notify(humanize(e));
        }
    });
}

fn set_member(signal: RwSignal<HashSet<Uuid>>, id: Uuid, member: bool) {
    signal.update(|set| {
        if member {
            set.insert(id);
        } else {
            set.remove(&id);
        }
    });
}

fn track_list(tracks: Vec<Track>, likes: Option<RwSignal<HashSet<Uuid>>>) -> impl IntoView {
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
                    let heart = likes.map(|likes| {
                        view! {
                            <button
                                class=move || {
                                    if likes.with(|set| set.contains(&id)) {
                                        "icon heart on"
                                    } else {
                                        "icon heart"
                                    }
                                }
                                title="Like"
                                on:click=move |_| toggle_like(likes, id)
                            >
                                "♥"
                            </button>
                        }
                    });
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
                            {heart}
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

fn album_list(albums: Vec<Album>, saved: Option<RwSignal<HashSet<Uuid>>>) -> impl IntoView {
    view! {
        <ul class="albums">
            {albums
                .into_iter()
                .map(|album| {
                    let id = album.id;
                    let save = saved.map(|saved| {
                        view! {
                            <button
                                class=move || {
                                    if saved.with(|set| set.contains(&id)) {
                                        "chip on"
                                    } else {
                                        "chip"
                                    }
                                }
                                on:click=move |_| toggle_saved(saved, id)
                            >
                                {move || {
                                    if saved.with(|set| set.contains(&id)) { "Saved" } else { "Save" }
                                }}
                            </button>
                        }
                    });
                    let artist_id = album.artist_id;
                    view! {
                        <li>
                            <img
                                class="cover"
                                src=format!("/api/cover/{id}")
                                alt=""
                                width="44"
                                height="44"
                                loading="lazy"
                            />
                            <span class="album-title">
                                <A href=format!("/albums/{id}")>{album.title}</A>
                            </span>
                            <span class="album-meta">
                                <A href=format!("/artists/{artist_id}")>{album.artist}</A>
                                " · "{album.released_year}
                            </span>
                            {save}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

const PAGE: usize = 30;

#[component]
fn HomePage() -> impl IntoView {
    let albums = Resource::new(|| (), |_| api::albums());
    let first_page = Resource::new(|| (), |_| api::tracks_page(0, PAGE as i64));
    let (liked, saved, _) = personal_sets();
    let extra = RwSignal::new(Vec::<Track>::new());
    let done = RwSignal::new(false);
    let busy = RwSignal::new(false);

    // Only the client observer calls it; SSR renders the first page.
    #[cfg_attr(not(feature = "hydrate"), allow(unused_variables))]
    let load_more = move || {
        if done.get_untracked() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        let offset = first_page
            .get()
            .and_then(Result::ok)
            .map(|page| page.len())
            .unwrap_or(0)
            + extra.with_untracked(Vec::len);
        leptos::task::spawn_local(async move {
            match api::tracks_page(offset as i64, PAGE as i64).await {
                Ok(page) => {
                    if page.len() < PAGE {
                        done.set(true);
                    }
                    extra.update(|list| list.extend(page));
                }
                Err(e) => notify(humanize(e)),
            }
            busy.set(false);
        });
    };

    let sentinel = NodeRef::<leptos::html::Div>::new();
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;
        let Some(node) = sentinel.get() else {
            return;
        };
        let closure = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::js_sys::Array)>::new(
            move |entries: web_sys::js_sys::Array| {
                let visible = (0..entries.length()).any(|i| {
                    entries
                        .get(i)
                        .dyn_into::<web_sys::IntersectionObserverEntry>()
                        .map(|entry| entry.is_intersecting())
                        .unwrap_or(false)
                });
                if visible {
                    load_more();
                }
            },
        );
        let callback: &web_sys::js_sys::Function = closure.as_ref().unchecked_ref();
        let Ok(observer) = web_sys::IntersectionObserver::new(callback) else {
            return;
        };
        observer.observe(node.as_ref());
        // shortcut: the observer and its callback live until the document does;
        // the page is never unmounted without a full navigation.
        closure.forget();
        std::mem::forget(observer);
    });

    view! {
        <Title text="Browse · spotify_rust"/>
        <h1>"Browse"</h1>

        <section>
            <h2>"Albums"</h2>
            <Suspense fallback=loading>
                {move || match albums.get() {
                    Some(Ok(list)) => album_list(list, Some(saved)).into_any(),
                    Some(Err(e)) => failure(e).into_any(),
                    None => ().into_any(),
                }}
            </Suspense>
        </section>

        <section>
            <h2>"Tracks"</h2>
            <Suspense fallback=loading>
                {move || match first_page.get() {
                    Some(Ok(page)) => {
                        let mut list = page;
                        list.extend(extra.get());
                        track_list(list, Some(liked)).into_any()
                    }
                    Some(Err(e)) => failure(e).into_any(),
                    None => ().into_any(),
                }}
            </Suspense>
            <div class="sentinel" node_ref=sentinel>
                {move || {
                    if done.get() {
                        "End of catalog."
                    } else if busy.get() {
                        "Loading more…"
                    } else {
                        "Scroll for more"
                    }
                }}
            </div>
        </section>
    }
}

#[component]
fn SearchPage() -> impl IntoView {
    // `?q=` seeds the box, so a link into a search works (the input keeps it in
    // sync from then on; typing does not rewrite the URL).
    let query_map = use_query_map();
    let (query, set_query) = signal(
        query_map
            .with_untracked(|params| params.get("q"))
            .unwrap_or_default(),
    );
    let results = Resource::new(move || query.get(), api::search);
    let (liked, saved, _) = personal_sets();

    view! {
        <Title text="Search · spotify_rust"/>
        <h1>"Search"</h1>
        <input
            class="search-input"
            type="search"
            placeholder="Songs, artists, albums"
            autofocus=true
            // Initial only: keeps SSR HTML honest on a `?q=` deep link. The field
            // is otherwise uncontrolled — the signal follows keystrokes, never the
            // other way round, so a cursor is never yanked.
            value=query.get_untracked()
            on:input=move |ev| set_query.set(event_target_value(&ev))
        />

        <Suspense fallback=loading>
            {move || {
                if query.get().trim().is_empty() {
                    return view! {
                        <p class="muted">"Start typing to search the catalog."</p>
                    }
                        .into_any();
                }
                match results.get() {
                    Some(Ok(found)) => {
                        let crate::models::SearchResults { artists, albums, tracks } = found;
                        if artists.is_empty() && albums.is_empty() && tracks.is_empty() {
                            return view! { <p class="muted">"No matches."</p> }.into_any();
                        }
                        view! {
                            {(!artists.is_empty())
                                .then(|| {
                                    view! {
                                        <section>
                                            <h2>"Artists"</h2>
                                            <ul class="row-list">
                                                {artists
                                                    .into_iter()
                                                    .map(|artist| {
                                                        view! {
                                                            <li class="row">
                                                                <A href=format!("/artists/{}", artist.id)>
                                                                    {artist.name}
                                                                </A>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        </section>
                                    }
                                })}
                            {(!albums.is_empty())
                                .then(|| {
                                    view! {
                                        <section>
                                            <h2>"Albums"</h2>
                                            {album_list(albums, Some(saved))}
                                        </section>
                                    }
                                })}
                            {(!tracks.is_empty())
                                .then(|| {
                                    view! {
                                        <section>
                                            <h2>"Songs"</h2>
                                            {track_list(tracks, Some(liked))}
                                        </section>
                                    }
                                })}
                        }
                            .into_any()
                    }
                    Some(Err(e)) => failure(e).into_any(),
                    None => ().into_any(),
                }
            }}
        </Suspense>
    }
}

#[component]
fn ArtistPage() -> impl IntoView {
    let params = use_params_map();
    let detail = Resource::new(
        move || params.with(|params| params.get("id")),
        |id| async move {
            match id.and_then(|id| Uuid::parse_str(&id).ok()) {
                Some(id) => api::artist_detail(id).await,
                None => Ok(None),
            }
        },
    );

    view! {
        <Suspense fallback=loading>
            {move || match detail.get() {
                Some(Ok(None)) => {
                    view! { <p class="muted">"Artist not found."</p> }.into_any()
                }
                Some(Ok(Some(detail))) => {
                    let player = expect_context::<Player>();
                    let (liked, saved, followed) = personal_sets();
                    let queue = detail.tracks.clone();
                    let artist_id = detail.artist.id;
                    view! {
                        <Title text=format!("{} · spotify_rust", detail.artist.name)/>
                        <div class="page-head">
                        <img
                            class="cover xl round"
                            src=format!("/api/cover/{artist_id}")
                            alt=""
                            width="160"
                            height="160"
                        />
                        <div>
                        <h1>{detail.artist.name}</h1>
                        <p>
                            <button
                                class="button"
                                disabled=queue.is_empty()
                                on:click=move |_| {
                                    let list = queue.clone();
                                    if !list.is_empty() {
                                        player.play_list(list, 0);
                                    }
                                }
                            >
                                "Play"
                            </button>
                            <button
                                class=move || {
                                    if followed.with(|set| set.contains(&artist_id)) {
                                        "chip on"
                                    } else {
                                        "chip"
                                    }
                                }
                                on:click=move |_| toggle_follow(followed, artist_id)
                            >
                                {move || {
                                    if followed.with(|set| set.contains(&artist_id)) {
                                        "Following"
                                    } else {
                                        "Follow"
                                    }
                                }}
                            </button>
                        </p>
                        </div>
                        </div>

                        <section>
                            <h2>"Albums"</h2>
                            {album_list(detail.albums, Some(saved))}
                        </section>
                        <section>
                            <h2>"Songs"</h2>
                            {track_list(detail.tracks, Some(liked))}
                        </section>
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

#[component]
fn AlbumPage() -> impl IntoView {
    let params = use_params_map();
    let detail = Resource::new(
        move || params.with(|params| params.get("id")),
        |id| async move {
            match id.and_then(|id| Uuid::parse_str(&id).ok()) {
                Some(id) => api::album_detail(id).await,
                None => Ok(None),
            }
        },
    );

    view! {
        <Suspense fallback=loading>
            {move || match detail.get() {
                Some(Ok(None)) => {
                    view! { <p class="muted">"Album not found."</p> }.into_any()
                }
                Some(Ok(Some(detail))) => {
                    let player = expect_context::<Player>();
                    let (liked, saved, _) = personal_sets();
                    let album = detail.album;
                    let album_id = album.id;
                    let artist_id = album.artist_id;
                    let queue = detail.tracks.clone();
                    view! {
                        <Title text=format!("{} · spotify_rust", album.title)/>
                        <div class="page-head">
                        <img
                            class="cover xl"
                            src=format!("/api/cover/{album_id}")
                            alt=""
                            width="160"
                            height="160"
                        />
                        <div>
                        <h1>{album.title.clone()}</h1>
                        <p class="album-meta">
                            <A href=format!("/artists/{artist_id}")>{album.artist.clone()}</A>
                            " · "{album.released_year}
                            <button
                                class=move || {
                                    if saved.with(|set| set.contains(&album_id)) {
                                        "chip on"
                                    } else {
                                        "chip"
                                    }
                                }
                                on:click=move |_| toggle_saved(saved, album_id)
                            >
                                {move || {
                                    if saved.with(|set| set.contains(&album_id)) {
                                        "Saved"
                                    } else {
                                        "Save"
                                    }
                                }}
                            </button>
                        </p>
                        <p>
                            <button
                                class="button"
                                disabled=queue.is_empty()
                                on:click=move |_| {
                                    let list = queue.clone();
                                    if !list.is_empty() {
                                        player.play_list(list, 0);
                                    }
                                }
                            >
                                "Play"
                            </button>
                        </p>
                        </div>
                        </div>
                        {track_list(detail.tracks, Some(liked))}
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

#[component]
fn LibraryPage() -> impl IntoView {
    let (reload, set_reload) = signal(0u32);
    let library = Resource::new(move || reload.get(), |_| api::library());
    let (title, set_title) = signal(String::new());
    let (renaming, set_renaming) = signal(None::<Uuid>);
    let (draft, set_draft) = signal(String::new());

    let create = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = title.get_untracked();
        leptos::task::spawn_local(async move {
            match api::create_playlist(name).await {
                Ok(_) => {
                    set_title.set(String::new());
                    set_reload.update(|n| *n += 1);
                }
                Err(e) => notify(humanize(e)),
            }
        });
    };

    view! {
        <Title text="Your library · spotify_rust"/>
        <h1>"Your library"</h1>

        <form class="auth inline" on:submit=create>
            <label>
                "New playlist"
                <input
                    type="text"
                    placeholder="Playlist name"
                    prop:value=move || title.get()
                    on:input=move |ev| set_title.set(event_target_value(&ev))
                />
            </label>
            <button type="submit">"Create"</button>
        </form>

        <Suspense fallback=loading>
        {move || match library.get() {
            Some(Ok(None)) => {
                view! {
                    <p class="muted">
                        "Sign in to keep playlists, liked songs and saved albums. "<a href="/login">"Sign in"</a>
                    </p>
                }
                    .into_any()
            }
            Some(Ok(Some(library))) => {
                view! {
                    <p class="muted">
                        <a href="/library/liked">"Liked songs"</a>
                        " · "
                        <a href="/discover">"Discover Weekly"</a>
                        " · "
                        <a href="/feed">"Feed"</a>
                    </p>

                    <section>
                        <h2>"Playlists"</h2>
                        {if library.playlists.is_empty() {
                            view! { <p class="muted">"No playlists yet."</p> }.into_any()
                        } else {
                            view! {
                                <ul class="row-list">
                                    {library
                                        .playlists
                                        .into_iter()
                                        .map(|playlist| {
                                            let id = playlist.id;
                                            let count = playlist.track_count;
                                            let is_public = playlist.is_public;
                                            let title = playlist.title;
                                            view! {
                                                <li class="row">
                                                    {move || {
                                                        // Fresh every run: the row re-renders when rename mode toggles.
                                                        let name = title.clone();
                                                        let view_name = name.clone();
                                                        let rename_name = name.clone();
                                                        if renaming.get() == Some(id) {
                                                            view! {
                                                                <input
                                                                    class="rename"
                                                                    prop:value=move || draft.get()
                                                                    on:input=move |ev| set_draft.set(event_target_value(&ev))
                                                                />
                                                                <button
                                                                    class="chip"
                                                                    on:click=move |_| {
                                                                        let name = draft.get_untracked();
                                                                        leptos::task::spawn_local(async move {
                                                                            match api::rename_playlist(id, name).await {
                                                                                Ok(()) => {
                                                                                    set_renaming.set(None);
                                                                                    set_reload.update(|n| *n += 1);
                                                                                }
                                                                                Err(e) => notify(humanize(e)),
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    "Save"
                                                                </button>
                                                                <button
                                                                    class="chip"
                                                                    on:click=move |_| set_renaming.set(None)
                                                                >
                                                                    "Cancel"
                                                                </button>
                                                            }
                                                                .into_any()
                                                        } else {
                                                            view! {
                                                                <span class="track-title">
                                                                    <A href=format!("/library/playlists/{id}")>
                                                                        {view_name}
                                                                    </A>
                                                                </span>
                                                                <span class="track-meta">
                                                                    {format!(
                                                                        "{count} track{}",
                                                                        if count == 1 { "" } else { "s" },
                                                                    )}
                                                                </span>
                                                                <button
                                                                    class="chip"
                                                                    on:click=move |_| {
                                                                        set_draft.set(rename_name.clone());
                                                                        set_renaming.set(Some(id));
                                                                    }
                                                                >
                                                                    "Rename"
                                                                </button>
                                                                <button
                                                                    class=if is_public { "chip on" } else { "chip" }
                                                                    on:click=move |_| {
                                                                        leptos::task::spawn_local(async move {
                                                                            match api::set_playlist_public(id, !is_public).await {
                                                                                Ok(()) => set_reload.update(|n| *n += 1),
                                                                                Err(e) => notify(humanize(e)),
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    {if is_public { "Public" } else { "Private" }}
                                                                </button>
                                                                <button
                                                                    class="chip"
                                                                    on:click=move |_| {
                                                                        if !confirm(
                                                                            &format!(
                                                                                "Delete the playlist “{}”? This cannot be undone.",
                                                                                name,
                                                                            ),
                                                                        ) {
                                                                            return;
                                                                        }
                                                                        leptos::task::spawn_local(async move {
                                                                            match api::delete_playlist(id).await {
                                                                                Ok(()) => set_reload.update(|n| *n += 1),
                                                                                Err(e) => notify(humanize(e)),
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    "Delete"
                                                                </button>
                                                            }
                                                                .into_any()
                                                        }
                                                    }}
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }}
                    </section>

                    <section>
                        <h2>"Saved albums"</h2>
                        {if library.albums.is_empty() {
                            view! {
                                <p class="muted">
                                    "Nothing saved yet — press Save next to an album on "<a href="/">"Browse"</a>"."
                                </p>
                            }
                                .into_any()
                        } else {
                            view! {
                                <ul class="row-list">
                                    {library
                                        .albums
                                        .into_iter()
                                        .map(|album| {
                                            let id = album.id;
                                            view! {
                                                <li class="row">
                                                    <img
                                                        class="cover"
                                                        src=format!("/api/cover/{id}")
                                                        alt=""
                                                        width="44"
                                                        height="44"
                                                        loading="lazy"
                                                    />
                                                    <span class="track-title">{album.title}</span>
                                                    <span class="track-meta">
                                                        {album.artist}" · "{album.released_year}
                                                    </span>
                                                    <button
                                                        class="chip"
                                                        on:click=move |_| {
                                                            leptos::task::spawn_local(async move {
                                                                match api::set_album_saved(id, false).await {
                                                                    Ok(()) => set_reload.update(|n| *n += 1),
                                                                    Err(e) => notify(humanize(e)),
                                                                }
                                                            });
                                                        }
                                                    >
                                                        "Unsave"
                                                    </button>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }}
                    </section>

                    <section>
                        <h2>"Artists you follow"</h2>
                        {if library.artists.is_empty() {
                            view! {
                                <p class="muted">
                                    "Press Follow on an artist page to keep them here."
                                </p>
                            }
                                .into_any()
                        } else {
                            view! {
                                <ul class="row-list">
                                    {library
                                        .artists
                                        .into_iter()
                                        .map(|artist| {
                                            view! {
                                                <li class="row">
                                                    <img
                                                        class="cover round"
                                                        src=format!("/api/cover/{}", artist.id)
                                                        alt=""
                                                        width="44"
                                                        height="44"
                                                        loading="lazy"
                                                    />
                                                    <span class="track-title">
                                                        <A href=format!("/artists/{}", artist.id)>
                                                            {artist.name}
                                                        </A>
                                                    </span>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }}
                    </section>
                }
                    .into_any()
            }
            Some(Err(e)) => failure(e).into_any(),
            None => ().into_any(),
        }}
        </Suspense>
    }
}

#[component]
fn LikedPage() -> impl IntoView {
    let player = expect_context::<Player>();
    let liked = Resource::new(|| (), |_| api::liked_tracks());
    let tracks = RwSignal::new(Vec::<Track>::new());

    Effect::new(move |_| {
        if let Some(Ok(Some(list))) = liked.get() {
            tracks.set(list);
        }
    });

    view! {
        <Title text="Liked songs · spotify_rust"/>
        <h1>"Liked songs"</h1>
        <p class="muted">
            <a href="/library">"Back to your library"</a>
        </p>

        <Suspense fallback=loading>
            {move || match liked.get() {
                Some(Ok(None)) => {
                    view! {
                        <p class="muted">
                            "Sign in to like songs. "<a href="/login">"Sign in"</a>
                        </p>
                    }
                        .into_any()
                }
                Some(Ok(Some(_))) => {
                    let current = tracks.get();
                    if current.is_empty() {
                        return view! {
                            <p class="muted">
                                "Nothing liked yet — press ♥ on any track."
                            </p>
                        }
                            .into_any();
                    }
                    let queue = current.clone();
                    view! {
                        <p>
                            <button
                                class="button"
                                on:click=move |_| player.play_list(current.clone(), 0)
                            >
                                "Play all"
                            </button>
                        </p>
                        <ol class="tracks">
                            {queue
                                .into_iter()
                                .enumerate()
                                .map(|(index, track)| {
                                    let id = track.id;
                                    let all = tracks.get_untracked();
                                    view! {
                                        <li>
                                            <button
                                                class=move || {
                                                    if player.is_current(id) { "track-row playing" } else { "track-row" }
                                                }
                                                on:click=move |_| player.play_list(all.clone(), index)
                                            >
                                                <span class="track-title">{track.title}</span>
                                                <span class="track-meta">
                                                    {track.artist}" — "{track.album}
                                                </span>
                                                <span class="track-time">{clock(track.duration_ms)}</span>
                                            </button>
                                            <button
                                                class="icon heart on"
                                                title="Remove from liked songs"
                                                on:click=move |_| {
                                                    tracks.update(|list| list.retain(|t| t.id != id));
                                                    leptos::task::spawn_local(async move {
                                                        if let Err(e) = api::set_liked(id, false).await {
                                                            notify(humanize(e));
                                                        }
                                                    });
                                                }
                                            >
                                                "♥"
                                            </button>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

#[component]
fn PlaylistPage() -> impl IntoView {
    let player = expect_context::<Player>();
    let params = use_params_map();
    let playlist_id = move || {
        params
            .with(|params| params.get("id"))
            .and_then(|id| Uuid::parse_str(&id).ok())
    };

    let (reload, set_reload) = signal(0u32);
    let detail = Resource::new(
        move || (playlist_id(), reload.get()),
        |(id, _)| async move {
            match id {
                Some(id) => api::playlist(id).await,
                None => Ok(None),
            }
        },
    );

    // Local copy for drag reordering; the server is told the final order.
    let tracks = RwSignal::new(Vec::<Track>::new());
    let drag_from = RwSignal::new(None::<usize>);

    Effect::new(move |_| {
        if let Some(Ok(Some(detail))) = detail.get() {
            tracks.set(detail.tracks);
        }
    });

    let (query, set_query) = signal(String::new());
    let results = Resource::new(move || query.get(), api::search_tracks);

    // Shared by drag-and-drop and the arrow buttons; the server gets the final order.
    let apply_move = move |from: usize, to: usize| {
        let Some(playlist) = playlist_id() else {
            return;
        };
        tracks.update(|list| move_item(list, from, to));
        let order = tracks.with_untracked(|list| list.iter().map(|t| t.id).collect::<Vec<_>>());
        leptos::task::spawn_local(async move {
            if let Err(e) = api::reorder_playlist(playlist, order).await {
                notify(humanize(e));
                set_reload.update(|n| *n += 1);
            }
        });
    };

    view! {
        <Title text="Playlist · spotify_rust"/>
        <Suspense fallback=loading>
            {move || match detail.get() {
                Some(Ok(None)) => {
                    view! { <p class="muted">"Playlist not found — it may belong to someone else."</p> }
                        .into_any()
                }
                Some(Ok(Some(detail))) => {
                    view! {
                        <h1>{detail.title}</h1>
                        <p>
                            <button
                                class="button"
                                disabled=tracks.with(|t| t.is_empty())
                                on:click=move |_| {
                                    let list = tracks.get_untracked();
                                    if !list.is_empty() {
                                        player.play_list(list, 0);
                                    }
                                }
                            >
                                "Play"
                            </button>
                        </p>

                        {move || {
                            let list = tracks.get();
                            if list.is_empty() {
                                return view! {
                                    <p class="muted">"Empty. Search below to add tracks."</p>
                                }
                                    .into_any();
                            }
                            let list_len = list.len();
                            view! {
                                <p class="hint">"Drag a row, or use the arrows, to reorder."</p>
                                <ol class="tracks">
                                    {list
                                        .into_iter()
                                        .enumerate()
                                        .map(|(index, track)| {
                                            let id = track.id;
                                            let all = tracks.get_untracked();
                                            view! {
                                                <li
                                                    class="draggable"
                                                    draggable="true"
                                                    on:dragstart=move |_| drag_from.set(Some(index))
                                                    on:dragover=move |ev| ev.prevent_default()
                                                    on:drop=move |ev| {
                                                        ev.prevent_default();
                                                        let Some(from) = drag_from.get_untracked() else {
                                                            return;
                                                        };
                                                        drag_from.set(None);
                                                        if from != index {
                                                            apply_move(from, index);
                                                        }
                                                    }
                                                >
                                                    <span class="grip">
                                                        <button
                                                            class="icon"
                                                            aria-label="Move up"
                                                            title="Move up"
                                                            disabled=index == 0
                                                            on:click=move |_| apply_move(index, index.saturating_sub(1))
                                                        >
                                                            "↑"
                                                        </button>
                                                        <button
                                                            class="icon"
                                                            aria-label="Move down"
                                                            title="Move down"
                                                            disabled=index + 1 == list_len
                                                            on:click=move |_| apply_move(index, index + 1)
                                                        >
                                                            "↓"
                                                        </button>
                                                    </span>
                                                    <button
                                                        class=move || {
                                                            if player.is_current(id) { "track-row playing" } else { "track-row" }
                                                        }
                                                        on:click=move |_| player.play_list(all.clone(), index)
                                                    >
                                                        <span class="track-title">{track.title}</span>
                                                        <span class="track-meta">
                                                            {track.artist}" — "{track.album}
                                                        </span>
                                                        <span class="track-time">{clock(track.duration_ms)}</span>
                                                    </button>
                                                    <button
                                                        class="icon"
                                                        title="Remove from playlist"
                                                        on:click=move |_| {
                                                            let Some(playlist) = playlist_id() else {
                                                                return;
                                                            };
                                                            tracks.update(|list| list.retain(|t| t.id != id));
                                                            leptos::task::spawn_local(async move {
                                                                if let Err(e) = api::remove_from_playlist(playlist, id).await {
                                                                    notify(humanize(e));
                                                                    set_reload.update(|n| *n += 1);
                                                                }
                                                            });
                                                        }
                                                    >
                                                        "✕"
                                                    </button>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ol>
                            }
                                .into_any()
                        }}

                        <section>
                            <h2>"Add tracks"</h2>
                            <input
                                class="search-input"
                                type="search"
                                placeholder="Search the catalog"
                                prop:value=move || query.get()
                                on:input=move |ev| set_query.set(event_target_value(&ev))
                            />
                            {move || {
                                if query.get().trim().is_empty() {
                                    return ().into_any();
                                }
                                match results.get() {
                                    Some(Ok(list)) if list.is_empty() => {
                                        view! { <p class="muted">"No matches."</p> }.into_any()
                                    }
                                    Some(Ok(list)) => {
                                        view! {
                                            <ul class="row-list">
                                                {list
                                                    .into_iter()
                                                    .map(|track| {
                                                        let track_id = track.id;
                                                        view! {
                                                            <li class="row">
                                                                <span class="track-title">{track.title}</span>
                                                                <span class="track-meta">
                                                                    {track.artist}" — "{track.album}
                                                                </span>
                                                                <button
                                                                    class="chip"
                                                                    on:click=move |_| {
                                                                        let Some(playlist) = playlist_id() else {
                                                                            return;
                                                                        };
                                                                        leptos::task::spawn_local(async move {
                                                                            match api::add_to_playlist(playlist, track_id).await {
                                                                                Ok(_) => set_reload.update(|n| *n += 1),
                                                                                Err(e) => notify(humanize(e)),
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    "Add"
                                                                </button>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        }
                                            .into_any()
                                    }
                                    Some(Err(e)) => failure(e).into_any(),
                                    None => ().into_any(),
                                }
                            }}
                        </section>
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

/// `window.confirm` on the client; the server never asks.
#[cfg(feature = "hydrate")]
fn confirm(message: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.confirm_with_message(message).ok())
        .unwrap_or(false)
}

#[cfg(not(feature = "hydrate"))]
fn confirm(_message: &str) -> bool {
    false
}

#[component]
fn FeedPage() -> impl IntoView {
    let (reload, set_reload) = signal(0u32);
    let feed = Resource::new(move || reload.get(), |_| api::feed());

    view! {
        <Title text="Feed · spotify_rust"/>
        <h1>"Feed"</h1>

        <Suspense fallback=loading>
            {move || match feed.get() {
                Some(Ok(None)) => {
                    view! {
                        <p class="muted">
                            "Sign in to follow people and see what they collect. "
                            <a href="/login">"Sign in"</a>
                        </p>
                    }
                        .into_any()
                }
                Some(Ok(Some(feed))) => {
                    view! {
                        <section>
                            <h2>"People"</h2>
                            {if feed.people.is_empty() {
                                view! { <p class="muted">"No one else has signed up yet."</p> }
                                    .into_any()
                            } else {
                                view! {
                                    <ul class="row-list">
                                        {feed
                                            .people
                                            .into_iter()
                                            .map(|person| {
                                                let id = person.id;
                                                let following = person.following;
                                                let display_name = person.display_name;
                                                view! {
                                                    <li class="row">
                                                        <span class="track-title">{display_name}</span>
                                                        <button
                                                            class=if following { "chip on" } else { "chip" }
                                                            on:click=move |_| {
                                                                leptos::task::spawn_local(async move {
                                                                    match api::set_user_followed(id, !following).await {
                                                                        Ok(()) => set_reload.update(|n| *n += 1),
                                                                        Err(e) => notify(humanize(e)),
                                                                    }
                                                                });
                                                            }
                                                        >
                                                            {if following { "Following" } else { "Follow" }}
                                                        </button>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                }
                                    .into_any()
                            }}
                        </section>

                        <section>
                            <h2>"Recent activity"</h2>
                            {if feed.items.is_empty() {
                                view! { <p class="muted">"Nothing yet — follow someone above."</p> }
                                    .into_any()
                            } else {
                                view! {
                                    <ul class="row-list">
                                        {feed
                                            .items
                                            .into_iter()
                                            .map(|item| {
                                                view! {
                                                    <li class="row">
                                                        <span class="track-title">
                                                            <A href=item.href.clone()>{item.title.clone()}</A>
                                                        </span>
                                                        <span class="track-meta">
                                                            {format!("{} {}", item.actor, item.action)}
                                                        </span>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                }
                                    .into_any()
                            }}
                        </section>
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

/// The worker fills this; the page only reads it, so a cold start shows what the
/// last run computed.
#[component]
fn DiscoverPage() -> impl IntoView {
    let player = expect_context::<Player>();
    let discover = Resource::new(|| (), |_| api::discover_weekly());

    view! {
        <Title text="Discover Weekly · spotify_rust"/>
        <h1>"Discover Weekly"</h1>
        <p class="muted">"Songs by artists you like or follow, rebuilt weekly."</p>

        <Suspense fallback=loading>
            {move || match discover.get() {
                Some(Ok(None)) => {
                    view! {
                        <p class="muted">
                            "Sign in to get a weekly mix. "<a href="/login">"Sign in"</a>
                        </p>
                    }
                        .into_any()
                }
                Some(Ok(Some(list))) if list.is_empty() => {
                    view! {
                        <p class="muted">
                            "Nothing yet — like a few songs or follow an artist and it refills on the next weekly run."
                        </p>
                    }
                        .into_any()
                }
                Some(Ok(Some(list))) => {
                    let queue = list.clone();
                    view! {
                        <p>
                            <button
                                class="button"
                                on:click=move |_| player.play_list(list.clone(), 0)
                            >
                                "Play all"
                            </button>
                        </p>
                        {track_list(queue, None)}
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}

/// Read-only view of someone's public playlist; editing stays behind
/// `/library/playlists/:id` so a shared link can never mutate anything.
#[component]
fn PublicPlaylistPage() -> impl IntoView {
    let player = expect_context::<Player>();
    let params = use_params_map();
    let detail = Resource::new(
        move || params.with(|params| params.get("id")),
        |id| async move {
            match id.and_then(|id| Uuid::parse_str(&id).ok()) {
                Some(id) => api::public_playlist(id).await,
                None => Ok(None),
            }
        },
    );

    view! {
        <Suspense fallback=loading>
            {move || match detail.get() {
                Some(Ok(None)) => {
                    view! { <p class="muted">"Playlist not found or not public."</p> }.into_any()
                }
                Some(Ok(Some(detail))) => {
                    let queue = detail.tracks.clone();
                    view! {
                        <Title text=format!("{} · spotify_rust", detail.title)/>
                        <h1>{detail.title}</h1>
                        <p>
                            <button
                                class="button"
                                disabled=queue.is_empty()
                                on:click=move |_| {
                                    let list = queue.clone();
                                    if !list.is_empty() {
                                        player.play_list(list, 0);
                                    }
                                }
                            >
                                "Play"
                            </button>
                        </p>
                        {track_list(detail.tracks, None)}
                    }
                        .into_any()
                }
                Some(Err(e)) => failure(e).into_any(),
                None => ().into_any(),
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

/// Moves one row to another index; out-of-range pairs are ignored.
fn move_item<T>(list: &mut Vec<T>, from: usize, to: usize) {
    if from < list.len() && to < list.len() {
        let moved = list.remove(from);
        list.insert(to, moved);
    }
}

#[cfg(test)]
mod tests {
    use super::move_item;

    #[test]
    fn move_item_reorders_in_place() {
        let mut list = vec!["a", "b", "c", "d"];
        move_item(&mut list, 0, 2);
        assert_eq!(list, vec!["b", "c", "a", "d"]);
        move_item(&mut list, 3, 0);
        assert_eq!(list, vec!["d", "b", "c", "a"]);
        // ignored, not a panic
        move_item(&mut list, 9, 0);
        move_item(&mut list, 0, 9);
        assert_eq!(list, vec!["d", "b", "c", "a"]);
    }
}

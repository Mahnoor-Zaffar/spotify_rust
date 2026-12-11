//! Playback: queue, transport controls, and the resume position. All state lives
//! on the client (D-016); the server only streams bytes.

use crate::api;
use crate::models::{clock, Track};
use leptos::html::Audio;
use leptos::prelude::*;
use uuid::Uuid;

const VOLUME_KEY: &str = "spotify_rust.volume";
const SHUFFLE_KEY: &str = "spotify_rust.shuffle";
const REPEAT_KEY: &str = "spotify_rust.repeat";
const POSITION_PREFIX: &str = "spotify_rust.position.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    All,
    One,
}

impl Repeat {
    fn from_value(value: Option<String>) -> Self {
        match value.as_deref() {
            Some("all") => Repeat::All,
            Some("one") => Repeat::One,
            _ => Repeat::Off,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Repeat::Off => "off",
            Repeat::All => "all",
            Repeat::One => "one",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Repeat::Off => "Repeat: off",
            Repeat::All => "Repeat: all",
            Repeat::One => "Repeat: one",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Player {
    audio: NodeRef<Audio>,
    queue: RwSignal<Vec<Track>>,
    index: RwSignal<Option<usize>>,
    playing: RwSignal<bool>,
    position: RwSignal<f64>,
    duration: RwSignal<f64>,
    volume: RwSignal<f64>,
    shuffle: RwSignal<bool>,
    repeat: RwSignal<Repeat>,
    show_queue: RwSignal<bool>,
    show_lyrics: RwSignal<bool>,
    /// Which track id is currently loaded into the `<audio>` element.
    loaded: RwSignal<Option<Uuid>>,
    /// Whole second last written to storage, to avoid a write 4× a second.
    saved_second: RwSignal<i64>,
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

impl Player {
    pub fn new() -> Self {
        Self {
            audio: NodeRef::new(),
            queue: RwSignal::new(Vec::new()),
            index: RwSignal::new(None),
            playing: RwSignal::new(false),
            position: RwSignal::new(0.0),
            duration: RwSignal::new(0.0),
            // Defaults only: the server cannot read the browser's storage, so the
            // SSR markup would disagree if these were loaded here. `restore`
            // applies the saved values once hydrated.
            volume: RwSignal::new(1.0),
            shuffle: RwSignal::new(false),
            repeat: RwSignal::new(Repeat::Off),
            show_queue: RwSignal::new(false),
            show_lyrics: RwSignal::new(false),
            loaded: RwSignal::new(None),
            saved_second: RwSignal::new(0),
        }
    }

    /// Applies saved preferences. Called once after hydration; reads no signals,
    /// so it cannot re-run itself.
    pub fn restore(&self) {
        if let Some(volume) = read_number(VOLUME_KEY) {
            self.volume.set(volume.clamp(0.0, 1.0));
        }
        if read_text(SHUFFLE_KEY).as_deref() == Some("1") {
            self.shuffle.set(true);
        }
        self.repeat.set(Repeat::from_value(read_text(REPEAT_KEY)));
    }

    pub fn element(&self) -> Option<web_sys::HtmlAudioElement> {
        self.audio.get()
    }

    pub fn current(&self) -> Option<Track> {
        let index = self.index.get()?;
        self.queue.get().get(index).cloned()
    }

    pub fn is_current(&self, id: Uuid) -> bool {
        self.current().is_some_and(|track| track.id == id)
    }

    pub fn play_list(&self, tracks: Vec<Track>, start: usize) {
        if let Some(track) = self.current() {
            let position = self.position.get_untracked();
            store(&position_key(track.id), &format!("{position:.1}"));
        }
        let next = tracks.get(start).map(|track| track.id);
        self.queue.set(tracks);
        self.index.set(Some(start));
        self.position.set(0.0);
        self.playing.set(true);
        // The same track may already be loaded, in which case the src does not
        // change and the element keeps its old playhead: restart it by hand.
        if next.is_some() && self.loaded.get_untracked() == next {
            self.seek(0.0);
        }
    }

    pub fn toggle(&self) {
        if self.index.get_untracked().is_none() {
            return;
        }
        let playing = self.playing.get_untracked();
        // Pressing play at the very end would end the track again instantly.
        if !playing && self.position.get_untracked() >= self.duration.get_untracked() - 0.25 {
            self.seek(0.0);
        }
        self.playing.set(!playing);
    }

    pub fn next_track(&self) {
        self.advance(true);
    }

    pub fn previous_track(&self) {
        if self.position.get_untracked() > 3.0 {
            self.seek(0.0);
            return;
        }
        let queue = self.queue.get_untracked();
        if let Some(index) = self.index.get_untracked() {
            if !queue.is_empty() {
                let previous = if index == 0 {
                    queue.len() - 1
                } else {
                    index - 1
                };
                self.index.set(Some(previous));
                self.position.set(0.0);
                self.playing.set(true);
            }
        }
    }

    pub fn ended(&self) {
        if self.repeat.get_untracked() == Repeat::One {
            self.seek(0.0);
            self.playing.set(true);
            return;
        }
        if !self.advance(false) {
            self.playing.set(false);
        }
    }

    pub fn seek(&self, seconds: f64) {
        if let Some(element) = self.element() {
            element.set_current_time(seconds);
        }
        self.position.set(seconds);
        self.saved_second.set(seconds as i64);
    }

    pub fn set_volume(&self, value: f64) {
        if let Some(element) = self.element() {
            element.set_volume(value);
        }
        self.volume.set(value);
        store(VOLUME_KEY, &format!("{value:.2}"));
    }

    pub fn toggle_shuffle(&self) {
        let value = !self.shuffle.get_untracked();
        self.shuffle.set(value);
        store(SHUFFLE_KEY, if value { "1" } else { "0" });
    }

    pub fn cycle_repeat(&self) {
        let next = match self.repeat.get_untracked() {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.repeat.set(next);
        store(REPEAT_KEY, next.as_str());
    }

    pub fn show_queue(&self) -> RwSignal<bool> {
        self.show_queue
    }

    /// Called from `timeupdate`: updates the bar and persists the playhead.
    pub fn save_progress(&self, seconds: f64) {
        self.position.set(seconds);
        let Some(track) = self.current() else {
            return;
        };
        let whole = seconds as i64;
        if whole == self.saved_second.get_untracked() {
            return;
        }
        self.saved_second.set(whole);
        store(&position_key(track.id), &format!("{seconds:.1}"));
    }

    /// Called from `loadedmetadata`: picks up where this track was left off.
    pub fn note_loaded(&self, duration: f64) {
        self.duration.set(duration);
        let saved = self
            .current()
            .and_then(|track| read_number(&position_key(track.id)))
            .unwrap_or(0.0);

        if saved > 1.0 && saved < duration - 3.0 {
            self.seek(saved);
        } else {
            self.saved_second.set(0);
        }
    }

    fn advance(&self, wrap: bool) -> bool {
        let queue = self.queue.get_untracked();
        let Some(current) = self.index.get_untracked() else {
            return false;
        };
        let Some(next) = self.pick_next(queue.len(), current, wrap) else {
            return false;
        };

        self.index.set(Some(next));
        self.position.set(0.0);
        self.playing.set(true);
        true
    }

    fn pick_next(&self, len: usize, current: usize, wrap: bool) -> Option<usize> {
        if self.shuffle.get_untracked() && len > 1 {
            return Some(random_index(len, current));
        }
        sequential_next(len, current, self.repeat.get_untracked(), wrap)
    }
}

/// Non-shuffle ordering. Pure so it can be tested.
pub fn sequential_next(len: usize, current: usize, repeat: Repeat, wrap: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if current + 1 < len {
        return Some(current + 1);
    }
    (wrap || repeat == Repeat::All).then_some(0)
}

/// No RNG dependency on the client: UUID v4 is random bytes we already have.
fn random_index(len: usize, avoid: usize) -> usize {
    for _ in 0..4 {
        let candidate = (Uuid::new_v4().as_u128() % len as u128) as usize;
        if candidate != avoid {
            return candidate;
        }
    }
    (avoid + 1) % len
}

fn position_key(id: Uuid) -> String {
    format!("{POSITION_PREFIX}{id}")
}

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(feature = "hydrate")]
fn read_text(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

#[cfg(feature = "hydrate")]
fn read_number(key: &str) -> Option<f64> {
    read_text(key)?.parse().ok()
}

#[cfg(feature = "hydrate")]
fn store(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(not(feature = "hydrate"))]
fn read_text(_key: &str) -> Option<String> {
    None
}

#[cfg(not(feature = "hydrate"))]
fn read_number(_key: &str) -> Option<f64> {
    None
}

#[cfg(not(feature = "hydrate"))]
fn store(_key: &str, _value: &str) {}

#[component]
pub fn PlayerBar() -> impl IntoView {
    let player = expect_context::<Player>();

    // Saved volume/shuffle/repeat arrive after hydration (see `Player::restore`).
    Effect::new(move |_| player.restore());

    // The one place that touches the media element: track src, volume, play state.
    Effect::new(move |_| {
        let Some(element) = player.element() else {
            return;
        };

        let id = player.current().map(|track| track.id);
        if player.loaded.get_untracked() != id {
            player.loaded.set(id);
            if let Some(id) = id {
                element.set_src(&format!("/api/stream/{id}"));
            }
        }

        element.set_volume(player.volume.get());
        if id.is_some() && player.playing.get() {
            let _ = element.play();
        } else {
            element.pause().ok();
        }
    });

    // Only fetched while the panel is open; re-runs when the track changes.
    let lyrics = Resource::new(
        move || player.current().map(|track| track.id),
        |id| async move {
            match id {
                Some(id) => api::lyrics(id).await,
                None => Ok(None),
            }
        },
    );

    // Keyboard: space play/pause, ←/→ seek 5 s, q queue, l lyrics.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;
        let Some(window) = web_sys::window() else {
            return;
        };
        let closure = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                if event.ctrl_key() || event.meta_key() || event.alt_key() {
                    return;
                }
                let typing = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok())
                    .is_some_and(|element| {
                        matches!(element.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
                            || element.is_content_editable()
                    });
                if typing {
                    return;
                }

                match event.key().as_str() {
                    " " => {
                        event.prevent_default();
                        player.toggle();
                    }
                    "ArrowRight" => {
                        event.prevent_default();
                        let end = player.duration.get_untracked();
                        let next = player.position.get_untracked() + 5.0;
                        player.seek(if end > 0.0 { next.min(end) } else { next });
                    }
                    "ArrowLeft" => {
                        event.prevent_default();
                        player.seek((player.position.get_untracked() - 5.0).max(0.0));
                    }
                    "q" | "Q" => player.show_queue.update(|open| *open = !*open),
                    "l" | "L" => player.show_lyrics.update(|open| *open = !*open),
                    _ => {}
                }
            },
        );
        let _ =
            window.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
        // shortcut: one listener per page load, never removed.
        closure.forget();
    });

    view! {
        <audio
            node_ref=player.audio
            preload="metadata"
            on:timeupdate=move |_| {
                if let Some(element) = player.element() {
                    player.save_progress(element.current_time());
                }
            }
            on:loadedmetadata=move |_| {
                if let Some(element) = player.element() {
                    player.note_loaded(element.duration());
                }
            }
            on:ended=move |_| player.ended()
            on:play=move |_| player.playing.set(true)
            on:pause=move |_| player.playing.set(false)
        />

        <div class="player">
            <div class="now-playing">
                <img
                    class=move || {
                        if player.current().is_some() { "cover" } else { "cover hidden" }
                    }
                    src=move || {
                        player
                            .current()
                            .map(|track| format!("/api/cover/{}", track.album_id))
                            .unwrap_or_else(|| "data:,".to_string())
                    }
                    alt=""
                    width="44"
                    height="44"
                />
                <div class="np-text">
                <span class="np-title">
                    {move || {
                        player
                            .current()
                            .map(|track| track.title)
                            .unwrap_or_else(|| "Nothing playing".to_string())
                    }}
                </span>
                <span class="np-artist">
                    {move || {
                        player
                            .current()
                            .map(|track| track.artist)
                            .unwrap_or_default()
                    }}
                </span>
                </div>
            </div>

            <div class="transport">
                <button
                    class="icon"
                    title="Previous"
                    on:click=move |_| player.previous_track()
                >
                    "⏮"
                </button>
                <button
                    class="icon play"
                    title="Play/pause"
                    disabled=move || player.index.get().is_none()
                    on:click=move |_| player.toggle()
                >
                    {move || if player.playing.get() { "⏸" } else { "▶" }}
                </button>
                <button class="icon" title="Next" on:click=move |_| player.next_track()>
                    "⏭"
                </button>
            </div>

            <div class="seek">
                <span class="time">
                    {move || clock((player.position.get() * 1000.0) as i32)}
                </span>
                <input
                    type="range"
                    min="0"
                    max=move || player.duration.get().max(0.1).to_string()
                    step="0.1"
                    prop:value=move || player.position.get().to_string()
                    on:input=move |event| {
                        player.seek(event_target_value(&event).parse().unwrap_or(0.0));
                    }
                />
                <span class="time">
                    {move || clock((player.duration.get() * 1000.0) as i32)}
                </span>
            </div>

            <div class="extras">
                <button
                    class=move || if player.shuffle.get() { "chip on" } else { "chip" }
                    on:click=move |_| player.toggle_shuffle()
                >
                    "Shuffle"
                </button>
                <button
                    class=move || if player.repeat.get() == Repeat::Off { "chip" } else { "chip on" }
                    on:click=move |_| player.cycle_repeat()
                >
                    {move || player.repeat.get().label()}
                </button>
                <input
                    class="volume"
                    type="range"
                    min="0"
                    max="1"
                    step="0.01"
                    title="Volume"
                    prop:value=move || player.volume.get().to_string()
                    on:input=move |event| {
                        player.set_volume(event_target_value(&event).parse().unwrap_or(1.0));
                    }
                />
                <button
                    class=move || if player.show_queue.get() { "chip on" } else { "chip" }
                    on:click=move |_| player.show_queue().update(|open| *open = !*open)
                >
                    "Queue"
                </button>
                <button
                    class=move || if player.show_lyrics.get() { "chip on" } else { "chip" }
                    on:click=move |_| player.show_lyrics.update(|open| *open = !*open)
                >
                    "Lyrics"
                </button>
            </div>
        </div>

        {move || {
            player
                .show_queue
                .get()
                .then(|| {
                    view! {
                        <aside class="queue">
                            <h3>"Queue"</h3>
                            <ol>
                                {move || {
                                    player
                                        .queue
                                        .get()
                                        .iter()
                                        .enumerate()
                                        .map(|(index, track)| {
                                            let id = track.id;
                                            let title = track.title.clone();
                                            let artist = track.artist.clone();
                                            view! {
                                                <li>
                                                    <button
                                                        class=move || {
                                                            if player.is_current(id) {
                                                                "track-row playing"
                                                            } else {
                                                                "track-row"
                                                            }
                                                        }
                                                        on:click=move |_| {
                                                            let tracks = player.queue.get_untracked();
                                                            player.play_list(tracks, index);
                                                        }
                                                    >
                                                        <span class="track-title">{title}</span>
                                                        <span class="track-meta">{artist}</span>
                                                    </button>
                                                </li>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </ol>
                        </aside>
                    }
                })
        }}
        {move || {
            player
                .show_lyrics
                .get()
                .then(|| {
                    view! {
                        <aside class="queue lyrics">
                            <h3>"Lyrics"</h3>
                            {move || match lyrics.get() {
                                Some(Ok(Some(text))) => {
                                    view! { <p class="lyrics-text">{text}</p> }.into_any()
                                }
                                Some(Ok(None)) => {
                                    view! { <p class="muted">"No lyrics for this track."</p> }
                                        .into_any()
                                }
                                Some(Err(_)) => {
                                    view! { <p class="muted">"Lyrics unavailable."</p> }.into_any()
                                }
                                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            }}
                        </aside>
                    }
                })
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::{sequential_next, Repeat};

    #[test]
    fn ordering_rules() {
        // middle of the queue
        assert_eq!(sequential_next(3, 0, Repeat::Off, false), Some(1));
        // end of queue with repeat off and no wrap requested
        assert_eq!(sequential_next(3, 2, Repeat::Off, false), None);
        // end of queue, repeat all
        assert_eq!(sequential_next(3, 2, Repeat::All, true), Some(0));
        // next button always wraps
        assert_eq!(sequential_next(3, 2, Repeat::Off, true), Some(0));
        // empty queue
        assert_eq!(sequential_next(0, 0, Repeat::All, true), None);
    }
}

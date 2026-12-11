# spotify_rust

A Spotify-style music streaming app — backend and UI in Rust. One axum binary serves the catalog API, audio streaming, server-rendered pages, and the WASM client.

This is a portfolio project: it aims at a complete, working core loop (browse → play → collect → discover), not a feature-parity checklist. Everything runs locally with `docker compose up -d`; each track's audio is generated at its catalogue duration (so seeking and resume behave like real media), the cover art is generated per id, and the lyrics are placeholder text, so the product works end to end without licensed media.

> **Status: M7 complete.** The seven-milestone roadmap is done — see [docs/PROGRESS.md](docs/PROGRESS.md) for what each one shipped and [docs/DECISIONS.md](docs/DECISIONS.md) for why.

## What you can do

- **Browse and search** a seeded catalog of artists, albums and 52 tracks, with infinite scroll on browse and entity search (artists, albums, songs).
- **Play** with a fixed player bar: queue, shuffle, repeat, volume, seek, resume position per track, and keyboard control.
- **Collect**: create/rename/delete playlists, reorder their tracks (drag on desktop, ↑/↓ on touch), like songs, save albums.
- **Pages** for every artist, album and playlist; public playlists are readable signed out.
- **Social**: follow artists and people, and see a feed of what they like, save and publish.
- **Discover Weekly**, rebuilt weekly by a background worker from your likes and follows.
- **Lyrics** panel with per-track text, and a PWA manifest + service worker.

## Stack

- **API** — axum + tokio + tower
- **Database** — Postgres + sqlx (runtime-checked queries + migrations)
- **Frontend** — Leptos, SSR + WASM via cargo-leptos
- **Storage** — RustFS locally (S3 API)
- **Auth** — argon2 + JWT session cookie
- **Audio** — HTTP Range streaming from object storage; HLS later

Rationale and rejected alternatives for each choice live in [docs/DECISIONS.md](docs/DECISIONS.md).

## Getting started

Two ways to run it, both local:

```sh
# 1. Everything in containers — no Rust toolchain needed
docker compose --profile full up -d --build
#    app on http://127.0.0.1:3000, Postgres, RustFS

# 2. Infra in containers, app from source (fast iteration)
docker compose up -d      # Postgres (host port 5433) + RustFS (S3 API)
cargo leptos watch        # dev server at http://127.0.0.1:3000
```

The app image is a multi-stage build (SSR binary + WASM bundle, then a slim runtime), so the first `--build` takes a few minutes; after that it starts in a second. The app service is behind the `full` profile so it never fights `cargo leptos watch` for port 3000.

Open <http://127.0.0.1:3000> and sign in with the seeded demo account:

```
demo@example.com / hunter2hunter2      (library, follows, Discover Weekly)
rita@example.com / hunter2hunter2      (publishes a playlist the demo feed shows)
```

Migrations, placeholder audio, lyrics and the demo accounts are seeded on first start, so a fresh clone opens with content instead of empty pages.

Postgres is published on **5433** because a machine-local Postgres commonly holds 5432 and would shadow the container. Set `DATABASE_URL` to override. `JWT_SECRET` defaults to a dev-only value with a startup warning.

Option 2 requires rustup (stable + `wasm32-unknown-unknown`) and `cargo-leptos`. On this machine `~/.cargo/bin` is added to `~/.zshrc`; non-interactive shells should `export PATH="$HOME/.cargo/bin:$PATH"` first.

### Android

`android/` is a Tauri 2 shell, not a native port: the app is server-rendered, so the APK opens a launcher where you enter the server URL and then loads the real app in a WebView. Build it with the Android SDK/NDK and JDK 21 (see [android/README.md](android/README.md)):

```sh
cd android
cargo tauri android build --apk --debug --target aarch64   # phone
cargo tauri android build --apk --debug --target x86_64    # emulator
```

Run the server reachable from the phone (`LEPTOS_SITE_ADDR=0.0.0.0:3000 cargo leptos serve`), then enter `http://<LAN IP>:3000` in the launcher (emulator: `http://10.0.2.2:3000`). Debug APKs allow cleartext HTTP; release builds need an `https://` server. See [D-023](docs/DECISIONS.md).

### Keyboard shortcuts

| Key | Action |
|---|---|
| `Space` | Play / pause |
| `←` / `→` | Seek back / forward 5 s |
| `q` | Toggle the queue |
| `l` | Toggle the lyrics panel |

Shortcuts are ignored while typing in an input.

### API docs

The non-Leptos HTTP surface has an OpenAPI 3.1 document at `/api/openapi.json` and a readable view at </docs>. The UI itself talks to Leptos server functions (`POST /api/<function><build-hash>`), listed in [src/api.rs](src/api.rs) and in the `/docs` page.

## Layout

```
src/app.rs        Leptos UI + all routes
src/api.rs        #[server] functions (catalog, auth, collections, social)
src/models.rs     DTOs shared by the server and the WASM client
src/player.rs     playback state, player bar, queue, lyrics, shortcuts
src/queries.rs    sqlx queries (ssr only)
src/auth.rs       argon2 + session JWT/cookie (ssr only)
src/state.rs      pool, config, migrations, placeholder audio/lyrics, demo seed (ssr only)
src/storage.rs    RustFS/S3 client and audio seeding (ssr only)
src/stream.rs     GET /api/stream/:id — Range-aware audio proxy (ssr only)
src/worker.rs     background jobs: Discover Weekly recompute (ssr only)
src/openapi.rs    OpenAPI spec + /docs page (ssr only)
migrations/       schema, seed catalog, collections, social, lyrics
style/main.css
public/           icons, manifest, service worker
Dockerfile        multi-stage app image (see `docker compose --profile full`)
android/          Tauri 2 Android shell (launcher + generated Gradle project)
```

## Roadmap

Seven milestones, each independently shippable: runs → catalog → play → collect → pages → social & recommendations → polish. Exit criteria and status are tracked in [docs/PROGRESS.md](docs/PROGRESS.md).

## Documentation

- [docs/PROGRESS.md](docs/PROGRESS.md) — what is done, what is next, dated log.
- [docs/DECISIONS.md](docs/DECISIONS.md) — architecture decisions and why.
- [AGENTS.md](AGENTS.md) — how AI agents work in this repo (and the doc protocol that keeps the above current).

## License

MIT — see [LICENSE](LICENSE).

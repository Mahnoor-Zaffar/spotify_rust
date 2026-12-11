# spotify_rust

A Spotify-style music streaming app — backend and UI in Rust. Portfolio project, runs locally via docker-compose.

## Read first

- `docs/PROGRESS.md` — what is done, what is next, dated log.
- `docs/DECISIONS.md` — every non-obvious choice and why. Read before changing architecture; append before making a new one.

## Stack (locked)

| Layer | Choice |
|---|---|
| API | axum + tokio + tower |
| DB | Postgres + sqlx (runtime-checked queries + migrations, see D-013) |
| Frontend | Leptos SSR + WASM, built with cargo-leptos |
| Files | RustFS locally (S3 API) |
| Auth | argon2 + JWT session cookie (D-014) |
| Audio | generated WAV per track at its real duration + HTTP Range; HLS deferred (D-024) |
| PWA | manifest + network-first service worker (`public/`) |
| Mobile | Tauri 2 Android shell in `android/` — WebView + launcher page (D-023) |

No Redis, Meilisearch, Stripe, or email until a milestone needs them (see D-009).

## Layout (current)

Root `Cargo.toml` is both the workspace root and the app package: the axum server and the Leptos UI live in one crate (see D-011).

```
Cargo.toml          workspace root + app package
src/app.rs          Leptos UI + routes (browse paging, search, collections, artist/album pages)
src/api.rs          #[server] functions: catalog, auth, session
src/models.rs       DTOs shared by the server and the WASM client
src/player.rs       playback state + player bar (client; queue, transport, resume, lyrics, shortcuts)
src/auth.rs         argon2 hashing + session JWT/cookie (ssr only)
src/queries.rs      sqlx catalog, collection, follow and feed queries (ssr only)
src/state.rs        AppState: pool, migrations, audio/lyrics/demo seeding (ssr only)
src/storage.rs      RustFS/S3 client + generated audio seeding (ssr only)
src/cover.rs        GET /api/cover/:id — deterministic SVG artwork (ssr only)
src/stream.rs       GET /api/stream/:id — Range-aware audio proxy (ssr only)
src/worker.rs       background jobs: Discover Weekly recompute (startup + weekly, ssr only)
src/openapi.rs      OpenAPI 3.1 doc + /docs page (ssr only)
src/main.rs         entry point: state, worker, bind
src/server.rs       router assembly + route-level tests (ssr only)
src/lib.rs          module tree + WASM hydration entry
migrations/         schema (0001), seed catalog (0002), collections (0003), social (0004), lyrics (0005)
style/main.css
public/             static assets: icons, manifest, pwa.js, sw.js
docker-compose.yml  Postgres + RustFS
android/            Tauri 2 Android shell (launcher page + generated Gradle project)
.github/workflows/  CI
```

Single crate through M2 (D-015); `crates/*` waits until something else needs to consume it.

Env: `DATABASE_URL` (default `postgres://spotify:spotify@localhost:5433/spotify` — 5433 because a native Postgres often owns 5432 and shadows the container) and `JWT_SECRET` (defaults to a dev-only value with a warning). Migrations run on startup, seed catalog included.

## Commands

```sh
docker compose up -d                      # Postgres, RustFS
docker compose --profile full up -d --build  # also the app, in a container
cargo leptos watch                        # dev server on 127.0.0.1:3000
cargo leptos serve --release              # build + serve release
cargo test --features ssr   # SQL/S3 tests skip unless DATABASE_URL is set
cargo fmt --all --check
cargo clippy --features ssr -- -D warnings

cd android && cargo tauri android build --apk --debug --target aarch64
```

Requires rustup (stable + `wasm32-unknown-unknown`) and `cargo-leptos`. On this machine `~/.cargo/bin` is in `~/.zshrc`; non-interactive shells must `export PATH="$HOME/.cargo/bin:$PATH"` first.

## Documentation protocol — keep it live

This repo's memory lives in `docs/`, not in chat history. Update it in the same change as the code.

1. After any meaningful change, append one dated line to the Log in `docs/PROGRESS.md`; tick a milestone only when its exit criteria are met.
2. Before implementing anything non-obvious (dependency, schema shape, API contract, architecture), add a numbered entry to `docs/DECISIONS.md`.
3. Reversing a decision: mark the old one `Superseded by D-0xx`, never delete it.
4. Keep entries short: what, why, what was rejected. Link files instead of copying code.
5. Update the Stack table and Commands above when either changes.

## Current state

M7 done (2026-12-08): lyrics panel, keyboard shortcuts, PWA manifest + service worker, `/docs` + `/api/openapi.json`, placeholder lyrics and a demo seed at startup, rewritten README. 18 tests (11 unit + 5 router + 2 SQL/S3). The seven-milestone roadmap is complete; next is whatever the README's "what you can do" list does not yet cover.

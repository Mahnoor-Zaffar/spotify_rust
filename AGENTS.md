# spotify_rust

A Spotify-style music streaming app — backend and UI in Rust. Portfolio project, runs locally via docker-compose.

## Read first

- `docs/PROGRESS.md` — what is done, what is next, dated log.
- `docs/DECISIONS.md` — every non-obvious choice and why. Read before changing architecture; append before making a new one.

## Stack (locked)

| Layer | Choice |
|---|---|
| API | axum + tokio + tower |
| DB | Postgres + sqlx (compile-checked queries, migrations) |
| Frontend | Leptos SSR + WASM, built with cargo-leptos |
| Files | MinIO locally (S3 API) |
| Auth | argon2 + JWT (refresh in HttpOnly cookie) |
| Audio | static files + HTTP Range; ffmpeg → HLS later |

No Redis, Meilisearch, Stripe, or email until a milestone needs them (see D-009).

## Layout (planned)

```
crates/api      axum: /api/* REST + /stream/:track + Leptos fallback
crates/domain   models, errors, service functions
crates/db       migrations + sqlx queries
crates/worker   tokio jobs: Discover Weekly, transcode, cleanup
crates/seed     bin: upload audio to MinIO + insert metadata
web/            Leptos app (ssr feature)
docs/           PROGRESS.md, DECISIONS.md
```

## Commands

Not scaffolded yet. Once M1 lands this section must list the real commands, currently expected:

```sh
docker compose up -d     # Postgres, MinIO
sqlx migrate run
cargo leptos watch
cargo test
```

## Documentation protocol — keep it live

This repo's memory lives in `docs/`, not in chat history. Update it in the same change as the code.

1. After any meaningful change, append one dated line to the Log in `docs/PROGRESS.md`; tick a milestone only when its exit criteria are met.
2. Before implementing anything non-obvious (dependency, schema shape, API contract, architecture), add a numbered entry to `docs/DECISIONS.md`.
3. Reversing a decision: mark the old one `Superseded by D-0xx`, never delete it.
4. Keep entries short: what, why, what was rejected. Link files instead of copying code.
5. Update the Stack table and Commands above when either changes.

## Current state

M1 not started. Nothing scaffolded yet.

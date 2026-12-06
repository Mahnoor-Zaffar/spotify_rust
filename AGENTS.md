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
| Files | RustFS locally (S3 API) |
| Auth | argon2 + JWT (refresh in HttpOnly cookie) |
| Audio | static files + HTTP Range; ffmpeg → HLS later |

No Redis, Meilisearch, Stripe, or email until a milestone needs them (see D-009).

## Layout (current)

Root `Cargo.toml` is both the workspace root and the app package: the axum server and the Leptos UI live in one crate (see D-011).

```
Cargo.toml          workspace root + app package
src/app.rs          Leptos UI + routes
src/main.rs         axum server, /health
src/lib.rs          WASM hydration entry
style/main.css
public/             static assets copied to the site root
docker-compose.yml  Postgres + MinIO
.github/workflows/  CI
```

At M2 the service/db/seed code splits into `crates/*`.

## Commands

```sh
docker compose up -d                      # Postgres, MinIO
cargo leptos watch                        # dev server on 127.0.0.1:3000
cargo leptos serve --release              # build + serve release
cargo test --features ssr
cargo fmt --all --check
cargo clippy --features ssr -- -D warnings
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

M1 done (2026-12-06): `cargo leptos build` and `serve` verified, `/health` returns ok, compose healthy, CI checks pass. Next: M2 — catalog + auth.

# Progress

Status values: `todo` · `doing` · `done` · `cut`

## Milestones

| # | Milestone | Exit criteria | Status |
|---|---|---|---|
| M1 | Runs | workspace + cargo-leptos, compose up, `/health`, Leptos hello page, CI | done |
| M2 | Catalog | seed ~50 tracks, browse + search, signup/login, `/me` | done |
| M3 | Play | Range streaming, player bar (play/pause/seek/volume/queue/shuffle/repeat), resume position | todo |
| M4 | Collect | playlist CRUD + drag reorder, liked songs, saved albums | todo |
| M5 | Pages | artist/album/playlist pages, entity search, infinite scroll | todo |
| M6 | Social + recs | follow users/artists, public playlists, activity feed, Discover Weekly worker | todo |
| M7 | Polish | lyrics, shortcuts, PWA, Swagger, demo seed, README | todo |

## Now

M2 done. Next: M3 — play (Range streaming from RustFS, player bar, resume position).

## Log

Newest first. One line per meaningful change, naming the files or decision touched.

- 2026-12-06 — M2 verified: SSR browse renders 14 albums + 52 tracks from Postgres; signup/login/session/logout and search exercised over `/api/*` with a cookie jar; 4 unit tests (argon2, JWT, cookie parse, email validation) pass.
- 2026-12-06 — M2 code: migrations `0001_init.sql` + `0002_seed_catalog.sql`, `src/{state,auth,queries,api,models}.rs`, browse/search/login/signup/account pages in `src/app.rs`. See D-013 (runtime sqlx), D-014 (session JWT), D-015 (still one crate).
- 2026-12-06 — Postgres now publishes host port 5433: a native Postgres already owned 5432 and silently shadowed the container. Default `DATABASE_URL` follows.
- 2026-12-06 — M1 verified end-to-end: `cargo leptos build`/`serve`, `/health` ok, SSR title + WASM bundle served, compose healthy, fmt/clippy/test/wasm check pass.
- 2026-12-06 — Swapped local MinIO for RustFS in `docker-compose.yml` (public MinIO images are gone). See D-012.
- 2026-12-06 — M1 scaffold: Leptos 0.8 SSR + hydration app, axum `/health`, `docker-compose.yml`, CI, rust-toolchain. See D-011.
- 2026-12-06 — Added `README.md` and MIT `LICENSE`.
- 2026-12-06 — Initialized git repo, added `.gitignore`, pushed `main` to `Mahnoor-Zaffar/spotify_rust`.
- 2026-12-06 — Created the docs system: `AGENTS.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md`. Seeded D-001…D-010 from planning.

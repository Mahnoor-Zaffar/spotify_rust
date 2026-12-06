# Progress

Status values: `todo` · `doing` · `done` · `cut`

## Milestones

| # | Milestone | Exit criteria | Status |
|---|---|---|---|
| M1 | Runs | workspace + cargo-leptos, compose up, `/health`, Leptos hello page, CI | done |
| M2 | Catalog | seed ~50 tracks, browse + search, signup/login, `/me` | todo |
| M3 | Play | Range streaming, player bar (play/pause/seek/volume/queue/shuffle/repeat), resume position | todo |
| M4 | Collect | playlist CRUD + drag reorder, liked songs, saved albums | todo |
| M5 | Pages | artist/album/playlist pages, entity search, infinite scroll | todo |
| M6 | Social + recs | follow users/artists, public playlists, activity feed, Discover Weekly worker | todo |
| M7 | Polish | lyrics, shortcuts, PWA, Swagger, demo seed, README | todo |

## Now

M1 done. Next: M2 — catalog + auth (seed ~50 tracks, browse/search, signup/login, `/me`).

## Log

Newest first. One line per meaningful change, naming the files or decision touched.

- 2026-12-06 — M1 verified end-to-end: `cargo leptos build`/`serve`, `/health` ok, SSR title + WASM bundle served, compose healthy, fmt/clippy/test/wasm check pass.
- 2026-12-06 — Swapped local MinIO for RustFS in `docker-compose.yml` (public MinIO images are gone). See D-012.
- 2026-12-06 — M1 scaffold: Leptos 0.8 SSR + hydration app, axum `/health`, `docker-compose.yml`, CI, rust-toolchain. See D-011.
- 2026-12-06 — Added `README.md` and MIT `LICENSE`.
- 2026-12-06 — Initialized git repo, added `.gitignore`, pushed `main` to `Mahnoor-Zaffar/spotify_rust`.
- 2026-12-06 — Created the docs system: `AGENTS.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md`. Seeded D-001…D-010 from planning.

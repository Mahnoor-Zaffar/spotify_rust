# Progress

Status values: `todo` · `doing` · `done` · `cut`

## Milestones

| # | Milestone | Exit criteria | Status |
|---|---|---|---|
| M1 | Runs | workspace + cargo-leptos, compose up, `/health`, Leptos hello page, CI | done |
| M2 | Catalog | seed ~50 tracks, browse + search, signup/login, `/me` | done |
| M3 | Play | Range streaming, player bar (play/pause/seek/volume/queue/shuffle/repeat), resume position | done |
| M4 | Collect | playlist CRUD + drag reorder, liked songs, saved albums | done |
| M5 | Pages | artist/album/playlist pages, entity search, infinite scroll | done |
| M6 | Social + recs | follow users/artists, public playlists, activity feed, Discover Weekly worker | done |
| M7 | Polish | lyrics, shortcuts, PWA, Swagger, demo seed, README | done |

## Now

M7 done. The seven-milestone roadmap is complete.

Post-M7: the app now has a Dockerfile, so `docker compose --profile full up -d --build` runs the whole stack, not just the infra.

## Log

Newest first. One line per meaningful change, naming the files or decision touched.

- 2026-12-12 — Integration tests: CI now starts Postgres 17 and RustFS and exports `DATABASE_URL`/`S3_*`; `AppState::for_integration` skips when `DATABASE_URL` is unset. Two tests drive real server functions through the router (`Login::PATH` sets the session cookie, `SessionUser::PATH` reads it, no cookie returns `null`, wrong password rejected) and Range streaming (uploaded 1 s WAV, `206` + exact `Content-Range` and body bytes, full `200`, unknown id `404`). 18 tests total; all seven router tests pass locally against native Postgres + RustFS. See D-027.

- 2026-12-11 — Router tests: router assembly moved from `main` to `src/server.rs` so tests and the binary share it; five `tower::oneshot` cases cover `/health`, `/api/openapi.json`, `/docs`, `/api/cover/{id}` (valid + rejected) and `/api/stream/nope` (400), using `AppState::for_tests` with a lazy pool so CI needs no Postgres or RustFS. Found and fixed `/api/openapi.json` being served as `text/plain`. 16 tests total. See D-026.

- 2026-12-11 — Generated cover art: `src/cover.rs` serves deterministic 300×300 SVGs at `GET /api/cover/{id}` (id validated, `image/svg+xml`, immutable cache, 11th unit test); browse/search album rows, the album and artist headers, saved albums, followed artists and the player bar now show them, which required `Track::album_id` in `models.rs` and all seven track queries. Verified desktop and 390px screenshots; the saved-album row needed `.row:has(.cover)` grid rules because the phone `.row:has(.track-meta)` column rule was squeezing the cover to zero. See D-025.

- 2026-12-10 — Android shell: `android/` Tauri 2 project (standalone workspace), a launcher page that stores and validates the server URL, generated icons from `public/icon.svg`, `cargo tauri android init` + aarch64 debug APK (`app-universal-debug.apk`, 128 MB, minSdk 24, INTERNET + ACCESS_LOCAL_NETWORK). `android/README.md` documents the toolchain, build commands, adb install and the `LEPTOS_SITE_ADDR=0.0.0.0` requirement; `Dockerfile`/`.gitignore` untouched. See D-023.
- 2026-12-10 — Toolchain: NDK 29.0.14033849, four Android Rust targets, tauri-cli 2.13.0 (JDK 21 from Android Studio).
- 2026-12-11 — Real durations: `storage::track_wav` replaces the 20s tone with generated audio lasting each track's catalogue duration (melody seeded from the object key, fade-out at the end); `state::seed_audio` regenerates objects whose size does not match, so existing buckets heal on boot. Verified with a Range request (206, `content-range` 1,904,044 for 3:58), browser playback showing 3:58 with seek to 3:20, resume from a stored position, and RMS 0.10 from `decodeAudioData`. 10 unit tests. See D-024.
- 2026-12-11 — Playlist reorder on touch: the decorative ⠿ grip became ↑/↓ buttons (disabled at the ends) sharing one `apply_move` closure with the existing drag-and-drop drop handler, so reordering works without a mouse; hint text updated. Verified at 390px (order changed, persisted to `playlist_tracks.position`, restored) and unchanged on desktop.
- 2026-12-11 — Phone layout pass in `style/main.css`'s 720px breakpoint: album, track and `.row` rows stack their meta under the title instead of ellipsizing it, `main` reserves the player's 166px, the extras row wraps the volume slider, and the queue popup clears the player. Verified every page (browse, search, library, feed, discover, album, artist, playlist, account) at 390px in Chromium; the emulator's software GPU ANRs on the 128 MB debug build, so it was not re-checked there.
- 2026-12-10 — Launcher input: `autocapitalize/autocorrect/spellcheck` off and the scheme lowercased in `clean()`, because Android's keyboard stored `Http://…` (validated case-insensitively, displayed ugly). Verified by opening the saved URL; the release APK is rebuilt with it.
- 2026-12-10 — Verified the shell on the `Medium_Phone_API_36.1` emulator (x86_64 debug APK, `adb install`, launcher → `http://10.0.2.2:3000`) and fixed two things it exposed: the launcher's `display: grid` defeated `[hidden]`, and the header overflowed phone widths, so `style/main.css`'s 720px breakpoint now wraps the topbar/nav and trims padding. Album page, stream and player all work inside the WebView.

- 2026-12-09 — Backfilled the M6/M7/image log entries below: the earlier replace-based doc edits matched nothing, and only the milestone table and `DECISIONS.md` landed.
- 2026-12-09 — Search deep links: `/search?q=atlas` seeds the input and renders results server-side; the field stays uncontrolled so keystrokes are never rewritten. Found while testing M7.
- 2026-12-08 — App image: multi-stage `Dockerfile` (rust:1-bookworm builds SSR + WASM via cargo-leptos, debian-slim runs the binary plus `site/`), `.dockerignore`, and an `app` service behind the `full` profile wired to `postgres`/`rustfs` by service name; plain `docker compose up -d` stays infra only so `cargo leptos watch` keeps port 3000. Verified with curl (health/docs/manifest/sw, login, library/feed/discover, lyrics, 206 + Content-Range streaming) and a browser play. See D-022.
- 2026-12-08 — M7 verified: lyrics seeded for 52 tracks and served signed out; the Lyrics chip and `l` toggle the panel, `q` the queue, space play/pause, `→` seeks 5 s, and typing in search is ignored; PWA manifest, icon, service worker (scope `/`) and theme colour served; `/docs` lists three HTTP endpoints and `/api/openapi.json` parses as OpenAPI 3.1.0; deleting both accounts and restarting re-seeds demo + Rita with a library, a feed and a 20-track Discover Weekly. 9 unit tests.
- 2026-12-08 — M7 code: `migrations/0005_lyrics.sql`, placeholder lyrics and an idempotent demo seed in `src/state.rs`, lyrics query + server fn, lyrics panel and keyboard shortcuts in `src/player.rs`, `src/openapi.rs` with `/docs` + `/api/openapi.json`, `public/` manifest/icon/service worker, rewritten `README.md`. See D-021.
- 2026-12-08 — M6 verified over curl + browser: follow/unfollow a user changes the feed both ways; the feed shows liked songs, saved albums and public playlists from people you follow; self-follow is refused; a public playlist reads anonymously and reads as missing once private; artist Follow lights up and lands in the library; Discover Weekly has 20 tracks, leads with the liked artist and plays. 8 unit tests.
- 2026-12-08 — M6 code: `migrations/0004_social.sql` (public flag, artist/user follows, discover_weekly), follow/public/feed/discover queries in `src/queries.rs`, six server fns in `src/api.rs`, `src/worker.rs` spawned from `src/main.rs`, and `/feed`, `/discover`, `/playlists/:id` plus follow buttons and a Public/Private chip in `src/app.rs`. See D-020.
- 2026-12-08 — M5 verified over curl + browser: browse renders 30 tracks, scrolling to the sentinel appends the remaining 22 and ends with "End of catalog."; album and artist pages load from `/albums/:id` and `/artists/:id` with album links, play, save chip and hearts; search returns Artists / Albums / Songs sections; signed-out pages show no hearts and refuse a like with the sign-in notice. 8 unit tests.
- 2026-12-08 — M5 code: `Artist`/`ArtistDetail`/`AlbumDetail`/`SearchResults` in `src/models.rs` (Albums now carry `artist_id`), paged catalog + by-artist/by-album + entity search queries in `src/queries.rs`, `tracks_page`/`artist_detail`/`album_detail`/`search` server fns in `src/api.rs`, `/artists/:id` and `/albums/:id` pages, linked album/artist rows, and an IntersectionObserver sentinel on browse in `src/app.rs`. See D-019.
- 2026-12-08 — M4 verified: create/rename/delete playlist, add via catalog search, drag reorder persisted across a reload, duplicate add ignored, like/unlike with optimistic hearts, liked page + Play all, save/unsave album, and per-user isolation (anonymous and foreign-id requests get nothing). 8 unit tests.
- 2026-12-08 — M4 code: `migrations/0003_collections.sql`, collection queries in `src/queries.rs`, 12 server fns in `src/api.rs`, `/library`, `/library/liked`, `/library/playlists/:id` plus hearts/save buttons in `src/app.rs`. See D-018.
- 2026-12-08 — Fixed a real hydration panic (blank page, 500 on submit): the library page read its resource outside `<Suspense>`, so the cursor-based hydrate hit `Element::cast_from(None).unwrap()`. Every resource read is now inside `Suspense` or an effect.
- 2026-12-07 — M3 verified: `/api/stream/:id` answers `200` (160 KB WAV) and `206` + `Content-Range` for `bytes=0-99` / suffix ranges / past-end, `404` unknown id; browser plays, pauses, seeks, next/prev (prev restarts past 3 s, wraps at the top), volume, shuffle, repeat off/all/one, auto-advance on track end, queue panel, and resume at the saved playhead after a reload.
- 2026-12-07 — M3 code: `src/stream.rs` (Range proxy over RustFS), `src/storage.rs` (S3 client + placeholder tone seeder, 52 objects uploaded on first run), `src/player.rs` (queue, transport, localStorage prefs/resume, player bar), clickable rows in `src/app.rs`, player CSS. See D-016 and D-017.
- 2026-12-07 — Fixed a hydration mismatch: preferences were read from `localStorage` during SSR, so the player showed defaults while behaving otherwise. They are now applied by `Player::restore` after hydration.
- 2026-12-06 — M2 verified: SSR browse renders 14 albums + 52 tracks from Postgres; signup/login/session/logout and search exercised over `/api/*` with a cookie jar; 4 unit tests (argon2, JWT, cookie parse, email validation) pass.
- 2026-12-06 — M2 code: migrations `0001_init.sql` + `0002_seed_catalog.sql`, `src/{state,auth,queries,api,models}.rs`, browse/search/login/signup/account pages in `src/app.rs`. See D-013 (runtime sqlx), D-014 (session JWT), D-015 (still one crate).
- 2026-12-06 — Postgres now publishes host port 5433: a native Postgres already owned 5432 and silently shadowed the container. Default `DATABASE_URL` follows.
- 2026-12-06 — M1 verified end-to-end: `cargo leptos build`/`serve`, `/health` ok, SSR title + WASM bundle served, compose healthy, fmt/clippy/test/wasm check pass.
- 2026-12-06 — Swapped local MinIO for RustFS in `docker-compose.yml` (public MinIO images are gone). See D-012.
- 2026-12-06 — M1 scaffold: Leptos 0.8 SSR + hydration app, axum `/health`, `docker-compose.yml`, CI, rust-toolchain. See D-011.
- 2026-12-06 — Added `README.md` and MIT `LICENSE`.
- 2026-12-06 — Initialized git repo, added `.gitignore`, pushed `main` to `Mahnoor-Zaffar/spotify_rust`.
- 2026-12-06 — Created the docs system: `AGENTS.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md`. Seeded D-001…D-010 from planning.

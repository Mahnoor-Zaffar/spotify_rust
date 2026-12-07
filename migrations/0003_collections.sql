-- Collections (M4): playlists, liked tracks, saved albums.
-- Everything is owned by one user; `position` is only an ordering hint inside a
-- playlist, rewritten wholesale on drag reorder.

create table playlists (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references users (id) on delete cascade,
    title text not null check (char_length(title) between 1 and 120),
    created_at timestamptz not null default now()
);

create table playlist_tracks (
    playlist_id uuid not null references playlists (id) on delete cascade,
    track_id uuid not null references tracks (id) on delete cascade,
    position int not null,
    added_at timestamptz not null default now(),
    primary key (playlist_id, track_id)
);

create table liked_tracks (
    user_id uuid not null references users (id) on delete cascade,
    track_id uuid not null references tracks (id) on delete cascade,
    liked_at timestamptz not null default now(),
    primary key (user_id, track_id)
);

create table saved_albums (
    user_id uuid not null references users (id) on delete cascade,
    album_id uuid not null references albums (id) on delete cascade,
    saved_at timestamptz not null default now(),
    primary key (user_id, album_id)
);

create index playlists_user_idx on playlists (user_id, created_at desc);
create index playlist_tracks_order_idx on playlist_tracks (playlist_id, position);
create index liked_tracks_user_idx on liked_tracks (user_id, liked_at desc);
create index saved_albums_user_idx on saved_albums (user_id, saved_at desc);

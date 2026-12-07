-- Social + recs (M6): follows, public playlists, Discover Weekly.
-- A follow is two ids and a timestamp; nothing is symmetric.

alter table playlists add column is_public boolean not null default false;

create table artist_follows (
    user_id uuid not null references users (id) on delete cascade,
    artist_id uuid not null references artists (id) on delete cascade,
    followed_at timestamptz not null default now(),
    primary key (user_id, artist_id)
);

create table user_follows (
    follower_id uuid not null references users (id) on delete cascade,
    followee_id uuid not null references users (id) on delete cascade,
    followed_at timestamptz not null default now(),
    primary key (follower_id, followee_id),
    check (follower_id <> followee_id)
);

-- Recomputed by the worker; `position` is the play order it was written with.
create table discover_weekly (
    user_id uuid not null references users (id) on delete cascade,
    track_id uuid not null references tracks (id) on delete cascade,
    position int not null,
    generated_at timestamptz not null default now(),
    primary key (user_id, track_id)
);

create index artist_follows_user_idx on artist_follows (user_id, followed_at desc);
create index user_follows_follower_idx on user_follows (follower_id, followed_at desc);
create index discover_weekly_order_idx on discover_weekly (user_id, position);

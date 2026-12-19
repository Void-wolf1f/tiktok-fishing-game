# TikTok Fishing Game

Local TikTok LIVE fishing game for a streamer PC, intended for OBS capture.

## Current architecture status

- Rust library: fishing probability, fish weight, EXP calculation, and four-board leaderboard aggregation.
- TikTok LIVE connector: Node.js 20+ using the unofficial `tiktok-live-connector` package. It is not yet migrated to Rust.
- Rendering: no Bevy renderer or OBS presentation scene is included yet. `config/visuals.json` defines the intended visual direction and billboard layout; it is not a live renderer.

## TikTok LIVE connector

Configured broadcaster username: ______zav (`config/game.json`).

Requirements: Node.js 20+, internet access, and a public TikTok LIVE room.

Install and run:

    npm install
    npm run live

The connector uses the unofficial tiktok-live-connector Node.js package. It connects by public username and does not require TikTok login cookies. TikTok can change its internal protocol at any time, so connection reliability is not guaranteed.

Only exact, case-insensitive chat commands /mancing and /fishing are accepted. Leading/trailing whitespace is ignored. Other text is ignored. Comments and gifts are emitted as JSON Lines to stdout; the game process applies game rules. Connector does not implement queue, fishing rolls, or gift rewards.

## Local control panel

The Rust control server is started with:

    cargo run --bin control-server

Open `http://127.0.0.1:8787`. It binds to localhost only. The panel exposes session/slot status and configuration for gift, like milestone, follow, share and manual buff triggers. TikTok connector events are not yet wired to this endpoint; an adapter is still required. The control state is currently in-memory and resets when the server restarts. The server advances session clocks on a 100 ms tick.

Default session: 100 seconds per player. Base cast interval: 5 seconds. Speed buffs are multiplicative and capped at 100× (50 ms per cast at 100×). Up to 16 sessions run concurrently.

## Rust modules

- `src/background_loot.rs`: level-scaled background fishing odds.
- `src/fish_weight.rs`: stage probability and weight multiplier.
- `src/fish_exp.rs`: fish EXP formula.
- `src/leaderboard.rs`: deterministic aggregation for highest level, biggest fish, highest rarity, and most gifts.

## Background fishing

- Background rolls apply only to viewers currently watching LIVE, including queue viewers.
- Registered users not watching LIVE do not fish.
- Outcomes: Common, Uncommon, Rare, Trash, Failed.
- Epic, Legendary, Mythic, Secret are impossible in background at every level.
- Levels 1–1,000; weighted chances interpolated between anchors.
- Independent rolls; no pity system.

See `docs/GAME_DESIGN.md` and `docs/TIKTOK_CONNECTOR.md`.

## Not yet implemented

Foreground rarity gacha, full game runtime, Rust TikTok connector, Bevy 3D renderer, OBS integration, actual imported 3D model binaries and sprite frame binaries, economy, and persistent player database.

# TikTok Fishing Game

## Local control dashboard
Start the Rust control server with cargo run --bin control-server and open http://127.0.0.1:8787.
The dashboard includes player slot actions, gift/Like milestone/Follow/Share trigger editor, manual skill buffs, session timing, speed controls and event monitoring.
Trigger keys: gift:<gift_id>, likes:<room_like_threshold>, follow, share. Trigger settings persist in config/control-settings.json. Active player sessions reset when the server stops.
Defaults: 16 slots, 100 seconds per player, 5 seconds per cast. Speed buffs are capped at 100x (50 ms cast interval).
Run npm install and npm run live in a second terminal to connect TikTok events to the Rust control API. The connector is unofficial and event payloads must be verified against a real LIVE session.

## Current implementation limits
The dashboard control API and event bridge are implemented as a control layer. Actual fish RNG, weight RNG, EXP, inventory and ownership are not connected to this session loop. Buff multipliers are stored and shown but do not yet modify fish/weight rolls. Casts are interval counters, not fish catches. There is no Bevy renderer, OBS WebSocket integration, live OBS scene, or imported 3D runtime yet.


## Game view

Open the 2D game and leaderboard at `http://127.0.0.1:8787/game` while the control server is running. See [2D game and leaderboard integration](docs/GAME_2D.md) for API event payloads and current scope.

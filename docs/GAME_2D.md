# 2D Game View & Leaderboard Integration

## Game view
Run the Rust control server and open `http://127.0.0.1:8787/game`.
The page renders a lightweight 2D harbor scene with four visual environment palettes:
Harbor, Coral Coast, Moonlit Bay, and Deep Sea. Active fishing sessions are drawn
as simple characters with rod, line, bobber, and a looping cast/reel motion. The
page polls the live state and leaderboard endpoints; it does not create catch
results or grant EXP itself.

## Leaderboard
All four boards are aggregated from the same `ControlState.player_stats` map:
- highest level
- biggest fish (integer milligrams)
- highest rarity, then weight
- most gift units

Player stats are persisted in `config/player-stats.json`. Gift units are added
when a known player receives a gift event. The connector/gameplay layer can
report progression and catches through the existing `POST /api/event` endpoint.

### Event payloads

Level update:

```json
{
  "type": "level_updated",
  "player_id": "tiktok-user-id",
  "display_name": "Player",
  "level": 12
}
```

Fish caught:

```json
{
  "type": "fish_caught",
  "player_id": "tiktok-user-id",
  "display_name": "Player",
  "level": 12,
  "fish": {
    "species_id": "blue_tang",
    "display_name": "Blue Tang",
    "weight_mg": 2500000,
    "rarity": "rare",
    "caught_at_ms": 1797800000000
  }
}
```

The fish event must only be emitted after the authoritative game RNG and catch
calculation complete. Never emit a decorative/demo animation as a real catch.

## API
- `GET /api/state` — active sessions and counters
- `GET /api/leaderboard` — the four leaderboard entries from one snapshot
- `POST /api/event` — TikTok/game events including `fish_caught` and `level_updated`
- `GET /game` — 2D game view
- `GET /` — control dashboard

## Current scope and limitations
This is a 2D visual foundation, not a completed production game engine. Characters
are drawn with Canvas primitives, and the four worlds are visual palette/layout
variants of one simple harbor scene rather than four separately authored maps.
The rod/bobber animation is visual only. Actual fish RNG, EXP awarding, character
sprite sheets, collision, movement, and live TikTok-to-catch event integration
remain separate implementation work.

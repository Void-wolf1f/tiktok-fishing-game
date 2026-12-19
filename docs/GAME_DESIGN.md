# Game design notes

## Architecture
- One local simulation on the streamer's PC, captured through OBS.
- TikTok LIVE connector forwards comments and gifts as JSON Lines.
- Player database uses permanent internal IDs, not mutable TikTok usernames.
- Up to 16 visible dock players is the current design constraint; queue/session policy remains open.

## TikTok LIVE
- Broadcaster username: `______zav` (config/game.json).
- Commands: `/Mancing`, `/Fishing`; case-insensitive exact whole-message match.
- Gift events are captured, but gift effects are not yet assigned.
- Connector is unofficial; see docs/TIKTOK_CONNECTOR.md.

## Background fishing
Only viewers currently watching LIVE, including queued viewers, receive background rolls. Offline registered accounts do not fish. Allowed: Common, Uncommon, Rare, Trash, Failed. Epic/Legendary/Mythic/Secret are always 0% in background. Every attempt is independent; there is no pity counter. Odds are defined in src/background_loot.rs and interpolated between anchors.

| Level | Common | Uncommon | Rare | Trash | Failed |
|---:|---:|---:|---:|---:|---:|
| 1 | 15% | 10% | 5% | 10% | 60% |
| 10 | 15% | 15% | 10% | 10% | 50% |
| 25 | 15% | 20% | 20% | 5% | 40% |
| 50 | 15% | 25% | 35% | 2% | 23% |
| 100 | 15% | 35% | 50% | 0% | 0% |
| 250 | 10% | 30% | 60% | 0% | 0% |
| 500 | 5% | 25% | 70% | 0% | 0% |
| 750 | 2% | 18% | 80% | 0% | 0% |
| 1000 | 1% | 9% | 90% | 0% | 0% |

## Fish weight model
Each successful fish catch makes one independent hidden integer roll, K, uniformly from 1 through 9,900 inclusive. The roll is converted to a multiplier:

`M(K) = 1.1 + 0.005 × K × (K + 1)`

Final weight is:

`W = W_min × M(K)`

- `W_min` is the configured minimum weight for that fish species, and the final weight uses the same unit (for example, grams).
- The maximum roll is possible but very unlikely to occur on any particular catch; there is no pity or guaranteed progression to larger rolls.
- The code is in `src/fish_weight.rs`; it validates the roll range and minimum weight and includes unit tests.
- Species-specific `W_min` values and display rounding are not configured yet.

## Fish catalogs
- Common: 120 named fish in assets/fish/common/manifest.json. Name-only; no images required.
- Uncommon: 75 named fish in assets/fish/uncommon/manifest.json. Name-only; no images required.
- Rare: 25 species from the supplied sprite pack are assigned to Rare. Their codes and unique display accent colors are in assets/fish/rare/manifest.json. Rare's shared rarity color is orange.
- Fish codes and accent colors are unique across the Common and Uncommon catalogs. Common rarity color is white; Uncommon rarity color is green.
- Species min/max weights and sale prices are not set; values remain null.
- Rare binary PNG sprite sheets are not yet committed. The source ZIP has 25 PNG sprite sheets, each with 30 rotation frames arranged in an 8x4 grid. Extract the 48px studio full-color sheets named `{code}_nopalette.png` and place them as `assets/fish/rare/sprites/{code}.png`. Do not claim the sprite images are committed until those binaries are actually uploaded.

## Foreground/dock fishing
Separate from background fishing. It may roll Common through Secret. Its complete rarity table is not finalized. Design milestone: Secret 0% at levels 1–4, rises from level 5 to 5% at level 10, then rises further with level.

## Deferred
- Epic, Legendary, Mythic and Secret fish catalogs.
- Foreground rarity table and XP curve (not yet agreed).
- Species-specific minimum weights, display rounding, sell prices and economy.
- Queue/session policy, gift effects.
- Renderer, camera, animations, sound, OBS integration, leaderboard.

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

## Fish weight and stage probability model
Each successful catch rolls a hidden stage K from 1 through 9,900. The cumulative probability of reaching at least stage K is:

`T(K) = 1 + 2 + ... + K = K × (K + 1) / 2`

`P(reach at least K) = 1 / T(K)`

Examples: K1 = 1/1; K2 = 1/3; K3 = 1/6; K100 = 1/5,050; K1000 = 1/500,500; K9900 = 1/49,009,950.

These are cumulative threshold probabilities, not mutually exclusive exact-stage probabilities. Exact-stage probability is `P(K) = P(reach K) - P(reach K+1)`; for K9900 it is `1/49,009,950`.

The implementation starts at K1 and advances from K to K+1 with probability `K/(K+2)`. This produces the specified cumulative probabilities without iterating through 49,009,950 outcomes.

Weight multiplier: `M(K) = 1.1 + 0.005 × K × (K + 1)`.

Final fish weight: `W = W_min × M(K)`. `W_min` is the configured minimum weight for that fish species; final weight uses the same unit. There is no pity counter or guaranteed progression. Species-specific minimum weights and display rounding are not configured yet.

## Fish EXP
EXP is awarded for a successful fish catch, using actual caught weight in grams and the same K stage:

`EXP = (10 × actual_weight_grams) × (K × 10%)`

Equivalently, `EXP = actual_weight_grams × K`.

Example: a 100 kg fish (100,000 g) at K1000 awards 100,000,000 EXP. Base EXP rate is 10 EXP per gram. Implementation: `src/fish_exp.rs`.

Level-up thresholds and per-level EXP reset/overflow handling are not implemented here; those still need to be finalized.

## Fish catalogs
- Common: 120 named fish in assets/fish/common/manifest.json. Name-only; no images required.
- Uncommon: 75 named fish in assets/fish/uncommon/manifest.json. Name-only; no images required.
- Rare: 25 species from the supplied sprite pack are assigned to Rare. Their codes and unique display accent colors are in assets/fish/rare/manifest.json. Rare's shared rarity color is orange.
- Fish codes and accent colors are unique across the Common and Uncommon catalogs. Common rarity color is white; Uncommon rarity color is green.
- Species min/max weights and sale prices are not set; values remain null.
- Rare binary PNG sprite sheets are not yet committed. The source ZIP has 25 PNG sprite sheets, each with 30 rotation frames arranged in an 8x4 grid. Extract the 48px studio full-color sheets named `{code}_nopalette.png` and place them as `assets/fish/rare/sprites/{code}.png`. Do not claim the sprite images are committed until those binaries are actually uploaded.

## Special fish catalog and catch presentation

The supplied special-creature pack contains 61 entries: 30 Epic (3 frames each), 17 Legendary (5 frames each), 9 Mythic (7 frames each), and 5 Secret (9 frames each). Names and stable IDs are recorded in `assets/fish/special/manifest.json`; animation rates are 6, 8, 10, and 12 FPS respectively. Secret entries have elemental identities: Air, Wind, Earth, Fire, and Electric.

Rarity presentation is defined in `assets/fish/special/effects.json`:
- Epic: violet glow, small sparkles and bubbles, soft ring burst.
- Legendary: red embers, crimson flash, expanding energy ring and brief lightning arcs.
- Mythic: golden dust/stars, radiant beams, double ring and a stronger light pulse.
- Secret: a distinct full-screen elemental reveal. Water uses a blue splash/vortex; Wind uses wind ribbons and mist; Earth uses rocks, leaves and a ground shockwave; Fire uses flames and embers; Electric uses branching lightning and blue sparks.

Special result visuals use one global FIFO queue. Catch ownership and rewards are stored immediately; visual sequencing never changes RNG or rewards. The five-second announcement cooldown applies after a special reveal. Offscreen players receive the result notification without character animation. Flashing and camera shake must remain brief and limited.

The manifest/effects configuration is committed. The PNG frame binaries from the ZIP still need to be copied into the matching `assets/fish/special/{epic,legendary,mythic,secret}/...` paths before the renderer can load them. This repository currently has no renderer or OBS presentation integration, so these effect definitions are specifications, not live in-game effects.

## Foreground/dock fishing
Separate from background fishing. It may roll Common through Secret. Its complete rarity table is not finalized. Design milestone: Secret 0% at levels 1–4, rises from level 5 to 5% at level 10, then rises further with level.

## Deferred
- Foreground rarity table and level-up threshold curve.
- Species-specific minimum weights, display rounding, sell prices and economy.
- Queue/session policy, gift effects.
- Renderer, camera, animations, sound, OBS integration, leaderboard.


## Harbor scene and live billboards

The Rust leaderboard core is in `src/leaderboard.rs`. All four boards are calculated from one player-state snapshot, so the displayed winners cannot drift because each board was updated from a different event stream. Weight is stored as integer milligrams; the connector/game state must normalize incoming units before updating it.

Board rules:
- Highest level: greatest level.
- Biggest fish: greatest recorded weight.
- Highest rarity: rarity rank first (Common through Secret), then fish weight.
- Most generous: greatest total gift units. This is deliberately not a money-spent ranking. Gift combo events must be normalized to actual gift units by the connector.
- Ties use earlier achievement time where the relevant record exists, then stable player ID. Level/gift ties use stable player ID.

The visual direction is configured in `config/visuals.json`: muted harbor colors, warm practical lights against cool water, restrained haze, slow camera movement, short rarity-only shake, capped particles, and no strobe. This file is a renderer-facing configuration, not a claim that a renderer is already running.

The current connector remains Node.js. The Rust game library now owns leaderboard aggregation, but the connector has not yet been migrated and there is no Bevy renderer or OBS scene in this commit. Asset ZIP contents are not copied wholesale: Fishing Bay assets are licensed for incorporation into a game but not standalone redistribution; Kenney and KayKit are CC0. Binary GLB/texture imports and sprite frame extraction remain a separate asset-integration step and are not represented as completed here.

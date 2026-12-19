# Game design notes

## Runtime architecture
- One local simulation on the streamer's PC, captured through OBS.
- TikTok LIVE connector receives room events and emits JSON Lines for the game process.
- Viewers are not separate networked clients.
- Permanent internal player IDs are separate from mutable TikTok usernames.
- Up to 16 visible/active dock players is the current design constraint; queue duration and repeat-entry policy remain undecided.

## TikTok commands
- Broadcaster username: ______zav.
- Exact commands: /Mancing, /Fishing, case-insensitive.
- Ordinary text, embedded commands, and partial matches do not trigger.
- Future purchases/upgrades/buffs may use slash-prefixed unique codes, but are not enabled.

## Background fishing
Background rolls apply to viewers currently watching LIVE, including viewers waiting in queue. Registered users who are not watching LIVE do not fish.

Allowed outcomes: Common, Uncommon, Rare, Trash, Failed. Epic, Legendary, Mythic, Secret are exactly 0% in background at every level.

The weighted table in src/background_loot.rs is level-scaled from 1 to 1,000, interpolated between anchors, and each roll is independent (no pity).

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
| 1,000 | 1% | 9% | 90% | 0% | 0% |

## Fish assets and rarity
The supplied 2D Fish Sprites Pack contains 25 species. The agreed classification is all 25 supplied species belong to Rare. Common and Uncommon species are to be authored separately later. Per-species accent colors distinguish the 25 Rare fish; the shared rarity color remains orange. Fish weight ranges and sell prices are not assigned yet; sell prices remain unset.

## Foreground fishing
Dock/foreground fishing is distinct from background fishing and may access Common through Secret. Its complete rarity table and level curve are not finalized. Design milestone discussed: Secret is 0% at levels 1–4, rises from level 5 to 5% at level 10, then continues increasing with level. Do not apply foreground odds to background rolls.

## Deferred
Full foreground rarity table, fish weight RNG and 9,900-value model, species min/max weights and sell prices, XP formula, queue/session rules and gift effects, rendering/animations/audio/OBS, leaderboard.

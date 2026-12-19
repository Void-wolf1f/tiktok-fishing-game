# TikTok Fishing Game

Local TikTok LIVE fishing game for a streamer PC, intended for OBS capture.

## TikTok LIVE connector

Configured broadcaster username: ______zav (config/game.json).

Requirements: Node.js 20+, internet access, and a public TikTok LIVE room.

Install and run:

    npm install
    npm run live

The connector uses the unofficial tiktok-live-connector Node.js package. It connects by public username and does not require TikTok login cookies. TikTok can change its internal protocol at any time, so connection reliability is not guaranteed.

Only exact, case-insensitive chat commands /mancing and /fishing are accepted. Leading/trailing whitespace is ignored. Other text is ignored. Comments and gifts are emitted as JSON Lines to stdout; the game process applies game rules. Connector does not implement queue, fishing rolls, or gift rewards.

## Background fishing

- Background rolls apply only to viewers currently watching LIVE, including queue viewers.
- Registered users not watching LIVE do not fish.
- Outcomes: Common, Uncommon, Rare, Trash, Failed.
- Epic, Legendary, Mythic, Secret are impossible in background at every level.
- Levels 1–1,000; weighted chances interpolated between anchors.
- Independent rolls; no pity system.

See docs/GAME_DESIGN.md and docs/TIKTOK_CONNECTOR.md.

Not yet implemented: foreground rarity gacha, fish species/weight RNG, fish image binaries, economy/sell prices, XP formula, queue/session rules, rendering/OBS integration, leaderboard.

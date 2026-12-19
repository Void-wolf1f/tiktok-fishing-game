# TikTok LIVE connector

## Configuration

The broadcaster username is configured as ______zav in config/game.json. This is the streamer account whose LIVE room is read, not the player identity.

## Runtime

Run on the streamer PC:

    npm install
    npm run live

The process emits one JSON object per line: connector_starting, connector_connected, chat_command, gift_event, viewer_stats, connector_error, connector_failed, live_disconnected.

Only /mancing and /fishing trigger chat_command, with case-insensitive exact matching. No purchases, upgrades, buffs, or other comment commands are enabled yet.

## Player identity

Events include TikTok numeric user ID where available, mutable unique username, and nickname. The game database must use its own permanent internal player ID; do not use TikTok username as the primary key.

## Operational caveats

This is an unofficial reverse-engineered client, not a TikTok-supported API. TikTok may change the protocol or restrict access. Connection may fail even with a correct username. This adapter listens to public room events and does not send chat messages or require account cookies.

Gift events are forwarded but no in-game reward is assigned yet. Gift-to-session extension rules remain undecided.

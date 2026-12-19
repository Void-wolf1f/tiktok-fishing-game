# TikTok LIVE connector
Start the Rust control server first, then run npm install and npm run live in a second terminal.
Open the dashboard at http://127.0.0.1:8787.
The connector forwards /mancing and /fishing chat commands, gifts, Like events, Follow and Share to the Rust control API. Set FISHING_CONTROL_URL to override the local API URL.
Trigger keys: gift:<gift_id>, likes:<room_like_threshold>, follow, share. Each trigger configures speed (1–100x), fish chance multiplier, weight chance multiplier and duration.
Follow, Share and room Like milestones apply buffs to all active fishing players. A configured gift applies to its sender if they occupy a slot.
Settings persist in config/control-settings.json; active player sessions reset when the server stops.
This connector uses an unofficial reverse-engineered TikTok client. Upstream event names and payload fields can change. Validate Like batch counts and gift streak behavior on a real LIVE session before relying on milestone automation.
Important: buff multipliers are currently stored and displayed but not yet applied to fish RNG or weight RNG. Casts remain interval counters, not actual fish catches. A 17th player is rejected; no waiting queue exists.

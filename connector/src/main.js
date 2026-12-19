import { ControlEvent, TikTokLiveConnection, WebcastEvent } from "tiktok-live-connector";
import { readFile } from "node:fs/promises";
import { parseChatCommand } from "./command-parser.js";

const config = JSON.parse(await readFile(new URL("../../config/game.json", import.meta.url), "utf8"));
const username = String(config.tiktok?.username ?? "").replace(/^@/, "").trim();
if (!username) throw new Error("Missing config.tiktok.username in config/game.json");

const connection = new TikTokLiveConnection(username);
function emit(type, payload = {}) {
  process.stdout.write(JSON.stringify({ type, receivedAt: new Date().toISOString(), ...payload }) + "\\n");
}

connection.on(ControlEvent.ERROR, ({ info, exception }) => emit("connector_error", {
  info: info ?? "TikTok connector error",
  error: exception instanceof Error ? exception.message : String(exception ?? "")
}));
connection.on(WebcastEvent.DISCONNECTED, () => emit("live_disconnected", { username }));

// Register listeners before connect(): initial messages can arrive during handshake.
connection.on(WebcastEvent.CHAT, (event) => {
  const user = event.user ?? {};
  const comment = event.content ?? event.comment ?? "";
  const parsed = parseChatCommand(comment);
  if (!parsed) return;
  emit("chat_command", {
    command: parsed.type,
    rawCommand: parsed.command,
    broadcaster: username,
    player: {
      tiktokUserId: user.userId == null ? null : String(user.userId),
      uniqueId: user.uniqueId ?? user.displayId ?? null,
      nickname: user.nickname ?? null
    }
  });
});

connection.on(WebcastEvent.GIFT, (event) => {
  const user = event.user ?? {};
  emit("gift_event", {
    broadcaster: username,
    player: {
      tiktokUserId: user.userId == null ? null : String(user.userId),
      uniqueId: user.uniqueId ?? user.displayId ?? null,
      nickname: user.nickname ?? null
    },
    gift: {
      giftId: event.giftId ?? null,
      giftName: event.giftName ?? null,
      repeatCount: event.repeatCount ?? 1,
      repeatEnd: event.repeatEnd ?? null,
      diamondCount: event.diamondCount ?? null
    }
  });
});
connection.on(WebcastEvent.ROOM_USER, (event) => emit("viewer_stats", {
  broadcaster: username, viewerCount: event.viewerCount ?? null
}));

emit("connector_starting", { username });
try {
  const state = await connection.connect();
  emit("connector_connected", { username, roomId: state.roomId });
} catch (error) {
  emit("connector_failed", { username, error: error instanceof Error ? error.message : String(error) });
  process.exitCode = 1;
}

async function shutdown(signal) {
  emit("connector_stopping", { signal });
  try { await connection.disconnect(); } finally { process.exit(0); }
}
process.once("SIGINT", () => void shutdown("SIGINT"));
process.once("SIGTERM", () => void shutdown("SIGTERM"));

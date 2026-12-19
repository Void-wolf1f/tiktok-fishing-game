const JOIN_COMMANDS = new Set(["/mancing", "/fishing"]);

/** Accept only an entire command, case-insensitively. */
export function parseChatCommand(rawComment) {
  if (typeof rawComment !== "string") return null;
  const normalized = rawComment.trim().toLowerCase();
  return JOIN_COMMANDS.has(normalized)
    ? { type: "join_fishing", command: normalized }
    : null;
}

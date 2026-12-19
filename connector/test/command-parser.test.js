import test from "node:test";
import assert from "node:assert/strict";
import { parseChatCommand } from "../src/command-parser.js";

test("accepts exact fishing commands case-insensitively", () => {
  assert.equal(parseChatCommand("/Mancing").type, "join_fishing");
  assert.equal(parseChatCommand("/FISHING").type, "join_fishing");
  assert.equal(parseChatCommand("  /mancing  ").type, "join_fishing");
});

test("rejects ordinary chat and partial command matches", () => {
  for (const input of ["mancing", "bang /mancing", "/mancing123", "/fishing dong", "", null]) {
    assert.equal(parseChatCommand(input), null);
  }
});

import assert from "node:assert/strict";
import test from "node:test";
import { hunks } from "./hunks.js";
import { segments } from "./segments.js";

test("history separates distant edits, keeping unchanged lines out of restore ranges", () => {
  const old = "a\nb\nc\nd\n",
    next = "B\nc\nD\n";
  const changes = hunks(old, next);
  assert.equal(changes.length, 2);
  assert.equal(changes[1].line, 4);
  assert.equal(changes[0].removed, "a\nb\n");
  assert.equal(changes[0].added, "B\n");
  let restored = old;
  for (const { from, removed, added } of changes.reverse())
    restored =
      restored.slice(0, from) + added + restored.slice(from + removed.length);
  assert.equal(restored, next);
  assert.deepEqual(hunks(old, old), []);
  assert.ok(hunks("a\n".repeat(5000), "b\n".repeat(5000))[0].whole);
});
test("large previews reparse changed ranges and leave fenced blocks intact", () => {
  const body = "one\n\ntwo\n\n".repeat(9000);
  const text = "# A\n\n" + body + "~~~js\n" + body + "~~~\n\nend";
  const first = segments(text);
  assert.ok(first.blocks.length > 5);
  assert.equal(first.blocks.join(""), text);
  assert.ok(first.blocks.some((s) => s.includes("~~~js\n" + body + "~~~")));
  const changed = text.replace("one", "new");
  const second = segments(changed, first);
  assert.deepEqual(second.blocks.slice(1), first.blocks.slice(1));
  assert.equal(second.blocks.join(""), changed);
  const pasted = changed.slice(0, 4400) + "paragraph\n\n" + changed.slice(4400);
  assert.equal(segments(pasted, second).blocks.join(""), pasted);
  assert.equal(segments(text + "\n[ref]: note.md").blocks.length, 1);
  assert.equal(segments("small").blocks.length, 1);
});

import test from "node:test";
import assert from "node:assert/strict";
import {
  searchText,
  ranked,
  pasteMarkdown,
  reorder,
  changedLines,
} from "./editing.js";

test("multiple matches, Unicode words and literal replacement", () => {
  const options = { text: "猫猫 猫\nCat cat cats", query: "cat", word: true };
  assert.deepEqual(
    searchText(options).hits.map((h) => [h.start, h.line]),
    [
      [5, 2],
      [9, 2],
    ],
  );
  assert.equal(searchText({ ...options, exact: true }).count, 1);
  assert.equal(searchText({ ...options, query: "猫" }).count, 1);
  assert.equal(
    searchText({ ...options, one: 1, replacement: "$&" }).output,
    "猫猫 猫\nCat $& cats",
  );
  assert.equal(searchText({ text: "a.b", query: "." }).count, 1);
});
test("regular expressions support captures and invalid syntax fails", () => {
  assert.equal(
    searchText({
      text: "a1 b2",
      query: "([a-z])(\\d)",
      regex: true,
      replacement: "$2$1",
      all: true,
    }).output,
    "1a 2b",
  );
  assert.throws(
    () => searchText({ text: "", query: "(", regex: true }),
    SyntaxError,
  );
});
test("visible results are bounded while totals and replace all cover every match", () => {
  const result = searchText({ text: "x".repeat(400), query: "x", all: true });
  assert.equal(result.count, 400);
  assert.equal(result.hits.length, 200);
  assert.equal(result.output, "");
});
test("palette favors exact matches and recent actions, supports initials", () => {
  const items = ["Rename space", "Replace in file", "Settings"].map(
    (label) => ({ label }),
  );
  assert.equal(ranked(items, "rif", {})[0].label, "Replace in file");
  assert.equal(
    ranked(items, "", { Settings: { count: 3, last: Date.now() } })[0].label,
    "Settings",
  );
});
test("command initials outrank shorter subsequence matches", () => {
  const items = ["Move lines up", "Open second pane"].map((label) => ({
    label,
  }));
  assert.equal(ranked(items, "osp", {})[0].label, "Open second pane");
});
test("pasting TSV escapes pipes and URLs wrap the selected label", () => {
  assert.equal(
    pasteMarkdown("a\tb\r\n1\t2|3", ""),
    "| a | b |\n| --- | --- |\n| 1 | 2\\|3 |",
  );
  assert.equal(
    pasteMarkdown("https://example.org", "site"),
    "[site](https://example.org)",
  );
  assert.equal(pasteMarkdown("a\tb\nx", ""), undefined);
});
test("reordering preserves identity and rejects invalid destinations", () => {
  const a = {},
    b = {};
  assert.equal(reorder([a, b], 0, 1)[1], a);
  assert.equal(reorder([a, b], 0, -1)[0], a);
});
test("review isolates additions and deletions without swallowing identical context", () => {
  assert.deepEqual(changedLines("alpha\nbeta\nend", "alpha\nend"), {
    start: 1,
    removed: ["beta"],
    added: [],
  });
});

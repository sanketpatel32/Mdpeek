import test from "node:test";
import assert from "node:assert/strict";
import { columnLabel, compareCells, sortOrder } from "./sheet.js";
import { findMatches, frameLines } from "./terminal-text.js";

test("spreadsheet column labels run like Excel", () => {
  assert.deepEqual([0, 25, 26, 27, 701].map(columnLabel), [
    "A",
    "Z",
    "AA",
    "AB",
    "ZZ",
  ]);
});

test("sorting compares numbers numerically and keeps blanks last", () => {
  const rows = [
    ["b", "10"],
    ["a", "9"],
    ["", ""],
    ["A", "2"],
  ];
  assert.deepEqual(sortOrder(rows, 0, "ascending"), [1, 3, 0, 2]);
  assert.deepEqual(sortOrder(rows, 0, "descending"), [0, 1, 3, 2]);
  assert.deepEqual(sortOrder(rows, 1, "ascending"), [3, 1, 0, 2]);
  assert.deepEqual(sortOrder(rows, 1, "descending"), [0, 1, 3, 2]);
  assert.ok(compareCells("file9", "file10") < 0);
  assert.ok(compareCells("x", "2") > 0);
});

test("terminal frames become searchable lines across scrollback pages", () => {
  const row = (y, text, x = 0) => [...text].map((ch, i) => [x + i, y, ch]);
  const lines = frameLines([...row(0, "git status"), ...row(1, "ok")], 3);
  assert.deepEqual(
    lines.map((l) => l.text),
    ["git status", "ok", ""],
  );
  const pages = [lines, frameLines(row(0, "earlier status"), 3)];
  assert.deepEqual(
    findMatches(pages, "STATUS").map((h) => [h.page, h.y, h.x, h.end]),
    [
      [1, 0, 8, 14],
      [0, 0, 4, 10],
    ],
  );
  assert.deepEqual(
    findMatches([lines], "ta").map((h) => [h.x, h.end]),
    [[5, 7]],
  );
  assert.deepEqual(findMatches(pages, "zzz"), []);
  assert.deepEqual(findMatches(pages, ""), []);
});

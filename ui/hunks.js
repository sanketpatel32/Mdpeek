import { diffLines } from "diff";
import { changedLines } from "./editing.js";

export function hunks(before, after) {
  const parts = diffLines(before, after, { timeout: 250, maxEditLength: 4000 });
  if (!parts) {
    const gap = changedLines(before, after);

    return [
      {
        line: gap.start + 1,
        from: 0,
        removed: before,
        added: after,
        whole: true,
      },
    ];
  }
  let at = 0,
    line = 1,
    pending;
  const result = [];
  for (const part of parts) {
    if (!part.added && !part.removed) pending = null;
    else {
      if (!pending) {
        pending = { line, from: at, removed: "", added: "" };
        result.push(pending);
      }
      pending[part.added ? "added" : "removed"] += part.value;
    }
    if (!part.added) {
      at += part.value.length;
      line += part.count;
    }
  }
  return result;
}

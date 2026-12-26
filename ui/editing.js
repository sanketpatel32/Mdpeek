export function searchText({
  text,
  query,
  replacement = "",
  regex = false,
  exact = false,
  word = false,
  all = false,
  one = -1,
}) {
  if (!query) return { hits: [], count: 0 };
  const pattern = regex ? query : query.replace(/[.*+?^$(){}|[\]\\]/g, "\\$&");
  const edge = "[\\p{L}\\p{N}\\p{M}_]";
  const re = new RegExp(
    word ? "(?<!" + edge + ")(?:" + pattern + ")(?!" + edge + ")" : pattern,
    "gu" + (exact ? "" : "i"),
  );
  const hits = [];
  let count = 0,
    offset = 0,
    line = 1,
    last = 0,
    output = "";
  for (const match of text.matchAll(re)) {
    const start = match.index,
      end = start + match[0].length;
    if (count < 200) {
      for (; offset < start; offset++) if (text[offset] === "\n") line++;
      const from = Math.max(
        start - 48,
        start ? text.lastIndexOf("\n", start - 1) + 1 : 0,
      );
      hits.push({
        start,
        end,
        line,
        prefix: text.slice(from, start),
        found: match[0].slice(0, 100),
        suffix: text.slice(end, end + 72).split("\n")[0],
      });
    }
    if (all || one === count) {
      const value = regex
        ? replacement.replace(/\$(\$|&|\d{1,2})/g, (token, key) =>
            key === "$"
              ? "$"
              : key === "&"
                ? match[0]
                : +key && +key < match.length
                  ? (match[+key] ?? "")
                  : token,
          )
        : replacement;
      output += text.slice(last, start) + value;
      if (output.length > 33554432)
        throw new Error("Replacement exceeds the editor limit.");
      last = end;
    }
    count++;
  }
  return {
    hits,
    count,
    output: all || one >= 0 ? output + text.slice(last) : undefined,
  };
}
export function ranked(items, query, usage) {
  const q = query.toLowerCase().trim();
  return items
    .map((item) => {
      const label = item.label.toLowerCase(),
        source = label + " " + (item.hint || "").toLowerCase();
      let score = 0;
      if (q) {
        let pos = -1,
          gap = 0;
        for (const char of q) {
          const next = source.indexOf(char, pos + 1);
          if (next < 0) return null;
          gap += next - pos - 1;
          pos = next;
        }
        const initials = label
          .split(/\s+/)
          .map((word) => word[0])
          .join("");
        score =
          label === q
            ? 500
            : label.startsWith(q)
              ? 300
              : initials === q
                ? 250
                : source.includes(q)
                  ? 200
                  : 100 - Math.min(95, gap);
      }
      const use = usage[item.label];
      if (use?.count)
        score +=
          Math.min(18, use.count * 2) +
          12 / (1 + Math.max(0, Date.now() - use.last) / 86400000);
      return { item, score };
    })
    .filter(Boolean)
    .sort((a, b) => b.score - a.score)
    .map((x) => x.item);
}
export function pasteMarkdown(text, selected) {
  if (/^https?:\/\/[^\s]+$/i.test(text) && selected)
    return "[" + selected + "](" + text.replaceAll(")", "%29") + ")";
  if (!text.includes("\t") || !text.includes("\n")) return;
  const rows = text
    .replace(/\r?\n$/, "")
    .split(/\r?\n/)
    .map((line) => line.split("\t"));
  if (rows.length < 2 || rows.some((r) => r.length !== rows[0].length)) return;
  rows.splice(
    1,
    0,
    rows[0].map(() => "---"),
  );
  return rows
    .map(
      (row) =>
        "| " +
        row.map((cell) => cell.replaceAll("|", "\\|")).join(" | ") +
        " |",
    )
    .join("\n");
}
export function reorder(tabs, from, to) {
  if (from < 0 || to < 0 || from >= tabs.length || to >= tabs.length)
    return tabs;
  const out = tabs.slice();
  out.splice(to, 0, ...out.splice(from, 1));
  return out;
}
export function changedLines(before, after) {
  const a = before.split("\n"),
    b = after.split("\n");
  let start = 0,
    tail = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  while (
    tail < Math.min(a.length, b.length) - start &&
    a.at(-tail - 1) === b.at(-tail - 1)
  )
    tail++;
  return {
    start,
    removed: a.slice(start, a.length - tail),
    added: b.slice(start, b.length - tail),
  };
}

export function frameLines(cells, rows) {
  const grid = Array.from({ length: rows }, () => []);
  for (const [x, y, glyph] of cells) if (grid[y]) grid[y][x] = glyph;
  return grid.map((row) => {
    let text = "";
    const xs = [];
    for (let x = 0; x < row.length; x++) {
      xs.push(x);
      const glyph = row[x] ?? " ";
      for (let i = 1; i < glyph.length; i++) xs.push(x);
      text += glyph;
    }
    return { text, xs };
  });
}
export function findMatches(pages, query) {
  const q = query.toLowerCase(),
    hits = [];
  if (!q) return hits;
  for (let p = pages.length - 1; p >= 0; p--)
    for (const [y, { text, xs }] of pages[p].entries()) {
      const lower = text.toLowerCase();
      for (
        let i = lower.indexOf(q);
        i >= 0;
        i = lower.indexOf(q, i + q.length)
      ) {
        const end = xs[i + q.length - 1];
        if (xs[i] !== undefined && end !== undefined)
          hits.push({ page: p, y, x: xs[i], end: end + 1, text });
      }
    }
  return hits;
}

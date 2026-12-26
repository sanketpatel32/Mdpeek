const collator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: "base",
});
export function columnLabel(index) {
  let label = "";
  for (let n = index + 1; n; n = Math.floor((n - 1) / 26))
    label = String.fromCharCode(65 + ((n - 1) % 26)) + label;
  return label;
}
export function compareCells(a, b) {
  const x = a.trim() && Number.isFinite(Number(a)) ? Number(a) : null,
    y = b.trim() && Number.isFinite(Number(b)) ? Number(b) : null;
  if (x !== null && y !== null) return x - y;
  return collator.compare(a, b);
}
export function sortOrder(rows, column, direction) {
  const factor = direction === "descending" ? -1 : 1,
    cell = (row) => row[column] ?? "";
  return rows
    .map((_, i) => i)
    .sort(
      (a, b) =>
        Number(!cell(rows[a])) - Number(!cell(rows[b])) ||
        factor * compareCells(cell(rows[a]), cell(rows[b])),
    );
}

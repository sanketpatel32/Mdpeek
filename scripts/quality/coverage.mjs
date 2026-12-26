import { readFileSync, appendFileSync } from "node:fs";
const [area, report] = process.argv.slice(2);
const raw = JSON.parse(readFileSync(report));
const totals = area === "native" ? raw.data[0].totals : raw.total;
const floors = JSON.parse(
  readFileSync(new URL("coverage.json", import.meta.url)),
)[area];
let summary = "### " + area + " coverage\n\n";
for (const metric of ["lines", "functions"]) {
  const value = totals[metric].percent ?? totals[metric].pct;
  if (!Number.isFinite(value) || value < floors[metric]) process.exitCode = 1;
  summary +=
    "- " +
    metric +
    " " +
    value.toFixed(2) +
    "% (baseline " +
    floors[metric] +
    "%)\n";
}
console.log(summary);
if (process.env.GITHUB_STEP_SUMMARY)
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, summary);

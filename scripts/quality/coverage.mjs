import { readFileSync, appendFileSync } from "node:fs";
const [area, report] = process.argv.slice(2);
const raw = JSON.parse(readFileSync(report));
const totals = area === "native" ? raw.data[0].totals : raw.total;
const baseline = JSON.parse(
  readFileSync(new URL("coverage.json", import.meta.url)),
);
let summary =
  "### " + area + " coverage against " + baseline.reference + "\n\n";
for (const metric of ["lines", "functions"]) {
  const value = totals[metric].percent ?? totals[metric].pct;
  const change = Number((value - baseline[area][metric]).toFixed(2));
  // Leave room for instrumentation differences between toolchain versions.
  if (!Number.isFinite(change) || change < -0.25) process.exitCode = 1;
  summary +=
    "- " +
    metric +
    " " +
    value.toFixed(2) +
    "% (" +
    (change > 0 ? "+" : "") +
    change.toFixed(2) +
    " percentage points)\n";
}
console.log(summary);
if (process.env.GITHUB_STEP_SUMMARY)
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, summary);

import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import { readFileSync, writeFileSync } from "node:fs";

const [version, signaturePath, installerName, outputPath, updateSignaturePath] =
  process.argv.slice(2);

if (
  !version ||
  !signaturePath ||
  !installerName ||
  !outputPath ||
  !updateSignaturePath
) {
  console.error(
    "Usage: node scripts/make-updater-manifest.mjs <version> <signature-path> <installer-name> <output-path> <update-signature>",
  );
  process.exit(1);
}

const signature = readFileSync(signaturePath, "utf8").trim();
const updateSignature = readFileSync(updateSignaturePath, "utf8").trim();
const patch = readFileSync(join(dirname(outputPath), installerName + ".delta"));
if (
  !updateSignature ||
  patch.toString("ascii", 0, 4) !== "MDP2" ||
  patch.length <= 36
)
  throw Error("Missing update image signature or invalid patch");
if (!signature) {
  console.error(`Empty updater signature: ${signaturePath}`);
  process.exit(1);
}

// Only advertise reusable installer blocks near the start. Keep latest.json small.
const installer = readFileSync(join(dirname(outputPath), installerName));
const blocks = [];
for (let i = 0; i + 4096 <= Math.min(installer.length, 262144); i += 4096) {
  blocks.push(
    createHash("sha256")
      .update(installer.subarray(i, i + 4096))
      .digest("base64"),
  );
}
const manifest = {
  version,
  notes: `mdpeek v${version}. See CHANGELOG.md for details.`,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature,
      blocks,
      executablePatch: {
        base: patch.subarray(4, 36).toString("base64"),
        bytes: patch.length,
        signature: updateSignature,
      },
      url: `https://github.com/sanketpatel32/Mdpeek/releases/download/v${version}/${installerName}`,
    },
  },
};

writeFileSync(outputPath, `${JSON.stringify(manifest, null, 2)}\n`);

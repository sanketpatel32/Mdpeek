import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { readFileSync, writeFileSync } from 'node:fs';

const [version, signaturePath, installerName, outputPath] = process.argv.slice(2);

if (!version || !signaturePath || !installerName || !outputPath) {
  console.error('Usage: node scripts/make-updater-manifest.mjs <version> <signature-path> <installer-name> <output-path>');
  process.exit(1);
}

const signature = readFileSync(signaturePath, 'utf8').trim();
if (!signature) {
  console.error(`Empty updater signature: ${signaturePath}`);
  process.exit(1);
}

// Only advertise reusable installer blocks near the start. Keep latest.json small.
const installer = readFileSync(join(dirname(outputPath), installerName));
const blocks = [];
for (let i = 0; i + 4096 <= Math.min(installer.length, 262144); i += 4096) {
  blocks.push(createHash('sha256').update(installer.subarray(i, i + 4096)).digest('base64'));
}
const manifest = {
  version,
  notes: `mdpeek v${version}. See CHANGELOG.md for details.`,
  pub_date: new Date().toISOString(),
  platforms: {
    'windows-x86_64': {
      signature,
      blocks,
      deltaBase: readFileSync(join(dirname(outputPath), installerName + '.delta')).subarray(4, 36).toString('base64'),
      url: `https://github.com/sanketpatel32/Mdpeek/releases/download/v${version}/${installerName}`,
    },
  },
};

writeFileSync(outputPath, `${JSON.stringify(manifest, null, 2)}\n`);

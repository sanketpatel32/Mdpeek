// Reuse moved ranges too. Fingerprints only choose candidates; verify every byte.
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { brotliCompressSync, brotliDecompressSync, constants } from "node:zlib";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
// Index the installed executable, before NSIS compression scrambles block boundaries.
const width = 32;
export function delta(base, target) {
  const chunks = new Map();
  const hash = (data) => data.reduce((h, b) => (Math.imul(h, 31) + b) | 0, 0);
  for (let i = 0; i + width <= base.length; i += width)
    chunks.set(hash(base.subarray(i, i + width)), i);
  let factor = 1;
  for (let i = 1; i < width; i++) factor = Math.imul(factor, 31);
  const parts = [];
  function header(offset, size) {
    const buf = Buffer.alloc(8);
    buf.writeUInt32LE(offset);
    buf.writeUInt32LE(size, 4);
    parts.push(buf);
  }
  let start = 0,
    pos = 0,
    h;
  function literal() {
    if (start < pos) {
      header(0xffffffff, pos - start);
      parts.push(target.subarray(start, pos));
    }
  }
  while (pos + width <= target.length) {
    h ??= hash(target.subarray(pos, pos + width));
    const offset = chunks.get(h);
    if (
      offset != null &&
      base
        .subarray(offset, offset + width)
        .equals(target.subarray(pos, pos + width))
    ) {
      literal();
      let len = width;
      while (
        pos + len < target.length &&
        target[pos + len] === base[offset + len]
      )
        len++;
      header(offset, len);
      pos += len;
      start = pos;
      h = undefined;
    } else {
      h =
        (Math.imul(h - Math.imul(target[pos], factor), 31) +
          target[pos + width]) |
        0;
      pos++;
    }
  }
  pos = target.length;
  literal();
  const stream = brotliCompressSync(Buffer.concat(parts), {
    params: { [constants.BROTLI_PARAM_QUALITY]: 6 },
  });
  return Buffer.concat([
    Buffer.from("MDP2"),
    createHash("sha256").update(base).digest(),
    stream,
  ]);
}

if (
  process.argv[1] &&
  pathToFileURL(resolve(process.argv[1])).href === import.meta.url
) {
  const [, , old, next, output, full] = process.argv;
  const base = readFileSync(old),
    target = readFileSync(next);
  const limit = 64 * 1024 * 1024;
  if (target.length > limit || base.length > limit)
    throw Error("Update exceeds client limits");
  const packed = delta(base, target);
  const patch = brotliDecompressSync(packed.subarray(36), {
    maxOutputLength: limit * 2,
  });
  const data = [];
  for (let p = 0; p < patch.length;) {
    const from = patch.readUInt32LE(p),
      size = patch.readUInt32LE(p + 4);
    p += 8;
    if (from === 0xffffffff) {
      data.push(patch.subarray(p, p + size));
      p += size;
    } else data.push(base.subarray(from, from + size));
  }
  const rebuilt = Buffer.concat(data);
  if (!rebuilt.equals(target))
    throw Error("Patch did not reproduce the installer");
  const size = readFileSync(full).length;
  console.log(
    "Full installer bytes",
    size,
    "delta bytes",
    packed.length,
    "saved",
    ((1 - packed.length / size) * 100).toFixed(1) + "%",
  );
  if (packed.length >= size)
    throw Error("Patch is larger than the full download");
  writeFileSync(output, packed);
}

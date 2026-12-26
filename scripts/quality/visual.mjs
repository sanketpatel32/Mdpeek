import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { PNG } from "pngjs";

for (const theme of ["light", "dark"])
  for (const width of [390, 1280])
    for (const surface of ["", "-editor"]) {
      const name = theme + "-" + width + surface + ".png";
      const expected = PNG.sync.read(
        readFileSync(new URL("baselines/" + name, import.meta.url)),
      );
      const actual = PNG.sync.read(readFileSync("quality-results/" + name));
      assert.equal(actual.width, expected.width, name);
      assert.equal(actual.height, expected.height, name);
      let changed = 0;
      for (let i = 0; i < expected.data.length; i += 4) {
        for (let channel = i; channel < i + 4; channel++) {
          if (Math.abs(expected.data[channel] - actual.data[channel]) > 24) {
            changed++;
            break;
          }
        }
      }
      console.log(name, changed, "changed pixels");
      // Tolerate tiny differences in antialiasing but catch a shifted control or line.
      assert.ok(
        changed <= Math.ceil(actual.width * actual.height * 0.0003),
        "Review visual change in " + name,
      );
    }

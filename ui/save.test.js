import test from "node:test";
import assert from "node:assert/strict";
import { blankDrawing, saveDocument } from "./save.js";

for (const action of ["copy", "overwrite", "reload", "failed-copy"]) {
  test(action + " protects edits made while the retry is pending", async () => {
    const doc = {
      name: "note.md",
      path: "note.md",
      text: "draft",
      saved: "old",
    };
    const pending = Promise.withResolvers();
    const started = Promise.withResolvers();
    let writes = 0;
    const ops = {
      async call(op, args) {
        if (op === "compare") return { disk: "external" };
        if (op === "save" && ++writes === 1)
          throw Error(
            action === "failed-copy" ? "denied" : "File changed on disk",
          );
        started.resolve({ op, args });
        return pending.promise;
      },
      decision: async (title) =>
        title === "File changed on disk"
          ? "compare"
          : action === "failed-copy"
            ? "copy"
            : action,
      confirm: () => true,
      notify() {},
      onSaved() {},
      update() {},
    };
    const job = saveDocument(doc, false, ops);
    const { op, args } = await started.promise;
    assert.equal(op, action === "reload" ? "read" : "save");
    if (op === "save") assert.equal(args.as, action !== "overwrite");
    if (action === "overwrite") assert.equal(args.reviewed, "external");
    assert.equal(doc.saving, true);
    await saveDocument(doc, false, ops);
    assert.equal(writes, action === "reload" ? 1 : 2);
    doc.text = "newer draft";
    pending.resolve({ text: "draft" });
    await job;
    assert.equal(doc.saving, false);
    assert.equal(doc.text, "newer draft");
    assert.equal(doc.saved, action === "reload" ? "old" : "draft");
  });
}

test("cancelling the first save keeps the drawing untitled", async () => {
  const doc = { kind: "Excalidraw" };
  let command;
  await saveDocument(doc, false, {
    call: async (op) => {
      command = op;
      return null;
    },
  });
  assert.equal(command, "drawing");
  assert.equal(blankDrawing(doc), true);
  assert.equal(doc.saving, false);
});

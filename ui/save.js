export const blankDrawing = (d) => d?.kind === "Excalidraw" && !d.path;
export async function saveDocument(
  d,
  asCopy,
  { call, decision, confirm, notify, onSaved, update },
) {
  if (!d || (d.text == null && !blankDrawing(d)) || d.saving) return;
  clearTimeout(d.saveTimer);
  d.saving = true;
  try {
    await write(asCopy);
  } finally {
    d.saving = false;
  }

  async function write(as, reviewed) {
    const text = d.text;
    try {
      const result = blankDrawing(d)
        ? await call("drawing")
        : await call("save", {
            text,
            as,
            path: d.path,
            name: d.name,
            reviewed,
            expected: d.saved,
          });
      if (result) {
        const latest = d.text;
        Object.assign(d, result, {
          saved: result.text,
          text: latest === text ? result.text : latest,
        });
        onSaved(d.path);
        update(true);
        notify("Saved " + d.name);
      }
    } catch (error) {
      if (!error.message.includes("File changed on disk")) {
        if (as) throw error;
        const action = await decision(
          "Could not save " + d.name,
          error.message,
          [["copy", "Save a copy"]],
        );
        if (action === "copy") return write(true);
        return;
      }
      const { disk, modified } = await call("compare", { path: d.path });
      const choice = await decision(
        "File changed on disk",
        d.name + " · Modified " + modified,
        [
          ["compare", "Compare"],
          ["copy", "Save a copy"],
        ],
      );
      const action =
        choice === "compare"
          ? await decision(
              "Compare changes",
              d.name,
              [
                ["reload", "Discard my edits"],
                ["overwrite", "Overwrite disk"],
                ["copy", "Save a copy"],
              ],
              [
                ["Your unsaved edits", text],
                ["On disk · " + modified, disk],
              ],
            )
          : choice;
      if (d.text !== text)
        return notify("The draft has changed. Save again to review it.");
      if (action === "copy") return write(true);
      if (
        action === "overwrite" &&
        confirm("Replace the file on disk with your edits?")
      )
        return write(false, disk);
      if (
        action === "reload" &&
        confirm("Discard your unsaved changes and reload the file?")
      ) {
        const data = await call("read", { path: d.path });
        if (d.text !== text)
          return notify("The draft has changed. Reload cancelled.");
        Object.assign(d, data, { saved: data.text });
        update();
      }
    }
  }
}

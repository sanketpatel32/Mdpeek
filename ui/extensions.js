import variant from "@jitl/quickjs-wasmfile-release-sync";
import binary from "@jitl/quickjs-wasmfile-release-sync/wasm?inline";
import {
  newVariant,
  newQuickJSWASMModuleFromVariant,
  shouldInterruptAfterDeadline,
} from "quickjs-emscripten-core";
import { tool, button, element, review } from "./tools.js";

const rights = {
  "read-selection": "Read the selected text",
  "read-document": "Read the current document",
  "edit-selection": "Propose replacing the selection",
  "edit-document": "Propose replacing the document",
  notify: "Show a message",
};
let runtime;
function parse(text) {
  const { name, permissions, code } = JSON.parse(text);
  if (
    typeof name !== "string" ||
    !name.trim() ||
    name.length > 70 ||
    typeof code !== "string" ||
    !code.trim() ||
    code.length > 65536 ||
    !Array.isArray(permissions) ||
    !permissions.length ||
    permissions.some((p) => !Object.hasOwn(rights, p))
  )
    throw Error("Check the extension name, permissions and script.");
  return { name: name.trim(), permissions: [...new Set(permissions)], code };
}
export function manageExtensions(prefs, save) {
  const modal = tool("Text extensions");
  const list = element("div");
  const form = element("textarea", null, {
    ariaLabel: "Extension JSON",
    rows: 9,
    value: JSON.stringify(
      {
        name: "Uppercase selection",
        permissions: ["read-selection", "edit-selection"],
        code: "return {selection: input.selection.toUpperCase()};",
      },
      null,
      2,
    ),
  });
  const help = element("details");
  help.append(
    element("summary", "Extension permissions"),
    ...Object.entries(rights).map(([key, title]) =>
      element("p", key + " · " + title),
    ),
    element(
      "p",
      "Scripts receive input.selection or input.document when granted. Return one of selection, document or message. No network, native commands or file access.",
    ),
  );
  const status = element(
    "p",
    "Review permissions before installing. Changes always require confirmation.",
    { role: "status" },
  );
  function draw() {
    list.replaceChildren();
    for (const ext of prefs.extensions || []) {
      const row = element("div", null, { className: "tool-actions" });
      row.append(
        element("strong", ext.name),
        button("Remove", () => {
          prefs.extensions = prefs.extensions.filter((x) => x !== ext);
          save();
          draw();
        }),
        element("small", (ext.permissions || ["edit-selection"]).join(", ")),
      );
      list.append(row);
    }
  }
  const check = button("Review permissions", () => {
    try {
      const ext = parse(form.value);
      if (prefs.extensions?.some((x) => x.name === ext.name))
        throw Error("Name already in use.");
      const grant = tool("Allow " + ext.name + "?");
      grant.append(
        ...ext.permissions.map((p) => element("p", rights[p])),
        element("pre", ext.code),
        button("Allow and install", () => {
          prefs.extensions ??= [];
          prefs.extensions.push(ext);
          save();
          draw();
          grant.close();
          status.textContent = "Added to Commands.";
        }),
      );
      grant.showModal();
    } catch (e) {
      status.textContent = e.message;
    }
  });
  draw();
  modal.append(list, help, form, check, status);
  modal.showModal();
}

export async function runExtension(
  ext,
  text,
  selection,
  replace,
  applyDocument,
  notify,
) {
  try {
    const allowed = new Set(ext.permissions);
    const input = {};
    if (allowed.has("read-selection")) input.selection = selection;
    if (allowed.has("read-document")) input.document = text;
    const data = JSON.stringify(input);
    if (data.length > 1000000)
      throw Error("Extension input exceeds 1 million characters.");
    runtime ??= newQuickJSWASMModuleFromVariant(
      newVariant(variant, {
        wasmBinary: () =>
          Uint8Array.from(atob(binary.split(",")[1]), (c) => c.charCodeAt(0))
            .buffer,
      }),
    );
    const engine = await runtime;
    // No host functions, loader or shared globals are installed in the guest VM.
    const value = engine.evalCode(
      "JSON.stringify((function(input){'use strict';\n" +
        ext.code +
        "\n})(" +
        data +
        "))",
      {
        memoryLimitBytes: 16 * 1024 * 1024,
        maxStackSizeBytes: 256 * 1024,
        shouldInterrupt: shouldInterruptAfterDeadline(Date.now() + 250),
      },
    );
    if (typeof value !== "string" || value.length > 1000000)
      throw Error("Invalid extension response.");
    const output = JSON.parse(value);
    const [key] = Object.keys(output);
    if (Object.keys(output).length !== 1 || typeof output[key] !== "string")
      throw Error("Return one string result.");
    if (key === "message" && allowed.has("notify"))
      return notify(output.message.slice(0, 500));
    if (!["selection", "document"].includes(key) || !allowed.has("edit-" + key))
      throw Error("Extension permission denied.");
    const whole = key === "document";
    // Never disclose existing text to the guest via the review dialog.
    review(
      whole ? text : selection,
      output[key],
      ext.name,
      "Apply change",
      () => (whole ? applyDocument : replace)(output[key]),
    );
  } catch (e) {
    notify(e.message || "Could not run extension.");
  }
}

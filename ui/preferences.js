import { tool, button, element } from "./tools.js";
const reserved = new Set(
  "cb csl cat cf cn ct co cse csd cam cp cap csf c, sat cq cw cs cas css cf4 cr cpageup cpagedown ctab cstab c+ cs+ c= c- c0 f11 escape ch ce cd cj aarrowup aarrowdown cai csh csp cst ck csx cs> ci csenter cg cz cy cx cc cv ca".split(
    " ",
  ),
);
export function shortcut(event) {
  return (
    (event.ctrlKey || event.metaKey ? "c" : "") +
    (event.shiftKey ? "s" : "") +
    (event.altKey ? "a" : "") +
    event.key.toLowerCase()
  );
}
export function bindShortcut(item, bindings, save) {
  const modal = tool("Set shortcut");
  const info = element(
    "p",
    "Press Ctrl or Alt with a letter or number for " + item.label + ".",
  );
  const status = element("p", "", { role: "status" });
  const footer = element("footer");
  const clear = button("Reset", () => {
    delete bindings[item.label];
    save();
    modal.close();
  });
  const ok = button("Assign", () => {
    bindings[item.label] = choice;
    save();
    modal.close();
  });
  let choice;
  ok.disabled = true;
  modal.onkeydown = (e) => {
    if (
      e.isComposing ||
      e.key === "Escape" ||
      e.key === "Tab" ||
      e.key === "Enter" ||
      e.key === " "
    )
      return;
    e.preventDefault();
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;
    const code = shortcut(e);
    const conflict = Object.entries(bindings).find(
      ([name, b]) => name !== item.label && b.code === code,
    );
    const hint = [
      e.ctrlKey || e.metaKey ? "Ctrl" : "",
      e.shiftKey ? "Shift" : "",
      e.altKey ? "Alt" : "",
      e.key.toUpperCase(),
    ]
      .filter(Boolean)
      .join(" ");
    const error =
      !(e.ctrlKey || e.metaKey || e.altKey) || !/^[a-z0-9]$/i.test(e.key)
        ? "Choose a letter or number with Ctrl or Alt."
        : reserved.has(code)
          ? "Already used by a built-in shortcut."
          : conflict
            ? "Assigned to " + conflict[0] + "."
            : "";
    ok.disabled = !!error;
    status.textContent = hint + (error ? " — " + error : "");
    choice = { code, hint };
  };
  footer.append(clear, ok);
  modal.append(info, status, footer);
  modal.showModal();
}
export function filterSettings(container, value) {
  const query = value.trim().toLowerCase();
  let heading,
    found = false;
  for (const el of container.children) {
    if (el.tagName === "H3") {
      heading = el;
      el.hidden = true;
      continue;
    }
    el.hidden = !((heading?.textContent || "") + " " + el.textContent)
      .toLowerCase()
      .includes(query);
    if (!el.hidden) {
      found = true;
      if (heading) heading.hidden = false;
    }
  }
  container.dataset.empty = String(!found);
  container.scrollTop = 0;
}
function readPreferences(text) {
  const config = JSON.parse(text);
  if (!config || Array.isArray(config) || typeof config !== "object")
    throw Error("Choose a settings file exported by MDpeek.");
  const result = {};
  for (const key of [
    "editor_word_wrap",
    "editor_line_numbers",
    "typewriter_mode",
    "autosave",
    "version_history",
    "auto_update",
    "spell",
    "dark_mode",
    "vim",
    "live",
    "hideRecent",
    "hideOutline",
    "hideTasks",
    "hideFind",
    "hideFormat",
    "hideTerminal",
  ]) {
    if (typeof config[key] === "boolean") result[key] = config[key];
  }
  if (["standard", "wide", "full"].includes(config.page_width))
    result.page_width = config.page_width;
  if (/^#[0-9a-f]{6}$/i.test(config.accent)) result.accent = config.accent;
  if (
    ["", "en-US", "en-GB", "hi", "fr", "es", "de", "pt", "it"].includes(
      config.language,
    )
  )
    result.language = config.language;
  if (
    Number.isInteger(config.goal) &&
    config.goal > 0 &&
    config.goal <= 10000000
  )
    result.goal = config.goal;
  for (const key of ["lightTheme", "darkTheme"]) {
    const theme = config[key],
      fields = ["bg", "soft", "ink", "accent"];
    if (
      theme &&
      fields.every(
        (field) =>
          typeof theme[field] === "string" &&
          /^#[0-9a-f]{6}$/i.test(theme[field]),
      )
    )
      result[key] = Object.fromEntries(
        fields.map((field) => [field, theme[field]]),
      );
  }
  if (!Object.keys(result).length)
    throw Error("No supported preferences found.");
  return result;
}
export function transferSettings(data, apply) {
  const modal = tool("Import or export settings");
  const input = element("textarea", null, {
    value: JSON.stringify(readPreferences(JSON.stringify(data)), null, 2),
    ariaLabel: "Settings JSON",
    rows: 12,
  });
  const status = element(
    "p",
    "Copy these settings or paste new values to import.",
    { role: "status" },
  );
  const bar = element("div", null, { className: "tool-actions" });
  bar.append(
    button("Copy JSON", async () => {
      input.select();
      try {
        await navigator.clipboard.writeText(input.value);
        status.textContent = "Copied settings.";
      } catch {
        status.textContent = "Press Ctrl+C to copy.";
      }
    }),
    button("Apply settings", () => {
      try {
        apply(readPreferences(input.value));
        modal.close();
      } catch (e) {
        status.textContent = e.message;
      }
    }),
  );
  modal.append(status, input, bar);
  modal.showModal();
}

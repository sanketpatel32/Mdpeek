import { manageExtensions, runExtension } from "./extensions.js";
import { Advanced } from "./advanced.jsx";
import { dictionary } from "./dictionary.js";
import { decision, ask } from "./dialogs.js";
import { editTable } from "./table-editor.js";
import { LiveSource } from "./live.jsx";
import { connections, attachments } from "./connections.js";
import { printPreview } from "./publishing.js";
import {
  assist,
  arrangeBlocks,
  htmlMarkdown,
  attachImage,
} from "./authoring.js";
import {
  calendar,
  inbox,
  previewFile,
  library,
  gitDiff,
  gallery,
} from "./workspace.js";
import {
  shortcut,
  bindShortcut,
  filterSettings,
  transferSettings,
} from "./preferences.js";
import { checkpoint, drafts, forget } from "./drafts.js";
import { ranked, pasteMarkdown, reorder } from "./editing.js";
import { tool, button, element, findPanel, review } from "./tools.js";
import "./tools.css";
import { createSignal, For, Show, createMemo, flush } from "solid-js";
import { render } from "@solidjs/web";
import PanelLeft from "@phosphor-icons/core/assets/regular/sidebar.svg?raw";
import LayoutGrid from "@phosphor-icons/core/assets/fill/squares-four-fill.svg?raw";
import ChevronDown from "@phosphor-icons/core/assets/regular/caret-down.svg?raw";
import Plus from "@phosphor-icons/core/assets/regular/plus.svg?raw";
import X from "@phosphor-icons/core/assets/regular/x.svg?raw";
import Ellipsis from "@phosphor-icons/core/assets/bold/dots-three-bold.svg?raw";
import SquareTerminal from "@phosphor-icons/core/assets/regular/terminal-window.svg?raw";
import FileText from "@phosphor-icons/core/assets/fill/file-text-fill.svg?raw";
import FolderOpen from "@phosphor-icons/core/assets/fill/folder-open-fill.svg?raw";
import Search from "@phosphor-icons/core/assets/regular/magnifying-glass.svg?raw";
import Settings from "@phosphor-icons/core/assets/regular/gear-six.svg?raw";
import Columns2 from "@phosphor-icons/core/assets/regular/columns.svg?raw";
import ArrowDownToLine from "@phosphor-icons/core/assets/regular/download-simple.svg?raw";
import Pin from "@phosphor-icons/core/assets/fill/push-pin-fill.svg?raw";
import Check from "@phosphor-icons/core/assets/regular/check.svg?raw";
import FilePlus from "@phosphor-icons/core/assets/regular/file-plus.svg?raw";
import Save from "@phosphor-icons/core/assets/regular/floppy-disk.svg?raw";
import Code from "@phosphor-icons/core/assets/regular/code.svg?raw";
import Eye from "@phosphor-icons/core/assets/regular/eye.svg?raw";
import BookOpen from "@phosphor-icons/core/assets/regular/book-open.svg?raw";
import History from "@phosphor-icons/core/assets/regular/clock-counter-clockwise.svg?raw";
import Folder from "@phosphor-icons/core/assets/fill/folder-fill.svg?raw";
import Pdf from "@phosphor-icons/core/assets/fill/file-pdf-fill.svg?raw";
import ImageFile from "@phosphor-icons/core/assets/fill/file-image-fill.svg?raw";
import Json from "@phosphor-icons/core/assets/bold/brackets-curly-bold.svg?raw";
import Sheet from "@phosphor-icons/core/assets/fill/file-xls-fill.svg?raw";
import Drawing from "@phosphor-icons/core/assets/fill/polygon-fill.svg?raw";
import Edit from "@phosphor-icons/core/assets/regular/pencil-simple.svg?raw";
import Minimize from "@phosphor-icons/core/assets/regular/minus.svg?raw";
import Maximize from "@phosphor-icons/core/assets/regular/square.svg?raw";
import Restore from "@phosphor-icons/core/assets/regular/copy.svg?raw";
import { call } from "./bridge";
import { blankDrawing, saveDocument } from "./save.js";
import { Preview, Media, Grid } from "./document";
import { Terminal, openTerminalTools } from "./terminal";
import "./style.css";
const icons = new Map();
function icon(data, size = 17) {
  if (!icons.has(data))
    icons.set(
      data,
      new DOMParser().parseFromString(data, "image/svg+xml").documentElement,
    );
  const svg = document.importNode(icons.get(data), true);
  svg.setAttribute("width", size);
  svg.setAttribute("height", size);
  svg.setAttribute("aria-hidden", "true");
  return svg;
}
function fileIcon(name) {
  const ext = name?.split(".").pop().toLowerCase();
  const glyph =
    {
      __proto__: null,
      pdf: Pdf,
      json: Json,
      csv: Sheet,
      xlsx: Sheet,
      tsv: Sheet,
      excalidraw: Drawing,
    }[ext] ||
    (/^(png|jpe?g|gif|webp|svg|bmp|avif)$/.test(ext) ? ImageFile : FileText);
  const node = icon(glyph, 18);
  node.setAttribute(
    "class",
    "file-symbol " +
      (glyph === Pdf
        ? "pdf"
        : glyph === Sheet
          ? "sheet-icon"
          : glyph === Json
            ? "json"
            : glyph === Drawing || glyph === ImageFile
              ? "art"
              : ""),
  );
  return node;
}
const windows = window.mdpeekWindows === true;
function windowAction(action) {
  window.ipc?.postMessage(JSON.stringify({ op: "window", action, id: 0 }));
}
const fileName = (path) => path?.split(/[\\/]/).pop();
let count = 0;
const closedTabs = [];
const directories = new Map();
const parked = new Map();
const allTabs = () => [
  ...s.tabs,
  ...Array.from(parked.values()).flatMap((v) => v.tabs),
];
const narrow = () => matchMedia("(max-width:680px)").matches;

function shellLocation(id, cwd) {
  if (!cwd || directories.get(id) === cwd) return;
  directories.set(id, cwd);
  update(true);
}
async function checkUpdate(manual) {
  if (manual) notify("Checking for updates…");
  try {
    const version = await call("checkUpdate");
    if (!manual && !s.settings.auto_update) return;
    s.version = version;
    update();
    if (!version && manual) notify("MDpeek is up to date");
  } catch (e) {
    if (manual) notify(e.message);
  }
}
async function install() {
  if (allTabs().some(dirty)) return notify("Save changes before updating");
  if (confirm("Install MDpeek " + s.version + " and restart?")) {
    update(true);
    await call("installUpdate");
    call("quit");
  }
}
const emptySpace = (name) => ({
  name,
  open_paths: [],
  active: 0,
  root_dir: null,
  sidebar_visible: false,
  document_positions: {},
});
const fresh = (text = "", name = "Untitled.md") => ({
  text,
  name,
  kind: name.endsWith(".md")
    ? "Markdown"
    : name.endsWith(".json")
      ? "Json"
      : "PlainText",
  mode: "Edit",
  saved: "",
  zoom: 1,
  marks: {},
});
const dirty = (d) =>
  d.text !== d.saved || Object.values(d.marks).some((x) => x.length);
const [state, commit] = createSignal({});
const s = {
  tabs: [],
  files: [],
  active: 0,
  settings: { editor_word_wrap: true, page_width: "standard" },
  space: emptySpace("Default"),
  other_spaces: [],
  recent_paths: [],
  recent_folders: [],
  pinned_paths: [],
  templates: [],
  dark_mode: matchMedia("(prefers-color-scheme:dark)").matches,
  terms: [],
  activeTerm: 0,
};
const doc = () => state().tabs?.[state().active];
const current = () => s.tabs[s.active];
const prefs = { usage: {}, bindings: {}, spaces: {}, spell: true, goal: 500 };
try {
  Object.assign(
    prefs,
    JSON.parse(localStorage.getItem("mdpeek.preferences") || "{}"),
  );
} catch {}
const localKeys = [
  "goal",
  "vim",
  "live",
  "spell",
  "language",
  "accent",
  "lightTheme",
  "darkTheme",
  "hideFind",
  "hideTerminal",
  "hideFormat",
  "hideRecent",
  "hideOutline",
  "hideTasks",
];
const editorKeysForSpace = [
  "editor_word_wrap",
  "editor_line_numbers",
  "typewriter_mode",
  "page_width",
];
let defaults;
function snapshot() {
  return {
    view: Object.fromEntries(localKeys.map((k) => [k, prefs[k]])),
    editor: Object.fromEntries(
      editorKeysForSpace.map((k) => [k, s.settings[k]]),
    ),
    dark: s.dark_mode,
  };
}
function scoped() {
  return (
    Object.hasOwn(prefs.spaces, s.space.name) &&
    prefs.spaces[s.space.name]?.options
  );
}
function switchPreferences() {
  const active = scoped() || defaults;
  for (const k of localKeys) prefs[k] = active.view[k];
  s.settings = { ...s.settings, ...active.editor };
  s.dark_mode = active.dark;
}
function scopePreferences(enable) {
  const key = s.space.name;
  if (enable) defaults = snapshot();
  Object.defineProperty(prefs.spaces, key, {
    configurable: true,
    writable: true,
    enumerable: true,
    value: {
      ...prefs.spaces[key],
      options: enable ? snapshot() : null,
      width: "",
    },
  });
  switchPreferences();
  storePrefs();
  update(true);
}
function saveSettings() {
  storePrefs();
  if (window.ipc)
    call("settings", { settings: { ...s.settings, ...defaults.editor } });
}
function applyPrefs({ dark_mode, spell, accent, ...settings }) {
  for (const key of [
    "hideRecent",
    "hideOutline",
    "hideTasks",
    "hideFormat",
    "hideFind",
    "hideTerminal",
    "vim",
    "live",
    "language",
    "goal",
    "lightTheme",
    "darkTheme",
  ]) {
    if (Object.hasOwn(settings, key)) {
      prefs[key] = settings[key];
      delete settings[key];
    }
  }

  if (dark_mode != null) s.dark_mode = dark_mode;
  if (spell != null) prefs.spell = spell;
  if (accent != null) prefs.accent = accent;
  s.settings = { ...s.settings, ...settings };
  storePrefs();
  update(true);
  saveSettings();
}
function storePrefs() {
  try {
    if (scoped()) prefs.spaces[s.space.name].options = snapshot();
    else defaults = snapshot();
    localStorage.setItem(
      "mdpeek.preferences",
      JSON.stringify({ ...prefs, ...defaults?.view }),
    );
  } catch {
    notify("Local preferences could not be saved.");
  }
}
const [position, setPosition] = createSignal("1:1");
function showPosition(el) {
  const before = el.value.slice(0, el.selectionStart);
  setPosition(
    before.split("\n").length +
      ":" +
      (before.length - before.lastIndexOf("\n")),
  );
}
function themeEditor() {
  const modal = tool("Customize theme"),
    values = {};
  const root = document.querySelector("main"),
    styles = getComputedStyle(root);
  const canvas = document.createElement("canvas").getContext("2d");
  for (const [key, label] of [
    ["bg", "Background"],
    ["ink", "Text"],
    ["soft", "Sidebar"],
    ["accent", "Accent"],
  ]) {
    const row = element("label", label, { className: "tool-actions" });
    canvas.fillStyle = styles.getPropertyValue("--" + key).trim();
    values[key] = element("input", null, {
      type: "color",
      value: canvas.fillStyle,
    });
    row.append(values[key]);
    modal.append(row);
  }
  const warning = element("p", "", { role: "status" });
  const mode = s.dark_mode ? "darkTheme" : "lightTheme";
  modal.append(
    warning,
    button("Reset theme", () => {
      delete prefs[mode];
      prefs.accent = "";
      storePrefs();
      modal.close();
      update();
    }),
    button("Apply theme", () => {
      const colors = Object.fromEntries(
        Object.entries(values).map(([k, v]) => [k, v.value]),
      );
      function light(color) {
        return color
          .slice(1)
          .match(/../g)
          .reduce((total, c, i) => {
            const v = parseInt(c, 16) / 255;
            return (
              total +
              [0.2126, 0.7152, 0.0722][i] *
                (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
            );
          }, 0);
      }
      function ratio(a, b) {
        const x = light(a),
          y = light(b);
        return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
      }
      if (
        [colors.bg, colors.soft].some(
          (bg) => ratio(bg, colors.ink) < 4.5 || ratio(bg, colors.accent) < 3,
        )
      ) {
        warning.textContent =
          "Increase text or accent contrast against both backgrounds.";
        return;
      }
      prefs[mode] = colors;
      prefs.accent = "";
      storePrefs();
      modal.close();
      update();
    }),
  );
  modal.showModal();
}
function palette(state) {
  const colors = prefs[state.dark_mode ? "darkTheme" : "lightTheme"] || {};
  return {
    "--bg": colors.bg,
    "--ink": colors.ink,
    "--soft": colors.soft,
    "--accent": prefs.accent || colors.accent,
  };
}
function diagnostics() {
  const modal = tool("Diagnostics");
  const nav = performance.getEntriesByType("navigation")[0];
  const info = [
    [
      "Interface loaded",
      nav?.loadEventEnd ? Math.round(nav.loadEventEnd) + " ms" : "Unavailable",
    ],
    ["Open documents", allTabs().length],
    ["Indexed files", s.files.length],
    [
      "JavaScript heap",
      performance.memory
        ? Math.round(performance.memory.usedJSHeapSize / 1048576) + " MiB"
        : "Unavailable",
    ],
    ["Native connection", window.ipc ? "Connected" : "Browser preview"],
  ];
  for (const [label, value] of info)
    modal.append(element("p", label + " · " + value));
  modal.showModal();
}
function encodedCopy(d) {
  const modal = tool("Save a text copy");
  const [encoding, ending] = (d.encoding || "UTF-8 · LF").split(" · ");
  const picker = (label, options, selected) => {
    const field = element("select", null, { ariaLabel: label });
    for (const name of options) field.append(element("option", name));
    if (options.includes(selected)) field.value = selected;
    const row = element("label", label, { className: "tool-actions" });
    row.append(field);
    modal.append(row);
    return field;
  };
  const charset = picker(
    "Encoding",
    ["UTF-8", "UTF-8 BOM", "UTF-16 LE", "UTF-16 BE"],
    encoding,
  );
  const newline = picker("Line endings", ["LF", "CRLF"], ending);
  const status = element("p", "The original file stays unchanged.", {
    role: "status",
  });
  modal.append(
    status,
    button("Choose destination…", async () => {
      try {
        const result = await call("copyText", {
          path: d.path,
          name: "Copy of " + d.name,
          text: d.text,
          encoding: charset.value,
          ending: newline.value,
        });
        if (result) {
          modal.close();
          notify("Text copy saved");
        }
      } catch (e) {
        status.textContent = e.message;
      }
    }),
  );
  modal.showModal();
}
function statistics() {
  const value = current().text,
    words = value.match(/\S+/g)?.length || 0;
  storePrefs();
  const modal = tool("Writing statistics");
  modal.append(
    element(
      "p",
      words.toLocaleString() +
        " words · " +
        value.length.toLocaleString() +
        " characters · " +
        Math.ceil(words / 220) +
        " min read",
    ),
    element(
      "p",
      "Today · approximately " +
        (prefs.day === new Date().toDateString() ? prefs.written : 0) +
        " words entered",
    ),
    element("p", "Daily word goal"),
    element("progress", null, {
      value: prefs.day === new Date().toDateString() ? prefs.written : 0,
      max: prefs.goal,
      ariaLabel: "Daily word goal",
    }),
  );
  const goal = element("input", null, {
    type: "number",
    min: "1",
    max: "10000000",
    value: String(prefs.goal),
    ariaLabel: "Word goal",
  });
  modal.append(
    goal,
    button("Save goal", () => {
      if (goal.value && goal.reportValidity()) {
        prefs.goal = Number(goal.value);
        storePrefs();
        modal.close();
      }
    }),
  );
  modal.showModal();
}

const [menu, setMenu] = createSignal("");
const [query, setQuery] = createSignal("");
const [results, setResults] = createSignal([]);
const [notice, setNotice] = createSignal("");
let noticeTimer,
  editor,
  dialog,
  filter,
  ready = false;
function expireNotice() {
  clearTimeout(noticeTimer);
  if (!document.hidden) noticeTimer = setTimeout(() => setNotice(""), 5000);
}
document.addEventListener("visibilitychange", () => {
  if (notice()) expireNotice();
});
function notify(message, label, action) {
  setNotice({ message, label, action });
  expireNotice();
}
window.addEventListener("unhandledrejection", (event) =>
  notify(event.reason?.message || String(event.reason)),
);
function recordSpace() {
  const tabs = s.terms.map((id) => ({
    cwd: directories.get(id) || s.space.root_dir || "",
    second_active: false,
  }));
  const active = Math.max(0, s.terms.indexOf(s.activeTerm));
  if (s.splitTerms && tabs.length === 2) {
    tabs[0].split = { direction: "right", cwd: tabs[1].cwd };
    tabs[0].second_active = active === 1;
    tabs.pop();
  }
  s.space.terminal = {
    tabs,
    active: Math.min(active, Math.max(0, tabs.length - 1)),
    visible: !!s.showTerm,
  };
  const disk = s.tabs.filter((d) => d.path);
  s.space.open_paths = disk.map((d) => d.path);
  s.space.active = Math.max(0, disk.indexOf(current()));
  for (const d of disk)
    s.space.document_positions[d.path] = {
      mode: d.mode,
      cursor: d.cursor || 0,
      editor_scroll_y: d.scroll || 0,
      preview_item: 0,
      preview_offset_in_item: 0,
    };
}
function update(persist = false) {
  commit({
    ...s,
    mountedTerms: [
      ...s.terms,
      ...Array.from(parked.values()).flatMap((v) => v.terms),
    ],
  });
  if (!ready || !window.ipc) return;
  const d = current();
  const changed = allTabs().some(dirty);
  const title = (d ? (dirty(d) ? "• " : "") + d.name + " — " : "") + "MDpeek";
  if (title !== document.title || changed !== s.dirty) {
    s.dirty = changed;
    document.title = title;
    call("title", { title, dirty: changed });
  }
  if (persist) {
    recordSpace();
    call("session", {
      state: {
        ...s.space,
        active_space: 0,
        other_spaces: s.other_spaces,
        recent_paths: s.recent_paths,
        recent_folders: s.recent_folders,
        pinned_paths: s.pinned_paths,
        dark_mode: scoped() ? defaults.dark : s.dark_mode,
      },
    });
  }
}
function rememberFile(path) {
  s.recent_paths = [path, ...s.recent_paths.filter((x) => x !== path)].slice(
    0,
    20,
  );
}
function add(data) {
  if (!data) return;
  const old = s.tabs.find((d) => d.path && d.path === data.path);
  if (old) {
    activate(s.tabs.indexOf(old));
    return;
  }
  const pos = s.space.document_positions?.[data.path];
  const mode =
    data.mode ||
    pos?.mode ||
    (data.kind === "Markdown" || data.image || data.rows ? "Preview" : "Edit");
  s.tabs = [
    ...s.tabs,
    {
      zoom: 1,
      saved: data.text,
      large: data.text?.length >= 100000,
      pinned: !!data.path && prefs.tabPins?.includes(data.path),
      marks: {},
      ...data,
      mode,
      cursor: pos?.cursor,
      scroll: pos?.editor_scroll_y,
    },
  ];
  if (data.path) rememberFile(data.path);
  if (data.text != null && dirty(s.tabs.at(-1))) queueDraft(s.tabs.at(-1));
  activate(s.tabs.length - 1);
}
async function loadTab(d) {
  if (d.pending) return d.pending;
  d.error = "";
  d.pending = call("read", { path: d.path })
    .then((data) => {
      Object.assign(d, data, { deferred: false, saved: data.text });
      update();
      if (current() === d) focusEditor();
    })
    .catch((error) => {
      d.error = error.message;
      update();
      throw error;
    })
    .finally(() => {
      d.pending = null;
    });
  return d.pending;
}
function activeEditor() {
  return editor?.isConnected ? editor : null;
}
function remember() {
  const d = current(),
    el = activeEditor();
  if (d && el) {
    d.cursor = el.selectionStart;
    d.scroll = el.scrollTop;
  }
}
function activate(i, rememberPrevious = true) {
  if (rememberPrevious) remember();
  if (s.side && s.tabs[i] === s.side)
    s.side = current()?.text != null ? current() : null;
  s.active = Math.max(0, i);
  update(true);
  if (ready) focusEditor();
  if (current()?.deferred) return loadTab(current());
}
function focusEditor() {
  flush();
  const d = current(),
    el = activeEditor();
  if (el && d) {
    el.setSelectionRange(d.cursor || 0, d.cursor || 0);
    showPosition(el);
    el.scrollTop = d.scroll || 0;
    if (!menu()) el.focus();
  }
}
async function allowClose(d) {
  if (d.saving) return false;
  if (!dirty(d)) return true;
  const pdf = d.kind === "Pdf";
  clearTimeout(d.saveTimer);
  const result = await decision(
    "Save changes to " + d.name + "?",
    pdf
      ? "Save annotations to a separate PDF."
      : "Closing without saving will discard your latest edits.",
    [
      ["discard", "Don’t save"],
      ["save", pdf ? "Save a copy" : "Save"],
    ],
  );
  if (result === "discard") return true;
  if (result !== "save") return false;
  if (pdf) return !!(await call("annotate", { path: d.path, marks: d.marks }));
  await save(false, d);
  return !dirty(d);
}
async function close(d = current()) {
  if (!d || !(await allowClose(d))) return;
  if (
    d.path &&
    window.ipc &&
    !allTabs().some((tab) => tab !== d && tab.path === d.path)
  )
    call("releaseBuffer", { path: d.path });
  clearTimeout(d.saveTimer);
  await removeDraft(d);
  if (s.side === d) s.side = null;
  remember();
  if (d.path) closedTabs.push(d.path);
  const previous = current();
  s.tabs = s.tabs.filter((x) => x !== d);
  s.active =
    previous === d
      ? Math.min(s.active, s.tabs.length - 1)
      : s.tabs.indexOf(previous);
  if (!s.tabs.length) s.focus = false;
  activate(s.active, false);
}
async function open(path) {
  const i = s.tabs.findIndex((d) => d.path && d.path === path);
  if (i >= 0) return activate(i);
  add(await call(path ? "read" : "open", { path }));
}
async function folder() {
  const dir = await call("folder");
  if (!dir) return;
  await openFolder(dir);
}
async function openFolder(dir) {
  const scope = s.space;
  const files = await call("files", { root: dir });
  if (scope !== s.space) return;
  s.recent_folders = [dir, ...s.recent_folders.filter((d) => d !== dir)].slice(
    0,
    8,
  );
  s.space.root_dir = dir;
  s.space.sidebar_visible = true;
  s.files = files;
  update(true);
}
async function loadSpace() {
  s.terms = [];
  s.showTerm = false;
  s.splitTerms = false;
  const layout = s.space.terminal;
  for (const [index, tab] of (layout?.tabs || []).entries()) {
    const id = ++count;
    s.terms.push(id);
    directories.set(id, tab.cwd);
    if (index === layout.active) s.activeTerm = id;
    if (tab.split) {
      const second = ++count;
      s.terms.push(second);
      directories.set(second, tab.split.cwd);
      if (index === layout.active && tab.second_active) s.activeTerm = second;
      s.splitTerms = true;
    }
  }
  s.showTerm = !!layout?.visible && s.terms.length > 0;

  const files = s.space.open_paths.slice(),
    active = s.space.active;
  s.space.document_positions ??= {};
  s.tabs = [];
  s.active = 0;
  s.files = [];
  const scope = s.space;
  const selected = files[active];
  for (const path of files) {
    if (
      path !== selected &&
      /\.(pdf|excalidraw|xlsx|png|jpe?g|webp|gif)$/i.test(path)
    ) {
      s.tabs.push({
        path,
        name: fileName(path),
        mode: "Preview",
        zoom: 1,
        marks: {},
        pinned: prefs.tabPins?.includes(path),
        deferred: true,
      });
      continue;
    }
    try {
      await open(path);
    } catch (error) {
      notify(error.message);
    }
  }
  if (scope.root_dir)
    refreshFiles().catch((error) =>
      notify(error.message, "Retry", refreshFiles),
    );
  const selectedIndex = s.tabs.findIndex((d) => d.path === selected);
  activate(
    selectedIndex >= 0 ? selectedIndex : Math.min(active, s.tabs.length - 1),
  );
}
async function changeSpace(space) {
  if (!ready || space === s.space) return;
  remember();
  recordSpace();
  const { tabs, active, files, terms, activeTerm, splitTerms, showTerm } = s;
  parked.set(s.space, {
    tabs,
    active,
    files,
    terms,
    activeTerm,
    splitTerms,
    showTerm,
  });
  s.other_spaces = [s.space, ...s.other_spaces.filter((x) => x !== space)];
  s.space = space;
  switchPreferences();
  s.side = null;
  const existing = parked.get(space);
  if (existing) {
    parked.delete(space);
    Object.assign(s, existing);
    activate(s.active, false);
  } else {
    ready = false;
    await loadSpace();
    ready = true;
    update(true);
  }
}
function queueDraft(d) {
  clearTimeout(d.backup);
  d.backup = setTimeout(() => {
    storePrefs();
    checkpoint(d).catch(() =>
      notify("Draft backup unavailable. Save this document to keep it."),
    );
  }, 350);
}
async function removeDraft(d) {
  clearTimeout(d.backup);
  if (d.draftId)
    await forget(d.draftId).catch(() =>
      notify("Could not clear draft backup."),
    );
}
async function recover(startup = false) {
  const saved = (await drafts())
    .filter((row) => !allTabs().some((d) => d.draftId === row.id))
    .sort((a, b) => b.time - a.time);
  if (!saved.length) {
    if (!startup) notify("No drafts to recover.");
    return;
  }
  const modal = tool("Recover drafts");
  modal.append(
    element(
      "p",
      "Open a draft as an unsaved copy. Files on disk stay unchanged.",
    ),
  );
  for (const row of saved) {
    const bar = element("div", null, { className: "tool-actions" });
    bar.append(
      button(row.name + " · " + new Date(row.time).toLocaleString(), () => {
        add({
          ...fresh(row.text, row.name),
          kind: row.kind,
          draftId: row.id,
          saved: null,
        });
        modal.close();
      }),
      button("Discard", async () => {
        if (
          (await decision("Discard draft?", row.name, [
            ["discard", "Discard"],
          ])) !== "discard"
        )
          return;
        await forget(row.id);
        bar.remove();
        if (!modal.querySelector(".tool-actions")) modal.close();
      }),
    );
    modal.append(bar);
  }
  modal.showModal();
}
async function start() {
  update();
  if (!window.ipc) {
    defaults = snapshot();
    switchPreferences();
    update();
    ready = true;
    await recover(true);
    return;
  }
  const { session, settings, templates, updates } = await call("init");
  const {
    other_spaces,
    recent_paths,
    recent_folders = [],
    pinned_paths,
    dark_mode,
    active_space,
    ...space
  } = session;
  Object.assign(s, {
    other_spaces,
    recent_paths,
    recent_folders,
    pinned_paths,
    dark_mode,
    space,
    settings,
    templates,
    updates,
  });
  defaults = snapshot();
  switchPreferences();
  await loadSpace();
  ready = true;
  update();
  recover(true).catch(() => notify("Draft recovery unavailable."));
  if (updates && settings.auto_update) checkUpdate(false);
}
async function save(as = false, d = current()) {
  await saveDocument(d, as, {
    call,
    decision,
    confirm,
    notify,
    update,
    onSaved: rememberFile,
  });
  if (d?.text != null && allTabs().includes(d)) queueDraft(d);
}
function edit(text, d = current()) {
  const today = new Date().toDateString();
  if (prefs.day !== today) {
    prefs.day = today;
    prefs.written = 0;
  }
  if (text.length < 500000 && d.text.length < 500000) {
    const words = text.match(/\S+/g)?.length || 0;
    const last = d.words ?? (d.text.match(/\S+/g)?.length || 0);
    prefs.written += Math.max(0, words - last);
    d.words = words;
  }
  queueDraft(d);
  d.text = text;
  update();
  clearTimeout(d.saveTimer);
  if (s.settings.autosave && d.path)
    d.saveTimer = setTimeout(() => {
      if (s.settings.autosave && allTabs().includes(d) && dirty(d))
        save(false, d);
    }, 900);
}
function focusMode(target) {
  const d = current();
  if (s.focus) {
    s.focus = false;
    if (d && s.focusDoc === d) mode(s.previousMode);
    else update();
    s.focusDoc = null;
  } else if (d) {
    s.focusDoc = d;
    s.previousMode = d.mode;
    s.focus = true;
    prefs.focusMode = target;
    storePrefs();
    if (d.text != null) mode(target);
    else update();
  }
}
function mode(value) {
  remember();
  current().mode = value;
  update(true);
  focusEditor();
}
function jump(line) {
  const d = current();
  d.cursor = d.text
    .split("\n")
    .slice(0, line)
    .reduce((n, l) => n + l.length + 1, 0);
  if (d.mode === "Preview") d.mode = "Split";
  update();
  requestAnimationFrame(() => {
    const el = activeEditor();
    if (el) {
      el.focus();
      el.setSelectionRange(d.cursor, d.cursor);
      el.scrollTop = Math.max(0, line * 23 - 80);
    }
  });
}
function insert(left, right = "") {
  const d = current();
  if (!d) return;
  const el = activeEditor(),
    a = el?.selectionStart ?? d.cursor ?? 0,
    b = el?.selectionEnd ?? a;
  if (!el) mode("Edit");
  const value = d.text;
  edit(value.slice(0, a) + left + value.slice(a, b) + right + value.slice(b));
  requestAnimationFrame(() => {
    editor?.focus();
    editor?.setSelectionRange(a + left.length, b + left.length);
  });
}
function zoom(delta) {
  const d = current();
  d.zoom = delta ? Math.max(0.4, Math.min(4, d.zoom + delta)) : 1;
  update();
}
function config(key, value) {
  if (key === "page_width" && prefs.spaces[s.space.name]?.width)
    prefs.spaces[s.space.name].width = "";
  s.settings = { ...s.settings, [key]: value };
  update();
  saveSettings();
}
function panel() {
  s.space.sidebar_visible = !s.space.sidebar_visible;
  update(true);
}
function terminal(newPane = false) {
  if (newPane || !s.terms.length) {
    s.activeTerm = ++count;
    s.terms = [...s.terms, s.activeTerm];
    s.showTerm = true;
  } else s.showTerm = !s.showTerm;
  update(true);
  requestAnimationFrame(() =>
    document.querySelector(".term-slot:not([hidden]) textarea")?.focus(),
  );
}
function closeTerm(id) {
  directories.delete(id);
  s.terms = s.terms.filter((x) => x !== id);
  s.activeTerm = s.terms.at(-1);
  s.showTerm = !!s.terms.length;
  if (s.terms.length < 2) s.splitTerms = false;
  update(true);
}
function pin(d) {
  s.pinned_paths = s.pinned_paths.includes(d.path)
    ? s.pinned_paths.filter((x) => x !== d.path)
    : [d.path, ...s.pinned_paths];
  update(true);
}
function outline(text) {
  let fence = false;
  const lines = [];
  (text || "").split("\n").forEach((line, i) => {
    if (/^\s*(```|~~~)/.test(line)) fence = !fence;
    if (fence) return;
    const head = line.match(/^(#{1,6})\s+(.+)/),
      task = line.match(/^\s*(?:[-*+]|\d+\.)\s+\[([ xX])\]\s+(.+)/);
    if (head || task)
      lines.push({
        line: i,
        title: (head || task)[2],
        level: head?.[1].length || 1,
        task: !!task,
        done: task && task[1] !== " ",
      });
  });
  return lines;
}
function toggle(t) {
  const lines = current().text.split("\n");
  lines[t.line] = lines[t.line].replace(/\[[ xX]\]/, t.done ? "[ ]" : "[x]");
  edit(lines.join("\n"));
}
function relativePath(path) {
  const root = state().space?.root_dir;
  return (root && path.startsWith(root) ? path.slice(root.length) : path)
    .replaceAll("\\", "/")
    .replace(/^\/+/, "");
}
function folderHint(path) {
  return path ? relativePath(path).split("/").slice(0, -1).join("/") : "";
}
function tabName(d) {
  const tabs = state().tabs;
  const parent = d.path?.split(/[\\/]/).at(-2);
  return parent && tabs.some((t) => t !== d && t.name === d.name)
    ? parent + " · " + d.name
    : d.name;
}
async function personalizeSpace() {
  const modal = tool("Personalize " + s.space.name);
  const name = s.space.name,
    bar = element("div", null, { className: "tool-actions" });
  const saved = prefs.spaces[name] || {};
  const emoji = element("input", null, {
    placeholder: "Icon or initials",
    value: saved.icon || "",
    maxLength: 6,
    ariaLabel: "Space icon",
  });
  const color = element("input", null, {
    type: "color",
    value: saved.color || "#4376bc",
    ariaLabel: "Space color",
  });
  const width = element("select", null, { ariaLabel: "Space page width" });
  for (const [key, title] of [
    ["", "Use global page width"],
    ["standard", "Standard"],
    ["wide", "Wide"],
    ["full", "Full"],
  ])
    width.append(element("option", title, { value: key }));
  width.value = saved.width || "";
  bar.append(emoji, color, width);
  modal.append(
    bar,
    button("Save layout", () => {
      prefs.spaces[name] = {
        ...saved,
        icon: emoji.value.trim(),
        color: color.value,
        width: width.value,
      };
      storePrefs();
      update();
      modal.close();
    }),
  );
  modal.showModal();
}
async function nameSpace(rename) {
  const value = await ask(
    rename ? "Rename space" : "New space",
    rename
      ? "Your tabs and folder will stay together."
      : "Keep a separate set of tabs, a folder and terminals.",
    rename ? "Rename" : "Create space",
    {
      label: "Space name",
      value: rename ? s.space.name : "",
      validate: (n) =>
        [...s.other_spaces, ...(rename ? [] : [s.space])].some(
          (x) => x.name.toLowerCase() === n.toLowerCase(),
        )
          ? "A space already uses this name."
          : "",
    },
  );
  if (!value) return;
  if (rename) {
    if (value !== s.space.name && Object.hasOwn(prefs.spaces, s.space.name)) {
      prefs.spaces[value] = prefs.spaces[s.space.name];
      delete prefs.spaces[s.space.name];
      storePrefs();
    }
    s.space.name = value;
    update(true);
  } else await changeSpace(emptySpace(value));
}
async function goToLine() {
  const d = current();
  if (d?.text == null) return;
  const max = d.text.split("\n").length;
  const n = await ask(
    "Go to line",
    "Enter a line number from 1 to " + max + ".",
    "Go",
    {
      label: "Line number",
      numeric: true,
      validate: (v) =>
        /^[0-9]+$/.test(v) && Number(v) > 0 && Number(v) <= max
          ? ""
          : "Choose a whole number from 1 to " + max + ".",
    },
  );
  if (n && current() === d) jump(Number(n) - 1);
}
const reports = {
  "Version history": [
    History,
    "No saved versions yet",
    "Earlier copies appear here when you save changes with version history enabled.",
  ],
  Backlinks: [
    FileText,
    "No backlinks yet",
    "No other Markdown files in this folder link to this document.",
  ],
  "Check links": [
    Check,
    "No broken local links",
    "External websites aren’t checked.",
  ],
};
const [reportStatus, setReportStatus] = createSignal("");
let requestId = 0,
  searchTimer;
async function loadResults(load) {
  const id = ++requestId;
  setResults([]);
  setReportStatus("Loading…");
  try {
    const rows = await load();
    if (id !== requestId) return;
    setResults(rows);
    setReportStatus("");
  } catch (error) {
    if (id === requestId)
      setReportStatus(error.message || "Could not load results.");
  }
}
function report(name, load) {
  popup(name);
  return loadResults(load);
}
function fileResults(hits) {
  return hits.map((h) =>
    option(
      h.text,
      async () => {
        await open(h.path);
        if (current()?.path === h.path) jump(h.line - 1);
      },
      FileText,
      relativePath(h.path) + " · " + h.line,
    ),
  );
}
let dragged;
function pinTab(d) {
  d.pinned = !d.pinned;
  if (d.path) {
    const pinned = new Set(prefs.tabPins || []);
    if (d.pinned) pinned.add(d.path);
    else pinned.delete(d.path);
    prefs.tabPins = [...pinned];
    storePrefs();
  }
  moveTab(d, d.pinned ? 0 : s.tabs.length - 1);
}
function moveTab(d, to) {
  const active = current();
  s.tabs = reorder(s.tabs, s.tabs.indexOf(d), to);
  s.active = s.tabs.indexOf(active);
  update(true);
}
function find(replace = false) {
  const d = current();
  if (d?.text == null) return;
  findPanel(
    d,
    (h) => {
      if (current() !== d) return;
      jump(h.line - 1);
      requestAnimationFrame(() =>
        activeEditor()?.setSelectionRange(h.start, h.end),
      );
    },
    (next, original) => {
      if (current() !== d || d.text !== original)
        return notify("Document changed. Search again.");
      edit(next);
      notify("Replaced text", "Undo", () => {
        if (current() === d && d.text === next) edit(original);
        else notify("Document changed since replacement.");
      });
    },
    replace,
  );
}
function popup(name) {
  if (name === "Find in file") return find();
  clearTimeout(searchTimer);
  requestId++;
  setReportStatus("");
  setMenu(name);
  setQuery("");
  setResults([]);
  if (!dialog.open) dialog.showModal();
  requestAnimationFrame(() => {
    if (name === "Settings")
      dialog.querySelector("input[type=search]")?.focus();
    else filter?.focus();
  });
}
function dismiss() {
  dialog.close();
  setMenu("");
}
function option(label, action, glyph = FileText, hint = "") {
  return { label, action, glyph, hint };
}
function newDrawing() {
  add({
    name: "Drawing.excalidraw",
    kind: "Excalidraw",
    index: 0,
    image:
      "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1200' height='800'%3E%3C/svg%3E",
  });
}
function actions(name) {
  const d = current(),
    root = s.space.root_dir,
    files = s.files;
  const run = (label, action, glyph, hint) =>
    option(label, action, glyph, hint);
  const newDocs = [
    run("New Markdown", () => add(fresh()), FilePlus, "Ctrl N"),
    run("New Excalidraw", newDrawing, Drawing),
    run("Daily note", () => daily(), BookOpen, "Ctrl Shift D"),
    run("Daily calendar", () => calendar(daily), BookOpen),
    run(
      "Browse templates",
      () => library(s.templates, prefs, storePrefs, (text) => add(fresh(text))),
      LayoutGrid,
    ),

    run("New text file", () => add(fresh("", "Untitled.txt")), FileText),
    run("New JSON file", () => add(fresh("{}", "Untitled.json")), Json),
    ...s.templates.map((t) =>
      run(t.name, () => add(fresh(t.text)), FileText, "Template"),
    ),
  ];
  if (name === "Reset preference")
    return Object.entries({
      editor_word_wrap: true,
      editor_line_numbers: false,
      autosave: false,
      typewriter_mode: false,
      version_history: true,
      auto_update: true,
      page_width: "standard",
      spell: true,
      accent: "",
      language: "",
      vim: false,
      live: false,
      goal: 500,
      hideFind: false,
      hideTerminal: false,
      hideFormat: false,
    }).map(([key, value]) =>
      run(
        "Reset " + key.replaceAll("_", " "),
        () => {
          applyPrefs({ [key]: value });
          popup("Settings");
        },
        Settings,
      ),
    );
  if (name === "Spaces")
    return [
      run("Personalize space", personalizeSpace, LayoutGrid),
      run("New space", () => nameSpace(false), Plus),
      run("Rename space", () => nameSpace(true), Edit, s.space.name),
      ...s.other_spaces.map((x) =>
        run(
          x.name,
          () => changeSpace(x),
          LayoutGrid,
          parked.get(x)?.tabs.some(dirty)
            ? "Unsaved changes"
            : (parked.get(x)?.tabs.length ?? x.open_paths.length) + " tabs",
        ),
      ),
    ];
  if (name === "Second pane")
    return s.tabs
      .filter((t) => t !== d && t.text != null)
      .map((t) =>
        run(
          tabName(t),
          () => {
            s.side = t;
            update();
          },
          Columns2,
        ),
      );
  if (name === "Tabs")
    return s.tabs.map((d, i) =>
      run(d.name, () => activate(i), i === s.active ? Check : FileText, d.path),
    );
  if (name === "Quick open")
    return [...new Set([...s.pinned_paths, ...s.recent_paths, ...files])].map(
      (path) => run(fileName(path), () => open(path), FileText, path),
    );
  if (name === "View")
    return [
      ...["Edit", "Split", "Preview"].map((m, i) =>
        run(
          m,
          () => mode(m),
          [Code, Columns2, Eye][i],
          d.mode === m ? "✓" : "",
        ),
      ),
      ...["standard", "wide", "full"].map((w) =>
        run(
          w[0].toUpperCase() + w.slice(1) + " width",
          () => config("page_width", w),
          BookOpen,
          s.settings.page_width === w ? "✓" : "",
        ),
      ),
      run(
        "Reading mode",
        () => {
          focusMode("Preview");
        },
        BookOpen,
        "F11",
      ),
    ];
  if (name === "Shortcuts")
    return actions("Commands")
      .filter((o) => !s.templates.some((t) => t.name === o.label))
      .map((o) => ({
        ...o,
        hint: prefs.bindings[o.label]?.hint || o.hint || "Assign",
        action: () =>
          bindShortcut(o, prefs.bindings, () => {
            storePrefs();
            update();
          }),
      }));
  if (name === "Format")
    return [
      ["Bold", "**", "**"],
      ["Italic", "_", "_"],
      ["Heading", "## "],
      ["Task", "- [ ] "],
      ["Code", "`", "`"],
      ["Quote", "> "],
      ["Callout", "> [!NOTE]\n> "],
      ["Code block", "\x60\x60\x60\n", "\n\x60\x60\x60\n"],
      [
        "Diagram",
        "\x60\x60\x60mermaid\nflowchart LR\n  Start --> Finish\n\x60\x60\x60\n",
      ],
      ["Divider", "---\n"],
      ["Link", "[", "](https://)"],
      ["Table", "| Name | Value |\n| --- | --- |\n|  |  |\n"],
    ].map(([label, a, b]) => run(label, () => insert(a, b), Code));
  const list = [
    ...newDocs,
    run("Open file", () => open(), FolderOpen, "Ctrl O"),
    run("Open folder", folder, FolderOpen, "Ctrl Shift E"),
    run("Diagnostics", diagnostics, Code),
    ...(d ? [run("View options", () => popup("View"), Eye)] : []),
    run(
      "Drawing gallery",
      () => gallery(s.recent_paths, files, open, newDrawing),
      Drawing,
    ),
    run("Task inbox", taskInbox, Check),
    run("Customize theme", themeEditor, Settings),
    run(
      "Manage text extensions",
      () => manageExtensions(prefs, storePrefs),
      Code,
    ),
    run("Find a file", () => popup("Quick open"), Search, "Ctrl P"),
    run(
      "Search in folder",
      () => (root ? popup("Search") : folder()),
      Search,
      "Ctrl Shift F",
    ),
    run("Toggle terminal", () => terminal(), SquareTerminal, "Ctrl Shift `"),
    run("Settings", () => popup("Settings"), Settings, "Ctrl ,"),
    run("Recover drafts", () => recover(), History),
    run(
      "Reopen closed tab",
      () =>
        closedTabs.length ? open(closedTabs.pop()) : notify("No closed files."),
      History,
      "Ctrl Alt T",
    ),
  ];
  if (root)
    list.push(
      run("Create file in folder", () => createChild(false), FilePlus),
      run("Create subfolder", () => createChild(true), Folder),
      run("Refresh file list", refreshFiles, FolderOpen),
    );
  if (d?.path && root && d.text != null)
    list.push(run("Git changes on disk", () => gitDiff(root, d.path), Code));
  if (d?.path && root)
    list.push(
      run(
        "Connections",
        () =>
          connections(root, d, async (row) => {
            await open(row.path);
            if (current()?.path === row.path) jump(row.line - 1);
          }),
        LayoutGrid,
      ),
      run(
        "Backlinks",
        () =>
          report("Backlinks", async () =>
            fileResults(await call("backlinks", { root, path: d.path })),
          ),
        FileText,
      ),
    );
  if (blankDrawing(d)) list.unshift(run("Save", () => save(), Save, "Ctrl S"));
  if (d?.text != null) {
    list.push(
      run("Find in file", () => popup("Find in file"), Search, "Ctrl F"),
      run(
        "Revise selection with AI",
        () => selectionAction(assist, true),
        Edit,
      ),
      ...(prefs.extensions || []).map((ext) =>
        run(
          "Extension · " + ext.name,
          () => {
            if (!ext.code) return insert(ext.before, ext.after);
            const original = d.text;
            selectionAction((selected, replace) =>
              runExtension(
                ext,
                original,
                selected,
                replace,
                (next) => {
                  if (current() === d && d.text === original) edit(next);
                  else notify("Document changed. Run the extension again.");
                },
                notify,
              ),
            );
          },
          Code,
        ),
      ),
      run("Replace in file", () => find(true), Search, "Ctrl H"),
      run(
        s.side ? "Close second pane" : "Open second pane",
        () => {
          if (s.side) {
            s.side = null;
            update();
          } else if (s.tabs.some((t) => t !== d && t.text != null))
            popup("Second pane");
          else {
            add(fresh());
            s.side = d;
            update();
          }
        },
        Columns2,
      ),
      run("Save with encoding", () => encodedCopy(d), Save),
      run("Writing statistics", statistics, BookOpen),
      run(
        "Personal dictionary",
        () =>
          dictionary(d, prefs, storePrefs, (before, after) => {
            if (d === current() && before === d.text) edit(after);
            else notify("Document changed. Check spelling again.");
          }),
        BookOpen,
      ),
      run("Go to line", goToLine, FileText, "Ctrl G"),
      run(
        "Resume focus layout",
        () => focusMode(prefs.focusMode || "Edit"),
        Eye,
      ),
      run(d.pinned ? "Unpin tab" : "Pin tab", () => pinTab(d), Pin),
    );
    list.push(
      run("Save as template", async () => {
        const name = await ask(
          "Save as template",
          "Reuse this document from the New menu.",
          "Save template",
          {
            label: "Template name",
            validate: (n) =>
              /[<>:"/\\|?*]|[. ]$/.test(n) ||
              n.startsWith(".") ||
              /\.(md|markdown|txt)$/i.test(n)
                ? "Use a name without a file extension or special characters."
                : s.templates.some(
                      (t) => t.name.toLowerCase() === n.toLowerCase(),
                    )
                  ? "A template already uses this name."
                  : "",
          },
        );
        if (!name) return;
        await call("snippet", { name, text: d.text });
        s.templates.push({ name, text: d.text, source: d.text, custom: true });
        notify("Template saved");
      }),
    );
    for (const label of [
      "Duplicate lines",
      "Join lines",
      "Move lines up",
      "Move lines down",
      "Sort ascending",
      "Sort descending",
      "Uppercase",
      "Lowercase",
      "Title case",
      "Toggle case",
      "Table of contents",
      "Insert date",
    ])
      list.push(run(label, () => transform(label), Code));
    if (d.kind === "Markdown")
      list.push(run("Edit table", tableEditor, LayoutGrid, "Ctrl Alt M"));
    if (d.path)
      list.push(
        run(
          "Reload from disk",
          async () => {
            if (dirty(d) && !confirm("Discard edits and reload?")) return;
            const file = await call("read", { path: d.path });
            Object.assign(d, file, { saved: file.text });
            update();
          },
          History,
          "Ctrl R",
        ),
      );
    list.unshift(
      run("Save", () => save(), Save, "Ctrl S"),
      run("Save as…", () => save(true), Save, "Ctrl Alt S"),
    );
    if (d.kind === "Json")
      list.push(
        run(
          "Validate JSON",
          async () => {
            await call("json", { text: d.text });
            notify("Valid JSON");
          },
          Check,
        ),
      );
    if (d.kind === "Json")
      for (const [label, compact] of [
        ["Format JSON", false],
        ["Minify JSON", true],
      ])
        list.push(
          run(
            label,
            async () => edit(await call("json", { text: d.text, compact })),
            Code,
          ),
        );
    if (d.kind === "Markdown") {
      list.push(
        run(
          "Document images",
          () =>
            attachments(d, (before, after) => {
              if (current() === d && d.text === before)
                review(before, after, "Review images", "Apply", () =>
                  edit(after),
                );
            }),
          ImageFile,
        ),
        run("Arrange paragraphs", blockEditor, LayoutGrid),
        run(
          "Insert image",
          () => {
            const input = element("input", null, {
              type: "file",
              accept: "image/*",
            });
            input.onchange = () => imageInput(input.files[0]);
            input.click();
          },
          ImageFile,
        ),
        run(
          "Check links",
          async () => {
            if (!d.path) {
              const choice = await decision(
                "Save before checking links?",
                "MDpeek uses the document’s folder to find local files.",
                [["save", "Save and check"]],
              );
              if (choice !== "save") return;
              await save(false, d);
              if (!d.path) return;
            }
            return report("Check links", async () => {
              const issues = await call("links", {
                path: d.path,
                root,
                text: d.text,
              });
              return issues.map((issue) => {
                const [line, ...parts] = issue.split(" · ");
                return run(
                  parts.join(" · "),
                  () => jump(Number(line.slice(5)) - 1),
                  FileText,
                  line,
                );
              });
            });
          },
          Check,
        ),
      );
      list.push(
        run("Print preview", () => printPreview(d, prefs, storePrefs), Eye),
      );
      for (const format of ["html", "pdf", "txt"])
        list.push(
          run(
            "Export " + format.toUpperCase(),
            () => call("export", { name: d.name, text: d.text, format }),
            ArrowDownToLine,
          ),
        );
      if (d.path)
        list.push(
          run(
            "Version history",
            () =>
              report("Version history", async () => {
                const versions = await call("history", { path: d.path });
                return versions.map((label, index) =>
                  run(
                    label,
                    async () => {
                      const text = await call("history", {
                        path: d.path,
                        index,
                      });
                      review(
                        d.text,
                        text,
                        "Compare " + label,
                        "Open as copy",
                        () => add(fresh(text, "Restored.md")),
                        (next) => {
                          if (current() === d) edit(next);
                        },
                      );
                    },
                    History,
                    index === 0 ? "Latest" : "Compare",
                  ),
                );
              }),
            History,
          ),
        );
    }
  }
  if (d?.path)
    list.push(
      run(
        s.pinned_paths.includes(d.path) ? "Unpin file" : "Pin file",
        () => pin(d),
        Pin,
      ),
    );
  return list;
}

async function refreshFiles() {
  const scope = s.space;
  const root = scope.root_dir;
  if (!root) return;
  const files = await call("files", { root });
  if (scope !== s.space) return;
  if (s.space.root_dir === root) {
    s.files = files;
    update(true);
  }
}
async function createChild(directory) {
  const root = s.space.root_dir;
  if (!root) return;
  const text = await ask(
    directory ? "Create subfolder" : "Create file",
    root,
    "Create",
    {
      label: directory ? "Folder name" : "File name",
      value: directory ? "" : "Untitled.md",
      validate: (name) =>
        /[\\/:]/.test(name) || name.startsWith(".")
          ? "Choose a name within this folder."
          : "",
    },
  );
  if (!text) return;
  const result = await call("createChild", { root, text, directory });
  if (result) add(result);
  await refreshFiles();
}
async function taskInbox() {
  if (!s.space.root_dir) await folder();
  if (!s.space.root_dir) return;
  const buffers = allTabs()
    .filter((d) => d.path && d.kind === "Markdown" && dirty(d))
    .map(({ path, text }) => ({ path, text }));
  inbox(s.space.root_dir, buffers, async (row) => {
    await open(row.path);
    if (current()?.path === row.path) jump(row.line - 1);
  });
}
async function daily(date, carry = false) {
  if (!s.space.root_dir) await folder();
  if (s.space.root_dir) {
    add(await call("daily", { root: s.space.root_dir, date, carry }));
    await refreshFiles();
  }
}
function byteOffset(text, n) {
  return new TextEncoder().encode(text.slice(0, n)).length;
}
async function transform(action) {
  const d = current(),
    text = d.text,
    el = activeEditor();
  const a = byteOffset(text, el?.selectionStart ?? d.cursor ?? 0),
    b = byteOffset(text, el?.selectionEnd ?? d.cursor ?? 0);
  const value = await call("transform", { text, action, a, b });
  if (current() !== d || d.text !== text) return;
  edit(value.text);
  if (!el) mode("Edit");
  requestAnimationFrame(() => {
    editor.focus();
    editor.setSelectionRange(value.start, value.end);
  });
}
async function tableEditor() {
  const d = current();
  if (d?.kind !== "Markdown") return;
  const text = d.text,
    index = byteOffset(text, activeEditor()?.selectionStart ?? d.cursor ?? 0);
  await editTable(text, index, (value) => {
    if (current() === d && d.text === text) edit(value);
    else notify("Document changed. Open the table again.");
  });
}
function selectionAction(action, needText = false) {
  const d = current(),
    el = activeEditor();
  const start = el?.selectionStart ?? d.cursor ?? 0,
    end = el?.selectionEnd ?? start;
  const original = d.text;
  if (needText && start === end) {
    notify("Select the text to revise first.");
    return;
  }
  action(original.slice(start, end), (value) => {
    if (current() !== d || d.text !== original)
      return notify("Document changed. Select text again.");
    if (!el) mode("Edit");
    edit(original.slice(0, start) + value + original.slice(end));
    requestAnimationFrame(() =>
      activeEditor()?.setSelectionRange(start, start + value.length),
    );
  });
}
function imageInput(file) {
  if (!file || !file.type.startsWith("image/")) return;
  if (file.size > 16 * 1024 * 1024)
    return notify("Choose an image smaller than 16 MiB.");
  selectionAction((_, apply) => attachImage(file, apply));
}
function blockEditor() {
  const d = current(),
    before = d.text;
  arrangeBlocks(before, (next) => {
    if (current() === d && d.text === before) edit(next);
    else notify("Document changed. Review the order again.");
  });
}
function editorKeys(e) {
  if (e.isComposing) return;
  const el = e.target,
    start = el.selectionStart;
  if (start !== el.selectionEnd || current().kind !== "Markdown") return;
  const line = el.value.slice(0, start).split("\n").at(-1);
  if (e.key === "/" && !line.trim() && !e.ctrlKey && !e.altKey) {
    e.preventDefault();
    popup("Format");
    return;
  }
  if (e.key !== "Enter" || e.shiftKey || e.ctrlKey) return;
  const match = line.match(
    /^(\s*(?:>\s*)*)([-*+]|\d+[.)])\s+(\[[xX ]\]\s+)?(.*)$/,
  );
  if (!match) return;
  e.preventDefault();
  const marker = match[2].replace(/^\d+/, (n) => Number(n) + 1);
  el.setRangeText(
    match[4] ? "\n" + match[1] + marker + " " + (match[3] ? "[ ] " : "") : "",
    match[4] ? start : start - line.length,
    start,
    "end",
  );
  edit(el.value);
}
function choose(o) {
  if (o) {
    if (menu() === "Commands") {
      prefs.usage[o.label] = {
        count: (prefs.usage[o.label]?.count || 0) + 1,
        last: Date.now(),
      };
      storePrefs();
    }
    dismiss();
    o.action();
  }
}
function resize(e, variable, axis, reverse = false) {
  const root = document.querySelector("main"),
    b = e.currentTarget.parentNode.getBoundingClientRect();
  const move = (ev) => {
    const ratio =
      axis === "x"
        ? (ev.clientX - b.left) / b.width
        : (ev.clientY - b.top) / b.height;
    root.style.setProperty(
      variable,
      Math.min(80, Math.max(15, (reverse ? 1 - ratio : ratio) * 100)) + "%",
    );
  };
  window.addEventListener("pointermove", move);
  window.addEventListener(
    "pointerup",
    () => window.removeEventListener("pointermove", move),
    { once: true },
  );
}
function App() {
  const [tabWidth, setTabWidth] = createSignal(window.innerWidth);
  window.addEventListener("resize", () => setTabWidth(window.innerWidth));
  const tabShare = () =>
    (tabWidth() - (windows ? 272 : 134)) /
    Math.max(1, state().tabs?.length || 1);

  const source = createMemo(() => doc()?.text || "");
  const advanced = () => state().settings && (prefs.vim || doc()?.large);
  const lines = createMemo(() => outline(source()));
  const activeHeading = createMemo(() =>
    lines()
      .filter(
        (item) => !item.task && item.line < Number(position().split(":")[0]),
      )
      .at(-1),
  );
  const wordCount = createMemo(() => source().match(/\S+/g)?.length || 0);
  const inSettings = () => menu() === "Settings" || menu() === "Shortcuts";
  const options = createMemo(() => {
    state();
    const m = menu();
    if (!m || m === "Settings") return [];
    if (m === "Search") return results();
    if (reports[m])
      return results().filter((o) =>
        (o.label + " " + o.hint)
          .toLowerCase()
          .includes(query().trim().toLowerCase()),
      );
    if (m === "Commands" || m === "Quick open")
      return ranked(
        actions(m),
        query(),
        m === "Commands" ? prefs.usage : {},
      ).slice(0, 150);
    const q = query().toLowerCase();
    return actions(m)
      .filter((x) => (x.label + " " + x.hint).toLowerCase().includes(q))
      .slice(0, m === "Tabs" ? undefined : 150);
  });
  const page = async (delta) => {
    const d = current();
    const ticket = (d.pageTicket = (d.pageTicket || 0) + 1);
    const data = await call("read", { path: d.path, index: d.index + delta });
    if (ticket !== d.pageTicket || !s.tabs.includes(d)) return;
    Object.assign(d, data);
    update();
  };
  const Button = (p) => (
    <button
      title={p.name}
      aria-label={p.name}
      aria-pressed={p.pressed == null ? undefined : String(p.pressed)}
      onClick={p.click}
    >
      {icon(p.icon)}
      {p.children}
    </button>
  );
  const Preference = (p) => (
    <label>
      <div>
        {p.label}
        {p.detail && <small>{p.detail}</small>}
      </div>
      <input
        type="checkbox"
        role="switch"
        aria-label={p.label}
        checked={!!state().settings[p.setting]}
        onChange={(e) => config(p.setting, e.currentTarget.checked)}
      />
    </label>
  );
  function Tree(p) {
    const groups = createMemo(() => {
      const folders = new Map(),
        files = [];
      for (const path of p.paths) {
        const parts = relativePath(path).split("/");
        if (parts.length <= p.depth + 1) {
          files.push(path);
          continue;
        }
        const dir = parts[p.depth];
        if (!folders.has(dir)) folders.set(dir, []);
        folders.get(dir).push(path);
      }
      return { folders: [...folders], files };
    });
    return (
      <>
        <For each={groups().folders}>
          {([name, paths]) => (
            <details open={paths.includes(doc()?.path)}>
              <summary>
                {icon(Folder, 17)}
                <span>{name}</span>
              </summary>
              <div class="depth">
                <Tree paths={paths} depth={p.depth + 1} />
              </div>
            </details>
          )}
        </For>
        <For each={groups().files}>{row}</For>
      </>
    );
  }
  const row = (path) => (
    <button
      class="file-row"
      aria-current={doc()?.path === path ? "page" : undefined}
      title={path + " · Alt+click to preview"}
      onClick={(e) => {
        if (e.altKey) return previewFile(path, open);
        if (narrow() && s.space.sidebar_visible) panel();
        open(path);
      }}
    >
      {fileIcon(path)}
      <span>{fileName(path)}</span>
    </button>
  );
  const welcome = (
    <div class="welcome">
      <div>
        <h1 class="brand">{icon(BookOpen, 32)} MDpeek</h1>
        <div class="start-actions">
          <button onClick={() => open()}>
            {icon(FolderOpen)} Open file <kbd>Ctrl O</kbd>
          </button>
          <button onClick={() => add(fresh())}>
            {icon(FilePlus)} New Markdown <kbd>Ctrl N</kbd>
          </button>
          <button onClick={newDrawing}>{icon(Drawing)} New Excalidraw</button>
          <button onClick={folder}>
            {icon(LayoutGrid)} Open folder <kbd>Ctrl Shift E</kbd>
          </button>
        </div>
        <Show when={state().recent_paths?.length}>
          <h4>Recent files</h4>
          <For each={state().recent_paths.slice(0, 5)}>{row}</For>
        </Show>
      </div>
    </div>
  );
  return (
    <main class={state().dark_mode ? "dark" : ""} style={palette(state())}>
      <Show when={!state().focus}>
        <header
          onMouseDown={(e) => {
            if (
              windows &&
              e.button === 0 &&
              !e.target.closest("button,.tab") &&
              e.detail === 1
            )
              windowAction("drag");
          }}
          onDblClick={(e) => {
            if (windows && !e.target.closest("button,.tab"))
              windowAction("maximize");
          }}
        >
          <Button
            name="Spaces"
            icon={LayoutGrid}
            click={() => popup("Spaces")}
          />
          <div
            class={
              tabShare() < 50
                ? "tabs dense tiny"
                : tabShare() < 108
                  ? "tabs dense"
                  : "tabs"
            }
            role="tablist"
            aria-label="Documents"
          >
            <For each={state().tabs}>
              {(d, i) => (
                <div
                  class="tab"
                  draggable={true}
                  onDragStart={(e) => {
                    dragged = d;
                    e.dataTransfer.setData("text/plain", d.name);
                    e.dataTransfer.effectAllowed = "move";
                  }}
                  onDragOver={(e) => {
                    if (dragged) e.preventDefault();
                  }}
                  onDrop={(e) => {
                    if (dragged) {
                      e.preventDefault();
                      moveTab(dragged, i());
                      dragged = null;
                    }
                  }}
                  onDragEnd={() => (dragged = null)}
                  onAuxClick={(e) => {
                    if (e.button === 1) close(d);
                  }}
                >
                  <button
                    role="tab"
                    aria-selected={String(state().active === i())}
                    tabIndex={state().active === i() ? 0 : -1}
                    title={state().tabs?.includes(d) && (d.path || d.name)}
                    aria-label={
                      state().tabs?.includes(d)
                        ? tabName(d) + (dirty(d) ? ", unsaved" : "")
                        : ""
                    }
                    onClick={() => activate(i())}
                    onDoubleClick={() => pinTab(d)}
                    onKeyDown={(e) => {
                      if (
                        ["ArrowRight", "ArrowLeft", "Home", "End"].includes(
                          e.key,
                        )
                      ) {
                        e.preventDefault();
                        if (e.shiftKey && e.altKey) {
                          moveTab(d, i() + (e.key === "ArrowLeft" ? -1 : 1));
                          return;
                        }
                        activate(
                          e.key === "Home"
                            ? 0
                            : e.key === "End"
                              ? s.tabs.length - 1
                              : (i() +
                                  (e.key === "ArrowRight" ? 1 : -1) +
                                  s.tabs.length) %
                                s.tabs.length,
                        );
                        requestAnimationFrame(() =>
                          document
                            .querySelector("[aria-selected=true]")
                            ?.focus(),
                        );
                      }
                    }}
                  >
                    {state().tabs?.includes(d) &&
                      (d.pinned ? icon(Pin) : fileIcon(d.name))}
                    {state().tabs?.includes(d) && dirty(d) && <i />}
                    <span>{state().tabs?.includes(d) && tabName(d)}</span>
                  </button>
                  <Button
                    name={"Close " + tabName(d)}
                    icon={X}
                    click={() => close(d)}
                  />
                </div>
              )}
            </For>
          </div>
          <Button name="New" icon={Plus} click={() => popup("New")} />
          <div class="grow" />
          <Show when={state().tabs?.length > 1}>
            <Button
              name="All tabs"
              icon={ChevronDown}
              click={() => popup("Tabs")}
            />
          </Show>
          <Show when={windows}>
            <div class="caption">
              <Button
                name="Minimize"
                icon={Minimize}
                click={() => windowAction("minimize")}
              />
              <Button
                name="Maximize or restore"
                icon={Maximize}
                click={() => windowAction("maximize")}
              />
              <Button
                name="Close window"
                icon={X}
                click={() => window.requestQuit()}
              />
            </div>
          </Show>
        </header>
      </Show>
      <Show when={windows}>
        <For each={["n", "nw", "ne", "s", "se", "sw", "w", "e"]}>
          {(edge) => (
            <div
              class={"edge " + edge}
              onMouseDown={(e) => {
                if (e.button === 0) windowAction(edge);
              }}
            />
          )}
        </For>
      </Show>
      <Show when={state().focus}>
        <button class="exit-focus" onClick={() => focusMode()}>
          Exit focus · Esc
        </button>
      </Show>
      <div class="workspace">
        <Show when={state().space?.sidebar_visible && !state().focus}>
          <aside>
            <div class="bar">
              <button class="space" onClick={() => popup("Spaces")}>
                <span
                  style={{ color: prefs.spaces[state().space?.name]?.color }}
                >
                  {prefs.spaces[state().space?.name]?.icon}
                </span>
                <span>{state().space.name}</span>
                {icon(ChevronDown, 13)}
              </button>
              <Button
                name="New document"
                icon={FilePlus}
                click={() => popup("New")}
              />
              <Show when={state().space.root_dir}>
                <Button icon={FolderOpen} name="Open folder" click={folder} />
              </Show>
              <button
                class="hide-tree"
                aria-label="Close sidebar"
                onClick={panel}
              >
                {icon(X)}
              </button>
            </div>
            <button class="quick" onClick={() => popup("Quick open")}>
              {icon(Search)} Find a file <kbd>Ctrl P</kbd>
            </button>
            <div class="tree">
              <Show when={state().recent_folders?.length && !prefs.hideRecent}>
                <details>
                  <summary>Recent folders</summary>
                  <For each={state().recent_folders}>
                    {(dir) => (
                      <button
                        class="file-row"
                        title={dir}
                        onClick={() => openFolder(dir)}
                      >
                        {icon(Folder)}
                        <span>{fileName(dir)}</span>
                      </button>
                    )}
                  </For>
                </details>
              </Show>
              <Show when={state().recent_paths.length && !prefs.hideRecent}>
                <details>
                  <summary>Recent files</summary>
                  <For each={state().recent_paths.slice(0, 10)}>{row}</For>
                </details>
              </Show>
              <Show when={state().pinned_paths?.length}>
                <details open>
                  <summary>Pinned</summary>
                  <For each={state().pinned_paths}>{row}</For>
                </details>
              </Show>
              <Show
                when={state().space.root_dir}
                fallback={
                  <button onClick={folder}>{icon(Plus)} Open folder</button>
                }
              >
                <h4 title={state().space.root_dir}>
                  {fileName(state().space.root_dir)}
                </h4>
                <div class="tool-actions">
                  <button onClick={() => createChild(false)}>New file</button>
                  <button onClick={() => createChild(true)}>New folder</button>
                </div>
                <details open>
                  <summary>Files</summary>
                  <Tree paths={state().files} depth={0} />
                </details>
                <Show when={!state().files.length}>
                  <p>No supported files</p>
                </Show>
              </Show>
            </div>
            <Show when={doc()?.kind === "Markdown"}>
              <For
                each={
                  state().settings &&
                  ["Outline", "Tasks"].filter((k) => !prefs["hide" + k])
                }
              >
                {(label) => (
                  <details class="outline">
                    <summary>{label}</summary>
                    <For
                      each={lines().filter(
                        (t) => t.task === (label === "Tasks"),
                      )}
                      fallback={
                        <p>No {label === "Tasks" ? "tasks" : "headings"}</p>
                      }
                    >
                      {(t) => (
                        <button
                          style={{ "padding-left": 8 + t.level * 8 + "px" }}
                          aria-current={
                            activeHeading() === t ? "location" : undefined
                          }
                          onClick={() => jump(t.line)}
                        >
                          {t.task ? (t.done ? "☑" : "☐") : "#"}{" "}
                          <span>{t.title}</span>
                        </button>
                      )}
                    </For>
                  </details>
                )}
              </For>
            </Show>
            <button onClick={() => popup("Settings")}>
              {icon(Settings)} Settings <kbd>Ctrl ,</kbd>
            </button>
          </aside>
        </Show>
        <div class="desk">
          <Show when={!state().focus}>
            <div
              class="bar docbar"
              data-hide-find={String(state().settings && !!prefs.hideFind)}
              data-hide-terminal={String(
                state().settings && !!prefs.hideTerminal,
              )}
              data-hide-format={String(state().settings && !!prefs.hideFormat)}
            >
              <Button
                name="Toggle sidebar"
                icon={PanelLeft}
                click={panel}
                pressed={state().space?.sidebar_visible}
              />
              <span class="crumb" title={doc()?.path}>
                {doc()?.path
                  ? relativePath(doc().path).split("/").join("  ›  ")
                  : ""}
              </span>
              <Show when={state().version}>
                <button onClick={install}>Install {state().version}</button>
              </Show>
              <Show when={doc()?.text != null}>
                <Show
                  when={doc()?.kind === "Markdown" && doc()?.mode !== "Preview"}
                >
                  <button
                    class="format"
                    title="Format text"
                    aria-label="Format text"
                    onClick={() => popup("Format")}
                  >
                    Aa
                  </button>
                </Show>
                <div class="modes">
                  <For each={["Edit", "Split", "Preview"]}>
                    {(v, i) => (
                      <button
                        aria-pressed={String(doc()?.mode === v)}
                        onClick={() => mode(v)}
                      >
                        {icon([Edit, Columns2, BookOpen][i()], 15)}
                        {v}
                      </button>
                    )}
                  </For>
                </div>
                <Button
                  name="Find in file (Ctrl F)"
                  icon={Search}
                  click={() => popup("Find in file")}
                />
              </Show>
              <Button
                name="Terminal"
                icon={SquareTerminal}
                click={() => terminal()}
                pressed={state().showTerm}
              />
              <Button
                name="Commands"
                icon={Ellipsis}
                click={() => popup("Commands")}
              />
            </div>
          </Show>
          <section
            class="pages"
            role="tabpanel"
            aria-label={doc()?.name || "Home"}
            style={{
              "--page": { standard: "820px", wide: "1020px", full: "100%" }[
                prefs.spaces[state().space?.name]?.width ||
                  state().settings?.page_width
              ],
              "--zoom": doc()?.zoom || 1,
            }}
          >
            <Show when={doc()} fallback={welcome}>
              <Show when={doc()?.deferred}>
                <div class="welcome">
                  <div>
                    {doc()?.error || "Opening " + doc()?.name + "…"}
                    <Show when={doc()?.error}>
                      <button onClick={() => loadTab(current())}>Retry</button>
                    </Show>
                  </div>
                </div>
              </Show>
              <Show when={doc()?.image}>
                <Media
                  doc={doc()}
                  save={() => save()}
                  page={page}
                  zoom={zoom}
                  zoomLevel={doc()?.zoom}
                  changed={() => update()}
                  notify={notify}
                />
              </Show>
              <Show when={doc()?.text != null && doc()?.mode !== "Preview"}>
                <div
                  class="editor"
                  style={{
                    flex:
                      doc()?.mode === "Split" ? "0 0 var(--split,50%)" : "1",
                  }}
                >
                  <Show when={advanced()}>
                    <Advanced
                      doc={doc()}
                      text={source()}
                      wrap={state().settings.editor_word_wrap}
                      numbers={state().settings.editor_line_numbers}
                      vim={state().settings && prefs.vim}
                      live={state().settings && prefs.live}
                      spell={state().settings && prefs.spell}
                      lang={
                        (state().settings && prefs.language) ||
                        navigator.language
                      }
                      register={(el) => (editor = el)}
                      edit={edit}
                      save={save}
                      position={setPosition}
                    />
                  </Show>
                  <Show when={!advanced()}>
                    <Show when={state().settings.editor_line_numbers}>
                      <pre class="numbers">
                        {doc()
                          ?.text?.split("\n")
                          .map((_, i) => i + 1)
                          .join("\n")}
                      </pre>
                    </Show>
                    <Show
                      when={
                        state().settings &&
                        prefs.live &&
                        doc()?.kind === "Markdown" &&
                        source().length < 100000
                      }
                    >
                      <LiveSource
                        text={source()}
                        wrap={state().settings.editor_word_wrap}
                      />
                    </Show>
                    <textarea
                      ref={editor}
                      lang={
                        (state().settings && prefs.language) ||
                        navigator.language
                      }
                      aria-label="Source"
                      placeholder={
                        doc()?.kind === "Markdown"
                          ? "Start writing…"
                          : undefined
                      }
                      spellcheck={
                        state().tabs &&
                        prefs.spell &&
                        ["Markdown", "PlainText"].includes(doc()?.kind)
                      }
                      onSelect={(e) => showPosition(e.currentTarget)}

                      onClick={(e) => showPosition(e.currentTarget)}
                      onDragOver={(e) => {
                        if (
                          doc()?.kind === "Markdown" &&
                          e.dataTransfer.types.includes("Files")
                        )
                          e.preventDefault();
                      }}
                      onDrop={(e) => {
                        if (
                          doc()?.kind === "Markdown" &&
                          e.dataTransfer.files.length
                        ) {
                          e.preventDefault();
                          imageInput(e.dataTransfer.files[0]);
                        }
                      }}
                      onPaste={(e) => {
                        if (doc()?.kind !== "Markdown") return;
                        if (
                          e.clipboardData.files[0]?.type.startsWith("image/")
                        ) {
                          e.preventDefault();
                          imageInput(e.clipboardData.files[0]);
                          return;
                        }
                        const el = e.currentTarget,
                          converted =
                            pasteMarkdown(
                              e.clipboardData.getData("text/plain"),
                              el.value.slice(
                                el.selectionStart,
                                el.selectionEnd,
                              ),
                            ) ||
                            htmlMarkdown(e.clipboardData.getData("text/html"));
                        if (converted) {
                          e.preventDefault();
                          el.setRangeText(
                            converted,
                            el.selectionStart,
                            el.selectionEnd,
                            "end",
                          );
                          edit(el.value);
                        }
                      }}
                      wrap={state().settings.editor_word_wrap ? "soft" : "off"}
                      value={doc()?.text ?? ""}
                      onKeyDown={editorKeys}
                      onInput={(e) => edit(e.currentTarget.value)}
                      onScroll={(e) => {
                        for (const layer of e.target.parentElement.querySelectorAll(
                          "pre",
                        )) {
                          layer.scrollTop = e.target.scrollTop;
                          if (layer.classList.contains("live-source"))
                            layer.scrollLeft = e.target.scrollLeft;
                        }
                      }}
                      onKeyUp={(e) => {
                        showPosition(e.currentTarget);
                        if (s.settings.typewriter_mode && e.key === "Enter")
                          e.target.scrollTop =
                            e.target.value
                              .slice(0, e.target.selectionStart)
                              .split("\n").length *
                              23 -
                            e.target.clientHeight / 2;
                      }}
                    />
                  </Show>
                </div>
              </Show>
              <Show when={doc()?.mode === "Split"}>
                <div
                  class="divider"
                  onPointerDown={(e) =>
                    resize(
                      e,
                      "--split",
                      matchMedia("(max-width: 680px)").matches ? "y" : "x",
                    )
                  }
                />
              </Show>
              <Show when={doc()?.rows && doc()?.mode !== "Edit"}>
                <Grid doc={doc()} page={page} />
              </Show>
              <Show
                when={
                  doc()?.text != null && !doc()?.rows && doc()?.mode !== "Edit"
                }
              >
                <div
                  class="reader"
                  onScroll={(e) => {
                    const sticky =
                      e.currentTarget.querySelector(".section-title");
                    if (!sticky) return;
                    const blocks =
                      e.currentTarget.querySelectorAll("h1,h2,h3,h4,h5,h6");
                    const headings = lines().filter((item) => !item.task);
                    const top = e.currentTarget.getBoundingClientRect().top;
                    let i = 0;
                    while (
                      i + 1 < blocks.length &&
                      blocks[i + 1].getBoundingClientRect().top <= top + 45
                    )
                      i++;
                    sticky.textContent =
                      blocks[i]?.getBoundingClientRect().bottom < top + 20
                        ? blocks[i].textContent
                        : "";
                    if (doc()?.mode === "Preview" && headings[i])
                      setPosition(headings[i].line + 1 + ":1");
                  }}
                >
                  <div class="section-title" aria-hidden="true" />
                  {doc()?.kind === "Markdown" ? (
                    <Preview
                      text={doc()?.text || ""}
                      path={doc()?.path}
                      root={state().space.root_dir}
                      tasks={lines().filter((t) => t.task)}
                      toggle={toggle}
                      notify={notify}
                      openLink={async (text) =>
                        add(
                          await call("relative", {
                            text,
                            path: current().path,
                            root: s.space.root_dir,
                          }),
                        )
                      }
                    />
                  ) : (
                    <pre>{doc()?.text}</pre>
                  )}
                </div>
              </Show>
            </Show>
            <Show
              when={state().side && state().side !== doc() && !state().focus}
            >
              <div class="side-editor">
                <div class="bar">
                  <span>{state().side?.name}</span>
                  <div class="grow" />
                  <button onClick={() => save(false, s.side)}>Save</button>
                  <Button
                    name="Close second pane"
                    icon={X}
                    click={() => {
                      s.side = null;
                      update();
                    }}
                  />
                </div>
                <textarea
                  aria-label="Second document"
                  value={state().side?.text ?? ""}
                  onInput={(e) => edit(e.currentTarget.value, s.side)}
                  onKeyDown={(e) => {
                    e.stopPropagation();
                    if (
                      (e.ctrlKey || e.metaKey) &&
                      e.key.toLowerCase() === "s"
                    ) {
                      e.preventDefault();
                      save(false, s.side);
                    }
                  }}
                />
              </div>
            </Show>
          </section>
          <div class="bottom" hidden={!state().showTerm || state().focus}>
            <div
              class="handle"
              onPointerDown={(e) => resize(e, "--terminal", "y", true)}
            />
            <div class="bar">
              <button onClick={() => openTerminalTools(s.activeTerm)}>
                Terminal tools
              </button>
              <button
                title="Keep this window and its live shells running. Launch MDpeek without a file to reconnect."
                onClick={async () => {
                  if (
                    (await decision(
                      "Leave terminals running?",
                      "The window will hide. Launch MDpeek without a file to resume your shells and scrollback. Quit ends them.",
                      [["detach", "Detach"]],
                    )) === "detach"
                  ) {
                    remember();
                    update(true);
                    call("detach").catch((e) => notify(e.message));
                  }
                }}
              >
                Detach
              </button>
              <For each={state().terms}>
                {(id) => (
                  <button
                    aria-pressed={String(state().activeTerm === id)}
                    onClick={() => {
                      s.activeTerm = id;
                      update();
                    }}
                  >
                    {icon(SquareTerminal)} Shell {id}
                  </button>
                )}
              </For>
              <Button
                icon={Plus}
                name="New shell"
                click={() => terminal(true)}
              />
              <Button
                icon={Columns2}
                name="Split terminals"
                click={() => {
                  s.splitTerms = !s.splitTerms;
                  if (s.splitTerms && s.terms.length < 2) terminal(true);
                  update(true);
                }}
              />
              <div class="grow" />
              <Button
                icon={X}
                name="Close terminal"
                click={() => closeTerm(s.activeTerm)}
              />
            </div>
            <div class="terminals">
              <For each={state().mountedTerms}>
                {(id) => (
                  <div
                    class="term-slot"
                    hidden={
                      !state().terms.includes(id) ||
                      (state().activeTerm !== id && !state().splitTerms)
                    }
                    onPointerDown={() => {
                      s.activeTerm = id;
                      update();
                    }}
                  >
                    <Terminal
                      id={id}
                      cwd={directories.get(id)}
                      onDirectory={shellLocation}
                      path={doc()?.path}
                      root={state().space.root_dir}
                    />
                  </div>
                )}
              </For>
            </div>
          </div>
        </div>
      </div>
      <Show when={doc() && !state().focus && !blankDrawing(doc())}>
        <footer class="status">
          <button
            disabled={doc()?.text == null}
            title={doc()?.text != null ? "Save (Ctrl S)" : undefined}
            onClick={() => save()}
          >
            {dirty(doc()) ? (
              <>
                <i class="unsaved" />
                Unsaved changes
              </>
            ) : doc()?.path ? (
              <>{icon(Check, 14)} Saved</>
            ) : (
              <>{icon(Save, 14)} Save as…</>
            )}
          </button>
          <div class="grow" />
          <Show when={doc()?.text != null}>
            <button title="Go to line (Ctrl G)" onClick={goToLine}>
              {position()}
            </button>
            <button title="Writing statistics" onClick={statistics}>
              {wordCount().toLocaleString()}{" "}
              {wordCount() === 1 ? "word" : "words"} ·{" "}
              {Math.ceil(wordCount() / 220)} min
            </button>
            <button
              title="Save with encoding or line endings"
              onClick={() => encodedCopy(current())}
            >
              {doc()?.encoding || "UTF-8 · LF"}
            </button>
          </Show>
        </footer>
      </Show>
      <dialog
        ref={dialog}
        aria-label={menu() || "Commands"}
        onCancel={() => setMenu("")}
        onClick={(e) => {
          if (e.target === dialog) dismiss();
        }}
      >
        <div class="chooser" data-settings={String(inSettings())}>
          <Show when={reports[menu()]}>
            <nav class="report-heading">
              {icon(reports[menu()]?.[0] || FileText)}
              <div>
                <strong>{menu()}</strong>
                <small>{doc()?.name}</small>
              </div>
              <Button name="Close" icon={X} click={dismiss} />
            </nav>
          </Show>
          <Show when={inSettings()}>
            <nav aria-label="Settings">
              <button
                aria-pressed={String(menu() === "Settings")}
                onClick={() => popup("Settings")}
              >
                Settings
              </button>
              <button
                aria-pressed={String(menu() === "Shortcuts")}
                onClick={() => popup("Shortcuts")}
              >
                Shortcuts
              </button>
              <div class="grow" />
              <Button name="Close settings" icon={X} click={dismiss} />
            </nav>
          </Show>
          <Show when={menu() === "Settings"}>
            <div class="bar">
              {icon(Search)}
              <input
                type="search"
                aria-label="Search settings"
                placeholder="Search settings"
                onInput={(e) =>
                  filterSettings(
                    dialog.querySelector(".preferences"),
                    e.currentTarget.value,
                  )
                }
              />
            </div>
            <div class="preferences">
              <h3>Space</h3>
              <label>
                <div>
                  Use separate settings for {state().space.name}
                  <small>
                    Keep this Space’s theme, editor, spelling, goal, toolbar and
                    sidebar independent. Turn off to restore shared settings.
                  </small>
                </div>
                <input
                  type="checkbox"
                  aria-label="Use separate settings"
                  checked={state().settings && !!scoped()}
                  onChange={(e) => scopePreferences(e.currentTarget.checked)}
                />
              </label>
              <h3>Appearance</h3>
              <button onClick={themeEditor}>Customize theme</button>
              <label>
                Accent color
                <select
                  value={(state().settings && prefs.accent) || ""}
                  onChange={(e) =>
                    applyPrefs({ accent: e.currentTarget.value })
                  }
                >
                  <option value="">Default blue</option>
                  <option value="#367f75">Jade</option>
                  <option value="#9566c4">Violet</option>
                  <option value="#b26137">Copper</option>
                </select>
              </label>
              <label>
                Theme
                <select
                  value={state().dark_mode ? "dark" : "light"}
                  onChange={(e) => {
                    s.dark_mode = e.currentTarget.value === "dark";
                    storePrefs();
                    update(true);
                  }}
                >
                  <option value="light">Light</option>
                  <option value="dark">Dark</option>
                </select>
              </label>
              <label>
                Page width
                <select
                  value={state().settings.page_width}
                  onChange={(e) => config("page_width", e.currentTarget.value)}
                >
                  <option value="standard">Standard</option>
                  <option value="wide">Wide</option>
                  <option value="full">Full</option>
                </select>
              </label>
              <h3>Editor</h3>
              <label>
                <div>
                  Live formatting
                  <small>Style Markdown as you type.</small>
                </div>
                <input
                  type="checkbox"
                  checked={state().settings && !!prefs.live}
                  onChange={(e) => {
                    prefs.live = e.currentTarget.checked;
                    storePrefs();
                    update();
                  }}
                />
              </label>
              <label>
                Spelling language
                <select
                  value={(state().settings && prefs.language) || ""}
                  onChange={(e) => {
                    prefs.language = e.currentTarget.value;
                    storePrefs();
                    update();
                  }}
                >
                  <option value="">System default</option>
                  <option value="en-US">English (US)</option>
                  <option value="en-GB">English (UK)</option>
                  <option value="hi">हिन्दी</option>
                  <option value="fr">Français</option>
                  <option value="es">Español</option>
                  <option value="de">Deutsch</option>
                  <option value="pt">Português</option>
                  <option value="it">Italiano</option>
                </select>
              </label>
              <label>
                <div>
                  Vim editing
                  <small>
                    Use motions, operators, visual mode and :w to save.
                  </small>
                </div>
                <input
                  type="checkbox"
                  checked={state().settings && !!prefs.vim}
                  onChange={(e) => {
                    prefs.vim = e.currentTarget.checked;

                    storePrefs();
                    update();
                  }}
                />
              </label>
              <label>
                <div>
                  Spell checking
                  <small>
                    Right-click a marked word for suggestions and dictionary
                    options supported by your system.
                  </small>
                </div>
                <input
                  type="checkbox"
                  aria-label="Spell checking"
                  checked={state().settings && prefs.spell}
                  onChange={(e) => {
                    prefs.spell = e.currentTarget.checked;
                    storePrefs();
                    update();
                  }}
                />
              </label>
              <Preference setting="editor_word_wrap" label="Wrap long lines" />
              <Preference
                setting="editor_line_numbers"
                label="Show line numbers"
              />
              <Preference
                setting="typewriter_mode"
                label="Typewriter mode"
                detail="Center the current line when you press Enter."
              />
              <h3>Sidebar</h3>
              <For
                each={[
                  ["Recent folders and files", "hideRecent"],
                  ["Outline", "hideOutline"],
                  ["Tasks", "hideTasks"],
                ]}
              >
                {([name, key]) => (
                  <label>
                    {name}
                    <input
                      type="checkbox"
                      checked={state().settings && !prefs[key]}
                      onChange={(e) =>
                        applyPrefs({ [key]: !e.currentTarget.checked })
                      }
                    />
                  </label>
                )}
              </For>
              <h3>Toolbar</h3>
              <For
                each={[
                  ["hideFind", "Find"],
                  ["hideFormat", "Formatting"],
                  ["hideTerminal", "Terminal"],
                ]}
              >
                {([key, title]) => (
                  <label>
                    {title}
                    <input
                      type="checkbox"
                      checked={state().settings && !prefs[key]}
                      onChange={(e) => {
                        prefs[key] = !e.currentTarget.checked;
                        storePrefs();
                        update();
                      }}
                    />
                  </label>
                )}
              </For>
              <h3>Preferences</h3>
              <button
                onClick={() =>
                  transferSettings(
                    {
                      ...prefs,
                      ...s.settings,
                      dark_mode: s.dark_mode,
                      spell: prefs.spell,
                      accent: prefs.accent,
                    },
                    applyPrefs,
                  )
                }
              >
                Import or export settings
              </button>
              <button onClick={() => popup("Reset preference")}>
                Reset a preference…
              </button>
              <h3>Files</h3>
              <Preference
                setting="autosave"
                label="Autosave"
                detail="Save existing files when you pause typing."
              />
              <Preference
                setting="version_history"
                label="Keep local version history"
              />
              <Show when={state().updates}>
                <h3>Updates</h3>
                <Preference
                  setting="auto_update"
                  label="Check for updates on startup"
                />
                <button
                  onClick={() => {
                    dismiss();
                    checkUpdate(true);
                  }}
                >
                  {icon(ArrowDownToLine)} Check for updates
                </button>
              </Show>
            </div>
          </Show>
          <div class="bar" hidden={menu() === "Settings"}>
            {icon(Search)}
            <input
              ref={filter}
              value={query()}
              placeholder={
                {
                  Search: "Search in folder",
                  Backlinks: "Filter by file or text",
                  "Version history": "Filter by date or size",
                  "Check links": "Filter missing links",
                  Commands: "Search commands",
                  Shortcuts: "Search shortcuts",
                  New: "Choose a document type",
                  "Quick open": "Find a file · Alt+Enter to preview",
                }[menu()] || menu()
              }
              aria-label={menu() || "Filter"}
              onInput={(e) => {
                const q = e.target.value;
                setQuery(q);
                if (menu() === "Search") {
                  clearTimeout(searchTimer);
                  requestId++;
                  setResults([]);
                  if (q.trim().length < 2) {
                    requestId++;
                    setResults([]);
                    setReportStatus("");
                    return;
                  }
                  setReportStatus("Searching…");
                  searchTimer = setTimeout(() => {
                    if (menu() === "Search" && query() === q)
                      loadResults(async () =>
                        fileResults(
                          await call("search", {
                            root: s.space.root_dir,
                            text: q,
                          }),
                        ),
                      );
                  }, 160);
                }
              }}
              onKeyDown={(e) => {
                if (e.isComposing) return;
                if (e.key === "Enter") {
                  e.preventDefault();
                  if (menu() === "Quick open" && e.altKey && options()[0]) {
                    const path = options()[0].hint;
                    dismiss();
                    previewFile(path, open);
                    return;
                  }
                  choose(options()[0]);
                }
                if (e.key === "ArrowDown") {
                  e.preventDefault();
                  dialog.querySelector("section button")?.focus();
                }
              }}
            />
            <kbd>Esc</kbd>
          </div>
          <section
            class={menu() === "Version history" ? "timeline" : ""}
            hidden={menu() === "Settings"}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown" || e.key === "ArrowUp") {
                e.preventDefault();
                (e.key === "ArrowDown"
                  ? e.target.nextElementSibling
                  : e.target.previousElementSibling || filter
                )?.focus();
              }
            }}
          >
            <For
              each={options()}
              fallback={
                <div class="empty-results" role="status">
                  {reportStatus() ||
                    (reports[menu()] && !results().length ? (
                      <>
                        <strong>{reports[menu()]?.[1]}</strong>
                        <p>{reports[menu()]?.[2]}</p>
                      </>
                    ) : menu() === "Search" && query().trim().length < 2 ? (
                      "Enter at least two characters to search this folder."
                    ) : menu() === "Find in file" && !query() ? (
                      "Type to find text in this file."
                    ) : menu() === "Quick open" && !query() ? (
                      "Open a file or folder to see it here."
                    ) : (
                      "No matches. Try a different search."
                    ))}
                </div>
              }
            >
              {(o) => (
                <button
                  class={
                    ["Backlinks", "Search", "Check links"].includes(menu())
                      ? "location-result"
                      : ""
                  }
                  title={o.hint ? o.label + " · " + o.hint : o.label}
                  onClick={(e) => {
                    if (e.altKey && menu() === "Quick open") {
                      dismiss();
                      previewFile(o.hint, open);
                    } else choose(o);
                  }}
                >
                  {icon(o.glyph)}
                  <span>{o.label}</span>
                  {o.hint &&
                    (menu() === "Tabs" || menu() === "Quick open" ? (
                      <kbd title={o.hint}>{folderHint(o.hint)}</kbd>
                    ) : (
                      <kbd>{o.hint}</kbd>
                    ))}
                </button>
              )}
            </For>
          </section>
        </div>
      </dialog>
      <Show when={notice()}>
        <output
          role="status"
          onFocusIn={() => clearTimeout(noticeTimer)}
          onFocusOut={expireNotice}
        >
          {notice()?.message}
          <Show when={notice()?.action}>
            <button
              onClick={() => {
                const fn = notice().action;
                setNotice("");
                fn();
              }}
            >
              {notice()?.label}
            </button>
          </Show>
        </output>
      </Show>
    </main>
  );
}
window.requestQuit = async () => {
  if (document.querySelector("dialog[open]")) return;
  for (const d of allTabs()) {
    if (dirty(d) && !s.tabs.includes(d)) {
      const entry = [...parked.entries()].find(([, v]) => v.tabs.includes(d));
      if (entry) await changeSpace(entry[0]);
    }
    if (dirty(d)) activate(s.tabs.indexOf(d));
    if (!(await allowClose(d))) return;
  }
  await Promise.all(allTabs().map(removeDraft));
  remember();
  update(true);
  call("quit");
};
window.addEventListener("keydown", (e) => {
  if (
    e.defaultPrevented ||
    e.isComposing ||
    document.querySelector("dialog[open]")
  )
    return;
  const d = current(),
    ctrl = e.ctrlKey || e.metaKey;
  const combo = shortcut(e);
  const command = (label) =>
    actions("Commands")
      .find((x) => x.label === label)
      ?.action();
  const shortcuts = {
    cb: () => (e.target === activeEditor() ? insert("**", "**") : panel()),
    csl: () => {
      s.dark_mode = !s.dark_mode;
      storePrefs();
      update(true);
    },
    cat: () => {
      if (closedTabs.length) open(closedTabs.pop());
    },
    cf: () => (d?.text != null ? popup("Find in file") : popup("Quick open")),
    cn: () => add(fresh()),
    ct: () => add(fresh()),
    co: () => open(),
    cse: folder,
    csd: daily,
    cam: tableEditor,
    cp: () => popup("Quick open"),
    cap: () => popup("Commands"),
    csf: () => (s.space.root_dir ? popup("Search") : folder()),
    "c,": () => popup("Settings"),
    sat: () => config("typewriter_mode", !s.settings.typewriter_mode),
    cq: window.requestQuit,
  };
  if (ctrl && e.shiftKey && e.code === "Backquote") {
    e.preventDefault();
    terminal();
    return;
  }
  if (e.target.closest(".terminal")) return;
  if (d)
    Object.assign(shortcuts, {
      cw: () => close(),
      cs: () => save(),
      cas: () => save(true),
      css: () => popup("New"),
      cf4: () => close(),
      cr: () => command("Reload from disk"),
      cpageup: () => activate((s.active + s.tabs.length - 1) % s.tabs.length),
      cpagedown: () => activate((s.active + 1) % s.tabs.length),
      ctab: () => activate((s.active + 1) % s.tabs.length),
      cstab: () => activate((s.active + s.tabs.length - 1) % s.tabs.length),
      "c+": () => zoom(0.1),
      "cs+": () => zoom(0.1),
      "c=": () => zoom(0.1),
      "c-": () => zoom(-0.1),
      c0: () => zoom(0),
      f11: () => {
        focusMode("Preview");
      },
      escape: () => {
        if (s.focus) focusMode();
        else if (narrow() && s.space.sidebar_visible) panel();
      },
    });
  if (d?.text != null)
    Object.assign(shortcuts, {
      ch: () => find(true),
      ce: () => mode(d.mode === "Edit" ? "Preview" : "Edit"),
      cd: () => transform("Duplicate lines"),
      cj: () => transform("Join lines"),
      aarrowup: () => transform("Move lines up"),
      aarrowdown: () => transform("Move lines down"),
      cai: () => command("Check links"),
      csh: () => command("Export HTML"),
      csp: () => command("Export PDF"),
      cst: () => command("Export TXT"),
      ck: () => insert("[", "](https://)"),
      csx: () => insert("~~", "~~"),
      "cs>": () => insert("> "),
      "c\x60": () => insert("\x60", "\x60"),
      ci: () => insert("_", "_"),
      csenter: () => {
        focusMode("Edit");
      },
      cg: goToLine,
    });
  const binding = Object.entries(prefs.bindings).find(
    ([, v]) => v.code === combo,
  );
  if (binding) {
    e.preventDefault();
    const option = actions("Commands").find((o) => o.label === binding[0]);
    if (option) option.action();
    else notify("That command isn't available here.");
    return;
  }
  if (Object.hasOwn(shortcuts, combo)) {
    e.preventDefault();
    shortcuts[combo]();
  }
});
render(() => <App />, document.getElementById("app"));
start();

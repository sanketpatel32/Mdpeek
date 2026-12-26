import { tool, button, element } from "./tools.js";
import { call } from "./bridge.js";
import { load, store } from "./store.js";
import { frameLines, findMatches } from "./terminal-text.js";

export function pdfNavigator(doc, go, changed) {
  const modal = tool("PDF pages");
  const key = "pdf:" + doc.path,
    bookmarks = new Set(load(key, []));
  const bar = element("div", null, { className: "tool-actions" });
  const toggle = button("", () => {
    if (bookmarks.has(doc.index)) bookmarks.delete(doc.index);
    else bookmarks.add(doc.index);
    store(key, [...bookmarks]);
    render();
  });
  const mode = element("select", null, { ariaLabel: "Show pages" });
  for (const title of ["All pages", "Bookmarks", "Annotations"])
    mode.append(element("option", title));
  const query = element("input", null, {
    type: "search",
    placeholder: "Search PDF text",
    ariaLabel: "Search PDF text",
  });
  const status = element("p", "", { role: "status" });
  const list = element("div", null, { className: "pdf-pages" });
  bar.append(mode, toggle);
  let pages,
    loading = false,
    revision = 0,
    offset = Math.floor(doc.index / 9) * 9;
  const paging = element("div", null, { className: "tool-actions" });
  const prev = button("Previous", () => {
      offset -= 9;
      render();
    }),
    next = button("Next", () => {
      offset += 9;
      render();
    });
  paging.append(prev, next);
  function render() {
    const id = ++revision;
    toggle.textContent = bookmarks.has(doc.index)
      ? "Remove bookmark"
      : "Bookmark this page";
    const term = query.value.toLowerCase().trim();
    list.replaceChildren();
    paging.hidden = true;
    if (term && !pages) {
      status.textContent = "Reading document text…";
      if (!loading) {
        loading = true;
        call("pdfText", { path: doc.path }).then(
          (data) => {
            pages = data;
            if (modal.open) render();
          },
          (e) => {
            loading = false;
            status.textContent = e.message;
          },
        );
      }
      return;
    }
    const filtered = Array.from({ length: doc.count }, (_, i) => i).filter(
      (i) =>
        (!term || pages[i]?.toLowerCase().includes(term)) &&
        (!mode.selectedIndex ||
          (mode.selectedIndex === 1 ? bookmarks.has(i) : doc.marks[i]?.length)),
    );
    if (offset >= filtered.length) offset = 0;
    status.textContent = filtered.length
      ? filtered.length +
        (filtered.length === 1 ? " page · " : " pages · ") +
        (offset + 1) +
        "–" +
        Math.min(offset + 9, filtered.length)
      : "No matching pages";
    paging.hidden = filtered.length <= 9;
    prev.disabled = !offset;
    next.disabled = offset + 9 >= filtered.length;
    const pending = [];
    for (const i of filtered.slice(offset, offset + 9)) {
      const card = element("div");
      const target = button(
        (bookmarks.has(i) ? "★ " : "") + "Page " + (i + 1),
        () => {
          modal.close();
          go(i - doc.index);
        },
      );
      target.setAttribute("aria-pressed", String(doc.index === i));
      const img = element("img", null, { alt: "" });
      target.prepend(img);
      card.append(target);
      pending.push([img, i]);
      for (const [j, item] of (doc.marks[i] || []).entries()) {
        const remove = button(
          "Remove " + (item.Note?.text || Object.keys(item)[0]),
          () => {
            doc.marks[i].splice(j, 1);
            changed();
            render();
          },
        );
        card.append(remove);
      }
      list.append(card);
    }
    (async () => {
      for (const [img, index] of pending) {
        if (!modal.open || revision !== id) return;
        try {
          img.src = await call("pdfThumb", { path: doc.path, index });
        } catch {
          img.alt = "Preview unavailable";
        }
      }
    })();
  }
  mode.onchange = query.oninput = () => {
    offset = 0;
    render();
  };
  modal.append(query, bar, status, list, paging);
  modal.showModal();
  render();
}
export function terminalTools(frame, paste, output) {
  const modal = tool("Terminal tools");
  const query = element("input", null, {
    placeholder: "Find in terminal output",
    ariaLabel: "Find in terminal output",
  });
  const results = element("div", null, { className: "matches" });
  let history;
  const pages = [
    frameLines(
      frame?.cells || [],
      Math.max(1, ...(frame?.cells || []).map((c) => c[1] + 1)),
    ),
  ];
  output().then((text) => {
    if (text && modal.open) {
      history = text.split("\n");
      query.oninput();
    }
  });
  query.oninput = () => {
    results.replaceChildren();
    if (!query.value) return;
    const term = query.value.toLowerCase();
    const lines = history
      ? history.filter((line) => line.toLowerCase().includes(term)).slice(-200)
      : new Set(findMatches(pages, query.value).map((h) => h.text));
    for (const line of lines) results.append(element("pre", line));
    if (!results.childElementCount)
      results.textContent = "No matches in terminal output.";
  };
  const command = element("input", null, {
    placeholder: "Command to save",
    ariaLabel: "Command to save",
  });
  const commands = load("commands", []);
  const saved = element("div");
  function draw() {
    saved.replaceChildren();
    commands.forEach((text, i) => {
      const row = element("div", null, { className: "tool-actions" });
      row.append(
        button(text, () => {
          modal.close();
          paste(text.replace(/[\x00-\x1f]/g, ""));
        }),
        button("Remove", () => {
          commands.splice(i, 1);
          store("commands", commands);
          draw();
        }),
      );
      saved.append(row);
    });
  }
  const save = button("Save command", () => {
    const text = command.value.trim();
    if (!text || commands.includes(text) || /[\x00-\x1f]/.test(text)) return;
    commands.push(text);
    store("commands", commands);
    command.value = "";
    draw();
  });
  const shell = element("select", null, {
    ariaLabel: "Shell for new terminals",
  });
  shell.append(
    element("option", window.mdpeekWindows ? "PowerShell" : "System shell", {
      value: "default",
    }),
    element(
      "option",
      window.mdpeekWindows ? "PowerShell without profile" : "/bin/sh",
      { value: "clean" },
    ),
  );
  shell.value = load("shell-profile", "default");
  shell.onchange = () => store("shell-profile", shell.value);
  const profile = element("select", null, {
    ariaLabel: "Terminal color profile",
  });
  for (const name of ["Default", "High contrast", "Grayscale", "Warm"])
    profile.append(element("option", name));
  profile.value = load("terminal-profile", "Default");
  const keep = element("input", null, {
    type: "checkbox",
    checked: load("keep-terminals", true),
  });
  keep.onchange = () => store("keep-terminals", keep.checked);
  const label = element(
    "label",
    " Keep running terminals when closing the window",
  );
  label.prepend(keep);
  profile.onchange = () => {
    store("terminal-profile", profile.value);
    applyProfile();
  };
  draw();
  modal.append(
    query,
    results,
    element("p", "Shell for new terminals"),
    shell,
    element("p", "Color profile"),
    profile,
    label,
    element(
      "p",
      "Reopen MDpeek without a file to return. Quit MDpeek (Ctrl+Q) ends your shells.",
    ),
    element(
      "p",
      "Saved locally. Click to paste without running. Avoid saving credentials.",
    ),
    command,
    save,
    saved,
  );
  modal.showModal();
}
export function applyProfile() {
  document.querySelector("main").dataset.terminal = load(
    "terminal-profile",
    "Default",
  );
}

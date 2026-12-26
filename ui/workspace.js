import { button, tool, element } from "./tools.js";
import { call } from "./bridge.js";

function localDay() {
  const now = new Date();
  return [
    now.getFullYear(),
    String(now.getMonth() + 1).padStart(2, "0"),
    String(now.getDate()).padStart(2, "0"),
  ].join("-");
}
export function calendar(open) {
  const modal = tool("Daily notes");
  const date = element("input", null, {
    type: "date",
    value: localDay(),
    ariaLabel: "Note date",
  });
  const carry = element("input", null, { type: "checkbox" });
  const label = element(
    "label",
    " Carry forward yesterday’s open tasks for a new note",
  );
  label.prepend(carry);
  const bar = element("div", null, { className: "tool-actions" });
  bar.append(
    button("Previous", () => date.stepDown()),
    button("Today", () => (date.value = localDay())),
    button("Next", () => date.stepUp()),
  );
  modal.append(
    date,
    bar,
    element("p", "Choose a day to open its note or create one."),
    label,
    button("Open daily note", () => {
      if (!date.value) return;
      modal.close();
      open(date.value, carry.checked);
    }),
  );
  modal.showModal();
}
export async function inbox(root, buffers, jump) {
  const modal = tool("Task inbox");
  const bar = element("div", null, { className: "tool-actions" });
  const filter = element("input", null, {
    type: "search",
    placeholder: "Filter tasks or files",
    ariaLabel: "Filter tasks or files",
  });
  const group = element("select", null, { ariaLabel: "Task filter" });
  for (const name of [
    "All",
    "High priority",
    "Due today",
    "Overdue",
    "No due date",
  ])
    group.append(element("option", name));
  const list = element("div", null, { className: "matches" });
  const status = element("p", "Scanning Markdown files…", { role: "status" });
  bar.append(filter, group);
  modal.append(
    bar,
    status,
    list,
    element(
      "small",
      "Use !high and @due(YYYY-MM-DD) in task text. Select a task to edit it.",
    ),
  );
  modal.showModal();
  try {
    const rows = await call("inbox", { root, buffers });
    const today = localDay();
    const tasks = rows
      .map((row) => ({
        ...row,
        due: row.text.match(/@due\((\d{4}-\d{2}-\d{2})\)/)?.[1],
        high: /!high\b/i.test(row.text),
      }))
      .sort(
        (a, b) =>
          Number(b.high) - Number(a.high) ||
          (a.due || "z").localeCompare(b.due || "z"),
      );
    function draw() {
      list.replaceChildren();
      const matches = tasks.filter(
        (t) =>
          (t.path + " " + t.text)
            .toLowerCase()
            .includes(filter.value.toLowerCase()) &&
          [true, t.high, t.due === today, t.due < today, !t.due][
            group.selectedIndex
          ],
      );
      status.textContent =
        matches.length +
        (matches.length === 1 ? " open task" : " open tasks") +
        " · Up to 1,000 files";
      for (const t of matches) {
        const title =
          t.text.replace(/!high\b|@due\(\d{4}-\d{2}-\d{2}\)/gi, "").trim() ||
          "Untitled task";
        const row = button(title, () => {
          modal.close();
          jump(t);
        });
        row.className = "inbox-item";
        row.title = t.path + " · " + t.line;
        row.dataset.urgent = String(t.high || t.due < today);
        const meta = [
          t.high ? "High priority" : "",
          t.due ? "Due " + t.due : "",
          t.path.split(/[\\/]/).pop() + " · Line " + t.line,
        ];
        row.append(element("small", meta.filter(Boolean).join(" · ")));
        list.append(row);
      }
    }
    filter.oninput = group.onchange = draw;
    draw();
  } catch (e) {
    status.textContent = e.message;
  }
}
export function previewFile(path, open) {
  const modal = tool(path.split(/[\\/]/).pop());
  const content = element("pre", "Loading preview…");
  const go = button("Open file", () => {
    modal.close();
    open(path);
  });
  modal.append(content, go);
  modal.showModal();
  call("peek", { path }).then(
    (text) => (content.textContent = text || "Empty file"),
    (e) => (content.textContent = e.message),
  );
}
export function library(templates, prefs, store, create) {
  const modal = tool("Templates");
  const category = element("select", null, { ariaLabel: "Template category" });
  for (const label of ["All", "Favorites", "Built-in", "My templates"])
    category.append(element("option", label));
  const bar = element("div", null, { className: "tool-actions" }),
    preview = element("pre"),
    title = element("input", null, {
      placeholder: "Document title",
      ariaLabel: "Document title",
    });
  const variables = element("div");
  const favorites = new Set(prefs.favorites || []);
  let selected;
  const favorite = button("Favorite", () => {
    if (favorites.has(selected.name)) favorites.delete(selected.name);
    else favorites.add(selected.name);
    prefs.favorites = [...favorites];
    store();
    draw();
  });
  const use = button("Create document", async () => {
    const item = selected;
    const text = await call("fillTemplate", {
      name: title.value.trim() || item.name,
      text: item.source || item.text,
    });
    modal.close();
    const values = new Map(
      Array.from(variables.querySelectorAll("input"), (field) => [
        field.name,
        field.value,
      ]),
    );
    create(
      text.replace(
        /\{\{([^{}]+)\}\}/g,
        (token, key) => values.get(key) || token,
      ),
    );
  });
  function select(item) {
    selected = item;
    title.hidden = use.hidden = favorite.hidden = !item;
    preview.textContent =
      item?.source || item?.text || "No templates in this category.";
    variables.replaceChildren();
    if (!item) return;
    title.value = item.name;
    const names = new Set(
      Array.from(
        preview.textContent.matchAll(/\{\{([^{}]+)\}\}/g),
        (m) => m[1],
      ),
    );
    for (const name of names) {
      if (/^(?:title|weekday|date(?::.+)?|time(?::.+)?)$/.test(name)) continue;
      const label = element("label", name, { className: "tool-actions" });
      label.append(element("input", null, { name, placeholder: name }));
      variables.append(label);
    }
    favorite.textContent = favorites.has(item.name) ? "Unfavorite" : "Favorite";
    for (const b of bar.children)
      b.setAttribute("aria-pressed", String(b.textContent === item.name));
  }
  function draw() {
    const entries = templates.filter(
      (t) =>
        [true, favorites.has(t.name), !t.custom, t.custom][
          category.selectedIndex
        ],
    );
    bar.replaceChildren(...entries.map((t) => button(t.name, () => select(t))));
    select(entries.includes(selected) ? selected : entries[0]);
  }
  category.onchange = draw;
  draw();
  modal.append(category, bar, preview, title, variables, favorite, use);
  modal.showModal();
}
export async function gitDiff(root, path) {
  const modal = tool("Git changes on disk");
  const pre = element("pre", "Comparing with HEAD…");
  modal.append(pre);
  modal.showModal();
  try {
    const diff = await call("gitDiff", { root, path });
    pre.replaceChildren();
    if (!diff)
      pre.textContent =
        "No tracked changes. Unsaved edits and untracked files are excluded.";
    for (const line of diff.split("\n")) {
      const el = element("div", line);
      if (/^[+-]/.test(line))
        el.className = line.startsWith("+") ? "addition" : "deletion";
      pre.append(el);
    }
  } catch (e) {
    pre.textContent = e.message;
  }
}

export function gallery(recent, files, open, create) {
  const modal = tool("Drawing gallery");
  const paths = [...new Set([...recent, ...files])].filter((path) =>
    path.toLowerCase().endsWith(".excalidraw"),
  );
  const filter = element("input", null, {
    type: "search",
    placeholder: "Filter drawings",
    ariaLabel: "Filter drawings",
  });
  const list = element("div", null, { className: "pdf-pages drawings" });
  let revision = 0;
  const add = button("New drawing", () => {
    modal.close();
    create();
  });
  async function draw() {
    const id = ++revision;
    const matches = paths.filter((path) =>
      path.toLowerCase().includes(filter.value.toLowerCase()),
    );
    list.replaceChildren();
    if (!matches.length) {
      list.append(
        element(
          "p",
          paths.length
            ? "No matching drawings."
            : "Open a drawing or folder to see previews.",
        ),
      );
      return;
    }
    for (const path of matches.slice(0, 24)) {
      if (!modal.open || id !== revision) return;
      const card = element("div"),
        img = element("img", null, { alt: "" }),
        name = path.split(/[\\/]/).pop();
      const b = button(name, () => {
        modal.close();
        open(path);
      });
      b.title = path;
      b.prepend(img);
      card.append(b);
      if (recent.includes(path)) card.append(element("small", "Recent"));
      list.append(card);
      try {
        img.src = await call("drawingThumb", { path });
      } catch {
        img.alt = "Preview unavailable";
      }
    }
    if (matches.length > 24)
      list.append(element("p", "Showing 24 drawings. Filter to see others."));
  }
  filter.oninput = draw;
  modal.append(filter, list, add);
  modal.showModal();
  draw();
}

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
        const row = button(t.text, () => {
          modal.close();
          jump(t);
        });
        row.title = t.path + " · " + t.line;
        row.prepend(
          element("small", t.path.split(/[\\/]/).pop() + " · " + t.line + "  "),
        );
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
    create(text);
  });
  function select(item) {
    selected = item;
    title.hidden = use.hidden = favorite.hidden = !item;
    preview.textContent =
      item?.source || item?.text || "No templates in this category.";
    if (!item) return;
    title.value = item.name;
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
  modal.append(category, bar, preview, title, favorite, use);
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

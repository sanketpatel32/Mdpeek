import { call } from "./bridge.js";
import { tool, button, element } from "./tools.js";

export async function connections(root, doc, visit) {
  const modal = tool("Connections");
  const status = element("p", "Finding references…", { role: "status" });
  const graph = element("div", null, { className: "link-map" });
  const detail = element("pre", "Select a document to preview its references.");
  const jump = button("Open reference", () => {
    modal.close();
    visit(selected);
  });
  jump.disabled = true;
  let selected;
  const fields = element("div", null, { className: "tool-actions" });
  const filter = element("input", null, {
    type: "search",
    ariaLabel: "Filter connections",
    placeholder: "Filter files or mentions",
  });
  const type = element("select", null, { ariaLabel: "Reference type" });
  for (const label of [
    "All references",
    "Backlinks",
    "Possible unlinked mentions",
  ])
    type.append(element("option", label));
  fields.append(filter, type);
  modal.append(fields, status, graph, detail, jump);
  modal.showModal();
  try {
    const name = doc.name.replace(/\.[^.]+$/, "");
    const [backlinks, hits] = await Promise.all([
      call("backlinks", { root, path: doc.path }),
      call("search", { root, text: name }),
    ]);
    const linked = new Set(backlinks.map((h) => h.path + "\n" + h.line));
    const mentions = hits.filter(
      (h) =>
        h.path !== doc.path &&
        /\.md(x|own)?$|\.markdown$/i.test(h.path) &&
        !linked.has(h.path + "\n" + h.line),
    );
    function render() {
      graph.replaceChildren();
      jump.disabled = true;
      detail.textContent = "Select a document to preview a reference.";
      const rows = [...backlinks, ...mentions].filter(
        (h) =>
          (h.path + " " + h.text)
            .toLowerCase()
            .includes(filter.value.toLowerCase()) &&
          (!type.selectedIndex ||
            type.selectedIndex ===
              (linked.has(h.path + "\n" + h.line) ? 1 : 2)),
      );
      const pages = new Map();
      for (const h of rows) {
        if (!pages.has(h.path)) pages.set(h.path, []);
        pages.get(h.path).push(h);
      }
      status.textContent =
        backlinks.length +
        (backlinks.length===1?" backlink · ":" backlinks · ") +
        mentions.length +
        (mentions.length===1?" possible mention":" possible mentions");
      graph.append(element("strong", doc.name));
      const branches = element("div");
      for (const [path, refs] of pages) {
        const target = button(
          path.slice(root.length + 1) + " (" + refs.length + ")",
          () => {
            for (const node of branches.children)
              node.setAttribute("aria-pressed", String(node === target));
            selected = refs[0];
            jump.disabled = false;
            detail.replaceChildren(
              ...refs.map((h) =>
                button("Line " + h.line + " · " + h.text, () => {
                  selected = h;
                  jump.click();
                }),
              ),
            );
          },
        );
        target.title = path;
        branches.append(target);
      }
      if (!pages.size) branches.append(element("p", "No matching references."));
      graph.append(branches);
    }
    filter.oninput = type.onchange = render;
    render();
  } catch (err) {
    status.textContent = err.message;
  }
}

export function attachments(doc, apply) {
  const modal = tool("Images in this document");
  const text = doc.text;
  const matches = [...text.matchAll(/!\[([^\]\n]*)\]\(([^)\n]+)\)/g)];
  modal.append(
    element(
      "p",
      matches.length
        ? "Edit descriptions or remove references. Original files stay untouched."
        : "No Markdown images found.",
    ),
  );
  for (const match of matches) {
    const line = element("div", null, { className: "tool-actions" });
    const input = element("input", null, {
      value: match[1],
      ariaLabel: "Image description",
    });
    const target = match[2];
    const remove = element("input", null, { type: "checkbox" });
    const label = element("label", " Remove");
    label.prepend(remove);
    const name = target.startsWith("data:")
      ? "Embedded · " + Math.ceil((target.length * 0.75) / 1024) + " KiB"
      : target;
    modal.append(element("small", name), line);
    line.append(input, label);
    match.field = input;
    match.remove = remove;
  }
  if (matches.length)
    modal.append(
      button("Apply changes", () => {
        let value = text;
        for (const match of matches.reverse()) {
          const replacement = match.remove.checked
            ? ""
            : "![" +
              match.field.value.replace(/[[\]]/g, "") +
              "](" +
              match[2] +
              ")";
          value =
            value.slice(0, match.index) +
            replacement +
            value.slice(match.index + match[0].length);
        }
        modal.close();
        apply(text, value);
      }),
    );
  modal.showModal();
}

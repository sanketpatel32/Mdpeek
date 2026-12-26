import { hunks } from "./hunks.js";
import { searchText } from "./editing.js";
export function element(tag, text, props = {}) {
  const el = document.createElement(tag);
  if (text != null) el.textContent = text;
  return Object.assign(el, props);
}
export const button = (text, onclick) =>
  element("button", text, { type: "button", onclick });
export function tool(title) {
  const modal = element("dialog", null, {
    className: "decision tool",
    ariaLabel: title,
  });
  const head = element("header");
  head.append(
    element("h2", title),
    button("Close", () => modal.close()),
  );
  modal.append(head);
  modal.addEventListener("close", () => modal.remove());
  document.querySelector("main").append(modal);
  return modal;
}
export function review(before, after, title, accept, apply, restore) {
  const modal = tool(title);
  const groups = hunks(before, after);
  const changes = element("div", null, { className: "changes" });
  modal.append(
    element(
      "p",
      groups.length === 0
        ? "No changes"
        : groups.length + " changed section" + (groups.length === 1 ? "" : "s"),
    ),
    changes,
  );
  for (const group of groups) {
    const { line, from, added, removed, whole } = group;
    const bar = element("div", null, { className: "tool-actions" });
    bar.append(
      element(
        "strong",
        whole ? "Whole document · large change" : "Line " + line,
      ),
    );
    if (restore && !whole)
      bar.append(
        button("Restore this change", () => {
          modal.close();
          restore(
            before.slice(0, from) + added + before.slice(from + removed.length),
          );
        }),
      );
    changes.append(bar);
    if (removed) changes.append(element("del", removed));
    if (added) changes.append(element("ins", added));
  }
  const footer = element("footer");
  const ok = button(accept, () => {
    modal.close();
    apply();
  });
  ok.disabled = before === after;
  footer.append(
    button("Cancel", () => modal.close()),
    ok,
  );
  if (restore && before !== after) {
    const chunks = after.split(/\n{2,}/);
    const select = element("select", null, {
      ariaLabel: "Paragraph to restore",
    });
    chunks.forEach((chunk, i) =>
      select.append(
        element("option", i + 1 + " · " + chunk.slice(0, 68), {
          value: String(i),
        }),
      ),
    );
    const bar = element("div", null, { className: "tool-actions" });
    bar.append(
      select,
      button("Restore paragraph…", () => {
        const i = Number(select.value),
          parts = before.split(/(\n{2,})/);
        if (i * 2 < parts.length) parts[i * 2] = chunks[i];
        else parts.push("\n\n" + chunks[i]);
        const next = parts.join("");
        review(
          before,
          next,
          "Review paragraph " + (i + 1),
          "Restore in editor",
          () => {
            modal.close();
            restore(next);
          },
        );
      }),
    );
    modal.append(bar);
  }
  modal.append(footer);
  modal.showModal();
}
export function findPanel(doc, select, apply, showReplace) {
  const modal = tool("Find and replace");
  const field = element("input", null, {
    placeholder: "Find in file",
    ariaLabel: "Find in file",
    autofocus: true,
  });
  const replace = element("input", null, {
    placeholder: "Replace with",
    ariaLabel: "Replace with",
  });
  const controls = element("div", null, { className: "tool-actions" });
  const options = {};
  const status = element("p", null, { role: "status" });
  const list = element("div", null, { className: "matches" });
  const text = doc.text;
  let worker,
    timer,
    cursor = 0,
    hits = [];
  function stop() {
    clearTimeout(timer);
    worker?.terminate();
    worker = null;
  }
  modal.addEventListener("close", stop);
  function choose(index) {
    if (!hits.length) return;
    cursor = (index + hits.length) % hits.length;
    for (const [i, row] of Array.from(list.children).entries())
      row.setAttribute("aria-pressed", String(i === cursor));
    list.children[cursor]?.scrollIntoView({ block: "nearest" });
  }
  function go() {
    if (hits[cursor]) {
      modal.close();
      select(hits[cursor]);
    }
  }
  function run(action) {
    stop();
    const query = field.value;
    const replacing = action === "one" || action === "all";
    if (!replacing) {
      list.replaceChildren();
      hits = [];
      cursor = 0;
    }
    single.disabled = every.disabled = true;
    if (!query) {
      status.textContent = "Enter text to search this document.";
      return;
    }
    status.textContent = "Searching…";
    const script =
      "const search=" +
      searchText.toString() +
      ";onmessage=({data})=>{try{postMessage(search(data))}catch(e){postMessage({error:e.message})}}";
    const url = URL.createObjectURL(
      new Blob([script], { type: "text/javascript" }),
    );
    const active = (worker = new Worker(url));
    URL.revokeObjectURL(url);
    timer = setTimeout(() => {
      if (active === worker) {
        stop();
        status.textContent = "Search timed out. Try a simpler pattern.";
      }
    }, 2500);
    active.onerror = () => {
      if (active === worker) {
        stop();
        status.textContent = "Search unavailable.";
      }
    };
    active.onmessage = ({ data }) => {
      if (active !== worker) return;
      stop();
      if (data.error) {
        status.textContent = data.error;
        return;
      }
      hits = data.hits;
      single.disabled = every.disabled = !hits.length;
      status.textContent =
        data.count +
        " " +
        (data.count === 1 ? "match" : "matches") +
        (data.count > 200 ? " · First 200 shown" : "");
      if (replacing) {
        review(
          text,
          data.output,
          "Review replacement",
          action === "one" ? "Replace" : "Replace all",
          () => {
            modal.close();
            apply(data.output, text);
          },
        );
        return;
      }
      for (const [i, h] of hits.entries()) {
        const row = button(null, () => {
          choose(i);
          go();
        });
        row.append(
          element("small", "Line " + h.line),
          h.prefix,
          element("mark", h.found || "│"),
          h.suffix,
        );
        list.append(row);
      }
      choose(0);
    };
    active.postMessage({
      ...options,
      query,
      text,
      replacement: replace.value,
      all: action === "all",
      one: action === "one" ? cursor : -1,
    });
  }
  for (const [key, label] of [
    ["exact", "Match case"],
    ["word", "Whole word"],
    ["regex", "Regex"],
  ]) {
    const b = button(label, () => {
      options[key] = !options[key];
      b.setAttribute("aria-pressed", String(options[key]));
      run();
    });
    b.setAttribute("aria-pressed", "false");
    controls.append(b);
  }
  const more = button("Show replacement", () => {
    box.hidden = !box.hidden;
    more.setAttribute("aria-expanded", String(!box.hidden));
    more.textContent = box.hidden ? "Show replacement" : "Hide replacement";
    if (!box.hidden) replace.focus();
  });
  const box = element("div", null, {
    className: "tool-actions",
    hidden: !showReplace,
  });
  more.setAttribute("aria-expanded", String(!!showReplace));
  more.textContent = showReplace ? "Hide replacement" : "Show replacement";
  controls.append(more);
  const single = button("Replace", () => run("one")),
    every = button("Replace all", () => run("all"));
  box.append(replace, single, every);
  field.oninput = () => run();
  field.onkeydown = (e) => {
    if (e.isComposing) return;
    if (e.key === "Enter") {
      e.preventDefault();
      go();
    }
    if (["ArrowDown", "ArrowUp"].includes(e.key)) {
      e.preventDefault();
      choose(cursor + (e.key === "ArrowDown" ? 1 : -1));
    }
  };
  modal.append(field, controls, box, status, list);
  modal.showModal();
  run();
}

import { segments } from "./segments.js";
import { pdfNavigator } from "./viewer-tools.js";
import { columnLabel, sortOrder } from "./sheet.js";
import { createSignal, createEffect, For, onCleanup } from "solid-js";
import { marked } from "marked";
import DOMPurify from "dompurify";
import { surface } from "./gpu";
import { call } from "./bridge";

export function preview(text, first = true) {
  const source = text
    .replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, (match) => (first ? "" : match))
    .replace(
      /\[\[([^\]\n]+)\]\]/g,
      (_, v) =>
        "[" + v + "](" + encodeURI(v.endsWith(".md") ? v : v + ".md") + ")",
    );
  return DOMPurify.sanitize(marked.parse(source), {
    ALLOWED_TAGS:
      "a p h1 h2 h3 h4 h5 h6 ul ol li pre code blockquote em strong del hr br table thead tbody th tr td img input details summary kbd mark sup sub".split(
        " ",
      ),
    ALLOWED_ATTR: [
      "class",
      "alt",
      "href",
      "src",
      "type",
      "checked",
      "disabled",
      "title",
      "start",
    ],
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
  });
}
function diagram(host, data) {
  if (!data || !host.isConnected) return;
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 " + data.width + " " + data.height);
  svg.style.maxWidth = data.width + "px";
  svg.style.width = "100%";
  function element(name, attrs) {
    const el = document.createElementNS(svg.namespaceURI, name);
    for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
    svg.append(el);
    return el;
  }
  for (const [a, b] of data.edges) {
    const [x, y] = data.positions[a],
      [u, v] = data.positions[b];
    element("line", {
      x1: x + 65,
      y1: y + 24,
      x2: u + 65,
      y2: v + 24,
      stroke: "var(--accent)",
      "stroke-width": 2,
    });
  }
  data.positions.forEach(([x, y], i) => {
    element("rect", {
      x,
      y,
      width: 130,
      height: 48,
      rx: 5,
      fill: "var(--soft)",
      stroke: "var(--line)",
    });
    element("text", {
      x: x + 65,
      y: y + 29,
      "text-anchor": "middle",
      fill: "currentColor",
      "font-size": 13,
    }).textContent = data.labels[i];
  });
  host.replaceWith(svg);
}
export function Preview(p) {
  let el,
    timer,
    previous,
    groups = [];
  onCleanup(() => clearTimeout(timer));
  createEffect(
    () => [p.text, p.path],
    ([text, path]) => {
      clearTimeout(timer);
      if (text.length > 64000) {
        timer = setTimeout(() => render(text, path), 160);
        return;
      }
      render(text, path);
    },
  );
  function render(text, path) {
    const host = el;
    const next = segments(text, previous);
    const prior = previous?.path === path ? previous.blocks : [];
    const common = Math.min(prior.length, next.blocks.length);
    let start = 0,
      tail = 0;
    while (start < common && prior[start] === next.blocks[start]) start++;
    while (
      tail < common - start &&
      prior.at(-tail - 1) === next.blocks.at(-tail - 1)
    )
      tail++;
    // Keep unchanged groups (including rendered math, diagrams and local images).
    const stop = groups.length - tail;
    const marker = groups[stop]?.[0] || null;
    for (const group of groups.slice(start, stop))
      for (const n of group) n.remove();
    const fresh = document.createDocumentFragment();
    const added = next.blocks
      .slice(start, next.blocks.length - tail)
      .map((part, i) => {
        const group = document.createElement("div");
        group.className = "render-group";
        group.innerHTML = preview(part, start + i === 0);
        fresh.append(group);
        return [group];
      });
    groups = [...groups.slice(0, start), ...added, ...groups.slice(stop)];
    previous = { ...next, path };
    host.parentElement.querySelector(".section-title").textContent = "";
    for (const block of fresh.querySelectorAll("pre > code.language-mermaid")) {
      call("mermaid", { text: block.textContent }).then((data) =>
        diagram(block.parentElement, data),
      );
    }
    for (const b of fresh.querySelectorAll("blockquote p:first-child")) {
      if (/^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]/i.test(b.textContent))
        b.parentElement.classList.add("callout");
    }
    if (text.includes("$") && window.ipc) {
      const walk = document.createTreeWalker(fresh, NodeFilter.SHOW_TEXT);
      const nodes = [];
      while (walk.nextNode())
        if (
          !walk.currentNode.parentElement.closest("code,pre") &&
          walk.currentNode.data.includes("$")
        )
          nodes.push(walk.currentNode);
      for (const node of nodes) {
        const parts = node.data.split(/\${1,2}([^$\n]+)\${1,2}/g);
        if (parts.length > 1)
          Promise.all(
            parts.map((t, i) => (i % 2 ? call("math", { text: t }) : t)),
          ).then((parts) => (node.data = parts.join("")));
      }
    }
    host.insertBefore(fresh, marker);
    const tasks = p.tasks;
    host.querySelectorAll("input").forEach((box, i) => {
      box.type = "checkbox";
      box.disabled = !tasks[i];
      box.onchange = () => {
        if (p.text === text) p.toggle(tasks[i]);
        else box.checked = !box.checked;
      };
    });
    for (const img of host.querySelectorAll("img:not([data-loaded])")) {
      const src = img.getAttribute("src");
      if (!src || src.startsWith("data:")) continue;
      img.dataset.loaded = "true";
      img.removeAttribute("src");
      if (path && !/^\w+:/.test(src))
        call("relative", {
          path,
          root: p.root,
          text: decodeURI(src),
          image: true,
        })
          .then((uri) => (img.src = uri))
          .catch(() => (img.title = "Image unavailable"));
    }
  }
  return (
    <article
      ref={el}
      class="prose"
      onClick={(e) => {
        const link = e.target.closest("a");
        if (!link) return;
        e.preventDefault();
        const href = link.getAttribute("href");
        if (!href) return;
        if (href[0] === "#") {
          const slug = decodeURIComponent(href.slice(1));
          [...el.querySelectorAll("h1,h2,h3,h4,h5,h6")]
            .find(
              (h) => h.textContent.toLowerCase().replace(/\s+/g, "-") === slug,
            )
            ?.scrollIntoView();
          return;
        }
        if (/^https?:/i.test(href)) {
          navigator.clipboard.writeText(href);
          p.notify("Web link copied");
          return;
        }
        p.openLink(decodeURI(href.split("#")[0]));
      }}
    />
  );
}
function PageControls(p) {
  return (
    <>
      {p.doc.count > 1 && (
        <>
          <button
            aria-label={p.doc.sheet ? "Previous sheet" : "Previous page"}
            disabled={!p.doc.index}
            onClick={() => p.page(-1)}
          >
            ‹
          </button>
          {p.doc.sheet || p.doc.index + 1} / {p.doc.count}
          <button
            aria-label={p.doc.sheet ? "Next sheet" : "Next page"}
            disabled={p.doc.index + 1 >= p.doc.count}
            onClick={() => p.page(1)}
          >
            ›
          </button>
        </>
      )}
    </>
  );
}

export function Media(p) {
  let canvas,
    overlay,
    renderer,
    disposed = false;
  const [tool, setTool] = createSignal("Ink");
  let draft;
  const marks = () => p.doc.marks[p.doc.index] || [];
  const coords = (e) => [
    e.offsetX / overlay.clientWidth,
    e.offsetY / overlay.clientHeight,
  ];
  function paint() {
    if (!overlay) return;
    const c = overlay.getContext("2d"),
      w = overlay.width,
      h = overlay.height;
    c.clearRect(0, 0, w, h);
    for (const mark of [...marks(), draft].filter(Boolean)) {
      if (mark.Ink) {
        c.beginPath();
        for (const [x, y] of mark.Ink) c.lineTo(w * x, h * y);
        c.strokeStyle = "#d73747";
        c.lineWidth = 4;
        c.stroke();
      }
      if (mark.Highlight) {
        const {
          start: [x, y],
          end: [u, v],
        } = mark.Highlight;
        c.fillStyle = "#ffd83166";
        c.fillRect(w * x, h * y, w * (u - x), h * (v - y));
      }
      if (mark.Note) {
        const {
          at: [x, y],
          text,
        } = mark.Note;
        c.font = "22px sans-serif";
        c.fillStyle = "#ffec8c";
        c.fillRect(x * w, y * h, c.measureText(text).width + 16, 36);
        c.fillStyle = "#202020";
        c.fillText(text, x * w + 8, y * h + 26);
      }
    }
  }
  function add(mark) {
    if (!mark) return;
    const d = p.doc;
    (d.marks[d.index] ??= []).push(mark);
    draft = null;
    paint();
    p.changed();
  }
  createEffect(
    () => p.doc.image,
    (src) => {
      const img = new Image();
      img.onload = async () => {
        if (disposed || src !== p.doc.image) return;
        renderer ??= await surface(canvas);
        if (disposed || src !== p.doc.image) return;
        renderer.image(img);
        if (overlay) {
          overlay.width = canvas.width;
          overlay.height = canvas.height;
          paint();
        }
      };
      img.onerror = () => p.notify("Could not decode image");
      img.src = src;
    },
  );
  let stamp,
    busy = false;
  const watch = setInterval(async () => {
    if (disposed || p.doc?.kind !== "Excalidraw" || !p.doc.path || busy) return;
    busy = true;
    try {
      const next = await call("changed", { path: p.doc.path });
      if (stamp && stamp !== next) await p.page(0);
      stamp = next;
    } catch (e) {
      p.notify(e.message);
    } finally {
      busy = false;
    }
  }, 1500);
  onCleanup(() => {
    clearInterval(watch);
    disposed = true;
    renderer?.release();
  });
  return (
    <div class="media">
      <div class="bar">
        {p.doc.kind === "Excalidraw" && !p.doc.path && (
          <button onClick={p.save}>Save drawing…</button>
        )}
        {p.doc.kind === "Excalidraw" && p.doc.path && (
          <>
            <button
              onClick={async () => {
                await navigator.clipboard.writeText(
                  await call("mcp", { path: p.doc.path }),
                );
                p.notify("MCP configuration copied");
              }}
            >
              Copy MCP config
            </button>
            <button onClick={() => p.page(0)}>Refresh</button>
            <button
              onClick={async () => {
                await navigator.clipboard.writeText(
                  "![" + p.doc.name + "](" + p.doc.image + ")",
                );
                p.notify("Drawing copied as a Markdown image");
              }}
            >
              Copy embed
            </button>
            <button
              onClick={async () => {
                const image = new Image();
                image.src = p.doc.image;
                await image.decode();
                const output = document.createElement("canvas");
                output.width = image.naturalWidth;
                output.height = image.naturalHeight;
                output.getContext("2d").drawImage(image, 0, 0);
                if (
                  await call("exportPng", {
                    path: p.doc.path,
                    text: output.toDataURL("image/png").split(",")[1],
                  })
                )
                  p.notify("Drawing exported");
              }}
            >
              Export PNG
            </button>
          </>
        )}
        <PageControls doc={p.doc} page={p.page} />
        {p.doc.kind === "Pdf" && (
          <>
            <button
              onClick={() =>
                pdfNavigator(p.doc, p.page, () => {
                  paint();
                  p.changed();
                })
              }
            >
              Pages and notes
            </button>
            <For each={["Ink", "Highlight", "Note"]}>
              {(t) => (
                <button
                  aria-pressed={String(tool() === t)}
                  onClick={() => setTool(t)}
                >
                  {t}
                </button>
              )}
            </For>
            <button
              onClick={() => {
                marks().pop();
                paint();
                p.changed();
              }}
            >
              Undo
            </button>
            <button
              onClick={async () => {
                if (
                  await call("annotate", {
                    path: p.doc.path,
                    marks: p.doc.marks,
                  })
                ) {
                  p.doc.marks = {};
                  paint();
                  p.changed();
                  p.notify("PDF copy saved");
                }
              }}
            >
              Save copy
            </button>
          </>
        )}
        <button aria-label="Zoom out" onClick={() => p.zoom(-0.1)}>
          −
        </button>
        <button title="Reset zoom" onClick={() => p.zoom(0)}>
          {Math.round(p.zoomLevel * 100)}%
        </button>
        <button aria-label="Zoom in" onClick={() => p.zoom(0.1)}>
          +
        </button>
      </div>
      <div class="media-scroll">
        <div class="sheet" style={{ width: 100 * p.zoomLevel + "%" }}>
          <canvas ref={canvas} aria-label={p.doc.name} />
          {p.doc.kind === "Pdf" && (
            <canvas
              class="marks"
              ref={overlay}
              onPointerDown={(e) => {
                overlay.setPointerCapture(e.pointerId);
                const at = coords(e);
                if (tool() === "Note") {
                  const text = prompt("Note");
                  if (text) add({ Note: { at, text } });
                } else
                  draft =
                    tool() === "Ink"
                      ? { Ink: [at] }
                      : { Highlight: { start: at, end: at } };
              }}
              onPointerMove={(e) => {
                if (!draft) return;
                if (draft.Ink) draft.Ink.push(coords(e));
                else draft.Highlight.end = coords(e);
                paint();
              }}
              onPointerUp={() => add(draft)}
              onPointerCancel={() => {
                draft = null;
                paint();
              }}
            />
          )}
        </div>
      </div>
    </div>
  );
}
export function Grid(p) {
  const [order, setOrder] = createSignal(null);
  const rows = () =>
    order()?.data === p.doc.rows
      ? order().indices.map((i) => p.doc.rows[i])
      : p.doc.rows;
  const sort = (c) => {
    const direction =
      order()?.column === c && order().direction === "ascending"
        ? "descending"
        : "ascending";
    setOrder({
      data: p.doc.rows,
      column: c,
      direction,
      indices: sortOrder(p.doc.rows, c, direction),
    });
  };
  return (
    <section class="media">
      <div class="bar">
        <PageControls doc={p.doc} page={p.page} />
        {p.doc.rows.length} of {p.doc.dimensions[0]} rows ·{" "}
        {p.doc.rows[0]?.length || 0} of {p.doc.dimensions[1]} columns
      </div>
      <div class="media-scroll">
        <button onClick={() => setOrder(null)}>Original order</button>
        <table>
          <thead>
            <tr>
              <th>#</th>
              <For each={p.doc.rows[0] || []}>
                {(_, i) => (
                  <th
                    aria-sort={
                      order()?.data === p.doc.rows && order()?.column === i()
                        ? order().direction
                        : "none"
                    }
                  >
                    <button onClick={() => sort(i())}>
                      {columnLabel(i())}
                      {order()?.data === p.doc.rows && order()?.column === i()
                        ? order().direction === "ascending"
                          ? " ↓"
                          : " ↑"
                        : ""}
                    </button>
                  </th>
                )}
              </For>
            </tr>
          </thead>
          <tbody>
            <For each={rows()}>
              {(row, i) => (
                <tr>
                  <th>
                    {(order()?.data === p.doc.rows
                      ? order().indices[i()]
                      : i()) + 1}
                  </th>
                  <For each={row}>{(cell) => <td>{cell}</td>}</For>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </div>
    </section>
  );
}

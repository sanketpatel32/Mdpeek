import { call } from "./bridge.js";
import { element } from "./tools.js";
export async function editTable(text, index, apply) {
  const rows = await call("table", { text, index });
  let sortColumn = 0;
  const order = element("select", null, { ariaLabel: "Sort by column" });

  order.onchange = () => (sortColumn = Number(order.value));
  function sort(sign) {
    rows.splice(
      1,
      rows.length - 1,
      ...rows.slice(1).sort(
        (a, b) =>
          sign *
          a[sortColumn].localeCompare(b[sortColumn], undefined, {
            numeric: true,
          }),
      ),
    );
  }
  const widths = [];
  const modal = document.createElement("dialog"),
    form = document.createElement("form");
  form.className = "table-editor";
  const table = document.createElement("table");
  function draw() {
    table.replaceChildren();
    order.replaceChildren(
      ...rows[0].map((title, i) =>
        element("option", title || "Column " + (i + 1), { value: String(i) }),
      ),
    );
    order.value = String(sortColumn);
    rows.forEach((row) => {
      const tr = table.insertRow();
      row.forEach((value, c) => {
        const input = document.createElement("input");
        input.value = value;
        input.ariaLabel = "Row " + (tr.rowIndex + 1) + ", column " + (c + 1);
        input.oninput = () => (row[c] = input.value);
        input.onpaste = (e) => {
          const pasted = e.clipboardData.getData("text/plain");
          if (!pasted.includes("\t")) return;
          e.preventDefault();
          const grid = pasted
            .replace(/\r?\n$/, "")
            .split(/\r?\n/)
            .map((line) => line.split("\t"));
          const width = Math.max(
            rows[0].length,
            ...grid.map((row) => c + row.length),
          );
          while (rows.length < tr.rowIndex + grid.length) rows.push([]);
          for (const r of rows) while (r.length < width) r.push("");
          grid.forEach((r, i) =>
            r.forEach((v, j) => (rows[tr.rowIndex + i][c + j] = v)),
          );
          draw();
        };
        const cell = tr.insertCell();
        if (widths[c]) input.style.width = widths[c] + "px";
        cell.append(input);
        if (!tr.rowIndex) {
          const range = element("input", null, {
            type: "range",
            min: 90,
            max: 420,
            value: widths[c] || 170,
            ariaLabel: "Width of column " + (c + 1),
          });
          range.style.cssText = "display:block;width:80px;min-width:0";
          range.oninput = () => {
            widths[c] = Number(range.value);
            for (const r of table.rows)
              r.cells[c].firstChild.style.width = range.value + "px";
          };
          cell.append(range);
        }
      });
    });
  }
  draw();
  form.append(table, order);
  for (const [label, fn] of [
    ["Sort ↑", () => sort(1)],
    ["Sort ↓", () => sort(-1)],
    ["Add row", () => rows.push(rows[0].map(() => ""))],
    ["Add column", () => rows.forEach((r) => r.push(""))],
    ["Cancel", () => modal.close()],
    [
      "Apply",
      async () => {
        const value = await call("table", { text, index, rows });
        apply(value);
        modal.close();
      },
    ],
  ]) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    b.onclick = () => {
      fn();
      draw();
    };
    form.append(b);
  }
  form.onsubmit = (e) => e.preventDefault();
  modal.onclose = () => modal.remove();
  modal.setAttribute("aria-label", "Edit table");
  modal.append(form);
  document.querySelector("main").append(modal);
  modal.showModal();
}

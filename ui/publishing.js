import { preview } from "./document.jsx";
import { tool, button, element } from "./tools.js";
import { call } from "./bridge.js";

export function printPreview(doc, prefs, save) {
  const modal = tool("Print preview");
  modal.classList.add("print-preview");
  const preset = element("select", null, { ariaLabel: "Print theme" });
  for (const name of ["Standard", "Book", "Compact"])
    preset.append(element("option", name));
  preset.value = prefs.printTheme || "Standard";
  const breaks = element("input", null, {
    type: "checkbox",
    checked: !!prefs.pageBreaks,
  });
  const label = element("label", " Start chapters on new pages");
  label.prepend(breaks);
  const paper = element("article", null, { className: "prose paper" });
  const controls = element("div", null, { className: "tool-actions" });
  controls.append(
    preset,
    label,
    button("Save preset", () => {
      prefs.printTheme = preset.value;
      prefs.pageBreaks = breaks.checked;
      save();
      status.textContent = "Preset saved.";
    }),
    button("Print", () => window.print()),
    button("Export HTML", async () => {
      const saved = await call("export", {
        name: doc.name,
        text: doc.text,
        format: "html",
        theme: preset.value,
        pageBreaks: breaks.checked,
      });
      if (saved) status.textContent = "HTML saved.";
    }),
  );
  const status = element("p", "Use Print for a PDF with the selected theme.", {
    role: "status",
  });
  function render() {
    paper.dataset.theme = preset.value;
    paper.classList.toggle("chapters", breaks.checked);
  }
  paper.innerHTML = preview(doc.text);
  controls.onchange = render;
  render();
  modal.append(controls, status, paper);
  modal.showModal();
}

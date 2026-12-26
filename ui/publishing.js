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
  const name = element("input", null, {
    ariaLabel: "Preset name",
    placeholder: "Preset name",
    maxLength: 60,
  });
  const size = element("input", null, {
    type: "number",
    min: 10,
    max: 32,
    ariaLabel: "Font size",
    value: 16,
  });
  const ink = element("input", null, {
    type: "color",
    ariaLabel: "Heading color",
    value: "#243856",
  });
  const saved = element("select", null, { ariaLabel: "Saved presets" });
  const presets = (prefs.printPresets ??= []);
  function pick(value) {
    saved.replaceChildren(
      element("option", "Custom", { value: "" }),
      ...presets.map((p) => element("option", p.name)),
    );
    const p = presets.find((p) => p.name === value);
    saved.value = name.value = p?.name || "";
    preset.value = p?.theme || prefs.printTheme || "Standard";
    breaks.checked = p?.breaks ?? !!prefs.pageBreaks;
    size.value = p?.size || { Book: 18, Compact: 13 }[preset.value] || 16;
    ink.value = p?.ink || "#243856";
  }
  pick(prefs.lastPreset);
  saved.onchange = () => pick(saved.value);
  preset.onchange = () =>
    (size.value = { Book: 18, Compact: 13 }[preset.value] || 16);
  const manage = element("div", null, { className: "tool-actions" });
  manage.append(
    saved,
    name,
    button("Delete preset", () => {
      const i = presets.findIndex((p) => p.name === saved.value);
      if (i < 0) return;
      presets.splice(i, 1);
      prefs.lastPreset = "";
      save();
      pick("");
      render();
      status.textContent = "Preset removed.";
    }),
  );
  manage.onchange = render;
  controls.append(
    preset,
    element("span", "Size"),
    size,
    element("span", "Headings"),
    ink,
    label,
    button("Save preset", () => {
      const key = name.value.trim();
      if (!key || !size.reportValidity()) {
        status.textContent = "Enter a preset name and size.";
        return;
      }
      const p = {
        name: key,
        theme: preset.value,
        breaks: breaks.checked,
        size: Number(size.value),
        ink: ink.value,
      };
      const i = presets.findIndex((x) => x.name === key);
      if (i >= 0) presets[i] = p;
      else presets.push(p);
      prefs.lastPreset = key;
      pick(key);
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
        fontSize: Number(size.value),
        headingColor: ink.value,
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
    paper.style.fontSize =
      Math.min(32, Math.max(10, Number(size.value))) + "px";
    paper.style.setProperty("--headings", ink.value);
    paper.classList.toggle("chapters", breaks.checked);
  }
  paper.innerHTML = preview(doc.text);
  controls.oninput = controls.onchange = render;
  render();
  modal.append(manage, controls, status, paper);
  modal.showModal();
}

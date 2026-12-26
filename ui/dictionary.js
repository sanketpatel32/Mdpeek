import { tool, button, element, review } from "./tools.js";

export function dictionary(doc, prefs, store, apply) {
  const modal = tool("Personal dictionary");
  const content = doc.text;
  const language = prefs.language || navigator.language;
  const lower = (word) => word.toLocaleLowerCase(language);
  const words = new Set(prefs.words?.[language] || []);
  const key = element("input", null, {
    placeholder: "Word to remember",
    ariaLabel: "Word to remember",
  });
  const notes = element(
    "p",
    "Use your own list alongside system spell checking. Load a UTF-8 text file with one word per line for this review. The file stays local.",
  );
  const status = element("p", "", { role: "status" });
  const results = element("div", null, { className: "matches" });
  const file = element("input", null, {
    type: "file",
    accept: ".txt",
    ariaLabel: "Local word list",
  });
  let lexicon;
  function remember() {
    prefs.words ??= {};
    prefs.words[language] = Array.from(words);
    store();
    render();
  }
  function render() {
    results.replaceChildren();
    status.textContent = language + " · " + words.size + " personal words";
    if (!lexicon) {
      for (const word of words)
        results.append(
          button(word + " · Remove", () => {
            words.delete(word);
            remember();
          }),
        );
      return;
    }
    const unknown = [
      ...new Set(
        (content.match(/\p{L}[\p{L}\p{M}'’-]*/gu) || []).filter(
          (word) => !words.has(lower(word)) && !lexicon.has(lower(word)),
        ),
      ),
    ];
    status.textContent += " · " + unknown.length + " unknown words";
    const groups = new Map();
    for (const candidate of lexicon) {
      const k = candidate[0] + candidate.length;
      if (!groups.has(k)) groups.set(k, []);
      groups.get(k).push(candidate);
    }
    for (const word of unknown.slice(0, 100)) {
      const row = element("div", null, { className: "tool-actions" });
      row.append(
        element("span", word),
        button("Remember", () => {
          words.add(lower(word));
          remember();
        }),
      );
      const first = lower(word)[0];
      const options = [word.length, word.length + 1, word.length - 1].flatMap(
        (length) => groups.get(first + length) || [],
      );
      for (const suggestion of options
        .filter((other) => near(lower(word), other))
        .slice(0, 2)) {
        row.append(
          button(suggestion, () => {
            const next = content.replace(/\p{L}[\p{L}\p{M}'’-]*/gu, (value) =>
              value === word ? suggestion : value,
            );
            review(content, next, "Replace " + word, "Replace all", () => {
              modal.close();
              apply(content, next);
            });
          }),
        );
      }
      results.append(row);
    }
  }
  file.onchange = async () => {
    const input = file.files[0];
    if (!input) return;
    if (input.size > 2 * 1024 * 1024) {
      status.textContent = "Choose a file under 2 MiB.";
      return;
    }
    lexicon = new Set(
      (await input.text())
        .split(/\r?\n/)
        .map((word) => lower(word.trim()))
        .filter(Boolean),
    );
    render();
  };
  modal.append(
    notes,
    file,
    key,
    button("Remember word", () => {
      if (key.value.trim()) {
        words.add(lower(key.value.trim()));
        key.value = "";
        remember();
      }
    }),
    status,
    results,
  );
  render();
  modal.showModal();
}
function near(a, b) {
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  if (a.length === b.length) return a.slice(i + 1) === b.slice(i + 1);
  return a.length > b.length
    ? a.slice(i + 1) === b.slice(i)
    : a.slice(i) === b.slice(i + 1);
}

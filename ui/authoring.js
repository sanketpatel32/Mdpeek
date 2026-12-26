import { tool, button, element, review } from "./tools.js";
import { call } from "./bridge.js";
import DOMPurify from "dompurify";

export function assist(selection, apply) {
  const modal = tool("Revise selection");
  const endpoint = element("input", null, {
    type: "url",
    ariaLabel: "Chat completions URL",
    value: "http://127.0.0.1:1234/v1/chat/completions",
  });
  const model = element("input", null, {
    ariaLabel: "Model",
    placeholder: "Model name",
  });
  const key = element("input", null, {
    type: "password",
    autocomplete: "off",
    placeholder: "Optional API key · used once",
    ariaLabel: "API key",
  });
  const instruction = element("textarea", null, {
    rows: 3,
    ariaLabel: "Instruction",
    placeholder: "How should the text change?",
  });
  const status = element(
    "p",
    "Only the instruction and selection below will be sent to this endpoint. Use a local model or an HTTPS chat completions service.",
    { role: "status" },
  );
  const send = button("Send selection", async () => {
    if (
      !model.value.trim() ||
      !instruction.value.trim() ||
      !endpoint.reportValidity()
    ) {
      status.textContent = "Enter an endpoint, model and instruction.";
      return;
    }
    send.disabled = true;
    const data = {
      text: selection,
      prompt: instruction.value,
      model: model.value,
      endpoint: endpoint.value,
      key: key.value,
    };
    key.value = "";
    status.textContent = "Waiting for a response…";
    try {
      const result = await call("assist", data);
      if (!modal.open) return;
      modal.close();
      review(selection, result, "Proposed revision", "Replace selection", () =>
        apply(result),
      );
    } catch (e) {
      status.textContent = e.message;
      send.disabled = false;
    }
  });
  modal.append(
    endpoint,
    model,
    key,
    instruction,
    element("pre", selection),
    status,
    send,
  );
  modal.showModal();
}

export function manageExtensions(prefs, save) {
  const modal = tool("Text extensions");
  const list = element("div");
  const form = element("textarea", null, {
    ariaLabel: "Extension JSON",
    rows: 6,
    value: JSON.stringify(
      {
        name: "Highlight selection",
        permission: "edit-selection",
        before: "==",
        after: "==",
      },
      null,
      2,
    ),
  });
  const status = element(
    "p",
    "These commands only wrap selected text. No scripts, file access or network requests.",
    { role: "status" },
  );
  function draw() {
    list.replaceChildren();
    for (const ext of prefs.extensions || []) {
      const row = element("div", null, { className: "tool-actions" });
      row.append(
        element("span", ext.name),
        button("Remove", () => {
          prefs.extensions = prefs.extensions.filter((x) => x !== ext);
          save();
          draw();
        }),
      );
      list.append(row);
    }
  }
  const install = button("Allow selection edits", () => {
    try {
      const { name, permission, before, after } = JSON.parse(form.value);
      if (
        permission !== "edit-selection" ||
        ![name, before, after].every(
          (x) => typeof x === "string" && x.length <= 1024,
        ) ||
        !name.trim() ||
        (!before && !after)
      )
        throw Error(
          "Provide a name, edit-selection permission and text before or after.",
        );
      prefs.extensions ??= [];
      if (prefs.extensions.some((x) => x.name === name))
        throw Error("Name already in use.");
      prefs.extensions.push({ name, before, after });
      save();
      draw();
      status.textContent = "Added to Commands.";
    } catch (e) {
      status.textContent = e.message;
    }
  });
  draw();
  modal.append(status, list, form, install);
  modal.showModal();
}

export function arrangeBlocks(text, apply) {
  const modal = tool("Arrange paragraphs");
  const blocks = [];
  let block = [],
    fence = "";
  for (const line of text.split("\n")) {
    const marker = line.match(/^ {0,3}(\x60{3,}|~{3,})/)?.[1];
    if (marker && !fence) fence = marker;
    else if (marker?.startsWith(fence) && fence) fence = "";
    if (!line.trim() && !fence && block.some((x) => x.trim())) {
      blocks.push(block.join("\n"));
      block = [];
    } else block.push(line);
  }
  if (block.length) blocks.push(block.join("\n"));
  const list = element("div", null, { className: "blocks" });
  let dragged = -1;
  function move(from, to) {
    if (from < 0 || to < 0 || to >= blocks.length || from === to) return;
    blocks.splice(to, 0, ...blocks.splice(from, 1));
    draw();
    list.children[to].focus();
  }
  function draw() {
    list.replaceChildren();
    blocks.forEach((value, i) => {
      const row = element("div", null, {
        className: "tool-actions",
        draggable: true,
        tabIndex: 0,
      });
      row.append(
        element("span", "⠿  " + (value.trim().slice(0, 100) || "Blank line")),
        button("Up", () => move(i, i - 1)),
        button("Down", () => move(i, i + 1)),
      );
      row.ondragstart = (e) => {
        dragged = i;
        e.dataTransfer.setData("text/plain", String(i));
      };
      row.ondragover = (e) => e.preventDefault();
      row.ondrop = (e) => {
        e.preventDefault();
        move(dragged, i);
        dragged = -1;
      };
      row.ondragend = () => (dragged = -1);
      list.append(row);
    });
  }
  draw();
  modal.append(
    element(
      "p",
      "Drag a block or use Up and Down. Review your changes before applying.",
    ),
    list,
    button("Review order", () =>
      review(text, blocks.join("\n\n"), "Review order", "Apply", () => {
        modal.close();
        apply(blocks.join("\n\n"));
      }),
    ),
  );
  modal.showModal();
}

export function htmlMarkdown(html) {
  const root = DOMPurify.sanitize(html, {
    RETURN_DOM_FRAGMENT: true,
    ALLOWED_TAGS: [
      "a",
      "p",
      "br",
      "strong",
      "b",
      "em",
      "i",
      "ul",
      "ol",
      "li",
      "h1",
      "h2",
      "h3",
      "h4",
      "h5",
      "h6",
      "code",
      "blockquote",
      "pre",
    ],
    ALLOWED_ATTR: ["href"],
  });
  if (
    !root.querySelector("a,b,strong,em,i,li,h1,h2,h3,h4,h5,h6,blockquote,pre")
  )
    return;
  function convert(node) {
    if (node.nodeType === 3) return node.textContent;
    const value = Array.from(node.childNodes, convert).join("");
    const tag = node.localName;
    if (/^h[1-6]$/.test(tag))
      return "#".repeat(Number(tag[1])) + " " + value + "\n\n";
    switch (tag) {
      case "strong":
      case "b":
        return "**" + value + "**";
      case "em":
      case "i":
        return "_" + value + "_";
      case "br":
        return "\n";
      case "p":
      case "ul":
      case "ol":
        return value + "\n\n";
      case "li":
        return (
          (node.parentNode.localName === "ol" ? "1. " : "- ") + value + "\n"
        );
      case "blockquote":
        return "> " + value + "\n\n";
      case "pre":
        return "\x60\x60\x60\n" + node.textContent + "\n\x60\x60\x60\n\n";
      case "code":
        return "\x60" + value + "\x60";
      case "a": {
        const href = node.getAttribute("href");
        return href && /^https?:\/\//i.test(href)
          ? "[" + value + "](" + href.replaceAll(")", "%29") + ")"
          : value;
      }
      default:
        return value;
    }
  }
  return convert(root).trim();
}

export function attachImage(file, apply) {
  const modal = tool("Insert image");
  const width = element("input", null, {
    type: "number",
    min: 1,
    max: 4096,
    ariaLabel: "Width in pixels",
  });
  const alt = element("input", null, {
    value: file.name.replace(/\.[^.]+$/, ""),
    ariaLabel: "Image description",
  });
  const status = element("p", "Preparing image…", { role: "status" });
  const image = element("img", null, { alt: "Image preview" });
  const url = URL.createObjectURL(file);
  modal.onclose = () => URL.revokeObjectURL(url);
  image.onerror = () => (status.textContent = "This image could not be read.");
  image.onload = () => {
    width.value = Math.min(image.naturalWidth, 1280);
    status.textContent =
      "Choose a description and width in pixels. A resized copy will be embedded in the note.";
    insert.disabled = false;
  };
  const insert = button("Embed image", () => {
    if (!width.value || !width.reportValidity()) return;
    const canvas = document.createElement("canvas");
    canvas.width = Number(width.value);
    canvas.height = Math.max(
      1,
      Math.round((canvas.width * image.naturalHeight) / image.naturalWidth),
    );
    if (canvas.height > 4096) {
      status.textContent = "Choose a smaller width.";
      return;
    }
    canvas.getContext("2d").drawImage(image, 0, 0, canvas.width, canvas.height);
    const uri = canvas.toDataURL("image/png");
    if (uri.length > 4 * 1024 * 1024) {
      status.textContent =
        "Choose a smaller width to keep the image below 4 MiB.";
      return;
    }
    modal.close();
    apply("![" + alt.value.replace(/[[\]]/g, "") + "](" + uri + ")");
  });
  insert.disabled = true;
  image.src = url;
  modal.append(image, status, alt, width, insert);
  modal.showModal();
}

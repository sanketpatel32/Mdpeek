export function decision(title, detail, choices, columns, field) {
  return new Promise((resolve) => {
    const modal = document.createElement("dialog");
    modal.className = "decision";
    const h = document.createElement("h2"),
      p = document.createElement("p"),
      footer = document.createElement("footer");
    h.textContent = title;
    modal.setAttribute("aria-label", title);
    p.id = "decision-detail";
    modal.setAttribute("aria-describedby", p.id);
    p.textContent = detail;
    modal.append(h, p);
    if (columns) {
      modal.classList.add("compare");
      const panes = document.createElement("div");
      for (const [label, value] of columns) {
        const pane = document.createElement("section"),
          heading = document.createElement("strong"),
          body = document.createElement("pre");
        heading.textContent = label;
        body.textContent = value;
        pane.append(heading, body);
        panes.append(pane);
      }
      modal.append(panes);
    }
    for (const [id, label] of [["cancel", "Cancel"], ...choices]) {
      const b = document.createElement("button");
      b.textContent = label;
      b.onclick = () => modal.close(id);
      footer.append(b);
    }
    if (field) {
      const input = document.createElement("input");
      input.setAttribute("aria-label", field.label);
      input.value = field.value || "";
      input.placeholder = field.label;
      input.autofocus = true;
      if (field.numeric) input.inputMode = "numeric";
      const issue = document.createElement("small");
      issue.setAttribute("role", "status");
      issue.id = "decision-error";
      input.setAttribute("aria-describedby", "decision-detail decision-error");
      const submit = footer.lastElementChild;
      const validate = () => {
        const value = input.value.trim();
        const error = value ? field.validate?.(value) : "";
        issue.textContent = error || "";
        input.setAttribute("aria-invalid", String(!!error));
        submit.disabled = !value || !!error;
      };
      input.oninput = validate;
      input.onkeydown = (e) => {
        if (e.key === "Enter" && !e.isComposing) {
          e.preventDefault();
          submit.click();
        }
      };
      submit.onclick = () => modal.close("accept");
      validate();
      modal.append(input, issue);
    }
    modal.append(footer);
    document.querySelector("main").append(modal);
    modal.onclose = () => {
      modal.remove();
      resolve(
        field
          ? modal.returnValue === "accept"
            ? modal.querySelector("input").value.trim()
            : null
          : modal.returnValue,
      );
    };
    modal.showModal();
    if (field) modal.querySelector("input").select();
  });
}

export function ask(title, detail, action, field) {
  return decision(title, detail, [["accept", action]], null, field);
}

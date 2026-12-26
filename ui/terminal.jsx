import { load } from "./store.js";
import { terminalTools, applyProfile } from "./viewer-tools.js";
const toolsById = new Map();
export function openTerminalTools(id) {
  toolsById.get(id)?.();
}
import { onCleanup, createSignal } from "solid-js";
import { surface } from "./gpu";
import { call } from "./bridge";
const panes = new Map();
window.frame = (id, f) => panes.get(id)?.(f);
const sequences = {
  Enter: "\r",
  Backspace: "\x7f",
  Escape: "\x1b",
  Tab: "\t",
  ArrowUp: "\x1b[A",
  ArrowDown: "\x1b[B",
  ArrowLeft: "\x1b[D",
  ArrowRight: "\x1b[C",
  Home: "\x1b[H",
  End: "\x1b[F",
  PageUp: "\x1b[5~",
  PageDown: "\x1b[6~",
  Delete: "\x1b[3~",
  Insert: "\x1b[2~",
  F1: "\x1bOP",
  F2: "\x1bOQ",
  F3: "\x1bOR",
  F4: "\x1bOS",
  F5: "\x1b[15~",
  F6: "\x1b[17~",
  F7: "\x1b[18~",
  F8: "\x1b[19~",
  F9: "\x1b[20~",
  F10: "\x1b[21~",
  F11: "\x1b[23~",
  F12: "\x1b[24~",
};
export function Terminal(props) {
  const id = props.id;
  const [status, setStatus] = createSignal("Starting shell…");
  let el,
    canvas,
    input,
    observer,
    renderer,
    current,
    first,
    started = false,
    disposed = false;
  const send = (action, args = {}) =>
    call("shell", { shell: id, action, ...args }).catch((e) =>
      setStatus(e.message),
    );
  function fit() {
    if (!el.clientWidth || !el.clientHeight) return;
    const cols = Math.max(2, Math.floor(el.clientWidth / 8)),
      rows = Math.max(1, Math.floor(el.clientHeight / 18));
    canvas.width = el.clientWidth * 2;
    canvas.height = el.clientHeight * 2;
    if (!started) {
      started = true;
      send("open", {
        clean: load("shell-profile", "default") === "clean",
        cols,
        rows,
        cwd: props.cwd,
        path: props.path,
        root: props.root,
      });
      input.focus();
    } else send("resize", { cols, rows });
    if (current) renderer?.terminal(current);
  }
  queueMicrotask(async () => {
    if (disposed) return;
    applyProfile();
    toolsById.set(id, () =>
      terminalTools(
        current,
        (text) => {
          input.focus();
          send("paste", { text });
        },
        () => send("output"),
      ),
    );
    panes.set(id, (f) => {
      current = f;
      props.onDirectory(id, f.cwd);
      setStatus(f.exited ? "Shell exited" : "");
      renderer?.terminal(f);
      input.style.left = (f.cursor?.[0] || 0) * 8 + "px";
      input.style.top = (f.cursor?.[1] || 0) * 18 + "px";
    });
    observer = new ResizeObserver(fit);
    observer.observe(el);
    renderer = await surface(canvas);
    if (disposed) renderer.release();
    else if (current) renderer.terminal(current);
  });
  onCleanup(() => {
    disposed = true;
    observer?.disconnect();
    panes.delete(id);
    toolsById.delete(id);
    renderer?.release();
    if (started) send("close");
  });
  async function keys(e) {
    if (e.isComposing || e.key === "Dead") return;
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "f") {
      e.preventDefault();
      openTerminalTools(id);
      return;
    }
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "c") {
      e.preventDefault();
      const text = await send("copy");
      if (text) await navigator.clipboard.writeText(text);
      return;
    }
    if (
      (e.ctrlKey || e.metaKey) &&
      e.key.toLowerCase() === "v" &&
      (e.shiftKey || e.metaKey)
    ) {
      e.preventDefault();
      try {
        await send("paste", { text: await navigator.clipboard.readText() });
      } catch {
        setStatus("Paste blocked by the system");
      }
      return;
    }
    let text = sequences[e.key];
    if (e.key === "Tab" && e.shiftKey) text = "\x1b[Z";
    if (e.ctrlKey && e.key.length === 1 && !e.altKey)
      text = String.fromCharCode(e.key.toUpperCase().charCodeAt(0) & 31);
    if (e.altKey && !e.ctrlKey && e.key.length === 1) text = "\x1b" + e.key;
    if (!text) return;
    e.preventDefault();
    const cursor = /^\x1b\[[ABCDHF]$/.test(text);
    const mod =
      1 + Number(e.shiftKey) + 2 * Number(e.altKey) + 4 * Number(e.ctrlKey);
    if (cursor && mod > 1) text = "\x1b[1;" + mod + text.at(-1);
    send("keys", { text, cursor: cursor && mod === 1 });
  }
  const pos = (e) => [
    Math.max(0, Math.floor(e.offsetX / 8)),
    Math.max(0, Math.floor(e.offsetY / 18)),
  ];
  return (
    <div
      class="terminal"
      ref={el}
      onWheel={(e) => {
        e.preventDefault();
        send("scroll", { lines: Math.sign(e.deltaY) * 3 });
      }}
    >
      <canvas
        ref={canvas}
        aria-label="Terminal output"
        onPointerDown={(e) => {
          input.focus();
          first = pos(e);
          canvas.setPointerCapture(e.pointerId);
        }}
        onPointerMove={(e) => {
          if (first && e.buttons === 1) send("select", { a: first, b: pos(e) });
        }}
        onPointerUp={() => (first = null)}
      />
      <textarea
        aria-label="Terminal input"
        ref={input}
        spellcheck={false}
        onKeyDown={keys}
        onInput={(e) => {
          if (!e.isComposing && input.value) {
            send("keys", { text: input.value });
            input.value = "";
          }
        }}
        onPaste={(e) => {
          e.preventDefault();
          send("paste", { text: e.clipboardData.getData("text/plain") });
        }}
      />
      {status() && <small>{status()}</small>}
    </div>
  );
}

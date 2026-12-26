import { createEffect, onCleanup } from "solid-js";
import { highlightSelectionMatches } from "@codemirror/search";
import { EditorState } from "@codemirror/state";
import {
  EditorView,
  drawSelection,
  keymap,
  lineNumbers,
} from "@codemirror/view";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { markdown } from "@codemirror/lang-markdown";
import {
  syntaxHighlighting,
  defaultHighlightStyle,
} from "@codemirror/language";
import { vim, Vim } from "@replit/codemirror-vim";

const writers = new WeakMap();
Vim.defineEx("write", "w", (cm) => writers.get(cm.cm6)?.());
export function Advanced(p) {
  let host,
    view,
    owner,
    last,
    external = false;
  const adapter = {
    get isConnected() {
      return !!view?.dom.isConnected;
    },
    get value() {
      return owner.text;
    },
    get selectionStart() {
      return view.state.selection.main.from;
    },
    get selectionEnd() {
      return view.state.selection.main.to;
    },
    get scrollTop() {
      return view.scrollDOM.scrollTop;
    },
    set scrollTop(value) {
      view.scrollDOM.scrollTop = value;
    },
    focus() {
      view.focus();
    },
    setSelectionRange(a, b) {
      const limit = view.state.doc.length;
      view.dispatch({
        selection: { anchor: Math.min(a, limit), head: Math.min(b, limit) },
        scrollIntoView: true,
      });
    },
  };
  createEffect(
    () => [p.doc, p.text, p.vim, p.wrap, p.numbers, p.live, p.spell, p.lang],
    ([doc, text, ...options]) => {
      const [modal, wrap, numbers, live, spell, lang] = options;
      if (owner !== doc || options.some((x, i) => x !== last?.[i])) {
        const focused = view?.hasFocus;
        view?.destroy();
        owner = doc;
        last = options;
        view = new EditorView({
          parent: host,
          state: EditorState.create({
            doc: text,
            selection: { anchor: Math.min(doc.cursor || 0, text.length) },
            extensions: [
              modal ? vim({ status: true }) : [],
              history(),
              drawSelection(),
              highlightSelectionMatches(),
              keymap.of([...defaultKeymap, ...historyKeymap]),
              numbers ? lineNumbers() : [],
              wrap ? EditorView.lineWrapping : [],
              live && doc.kind === "Markdown"
                ? [markdown(), syntaxHighlighting(defaultHighlightStyle)]
                : [],
              EditorView.contentAttributes.of({
                "aria-label": "Source",
                spellcheck: String(!!spell),
                lang,
              }),
              EditorView.updateListener.of((u) => {
                if (external || owner !== doc) return;
                if (u.docChanged) p.edit(u.state.doc.toString(), doc);
                if (u.selectionSet || u.docChanged) {
                  const at = u.state.selection.main.head,
                    line = u.state.doc.lineAt(at);
                  doc.cursor = at;
                  p.position(line.number + ":" + (at - line.from + 1));
                }
              }),
            ],
          }),
        });
        writers.set(view, () => p.save(false, doc));
        p.register(adapter);
        if (focused) view.focus();
      } else if (view.state.doc.toString() !== text) {
        external = true;
        try {
          view.dispatch({
            changes: { from: 0, to: view.state.doc.length, insert: text },
          });
        } finally {
          external = false;
        }
      }
    },
  );
  onCleanup(() => {
    view?.destroy();
  });
  return <div class="advanced" ref={host} />;
}

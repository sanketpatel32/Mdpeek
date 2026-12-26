import { createEffect, onCleanup } from "solid-js";

// Mirrors source characters exactly, so the native textarea owns selection,
// spell checking, input methods and the undo stack.
export function LiveSource(p) {
  let mirror;
  let observer;
  onCleanup(() => observer?.disconnect());
  createEffect(
    () => [p.text, p.wrap],
    ([text, wrap]) => {
      const el = mirror.nextElementSibling;
      const fragment = document.createDocumentFragment();
      const pattern =
        /^#{1,6} .+$|\*\*[^*\n]+\*\*|_[^_\n]+_|\x60[^\x60\n]+\x60|~~[^~\n]+~~|\[[^\]\n]+\]\([^)]+\)|^>\s.*$/gm;
      let cursor = 0;
      for (const match of text.matchAll(pattern)) {
        fragment.append(text.slice(cursor, match.index));
        const token = document.createElement("span");
        token.className = {
          "#": "heading",
          "*": "bold",
          _: "italic",
          "\x60": "inline-code",
          "~": "strike",
          "[": "link",
          ">": "quote",
        }[match[0][0]];
        token.textContent = match[0];
        fragment.append(token);
        cursor = match.index + match[0].length;
      }
      fragment.append(text.slice(cursor) + "\n");
      mirror.replaceChildren(fragment);
      mirror.style.whiteSpace = wrap ? "pre-wrap" : "pre";
      function sync() {
        mirror.style.width = el.clientWidth + "px";
        mirror.style.left = el.offsetLeft + "px";
        mirror.scrollTop = el.scrollTop;
        mirror.scrollLeft = el.scrollLeft;
      }
      observer?.disconnect();
      observer = new ResizeObserver(sync);
      observer.observe(el);
      sync();
    },
  );
  return <pre class="live-source" aria-hidden="true" ref={mirror} />;
}

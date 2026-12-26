import { TreeFragment } from "@lezer/common";
import { parser, GFM } from "@lezer/markdown";

const md = parser.configure(GFM);
export function segments(text, prev) {
  // Reference definitions and raw HTML can change rendering outside a single block.
  if (
    text.length < 64000 ||
    /^ {0,3}\[[^\]\n]+\]:|^ {0,3}<(?:[a-z]|!)/im.test(text)
  )
    return { text, blocks: [text] };
  let fragments = [];
  if (prev?.tree) {
    const old = prev.text,
      limit = Math.min(text.length, old.length);
    let from = 0,
      tail = 0;
    while (from < limit && old[from] === text[from]) from++;
    while (
      tail < limit - from &&
      old[old.length - tail - 1] === text[text.length - tail - 1]
    )
      tail++;
    fragments = TreeFragment.applyChanges(TreeFragment.addTree(prev.tree), [
      {
        fromA: from,
        fromB: from,
        toA: old.length - tail,
        toB: text.length - tail,
      },
    ]);
  }
  const tree = md.parse(text, fragments);
  const blocks = [];
  let start = 0;
  for (let node = tree.topNode.firstChild; node; node = node.nextSibling) {
    if (
      node.from - start > 4096 &&
      text.slice(node.from - 2, node.from) === "\n\n"
    ) {
      blocks.push(text.slice(start, node.from));
      start = node.from;
    }
  }
  blocks.push(text.slice(start));
  return { text, tree, blocks };
}

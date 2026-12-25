const pending = new Map();
let serial = 0;
window.reply = ({ id, data, error }) => {
  const p = pending.get(id);
  if (!p) return;
  pending.delete(id);
  if (error) p.reject(new Error(error));
  else p.resolve(data);
};
export function call(op, args = {}) {
  return new Promise((resolve, reject) => {
    if (!window.ipc)
      return reject(
        new Error(
          "Open MDpeek on your desktop to use native files and shells.",
        ),
      );
    const id = ++serial;
    pending.set(id, { resolve, reject });
    window.ipc.postMessage(JSON.stringify({ ...args, id, op }));
  });
}

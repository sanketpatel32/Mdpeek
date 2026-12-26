// Each document owns its record. A second window never clears another window's drafts.
let db;
function database() {
  return (db ??= new Promise((resolve, reject) => {
    const request = indexedDB.open("mdpeek-drafts", 1);
    request.onupgradeneeded = () =>
      request.result.createObjectStore("drafts", { keyPath: "id" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  }));
}
async function transaction(mode, run) {
  const conn = await database();
  return new Promise((resolve, reject) => {
    const tx = conn.transaction("drafts", mode);
    const result = run(tx.objectStore("drafts"));
    tx.oncomplete = () => resolve(result?.result);
    tx.onabort = () => reject(tx.error);
  });
}
export const drafts = () => transaction("readonly", (store) => store.getAll());
export const forget = (id) =>
  transaction("readwrite", (store) => store.delete(id));
export function checkpoint(doc) {
  if (doc.text === doc.saved)
    return doc.draftId ? forget(doc.draftId) : Promise.resolve();
  doc.draftId ??= crypto.randomUUID?.() ?? crypto.getRandomValues(new Uint32Array(4)).join('-');
  const record = {
    id: doc.draftId,
    name: doc.name,
    kind: doc.kind,
    text: doc.text,
    time: Date.now(),
  };
  return transaction("readwrite", (store) => store.put(record));
}

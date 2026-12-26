export function load(key, fallback) {
  try {
    return JSON.parse(localStorage.getItem("mdpeek:" + key)) ?? fallback;
  } catch {
    return fallback;
  }
}
export function store(key, value) {
  try {
    localStorage.setItem("mdpeek:" + key, JSON.stringify(value));
  } catch {}
}

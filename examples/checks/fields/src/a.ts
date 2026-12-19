declare function mutateElement(el: object, updates: object): void;
export function publish(name: string, lib: Blob) {
  const form = new FormData();
  form.append("title", name);
  form.append("excalidrawLib", lib);
  return fetch("/submit", { method: "post", body: form });
}
export function stream(url: string, messages: string[]) {
  return fetch(url, {
    method: "POST",
    headers: { Accept: "text/event-stream", "Content-Type": "application/json" },
    body: JSON.stringify({ messages }),
  });
}
export function remove(el: { isDeleted: boolean }) {
  const gone = true;
  mutateElement(el, { isDeleted: gone });
  el.isDeleted = true;
  return { ...el, isDeleted: false };
}
export function save(url: string, data: string) {
  const opts = { method: "PUT", body: data };
  return fetch(url, opts);
}
export function relay(url: string, init: object) {
  return fetch(url, init);
}
export const caller = () => relay("/x", { method: "GET" });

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
function encode(text: string) {
  return { version: 2, data: text };
}
export async function upload(text: string) {
  const payload = encode(text);
  return fetch("/post", { method: "POST", body: payload });
}
function at(list: number[], index: number) {
  return list[index];
}
const START = 0;
export function first(xs: number[]) { return at(xs, START); }
export function pick(xs: number[], i: number) { return at(xs, i); }
export const last = (xs: number[]) => at(xs, xs.length - 1);
// what a database is asked for writes nothing; what it is given does
export const found = (db: any) => db.note.findMany({ where: { OR: [{ isDeleted: true }] }, select: { isDeleted: true, by: { select: { isDeleted: true } } } });
export const dropped = (db: any) => db.note.update({ where: { isDeleted: false }, data: { isDeleted: true } });

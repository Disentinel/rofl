// What domains/cs/software/code/js/checks says and what it keeps silent about; `// !NAME` marks a line it must name.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import * as path from "node:path";
import { MARKED } from "./patterns";

const STATE = path.join("data", "state.json");

function load(): Record<string, string> {
  try { return JSON.parse(readFileSync(STATE, "utf8")); } catch { return {}; } // !read_as_empty
}

export function save(k: string, v: string) {
  const s = load();
  s[k] = v;
  writeFileSync(STATE, JSON.stringify(s));
}

export async function ignore(root: string, line: string) {
  const file = path.join(root, ".gitignore");
  const old = await readFile(file, "utf8").catch(() => ""); // !read_as_empty
  await writeFile(file, old + line);
}

// told apart: only a file that is not there is empty
export function saveTold(file: string, line: string) {
  let old = "";
  try { old = readFileSync(file, "utf8"); } catch (e: any) { if (e.code !== "ENOENT") throw e; }
  writeFileSync(file, old + line);
}

// it gives up where the file does not read
export function strip(file: string) {
  let old: string;
  try { old = readFileSync(file, "utf8"); } catch { return false; }
  writeFileSync(file, old.trim());
  return true;
}

// written only where no file is
export function claim(file: string) {
  try { return readFileSync(file, "utf8"); } catch {}
  writeFileSync(file, "me", { flag: "wx" });
  return "me";
}

function find(id: number) {
  if (id === 0) throw new Error(`no job ${id} here`);
  return id;
}

export function ask(id: number) {
  try { return find(id); } catch (e: any) {
    if (e.message.includes("no job")) return null; // !told_by_text
    throw e;
  }
}

export function locked(id: number) {
  try { return find(id); } catch (e: any) {
    if (e.message.includes("SQLITE_BUSY")) return null;
    throw e;
  }
}

// written whole from elsewhere where it differs: nothing is lost
export function refresh(file: string, text: string) {
  let old = "";
  try { old = readFileSync(file, "utf8"); } catch { old = ""; }
  if (old !== text) writeFileSync(file, text);
}

// it goes on only where there was a file
export async function trim(file: string) {
  const old = await readFile(file, "utf8").catch(() => null);
  if (old === null) return;
  await writeFile(file, old.trim());
}

async function known(name: string): Promise<boolean> {
  return (await readFile(STATE, "utf8")).includes(name);
}

export async function open(name: string) {
  if (!known(name)) throw new Error("nobody"); // !promise_as_value
  return name;
}

export async function openWell(name: string) {
  if (!(await known(name))) throw new Error("nobody");
  return known(name).then((k) => k);
}

export async function read(name: string) {
  try {
    return readFile(name, "utf8"); // !past_the_handler
  } catch {
    return null;
  }
}

export async function readWell(name: string) {
  try {
    return await readFile(name, "utf8");
  } catch {
    return null;
  }
}

const NAMED = /<<\w+>>/g;
const HELD = new RegExp("<<\\w+>>", "g");
const PLAIN = /<<\w+>>/;

export function tooltip(text: string) {
  return NAMED.test(text) ? text : null; // !pattern_remembers
}

export function hint(text: string) {
  return HELD.test(text) || PLAIN.test(text); // !pattern_remembers
}

export class Bar {
  constructor(private tracker: NodeJS.EventEmitter) {}
  show() {}
  on() { this.tracker.on("change", this.show.bind(this)); }
  off() { this.tracker.removeListener("change", this.show.bind(this)); } // !never_taken_off
}

export async function closeAll(names: string[]) {
  await Promise.all(names.map((n) => { void known(n); })); // !waits_for_nothing
  await Promise.all(names.map((n) => known(n)));
}

export function longest(names: string[]) {
  names.sort((a, b) => a.length < b.length); // !sorted_by_yes_no
  return names.toSorted((a, b) => b.length - a.length)[0];
}

export function clean(name: string) {
  name.trim(); // !new_value_dropped
  return name.trim();
}

export async function copyAll(names: string[]) {
  names.forEach(async (n) => { await writeFile(n + ".old", await readFile(n)); }); // !waits_for_nothing
  names.forEach(async (n) => { try { await known(n); } catch { console.log(n); } });
}

export function copyInTheBackground(names: string[]) {
  names.forEach(async (n) => { await writeFile(n + ".old", await readFile(n)); });
}

export function mentions(text: string) {
  return MARKED.test(text); // !pattern_remembers
}

export async function ages(names: string[]) {
  return Promise.all(names.map(async (n) => (await known(n)) ? 1 : 0) || []);
}

export function put(editor: any, name: string) {
  editor.panel?.replaceAll(name);
  name.replaceAll("a", "b"); // !new_value_dropped
  return name;
}

async function addLine(file: string, line: string) {
  const old = await readFile(file, "utf8");
  await writeFile(file, old + line);
}

export async function tryAddLine(file: string, line: string) {
  try {
    await addLine(file, line);
  } catch {
    return false;
  }
  return true;
}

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
    if (e.message.includes("no job")) return null; // !aside(told_by_text, tidying)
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

export async function moveLine(from: string, to: string, line: string) {
  addLine(to, line);
  await addLine(from, line);
  await addLine(from, line);
  await addLine(from, line);
  void addLine(from, line);
  addLine(from, line).catch(() => {});
}

export function lineInTheBackground(file: string, line: string) {
  addLine(file, line);
}

export class Picker {
  slice(from: number) { console.log(from); }
}

export function pick(picker: any, name: string) {
  picker.slice(1);
  name.toUpperCase(); // !new_value_dropped
}

export async function again(file: string, left: number): Promise<string> {
  try {
    return again(file, left - 1);
  } catch {
    return readFile(file, "utf8");
  }
}

// a read that fails does not come to the write
export async function bump(file: string) {
  try {
    const old = await readFile(file, "utf8");
    await writeFile(file, old + "1");
  } catch {}
}

export async function shelf(name: string) {
  const there = known(name);
  if (there) return 1; // !promise_as_value
  const later = known(name);
  return (await later) ? 2 : 3;
}

async function sorry(why: string) {
  return new Error(await readFile(why, "utf8"));
}

export async function refuse(why: string) {
  throw sorry(why); // !promise_as_value
}

function putAll(files: string[]) {
  files.forEach(async (f) => { await writeFile(f, f); }); // !waits_for_nothing
}

export async function export_(files: string[]) {
  putAll(files);
  return "done";
}

function askSoon(q: string): Promise<string> {
  return new Promise((yes, no) => setTimeout(() => (q ? yes(q) : no(new Error("nothing asked"))), 1));
}

export async function answers(q: string) {
  try {
    if (q === "soon") return askSoon(q); // !past_the_handler
    if (q === "new") return new Promise((_, no) => setTimeout(no, 1)); // !past_the_handler
    return (await fetch(q)).json(); // !past_the_handler
  } catch {
    return "no answer";
  }
}

async function sweep(file: string) {
  try {
    await writeFile(file, "");
  } catch {}
}

export async function sweepAll(file: string) {
  await sweep(file);
  sweep(file);
}

class Base {
  constructor(private db: any) {}
  async change(level: string) {
    return this.db.change(await level);
  }
}

export async function changes(level: string) {
  const db: any = { change: () => ({ run: (f: () => void) => f() }) };
  for (const b of [new Base(db), new Base(new Base(db))]) if (b) (b as any).db.change().run(() => {});
  return new Base(db).change(level).run; // !promise_as_value
}

async function note(line: string) {
  await writeFile("notes", line);
}

export async function noteAll(line: string) {
  await note(line);
  note(line);
  try {
    note(line); // !past_the_handler
  } catch {
    return false;
  }
  return true;
}

declare function promisify(f: unknown): (...a: unknown[]) => Promise<void>;
const send = promisify(readFileSync);

export async function handOut(file: string) {
  try {
    if (file) return send(file); // !past_the_handler
  } catch {
    return;
  }
  try {
    return known(file); // !past_the_handler
  } finally {
    await writeFile(file, "");
  }
}

// takes every failure of its own: a handler further out waits for none
async function quietly(file: string): Promise<string> {
  try {
    return await readFile(file, "utf8");
  } catch {
    return "";
  }
}

export async function quiet(file: string) {
  try {
    return quietly(file);
  } catch {
    return null;
  }
}

export async function andOn(name: string) {
  try {
    return readFile(name, "utf8"); // !aside(past_the_handler, passed_on)
  } catch (e) {
    console.error(e);
    throw e;
  }
}

export async function andSaid(name: string) {
  try {
    return readFile(name, "utf8"); // !past_the_handler
  } catch (e: any) {
    e.message = `of ${name}: ${e.message}`;
    throw e;
  }
}

export function idOf(file: string) {
  let id = "";
  try { id = readFileSync(file, "utf8"); } catch {} // !aside(read_as_empty, made_anew)
  if (!id) {
    id = "";
    writeFileSync(file, String(Math.random()));
  }
  return id;
}

export async function twiceOver(line: string) {
  try {
    note(line); // !past_the_handler
    note(line); // !aside(past_the_handler, as_above)
  } catch {
    return false;
  }
  return true;
}

async function reply(code: number, text: string) {
  await writeFile("reply", `${code} ${text}`);
}

export async function replied(name: string) {
  try {
    if (!name) return reply(400, "no name"); // !aside(past_the_handler, same_way)
    return await reply(200, name);
  } catch {
    return reply(500, "failed");
  }
}

class Lexer {
  constructor(private notes?: { drain(): Promise<void> }) {}
  run() {
    this.trim();
  }
  [k: string]: any;
}

async function drain(): Promise<void> {
  await writeFile("notes", "");
}

export function closing(x: { drain?: () => Promise<void> } = { drain }) {
  const done = x.drain?.();
  if (done) return "waiting";
  const made = drain();
  if (made instanceof Promise) return made;
  return new Lexer().run();
}

export async function andTold(name: string) {
  try {
    return readFile(name, "utf8"); // !past_the_handler
  } catch (e) {
    console.warn(`cannot read ${name}: is it there?`);
    throw e;
  }
}

// a promise put where its value is read: in a field, taken apart, or handed as it is
async function populate(doc: string): Promise<any> {
  return { title: doc.trim(), tags: await readFile(doc, "utf8") };
}

function update({ data }: any) {
  return data.title;
}

function spreadOut(args: any) {
  const { data } = args;
  return { ...data };
}

function renamed(args: any) {
  const doc = args.data;
  return doc.title;
}

function shown(doc: any) {
  return doc.title;
}

async function waits(args: any) {
  const doc = await args.data;
  return [doc.title, args.data];
}

function asksWhich(args: any) {
  return args.data instanceof Promise ? null : args.data.title;
}

function givenOrNot({ data }: any) {
  return data ? [data] : [];
}

export async function populated(doc: string) {
  update({ data: populate(doc) }); // !promise_as_value
  spreadOut({ data: populate(doc) }); // !promise_as_value
  renamed({ data: populate(doc) }); // !promise_as_value
  shown(populate(doc)); // !promise_as_value
  await waits({ data: populate(doc) });
  asksWhich({ data: populate(doc) });
  givenOrNot({ data: populate(doc) });
  update({ data: await populate(doc) });
}

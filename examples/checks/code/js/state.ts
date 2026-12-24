// What domains/cs/software/code/js/checks says and what it keeps silent about; `// !NAME` marks a line it must name.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import * as path from "node:path";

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

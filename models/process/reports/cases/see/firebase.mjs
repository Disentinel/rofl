import { AT, real } from "./own_code.mjs"; import fs from "node:fs"; import os from "node:os";
const d = fs.mkdtempSync(os.tmpdir() + "/empty-");
const { readOrNull, LocalFileSystem } = await real(AT + "/firebase-tools/src/frameworks/compose/discover/filesystem.ts", [/^(fs-extra|path)$/], { "../../../logger": { logger: { error() {}, debug() {} } } });
try { console.log("readOrNull of a file that is not there:", await readOrNull(new LocalFileSystem(d), "package.json")); } catch (e) { console.log("readOrNull of a file that is not there throws", (e.code ?? e.message) + ", its own comment says: Convert ENOENT errors into null"); }

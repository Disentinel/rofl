// insomnia: a copy of the base restored by their own restoreBackup inside a real Electron, 25 files of 8 MB
//   npm i esbuild electron; AT=~/clones node insomnia.mjs [FILES] [BYTES]      (under Linux it needs xvfb-run)
import fs from "node:fs"; import os from "node:os"; import path from "node:path"; import { spawnSync } from "node:child_process"; import { AT, real } from "./own_code.mjs";
const N = +(process.argv[2] ?? 25), size = +(process.argv[3] ?? 8e6), d = fs.mkdtempSync(os.tmpdir() + "/insomnia-"), b = path.join(d, "backups", "9.0.0");
fs.mkdirSync(b, { recursive: true });
const names = Array.from({ length: N }, (_, i) => `insomnia.${i}.db`);
for (const n of names) { fs.writeFileSync(path.join(b, n), Buffer.alloc(size, "good ")); fs.writeFileSync(path.join(d, n), "broken\n"); }
const file = AT + "/insomnia/packages/insomnia/src/main/backup.ts"; await real(file, [/^node:/, /^path$/, /^fs/, /safe-fs-write$/], { electron: { app: {} } });
fs.writeFileSync("insomnia_main.cjs", `const electron = require("electron"); electron.app.setPath("userData", ${JSON.stringify(d)}); electron.app.relaunch = () => {}; // not started again
globalThis.__stand = { electron }; electron.app.whenReady().then(() => require(${JSON.stringify(path.resolve("out", file.replace(/\W/g, "_") + ".cjs"))}).restoreBackup("9.0.0"));`);
const electron = ["node_modules/electron/dist/electron", "--no-sandbox", "insomnia_main.cjs"], [run, ...args] = process.platform === "linux" ? ["xvfb-run", "-a", ...electron] : electron;
const r = spawnSync(run, args, { env: { ...process.env, INSOMNIA_DATA_PATH: d }, encoding: "utf8", timeout: 60000 });
console.log((r.stdout + r.stderr).split("\n").filter((l) => /\[main\]/.test(l)).join("\n").replaceAll(d, "DATA"));
const c = { restored: 0, old: 0, cut: 0 }; for (const n of names) { const s = fs.statSync(path.join(d, n)).size; c[s === size ? "restored" : s === 7 ? "old" : "cut"]++; }
console.log(N, "files of", size, "bytes:", c); fs.rmSync(d, { recursive: true });

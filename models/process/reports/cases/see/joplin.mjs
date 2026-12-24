// joplin: two retries that never try again, and an address without its tail
import { AT, real } from "./own_code.mjs"; import http from "node:http";
const J = AT + "/joplin/packages/"; const msleep = ms => new Promise(r => setTimeout(r, Math.min(ms, 5)));
let asked = 0, told = 0;
const s = http.createServer((q, r) => { asked++; if (asked < 3) q.socket.destroy(); else r.end("ok"); }).listen(0);
await new Promise(r => s.once("listening", r));
const { fetchWithRetry } = await real(J + "utils/net.ts", [], { "./time": { msleep } });
try { console.log("fetchWithRetry:", (await fetchWithRetry("http://127.0.0.1:" + s.address().port, { retry: 3, callback: () => told++ })).status); }
catch (e) { console.log("fetchWithRetry (the server drops two, answers the third):", e.message, "| asked", asked, "of 3, callback", told); }
s.close(); s.closeAllConnections();
let puts = 0;
const { default: Q } = await real(J + "transcribe/src/services/queue/SqliteQueue.ts", [], { "@joplin/utils/time": { msleep, Minute: 6e4, Second: 1e3 },
  knex: { __esModule: true, default: () => ({ insert: () => ({ table: () => ({ returning: async () => { puts++; if (puts < 3) throw Object.assign(new Error("database is locked"), { code: "SQLITE_BUSY" }); return [{ id: 7 }]; } }) }) }) } });
try { console.log("queue:", await new Q("q").send({})); } catch (e) { console.log("SqliteQueue.send (busy twice, free the third time):", e.message, "| tried", puts, "of 3"); }

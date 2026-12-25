import { AT, real } from "./own_code.mjs"; import http from "node:http"; 
// axios, as far as the provider asks it: a refused request throws with the answer inside
const post = async (url, body, o) => { const r = await fetch(url, { method: o?.method ?? "POST", body: JSON.stringify(body ?? o?.data) }); if (!r.ok) throw Object.assign(new Error("Request failed with status code " + r.status), { response: { status: r.status, data: await r.json() } }); return r; };
const axios = { post, request: o => post(o.url, o.data, o) };
const s = http.createServer((q, r) => { r.writeHead(400, { "content-type": "application/json" }); r.end('{"message":"Invalid routing key"}'); }).listen(0);
await new Promise(r => s.once("listening", r)); const u = "http://127.0.0.1:" + s.address().port;
for (const [n, note] of [["pagerduty", { pagerdutyIntegrationUrl: u }], ["squadcast", { squadcastWebhookURL: u }]]) {
  const P = await real(AT + "/uptime-kuma/server/notification-providers/" + n + ".js", [/notification-provider$/], { axios, "../settings": { Settings: { get: async () => null } } });
  try { console.log(await new P().send(note, "test")); } catch (e) { console.log(n + ":", e.message); }
}
s.close();

import { Rofl } from '../src/api.ts'; import fs from 'node:fs';
const w = JSON.parse(fs.readFileSync('/tmp/worldfiles.json','utf8'))[process.argv[2]];
const r:any = new (Rofl as any)(); r.load(fs.readFileSync('boot.rofl','utf8'));
for (const f of w.files) r.load(fs.readFileSync(f,'utf8'));
for (let i=0;i<(w.ticks??0);i++) r.tick?.();
const budget = w.budget;
for (const q of process.argv.slice(3)) { const [op,...x]=q.split(' '); const a = op==='ask'? r.query(x.join(' '),{budget}) : r[op](x.join(' '),{budget}); console.log(q, JSON.stringify(a,null,1).slice(0,9000)); }

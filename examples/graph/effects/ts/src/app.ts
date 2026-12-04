import * as fs from 'node:fs';
import { readFileSync } from 'fs';
import * as http from 'http';
import * as net from 'net';
import { lookup } from 'dns';
import { spawn } from 'child_process';
import * as os from 'os';
import * as axios from 'axios';

export function readConfig(path: string): string {
  return readFileSync(path, 'utf8');
}

export function save(path: string, data: string): void {
  fs.writeFileSync(path, data);
}

export function clean(path: string): void {
  fs.unlinkSync(path);
}

export function serve(): void {
  http.createServer(() => {}).listen(80);
}

export function connect(): void {
  const s = net.createConnection(80, 'x');
  s.write('hi');
}

export function resolveHost(h: string): void {
  lookup(h, () => {});
}

export function run(): void {
  spawn('ls');
}

export function cores(): number {
  return os.cpus().length;
}

export function home(): string | undefined {
  return process.env.HOME;
}

export function quit(): void {
  process.exit(1);
}

export function download(url: string): Promise<unknown> {
  return axios.get(url);
}

export function browser(url: string): void {
  fetch(url);
  const x = new XMLHttpRequest();
  x.send();
  localStorage.setItem('k', 'v');
  console.log(Date.now(), Math.random());
  setTimeout(() => {}, 10);
}

export function pure(a: number): number {
  return Math.max(a, 1) + JSON.stringify(a).length;
}

export function main(): void {
  save('a', readConfig('b'));
  clean('a');
  run();
  serve();
  download('http://x');
}
export function setEnv() {
  process.env.MODE = 'x';
  delete process.env.OLD;
}

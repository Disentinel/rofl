const PORT = 3918;
const BASE = `http://127.0.0.1:${PORT}`;

export async function ping() {
  return fetch(`${BASE}/health`);
}

export async function listUsers() {
  return fetch(BASE + '/api/users');
}

export async function addUser(user) {
  return fetch(`${BASE}/api/users`, { method: 'POST', body: JSON.stringify(user) });
}

export async function getUser(id) {
  return fetch(`${BASE}/api/users/${id}`);
}

export async function upload() {
  return fetch('http://127.0.0.1:3918/files/upload', { method: 'POST' });
}

export async function removeUser(id) {
  return fetch(`${BASE}/api/users/${id}`, { method: 'DELETE' });
}

export async function lost() {
  return fetch(`${BASE}/nowhere`);
}

const calls = [['ping', ping], ['listUsers', listUsers], ['addUser', addUser], ['getUser', getUser],
  ['upload', upload], ['removeUser', removeUser], ['lost', lost]];
for (const [name, f] of calls) {
  const r = await f(7);
  console.log(name, r.status, r.status < 400 ? await r.text() : '');
}

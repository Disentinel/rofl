export function add(rows: Row[], row: Row, seen: Set<string>): void {
  const key = [row.book, row.name, ...row.args.map((a) => String(a))].join('|');
  if (seen.has(key)) return; // !guard_missing
  rows.push({ ...row, key, at: Date.now(), by: row.by ?? 'nobody' });
}

export function put(rows: Row[], row: Row): number {
  const key = [row.book, row.name, ...row.args.map((a) => String(a))].join('|');
  rows.push({ ...row, key, at: Date.now(), by: row.by ?? 'nobody' });
  return rows.length;
}

export function mark(node: Node, open: boolean, dead: boolean): void {
  if (open && !dead) { node.seen = true; node.count += 1; } // !condition_shorter
}

export function markAll(nodes: Node[], open: boolean): void {
  for (const node of nodes) if (open) { node.seen = true; node.count += 1; }
}

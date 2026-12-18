import { useEffect, useMemo, useState } from 'react';

const DEFAULTS = { page: 1 };

function Results({ query, options }) {
  const [rows, setRows] = useState([]);
  useEffect(() => {
    fetch(`/search?q=${query}&page=${options.page}`).then((r) => r.json()).then(setRows);
  }, [query, options]);
  return <ul>{rows.map((r) => <li key={r.id}>{r.title}</li>)}</ul>;
}

export function Fresh() {
  return <Results query="react" options={{ page: 1 }} />;
}

export function Kept() {
  const options = useMemo(() => ({ page: 1 }), []);
  return <Results query="react" options={options} />;
}

export function Outside() {
  return <Results query="react" options={DEFAULTS} />;
}

import { useEffect, useState } from 'react';

function useFilters(kind) {
  return { kind, active: true };
}

export function List({ kind }) {
  const [items, setItems] = useState([]);
  const filters = useFilters(kind);
  useEffect(() => {
    fetch('/items', { method: 'POST', body: JSON.stringify(filters) }).then((r) => r.json()).then(setItems);
  }, [filters]);
  return <p>{items.length}</p>;
}

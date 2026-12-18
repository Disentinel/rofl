import { useEffect, useState } from 'react';

function Badge({ n }) {
  return <span>{n}</span>;
}

function Panel({ children }) {
  return <section>{children}</section>;
}

export function Counter() {
  const [count, setCount] = useState(0);
  const [loaded, setLoaded] = useState(false);
  useEffect(() => {
    fetch('/count').then(() => setLoaded(true));
  }, []);
  const bump = () => setCount(count + 1);
  return (
    <Panel>
      <button onClick={bump}>+</button>
      <Badge n={count} />
      {loaded && <Badge n={0} />}
    </Panel>
  );
}

export function Static() {
  return <Badge n={1} />;
}

import { useEffect } from 'react';
function MyComponent({ items }) {
  useEffect(() => {
    console.log(items[0]);
  }, [items, items[0]]);
}

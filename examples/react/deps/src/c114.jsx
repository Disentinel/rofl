import { useEffect } from 'react';
function MyComponent() {
  const local = /foo/;
  useEffect(() => {
    console.log(local);
  }, []);
}

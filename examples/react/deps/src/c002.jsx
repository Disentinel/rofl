import { useEffect } from 'react';
function MyComponent() {
  useEffect(() => {
    const local = {};
    console.log(local);
  }, []);
}

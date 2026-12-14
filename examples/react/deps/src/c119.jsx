import { useEffect } from 'react';
function MyComponent() {
  const local = {};
  useEffect(() => {
    try {
      console.log(local);
    } finally {}
  }, []);
}

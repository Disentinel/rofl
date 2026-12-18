import { useEffect } from 'react';
function MyComponent() {
  useEffect(() => {
    window.scrollTo(0, 0);
  }, [window]);
}

import { useEffect } from 'react';
function Example() {
  useEffect(() => {
    const bar = () => {
      arguments;
    };
    bar();
  }, [])
}

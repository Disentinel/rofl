import { useCallback } from 'react';
function Example() {
  const foo = useCallback(() => {
    foo();
  }, [foo]);
}

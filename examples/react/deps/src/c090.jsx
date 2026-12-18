import { useCallback } from 'react';
function Example({ prop }) {
  const foo = useCallback(() => {
    if (prop) {
      foo();
    }
  }, [prop]);
}

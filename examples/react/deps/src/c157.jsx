import { useCallback } from 'react';
function MyComponent() {
  const local1 = {};
  useCallback(() => {}, [local1]);
}

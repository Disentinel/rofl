import { useEffect } from 'react';
function MyComponent({ history }) {
  useEffect(() => {
    return [
      history?.foo
    ];
  }, []);
}

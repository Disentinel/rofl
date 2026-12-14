import { useEffect } from 'react';
function MyComponent({ history }) {
  useEffect(() => {
    return history.listen();
  }, [history]);
}

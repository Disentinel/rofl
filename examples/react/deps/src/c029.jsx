import { useCallback } from 'react';
function MyComponent(props) {
  useCallback(() => {
    console.log(props.foo?.toString());
  }, [props.foo]);
}

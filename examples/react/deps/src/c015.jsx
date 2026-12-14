import { useEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {
    console.log(props.foo);
  }, [props.foo]);
}

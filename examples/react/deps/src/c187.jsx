import { useEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {
    externalCall(props);
    props.onChange();
  }, []);
}

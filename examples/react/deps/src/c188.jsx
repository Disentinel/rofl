import { useEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {
    props.onChange();
    externalCall(props);
  }, []);
}

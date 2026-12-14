import { useImperativeHandle } from 'react';
const MyComponent = forwardRef((props, ref) => {
  useImperativeHandle(ref, () => ({
    focus() {
      alert(props.hello);
    }
  }), [props.hello])
});

import { useEffect, useState } from 'react';
function MyComponent(props) {
  const [skillsCount] = useState();
  useEffect(() => {
    if (skillsCount === 0 && !props.isEditMode) {
      props.toggleEditMode();
    }
  }, [skillsCount, props.isEditMode, props.toggleEditMode]);
}

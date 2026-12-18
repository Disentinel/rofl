import { useEffect, useState } from 'react';
function Podcasts() {
  useEffect(() => {
    alert(podcasts);
  }, []);
  let [podcasts, setPodcasts] = useState(null);
}

// What a page makes the browser do on a user's action: a link, handlers inline and by name, a form by its action URL,
// a form whose action is a function (React 19), a handler that only sets state, a link to a place on the page.
import { useState } from 'react';
import { createRoot } from 'react-dom/client';

function save() {
  fetch('/r/save/x.txt', { method: 'POST' });
}

async function subscribe(data) {
  await fetch('/r/subscribe/x.txt', { method: 'POST', body: data });
}

function NavLink({ to, id }) {
  return (
    <a id={id} href={to}>
      go
    </a>
  );
}

function Counter() {
  const [n, setN] = useState(0);
  return (
    <button id="count" onClick={() => setN(n + 1)}>
      {n}
    </button>
  );
}

function Search() {
  return (
    <form id="search" action="/r/search/a.html">
      <input name="q" defaultValue="x" />
      <button id="searchbutton">search</button>
    </form>
  );
}

function Subscribe() {
  return (
    <form id="subscribe" action={subscribe}>
      <input name="email" defaultValue="a@b.c" />
      <button id="subscribebutton">subscribe</button>
    </form>
  );
}

function App() {
  return (
    <main>
      <a id="link" href="/r/link/a.html">
        link
      </a>
      <NavLink id="navlink" to="/r/navlink/a.html" />
      <a id="top" href="#here">
        top
      </a>
      <button id="load" onClick={() => fetch('/r/load/x.txt')}>
        load
      </button>
      <button id="save" onClick={save}>
        save
      </button>
      <button id="go" onClick={() => location.assign('/r/go/a.html')}>
        go
      </button>
      <Counter />
      <Search />
      <Subscribe />
    </main>
  );
}

createRoot(document.getElementById('root')).render(<App />);

# Security

ROFL reads files you give it and runs rules over them. It does not need the network, except where you point it at
one: `ROFL_STORE` (a shared store), `ROFL_NODE` (several engines), `rofl serve`, and the workbench page fetching a
notebook you link.

## Reporting a vulnerability

Please report it privately through GitHub: the repository's **Security** tab, **Report a vulnerability**. Do not
open a public issue for it.

Say what an attacker controls (a file, a notebook, a request to `rofl serve`, a store) and what they get. A short
reproduction helps most.

This is a one-maintainer project: expect a first answer within a week. A fix goes into `main` and the next release
of the npm packages (`@grafema/rofl`) and the VS Code extension.

## Supported versions

Only the latest release and `main` get fixes.

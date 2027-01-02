---
world: js-modules
books: ast_oxc, audit, code, flow, fs, main, tree, type, value
default: code
---

# js-modules

> js-modules.rofl — THE FILE IMPORT, at the module-graph layer.
> 
> Three relations and never one `imports` edge: DEPENDS is potential (if B
> changes, A might break), FLOWS is actual (a value travels), EVALUATES means
> the module body runs. A type-only import is a DEPENDS with nothing flowing,
> and erasure has TWO markers, neither implying the other:
>   import type { e } from './d'   declaration "type", specifier "value"
>   import { type c } from './d'   declaration "value", specifier "type"
> so a rule reading one marker is wrong about one form.
> 
> Resolution is a path walk over the disk, which no AST can see: the host
> emits the specifier cut into segments and the file tree as facts, blind.
> Which directory to start in, when to walk up and what counts as arriving is
> a join, and it is here.

> from outside the AST (domains/cs/software/code/js/facts/js-modules.rofl): the disk in its own ledger,
> has_file[fs](Dir, Name) and has_dir[fs](Parent, Name), a directory named by its path;
> node_prefix_only(Canonical); shape_verdict(Shape, Reason); unknown_because.

Reads:

- from js-callgraph, in the audit: [shape_verdict](js-callgraph.rofl.md#shape_verdict)
- from js-callgraph: [export_member](js-callgraph.rofl.md#export_member), [fn_name](js-callgraph.rofl.md#fn_name), [has_shape](js-callgraph.rofl.md#has_shape), [resolved_site](js-callgraph.rofl.md#resolved_site)
- from js-dataflow: [binder](js-dataflow.rofl.md#binder), [binder_read](js-dataflow.rofl.md#binder_read), [declarator_id](js-dataflow.rofl.md#declarator_id), [external_module](js-dataflow.rofl.md#external_module), [free_global](js-dataflow.rofl.md#free_global), [imports_ns](js-dataflow.rofl.md#imports_ns), [top_read](js-dataflow.rofl.md#top_read)
- from js-dataflow, in the flow: [decl_value](js-dataflow.rofl.md#decl_value)
- from js-jsx, in the walk: [callee](js-jsx.rofl.md#callee), [has](js-jsx.rofl.md#has)
- from js-structure: [argument_at](js-structure.rofl.md#argument_at), [meta_form](js-structure.rofl.md#meta_form)
- from js-walk, in the walk: [binds](js-walk.rofl.md#binds)
- from outside these files, in the ast_oxc:
  - <a id="attr"></a>`attr`
  - <a id="child"></a>`child`
  - <a id="node"></a>`node`
- from outside these files, in the tree:
  - <a id="at"></a>`at`
  - <a id="inside"></a>`inside`
  - <a id="nth"></a>`nth`
  - <a id="parent"></a>`parent`
  - <a id="program"></a>`program`
- from outside these files, in the value:
  - <a id="assign"></a>`assign`
  - <a id="awaits"></a>`awaits`
  - <a id="call"></a>`call`
  - <a id="decl"></a>`decl`
  - <a id="key"></a>`key`
  - <a id="literal"></a>`literal`
  - <a id="member"></a>`member`
  - <a id="module_expr"></a>`module_expr`
  - <a id="module_ref"></a>`module_ref`
  - <a id="pattern_prop"></a>`pattern_prop`
  - <a id="ref"></a>`ref`
  - <a id="spread_props"></a>`spread_props`
  - <a id="target"></a>`target`
  - <a id="unary"></a>`unary`
  - <a id="value"></a>`value`

## Words

Phrases this file defines in one step, each by the sentence it stands for:

- <a id="site_source_literal"></a>A site has a literal source if [the source text](#site_source) of it is some text.
- <a id="has_explicit_shape"></a>A text S has an explicit shape if S [has the explicit shape](#explicit_shape) some shape.
- A call has a shape if [the site shape](#site_shape) of it is some shape.
- <a id="import_specifier_node"></a>A node names an import if [`decl`](#decl)(it, `import`).
- <a id="has_specifier"></a>A site has a specifier if it [has the import specifier](#import_spec) some node.
- <a id="export_bound"></a>A node has an export binding if some node [exports](#export_binding) some name as some name at it.
- <a id="default_external"></a>A node exports by default as "default" if it [is a default export site](#export_default_site).
- <a id="has_default_internal"></a>A node has a default internal if it [exports by default](#default_internal) some name.
- <a id="has_value_binding"></a>A site binds a value if it [binds a value](#value_binding) at some node.
- <a id="has_module_target"></a>A site names a file of the code if it [means the file](#module_target) some file.
- <a id="has_site_kind"></a>A site has a site kind if [the site kind](#site_kind) of it is some kind.
- <a id="has_verdict"></a>A shape has a verdict if [`shape_verdict`](js-callgraph.rofl.md#shape_verdict)(it, something) in the main.
- <a id="self_referential_module"></a>A file F is self referential if F [has the module meta](#module_meta) some node.
- <a id="not_module_meta"></a>A node is not module meta if it [has the meta form](js-structure.rofl.md#meta_form) `new_target`.
- <a id="module_type"></a>A node imports the module type T if it [imports with the attribute](#module_attr) "type" holding T.

`imports` lists:

| book | book |
|---|---|
| `code` | `fs` |

Declared as facts:

- <a id="has_file"></a>A directory D holds the file Name — rows from the host, which lists the files
- <a id="has_dir"></a>A directory D holds the directory Name — rows from the host, which lists the files

> a file's and a directory's path: its directory's path and its name joined, the root's children by name alone

<a id="file_at"></a>A directory E holds the file N being X either:

1. if "." [holds the file](#has_file) N, E is ".", and X is N;
2. if E [holds the file](#has_file) N, E differs from ".", S is concat(E, "/"), and X is concat(S, N).

<a id="dir_at"></a>A directory E holds the directory N being a directory X either:

1. if "." [holds the directory](#has_dir) N, E is ".", and X is N;
2. if all of:
   - E [holds the directory](#has_dir) N;
   - E differs from ".";
   - S is concat(E, "/");
   - X is concat(S, N).

Declared as facts:

- <a id="node_prefix_only"></a>A spec Spec is loaded only under its scheme — rows from domains/cs/software/code/js/facts/js-modules.rofl
- <a id="host_module"></a>A host H has the module Spec — rows from domains/cs/software/code/js/facts/js-host-surface.rofl
- The shape verdict of a shape S is a verdict N — rows from domains/cs/software/code/js/facts/js-modules.rofl
- <a id="unknown_because"></a>A kind K is unknown in a layer L of a language Lang because a reason R — rows from domains/cs/software/code/js/facts/js-modules.rofl
- A kind K is unknown with a shape S in a layer Lay of a language Lang because a reason R — rows from domains/cs/software/code/js/facts/js-modules.rofl

## 1. THE PLACES A MODULE SPECIFIER OCCURS — five kinds. A re-export is a site

> because it has a `source`, not because of its kind: `export { a as b }` and
> `export { a as b } from './d'` are one kind. `import_site` keeps its meaning
> (section 4 binds LOCAL names and a re-export introduces none); `module_site`
> is the union every later rule reads.
> The roles merge the forms that are one in JS: `import x from "m"` is `import {default as x} from "m"`, and
> `import "m"` is `export {} from "m"`. A declaration with a source and no export specifier is a static_import; the
> re-export with specifiers and the export-all are told apart by what they put into the exports.
> 
> The roles name the module by `module_ref`: on the string of a declaration, and on a dynamic import itself (a call).

<a id="static_source"></a>`static_source`(D, Src, Spec) either:

1. if all of:
   - [`module_ref`](#module_ref)(Src, Spec);
   - [`parent`](#parent)(D, Src);
   - unless [`call`](#call)(Src);
2. if [`module_ref`](#module_ref)(Src, Spec) in the type and [`parent`](#parent)(D, Src).

<a id="import_site"></a>A node I is an import site of a form N either:

1. if all of:
   - [`static_source`](#static_source)(I, Src, something);
   - N is `static_import`;
   - unless [`spread_props`](#spread_props)(something, something, Src);
   - unless I [is a reexport site](#reexport_site) of `reexport_named`;
2. if [`module_ref`](#module_ref)(I, something), [`call`](#call)(I), and N is `dynamic_import`;
3. if [`module_expr`](#module_expr)(I, something) and N is `dynamic_import`.

<a id="reexport_site"></a>A node E is a reexport site of a form N either:

1. if all of:
   - E [has the export specifier](#export_spec) some node;
   - [`static_source`](#static_source)(E, something, something);
   - N is `reexport_named`;
2. if all of:
   - [`static_source`](#static_source)(E, Src, something);
   - [`spread_props`](#spread_props)(something, something, Src);
   - N is `reexport_all`.

> `require('./p')` is CommonJS's import: a call whose callee is the free
> global `require` and whose first argument is the specifier; a `require` the
> file declares itself is not node's. `require.resolve(s)` names a file and
> loads nothing, and is not a site.

<a id="require_site"></a>A node is a require site if all of:
  - a node N [refers to the free](js-dataflow.rofl.md#free_global) "require" in some file;
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - [`call`](#call)(it);
  - it [is given](js-structure.rofl.md#argument_at) at 0 some node.

> ...and what `createRequire(import.meta.url)` made is node's too: `const require = createRequire(..); require('sqlite')`

A node is a require site if all of:
  - [`makes_require`](#makes_require)(G);
  - a node D [binds](js-dataflow.rofl.md#binder) Name to a node G in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node N;
  - [`callee`](js-jsx.rofl.md#callee)(it, N) in the value;
  - [`call`](#call)(it);
  - it [is given](js-structure.rofl.md#argument_at) at 0 some node.

<a id="makes_require"></a>`makes_require`(G) either:

1. if [`callee`](js-jsx.rofl.md#callee)(G, N) in the value and [`ref`](#ref)(N, "createRequire");
2. if [`callee`](js-jsx.rofl.md#callee)(G, N) in the value and [`member`](#member)(N, something, "createRequire").

<a id="module_site"></a>A node N is a module site of a form K either:

1. if N [is an import site](#import_site) of K;
2. if N [is a reexport site](#reexport_site) of K;
3. if N [is a require site](#require_site) and K is `require_call`.

<a id="site_kind"></a>The site kind of a node I is N either:

1. if I [is an import site](#import_site) of `static_import` and N is `import_declaration`;
2. if I [is an import site](#import_site) of `dynamic_import` and N is `import_expression`;
3. if I [is a reexport site](#reexport_site) of `reexport_named` and N is `export_named_declaration`;
4. if I [is a reexport site](#reexport_site) of `reexport_all` and N is `export_all_declaration`;
5. if I [is a require site](#require_site) and N is `call_expression`.

A site

- <a id="site_file"></a>sits in a file F if it [is a module site](#module_site) of some form and [`at`](#at)(it, F, something).
- <a id="site_line"></a>sits at line L if it [is a module site](#module_site) of some form and [`at`](#at)(it, something, L).

<a id="site_source_node"></a>The source node of a site I is a node Src either:

1. if [`static_source`](#static_source)(I, Src, something);
2. if [`module_ref`](#module_ref)(I, something), [`call`](#call)(I), and [`nth`](#nth)(I, 0, Src);
3. if [`module_expr`](#module_expr)(I, Src);
4. if I [is a require site](#require_site) and I [is given](js-structure.rofl.md#argument_at) at 0 Src.

<a id="site_source"></a>The source text of a site I is S either:

1. if [`static_source`](#static_source)(I, something, S);
2. if [`module_ref`](#module_ref)(I, S) and [`call`](#call)(I);
3. if all of:
   - I [is a require site](#require_site);
   - [the source node](#site_source_node) of I is a node Src;
   - [`literal`](#literal)(Src, S);
   - `string` is type_of(S).

> the one irreducible cell: `import(pathVar)` names a module that does not
> exist until the expression is evaluated

<a id="site_source_computed"></a>A site has a computed source if [the source node](#site_source_node) of it is some node, unless it [has a literal source](#site_source_literal).

> A specifier's text cut the way node reads it, by the kernel's string operations: its first character, its
> scheme before the first ":", its segments on "/". Read off the texts a site names, so no string of a file
> is a fact of the world before a rule asks for it.

<a id="str_segs"></a>`str_segs`(S, N) if all of:
  - [the source text](#site_source) of some site is S;
  - L is the length of S;
  - L > 0;
  - N is the number of segments of S split by "/".

A text S

- <a id="str_char0"></a>starts with a text C if [`str_segs`](#str_segs)(S, something) and C is the character 0 of S.
- <a id="str_scheme"></a>has the scheme P if [`str_segs`](#str_segs)(S, something), P is the prefix of S before ":", and P differs from "".

<a id="str_seg"></a>`str_seg`(S, E, G) either:

1. if [`str_segs`](#str_segs)(S, something), G is the segment 0 of S split by "/", and E is 0;
2. if all of:
   - [`str_seg`](#str_seg)(S, K, something);
   - [`str_segs`](#str_segs)(S, N);
   - E is K + 1;
   - E < N;
   - G is the segment E of S split by "/".

## 2. SOURCE SHAPE — total over literal sources, disjoint, keyed on the STRING.

> `./x` and `../x`: the first character discriminates. `#foo` is a package
> subpath (needs package.json `imports`, not read here). `node:` is a builtin
> by scheme, whatever follows; the bare form is a builtin of the host surface
> spelled without its scheme, `fs/promises` included. `bare` is the complement: the classification has no hole.

<a id="explicit_shape"></a>A text S has the explicit shape N either:

1. if S [starts with](#str_char0) "." and N is `relative`;
2. if S [starts with](#str_char0) "#" and N is `subpath`;
3. if S [has the scheme](#str_scheme) "node" and N is `node_builtin`;
4. if S [is the bare name](#node_builtin_bare) of some spec and N is `node_builtin`.

> a builtin of the host surface is reachable bare unless node says otherwise

In the main:

<a id="node_builtin_bare"></a>A text B is the bare name of a spec C if all of:
  - `node` [has the module](#host_module) C;
  - L is the length of C;
  - N is L - 5;
  - B is the substring of C from 5 of length N;
  - unless C [is loaded only under its scheme](#node_prefix_only).

In the code:

<a id="src_shape"></a>The shape of a text S is a shape Sh either:

1. if S [has the explicit shape](#explicit_shape) Sh;
2. if all of:
   - S [starts with](#str_char0) some text;
   - Sh is `bare`;
   - unless S [has an explicit shape](#has_explicit_shape).

<a id="site_shape"></a>The site shape of a site I is a shape Sh if [the source text](#site_source) of I is S and [the shape](#src_shape) of S is Sh.

## 3. RESOLUTION — a walk over the directory tree one segment at a time,

> STARTING in the importing file's own directory, which is the whole content of
> `relative`. `..` stops at the scanned root. Arrival: the LAST segment names a
> file where the walk reached — without `str_segs(S, N)` `./sub/c.ts` would
> also claim a file called `sub`. A builtin resolves to its canonical `node:`
> name by table, because a rule cannot prefix a string. `dangling_import` is a
> broken import, not a missing rule.

<a id="walk"></a>A site walks at 0 to a directory D if all of:
  - [the site shape](#site_shape) of it is `relative`;
  - it [sits in](#site_file) a file F;
  - D [holds the file](#file_at) some text being F.

> a site's segments by the site: a step of the walk reads its own segment by (I, K), not every source with `..` at K

<a id="walk_seg"></a>`walk_seg`(I, K, Seg) if all of:
  - [the site shape](#site_shape) of a site I is `relative`;
  - [the source text](#site_source) of I is S;
  - [`str_seg`](#str_seg)(S, K, Seg).

A site

- walks at a step K1 to a directory D if it [walks](#walk) at a step K to D, [`walk_seg`](#walk_seg)(it, K, "."), and K1 is K + 1.
- walks at a step K1 to a directory P if all of:
  - it [walks](#walk) at a step K to a directory D;
  - [`walk_seg`](#walk_seg)(it, K, "..");
  - P [holds the directory](#dir_at) some text being D;
  - K1 is K + 1.

> the empty segment of `../` stays where it is, so a directory's index answers

A site

- walks at a step K1 to a directory D if it [walks](#walk) at a step K to D, [`walk_seg`](#walk_seg)(it, K, ""), and K1 is K + 1.
- walks at a step K1 to a directory C if all of:
  - it [walks](#walk) at a step K to a directory D;
  - [the source text](#site_source) of it is S;
  - [`str_seg`](#str_seg)(S, K, Seg);
  - Seg differs from ".";
  - Seg differs from "..";
  - Seg differs from "";
  - D [holds the directory](#dir_at) Seg being C;
  - K1 is K + 1.

> `../build/lib/x.js`, where the tsconfig builds into `build` and build was not scanned: the source it is built from

A site

- walks at a step K1 to a directory C if all of:
  - it [walks](#walk) at a step K to a directory D;
  - [`walk_seg`](#walk_seg)(it, K, Seg);
  - [`built_dir`](#built_dir)(D, Seg, C);
  - K1 is K + 1;
  - unless D [holds the directory](#has_dir) Seg.
- <a id="resolved_import"></a>resolves to the file T if all of:
  - it [walks](#walk) at a step K to a directory D;
  - [the source text](#site_source) of it is S;
  - [`str_seg`](#str_seg)(S, K, Seg);
  - D [holds the file](#file_at) Seg being T;
  - N is K + 1;
  - N is the number of segments of S split by "/".

<a id="builtin_canonical"></a>The canonical builtin of a text S is a spec N either:

1. if S [has the scheme](#str_scheme) "node" and N is S;
2. if S [is the bare name](#node_builtin_bare) of N.

<a id="resolved_builtin"></a>A site resolves to the builtin C if all of:
  - [the site shape](#site_shape) of it is `node_builtin`;
  - [the source text](#site_source) of it is S;
  - [the canonical builtin](#builtin_canonical) of S is C.

A node I is resolved either:

1. if I [resolves to the file](#resolved_import) some file;
2. if I [resolves to the builtin](#resolved_builtin) some spec.

<a id="dangling_import"></a>A site is a dangling import of a text S if all of:
  - [the site shape](#site_shape) of it is `relative`;
  - [the source text](#site_source) of it is S;
  - unless it [is resolved](js-callgraph.rofl.md#resolved_site).

## 3b. WHICH FILE THE CODE MEANS, for section 5 and the call graph: node's answer, else

> TypeScript's. `./config.js` written in TypeScript names `config.ts`,
> `./config` names `config.ts` or `config.js`, `./handlers` names
> `handlers/index.ts`. `resolved_import` stays node's alone, because
> domains/cs/software/code/js/rules/js-resolve.rofl holds it to node's own resolver.
> TypeScript tries the candidates in this order and takes the first file that
> exists: `./utils` beside `utils.ts` and `utils/index.ts` is `utils.ts` alone.

<a id="ts_ext"></a>`ts_ext` lists:

| text | text | rank |
|---|---|---|
| "js" | "ts" | 0 |
| "js" | "tsx" | 1 |
| "jsx" | "tsx" | 0 |
| "mjs" | "mts" | 0 |
| "cjs" | "cts" | 0 |

<a id="probe_ext"></a>`probe_ext` lists:

| text | rank |
|---|---|
| "ts" | 10 |
| "tsx" | 11 |
| "js" | 12 |
| "jsx" | 13 |
| "mjs" | 14 |
| "cjs" | 15 |
| "json" | 16 |

<a id="index_file"></a>`index_file` lists:

| name | rank |
|---|---|
| "index.ts" | 20 |
| "index.tsx" | 21 |
| "index.js" | 22 |
| "index.jsx" | 23 |

<a id="last_ext"></a>The extension of Name and L is E if all of:
  - some directory [holds the file](#file_at) Name being some file;
  - N is the number of segments of Name split by ".";
  - N > 1;
  - K is N - 1;
  - E is the segment K of Name split by ".";
  - L is the length of E.

<a id="site_last_seg"></a>A site reaches a directory D before a segment Seg if all of:
  - it [walks](#walk) at a step K to D;
  - [the source text](#site_source) of it is S;
  - [`str_seg`](#str_seg)(S, K, Seg);
  - N is K + 1;
  - N is the number of segments of S split by "/".

> A file is found by its name, not by holding each site against every file of
> its folder: a file's stem is its name less the last extension.

<a id="file_stem"></a>A folder has the stem Stem and E and T if all of:
  - it [holds the file](#file_at) Name being T;
  - [the extension](#last_ext) of Name and L is E;
  - Ln is the length of Name;
  - K is Ln - L - 1;
  - Stem is the substring of Name from 0 of length K.

<a id="ts_candidate"></a>A site I may name under typescript T at a rank R either:

1. if all of:
   - I [reaches](#site_last_seg) a directory D before a segment Seg;
   - N is the number of segments of Seg split by ".";
   - N > 1;
   - K is N - 1;
   - Es is the segment K of Seg split by ".";
   - Ls is the length of Seg;
   - Les is the length of Es;
   - Stem is Ls - Les - 1;
   - a text P is the substring of Seg from 0 of length Stem;
   - D [has the stem](#file_stem) P and En and T;
   - Es [is written for](#ts_ext) En at R;
2. if all of:
   - I [reaches](#site_last_seg) a directory D before a segment Seg;
   - D [has the stem](#file_stem) Seg and E and T;
   - E [is probed](#probe_ext) at R;
3. if all of:
   - I [walks](#walk) at a step N to a directory D;
   - [the source text](#site_source) of I is S;
   - N is the number of segments of S split by "/";
   - Name [is an index file](#index_file) at R;
   - D [holds the file](#file_at) Name being T.

A site

- <a id="ts_passed_over"></a>passes over under typescript a rank R if all of:
  - it [may name under typescript](#ts_candidate) some file at R;
  - it [may name under typescript](#ts_candidate) some file at a rank R2;
  - R2 < R.
- <a id="ts_resolved"></a>names under typescript T if it [may name under typescript](#ts_candidate) T at a rank R, unless it [passes over under typescript](#ts_passed_over) R.

> `require('../..')`, a folder with a manifest of its own: the file its package.json names, before the folder's index

<a id="folder_cand"></a>`folder_cand`(D, T, R2) if all of:
  - [`pkg_target`](#pkg_target)(D, "", R, P);
  - [`bare_probe`](#bare_probe)(X, K);
  - a file T is concat(P, X);
  - some directory [holds the file](#file_at) some text being T;
  - R2 is R * 100 + K.

<a id="folder_passed"></a>`folder_passed`(D, R) if all of:
  - [`folder_cand`](#folder_cand)(D, something, R);
  - [`folder_cand`](#folder_cand)(D, something, R2);
  - R2 < R.

<a id="folder_main"></a>`folder_main`(D, T) if [`folder_cand`](#folder_cand)(D, T, R), unless [`folder_passed`](#folder_passed)(D, R).

A site may name under typescript T at 19 if all of:
  - it [walks](#walk) at a step N to a directory D;
  - [the source text](#site_source) of it is S;
  - N is the number of segments of S split by "/";
  - [`folder_main`](#folder_main)(D, T).

<a id="module_target"></a>A site I means the file T either:

1. if I [resolves to the file](#resolved_import) T;
2. if I [names under typescript](#ts_resolved) T, unless I [resolves to the file](#resolved_import) some file;
3. if [`bare_resolved`](#bare_resolved)(I, T).

## 3c. A BARE SPECIFIER THAT NAMES THE CORPUS ITSELF: a `paths` pattern of the nearest tsconfig.json or

> jsconfig.json, else a package of the corpus by the name its package.json gives (a workspace, which node reaches
> through node_modules). The manifests are the host's facts (domains/cs/software/code/js/scanner/host_facts.ts):
> `pkg_name[fs](Dir, Name)`, `pkg_target[fs](Dir, Subpath, Rank, Path)` for every target its `exports` (else
> `source`, `module`, `main`) names under any condition (a subpath without its leading `.`), `ts_config[fs](Dir)`, `ts_scope[fs](File, Dir)` (the
> deepest tsconfig above a file) and `ts_path[fs](Dir, Pattern, Rank, Path)`, each Path from the root with its `*` kept. Of the targets the first in the order written that names a
> file of the corpus is the one: the corpus is the source, so a condition whose file is a build output that was
> not scanned is passed over. A bare specifier that names nothing here stays external (js-dataflow.rofl).

Declared as facts:

- <a id="pkg_name"></a>`pkg_name` — no rows: declared so a rule may read it
- <a id="pkg_target"></a>`pkg_target` — no rows: declared so a rule may read it
- <a id="ts_config"></a>`ts_config` — no rows: declared so a rule may read it
- <a id="ts_scope"></a>`ts_scope` — rows from the rules in this file
- <a id="ts_path"></a>`ts_path` — no rows: declared so a rule may read it

> `built_dir[fs](Dir, Name, Source)`: a tsconfig builds into the folder Name of Dir what stands in Source

Declared as facts:

- <a id="built_dir"></a>`built_dir` — no rows: declared so a rule may read it
- <a id="pkg_import"></a>`pkg_import` — no rows: declared so a rule may read it
- <a id="pkg_scope"></a>`pkg_scope` — no rows: declared so a rule may read it

> The resolution is of a text in a file, below the module graph: the texts are what the files write as a specifier
> (`module_ref`: an import's or export's source, `import(s)`; the first argument of a call of `require`), read off
> the roles and not off `site_source`, so the paths it makes with `concat` are made outside the recursion the
> module graph is in (safety.rofl, unbounded_in_recursion).

<a id="bare_spec"></a>`bare_spec`(F, S) either:

1. if [`module_ref`](#module_ref)(X, S) and [`at`](#at)(X, F, something);
2. if [`module_ref`](#module_ref)(X, S) in the type and [`at`](#at)(X, F, something);
3. if all of:
   - [`ref`](#ref)(N, "require");
   - [`callee`](js-jsx.rofl.md#callee)(C, N) in the value;
   - [`nth`](#nth)(C, 0, Y);
   - [`literal`](#literal)(Y, S);
   - `string` is type_of(S);
   - [`at`](#at)(C, F, something).

<a id="bare_text"></a>`bare_text`(S) if all of:
  - [`bare_spec`](#bare_spec)(something, S);
  - L is the length of S;
  - L > 0;
  - C is the character 0 of S;
  - C differs from ".";
  - C differs from "/";
  - C differs from "#".

> the package a text names, and the subpath under it without its leading `.`: `@s/p/x/y` is `@s/p` and `/x/y`,
> as the host writes a subpath of `exports` (`.` is "", `./*` is "/*")

<a id="bare_pkg"></a>`bare_pkg`(S, E, X) either:

1. if all of:
   - [`bare_text`](#bare_text)(S);
   - C is the character 0 of S;
   - C differs from "@";
   - N is the number of segments of S split by "/";
   - N is 1;
   - E is S;
   - X is "";
2. if all of:
   - [`bare_text`](#bare_text)(S);
   - C is the character 0 of S;
   - C differs from "@";
   - N is the number of segments of S split by "/";
   - N > 1;
   - E is the segment 0 of S split by "/";
   - [`pkg_name`](#pkg_name)(something, E);
   - L is the length of S;
   - K is the length of E;
   - R is L - K;
   - X is the substring of S from K of length R;
3. if all of:
   - [`bare_text`](#bare_text)(S);
   - C is the character 0 of S;
   - C is "@";
   - N is the number of segments of S split by "/";
   - N is 2;
   - E is S;
   - X is "";
4. if all of:
   - [`bare_text`](#bare_text)(S);
   - C is the character 0 of S;
   - C is "@";
   - N is the number of segments of S split by "/";
   - N > 2;
   - Y is the segment 0 of S split by "/";
   - B is the segment 1 of S split by "/";
   - Ka is the length of Y;
   - Kb is the length of B;
   - K is Ka + Kb + 1;
   - E is the substring of S from 0 of length K;
   - [`pkg_name`](#pkg_name)(something, E);
   - L is the length of S;
   - R is L - K;
   - X is the substring of S from K of length R.

> the tsconfig that holds a file, the deepest above it, as the scanner found it

`ts_scope`(F, D) if [`ts_scope`](#ts_scope)(F, D) in the fs.

> a `#` specifier is the package's own (`imports` of the package.json that holds the file, `pkg_import[fs](Dir, Key,
> Rank, Path)`, `pkg_scope[fs](File, Dir)`): a key written exactly, else a `#x/*` pattern, the longest prefix first

<a id="hash_text"></a>`hash_text`(S) if all of:
  - [`bare_spec`](#bare_spec)(something, S);
  - L is the length of S;
  - L > 1;
  - C is the character 0 of S;
  - C is "#".

> a pattern against a text: its one `*` standing for what lies between its prefix and its suffix

<a id="glob_try"></a>`glob_try`(Pat, S) either:

1. if all of:
   - [`bare_spec`](#bare_spec)(F, S);
   - [`bare_text`](#bare_text)(S);
   - [`ts_scope`](#ts_scope)(F, D);
   - [`ts_path`](#ts_path)(D, Pat, something, something);
2. if all of:
   - [`bare_pkg`](#bare_pkg)(something, Name, S);
   - [`pkg_name`](#pkg_name)(Dir, Name);
   - [`pkg_target`](#pkg_target)(Dir, Pat, something, something);
3. if all of:
   - [`bare_spec`](#bare_spec)(F, S);
   - [`hash_text`](#hash_text)(S);
   - [`pkg_scope`](#pkg_scope)(F, D);
   - [`pkg_import`](#pkg_import)(D, Pat, something, something).

<a id="glob_fill"></a>`glob_fill`(Pat, Text, Star) if all of:
  - [`glob_try`](#glob_try)(Pat, Text);
  - N is the number of segments of Pat split by "*";
  - N is 2;
  - Pre is the prefix of Pat before "*";
  - Suf is the segment 1 of Pat split by "*";
  - Lp is the length of Pre;
  - Ls is the length of Suf;
  - Lt is the length of Text;
  - M is Lp + Ls;
  - Lt >= M;
  - P2 is the substring of Text from 0 of length Lp;
  - P2 is Pre;
  - Ks is Lt - Ls;
  - S2 is the substring of Text from Ks of length Ls;
  - S2 is Suf;
  - Lm is Lt - Lp - Ls;
  - Star is the substring of Text from Lp of length Lm.

> the paths a text in a file may mean, ranked: a tsconfig's before a package's, an exact pattern before a `*`

<a id="bare_path"></a>`bare_path`(F, S, R, T) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`bare_text`](#bare_text)(S);
  - [`ts_scope`](#ts_scope)(F, D);
  - [`ts_path`](#ts_path)(D, S, R, T).

`bare_path`(F, S, R2, P) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`bare_text`](#bare_text)(S);
  - [`ts_scope`](#ts_scope)(F, D);
  - [`ts_path`](#ts_path)(D, Pat, R, T);
  - [`glob_fill`](#glob_fill)(Pat, S, Star);
  - N is the number of segments of T split by "*";
  - N is 2;
  - X is the prefix of T before "*";
  - B is the segment 1 of T split by "*";
  - AS is concat(X, Star);
  - P is concat(AS, B);
  - R2 is R + 100000.

`bare_path`(F, S, R2, T) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`bare_pkg`](#bare_pkg)(S, Name, Sub);
  - [`pkg_name`](#pkg_name)(Dir, Name);
  - [`pkg_target`](#pkg_target)(Dir, Sub, R, T);
  - R2 is R + 1000000.

`bare_path`(F, S, R2, P) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`bare_pkg`](#bare_pkg)(S, Name, Sub);
  - [`pkg_name`](#pkg_name)(Dir, Name);
  - [`pkg_target`](#pkg_target)(Dir, Pat, R, T);
  - [`glob_fill`](#glob_fill)(Pat, Sub, Star);
  - N is the number of segments of T split by "*";
  - N is 2;
  - X is the prefix of T before "*";
  - B is the segment 1 of T split by "*";
  - AS is concat(X, Star);
  - P is concat(AS, B);
  - R2 is R + 2000000.

`bare_path`(F, S, R, T) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`hash_text`](#hash_text)(S);
  - [`pkg_scope`](#pkg_scope)(F, D);
  - [`pkg_import`](#pkg_import)(D, S, R, T).

`bare_path`(F, S, R2, P) if all of:
  - [`bare_spec`](#bare_spec)(F, S);
  - [`hash_text`](#hash_text)(S);
  - [`pkg_scope`](#pkg_scope)(F, D);
  - [`pkg_import`](#pkg_import)(D, Pat, R, T);
  - [`glob_fill`](#glob_fill)(Pat, S, Star);
  - N is the number of segments of T split by "*";
  - N is 2;
  - X is the prefix of T before "*";
  - B is the segment 1 of T split by "*";
  - AS is concat(X, Star);
  - P is concat(AS, B);
  - Lp is the prefix of Pat before "*";
  - K is the length of Lp;
  - D2 is 1000 - K;
  - R2 is R + 100000 + D2 * 1000.

> a path names a file as TypeScript reads it: `.js` written for `.ts`, itself, an extension left out, a folder's index

<a id="bare_probe"></a>`bare_probe` lists:

| arg 1 | arg 2 |
|---|---|
| "" | 3 |
| ".ts" | 10 |
| ".tsx" | 11 |
| ".js" | 12 |
| ".jsx" | 13 |
| ".mjs" | 14 |
| ".cjs" | 15 |
| "/index.ts" | 20 |
| "/index.tsx" | 21 |
| "/index.js" | 22 |
| "/index.jsx" | 23 |

<a id="bare_cand"></a>`bare_cand`(F, S, T, R2) either:

1. if all of:
   - [`bare_path`](#bare_path)(F, S, R, P);
   - [`bare_probe`](#bare_probe)(X, K);
   - a file T is concat(P, X);
   - some directory [holds the file](#file_at) some text being T;
   - R2 is R * 100 + K;
2. if all of:
   - [`bare_path`](#bare_path)(F, S, R, P);
   - N is the number of segments of P split by ".";
   - N > 1;
   - K is N - 1;
   - Es is the segment K of P split by ".";
   - Es [is written for](#ts_ext) Et at a rank J;
   - L is the length of P;
   - Le is the length of Es;
   - Lb is L - Le;
   - B is the substring of P from 0 of length Lb;
   - a file T is concat(B, Et);
   - some directory [holds the file](#file_at) some text being T;
   - R2 is R * 100 + 1 + J.

<a id="bare_passed"></a>`bare_passed`(F, S, R) if all of:
  - [`bare_cand`](#bare_cand)(F, S, something, R);
  - [`bare_cand`](#bare_cand)(F, S, something, R2);
  - R2 < R.

<a id="bare_file"></a>`bare_file`(F, S, T) if [`bare_cand`](#bare_cand)(F, S, T, R), unless [`bare_passed`](#bare_passed)(F, S, R).

<a id="bare_resolved"></a>`bare_resolved`(I, T) if all of:
  - [the site shape](#site_shape) of a site I is `bare` or `subpath`;
  - [the source text](#site_source) of I is S;
  - I [sits in](#site_file) a file F;
  - [`bare_file`](#bare_file)(F, S, T).

## 4. IMPORT BINDINGS — the four specifier kinds. `imported` may be a

> StringLiteral (`import { "a-b" as c }`): two lines are cheaper than a
> verdict. A default binds `"default"`, a namespace `"*"`.

`import_specifier_node` of A is read through its rules and never stored.

`import_spec` of A and B is read through its rules and never stored.

<a id="import_spec"></a>A site has the import specifier Sp if Sp [names an import](#import_specifier_node) and [`parent`](#parent)(it, Sp).

<a id="spec_local"></a>A node binds locally L if all of:
  - it [names an import](#import_specifier_node);
  - [`target`](#target)(it, N);
  - [`binds`](js-walk.rofl.md#binds)(N, L) in the type.

<a id="spec_imported"></a>A node Sp imports the name M either:

1. if all of:
   - [`decl`](#decl)(Sp, `import`);
   - [`parent`](#parent)(Sp, L);
   - [`pattern_prop`](#pattern_prop)(something, M, L);
2. if all of:
   - Sp [names an import](#import_specifier_node);
   - [`assign`](#assign)(Sp, something, something);
   - M is "*".

> the name of an import_specifier written as an identifier (a string `imported` has none); a default specifier's "default" is not

<a id="spec_key_string"></a>`spec_key_string`(Sp) if all of:
  - a node Sp [names an import](#import_specifier_node);
  - [`parent`](#parent)(Sp, I);
  - [`literal`](#literal)(I, something).

<a id="import_ident_key"></a>`import_ident_key`(Sp, Key) if a node Sp [imports the name](#spec_imported) Key, unless [`spec_key_string`](#spec_key_string)(Sp).

<a id="binding"></a>A site binds the name Local to Imported at a specifier Sp if all of:
  - it [has the import specifier](#import_spec) Sp;
  - Sp [binds locally](#spec_local) Local;
  - Sp [imports the name](#spec_imported) Imported.

## 4b. EXPORT BINDINGS mirror section 4 and read OPPOSITE children: an export

> binds an EXTERNAL name to a name in THIS module, and the two can differ. An
> ExportNamespaceSpecifier carries `exported` and NO `local`, and
> `export * as ns from` is an ExportNamedDeclaration. Nothing here reads
> `source`: the naming question and the edge question are separate. Erasure
> has the same two markers as an import; a namespace specifier carries none
> and is a value binding, correctly.
> A specifier is the member of the program's exports that stands for it: the specifier itself, or for `* as ns` the
> name `ns` under it. A type-only specifier is a member of the types ([type]), a value one of the values; the roles
> merge `export type {X}` and `export {type X}`. A member of a class or a declared name is not under the declaration.

<a id="export_spec"></a>A node E has the export specifier Sp either:

1. if all of:
   - [`program`](#program)(Ns, something);
   - [`has`](js-jsx.rofl.md#has)(Ns, Sp) in the value;
   - [`parent`](#parent)(E, Sp);
   - [`parent`](#parent)(Ns, E);
2. if all of:
   - [`program`](#program)(Ns, something);
   - [`has`](js-jsx.rofl.md#has)(Ns, Sp) in the type;
   - [`parent`](#parent)(E, Sp);
   - [`parent`](#parent)(Ns, E);
3. if all of:
   - [`has`](js-jsx.rofl.md#has)(something, M) in the value;
   - [`value`](#value)(M, Src);
   - [`module_ref`](#module_ref)(Src, something);
   - [`parent`](#parent)(Sp, M);
   - [`parent`](#parent)(E, Sp);
4. if all of:
   - [`has`](js-jsx.rofl.md#has)(something, M) in the type;
   - [`value`](#value)(M, Src);
   - [`module_ref`](#module_ref)(Src, something);
   - [`parent`](#parent)(Sp, M);
   - [`parent`](#parent)(E, Sp).

<a id="export_value_spec"></a>`export_value_spec`(E, Sp) either:

1. if a node E [has the export specifier](#export_spec) Sp and [`has`](js-jsx.rofl.md#has)(something, Sp) in the value;
2. if all of:
   - a node E [has the export specifier](#export_spec) Sp;
   - [`parent`](#parent)(Sp, M);
   - [`has`](js-jsx.rofl.md#has)(something, M) in the value.

<a id="spec_external"></a>A node Sp exports as X either:

1. if some node [has the export specifier](#export_spec) Sp and [`key`](#key)(Sp, X);
2. if some node [has the export specifier](#export_spec) Sp and [`key`](#key)(Sp, X) in the type;
3. if all of:
   - some node [has the export specifier](#export_spec) Sp;
   - [`parent`](#parent)(Sp, M);
   - [`key`](#key)(M, X);
4. if all of:
   - some node [has the export specifier](#export_spec) Sp;
   - [`parent`](#parent)(Sp, M);
   - [`key`](#key)(M, X) in the type.

> the name of a local export is the name it reads; of a re-export the name it destructures from the other module

<a id="spec_internal"></a>A node Sp exports the local L either:

1. if all of:
   - some node [has the export specifier](#export_spec) Sp;
   - [`value`](#value)(Sp, N);
   - [`ref`](#ref)(N, L);
2. if all of:
   - some node [has the export specifier](#export_spec) Sp;
   - [`value`](#value)(Sp, N) in the type;
   - [`ref`](#ref)(N, L);
3. if a node E [has the export specifier](#export_spec) Sp and [`pattern_prop`](#pattern_prop)(E, L, Sp);
4. if all of:
   - some node [has the export specifier](#export_spec) Sp;
   - [`parent`](#parent)(Sp, M);
   - [`value`](#value)(M, Src);
   - [`module_ref`](#module_ref)(Src, something);
   - L is "*".

A node

- <a id="export_binding"></a>exports Internal as External at a node Sp if all of:
  - it [has the export specifier](#export_spec) Sp;
  - Sp [exports as](#spec_external) External;
  - Sp [exports the local](#spec_internal) Internal.
- <a id="export_renamed"></a>renames on export Internal to External if some node [exports](#export_binding) Internal as External at it and External differs from Internal.

> a declaration with no member names its module in the world of types (`import type {} from`, `export type * from`)

<a id="type_sited"></a>`type_sited`(E) if [`module_ref`](#module_ref)(Src, something) in the type and [`parent`](#parent)(E, Src).

<a id="export_value_binding"></a>A node binds a value export at a node Sp if it [exports](#export_binding) some name as some name at Sp and [`export_value_spec`](#export_value_spec)(it, Sp).

> the gates: every specifier yields exactly one external and one internal name
> — none is an unread child, two is a name that is not a function of the node

In the audit:

A node

- <a id="export_binding_missing"></a>has no export binding if some node [has the export specifier](#export_spec) it, unless it [has an export binding](#export_bound).
- <a id="export_binding_conflict"></a>has two export bindings X and B if all of:
  - some node [exports](#export_binding) some name as X at it;
  - some node [exports](#export_binding) some name as B at it;
  - X differs from B.
- <a id="export_internal_conflict"></a>has two internal bindings X and B if all of:
  - some node [exports](#export_binding) X as some name at it;
  - some node [exports](#export_binding) B as some name at it;
  - X differs from B.

## 4c. THE DEFAULT EXPORT — no specifier node to hang a name on. Eight spellings

> split four and four on whether an internal name exists at all: `export
> default 42` offers `default` and nothing is named. The external name is the
> string `"default"`, the same section 4 writes for an ImportDefaultSpecifier,
> so both ends meet on one spelling. `export default q`: the declaration IS
> the name (an identifier has `name` and no `id`), hence the second arm.
> `export default interface I {}` is erased and carries `export_kind`
> "value"; its kind has no site here.

In the code:

<a id="export_default_site"></a>E is a default export site if all of:
  - [`program`](#program)(Ns, something);
  - [`has`](js-jsx.rofl.md#has)(Ns, E) in the value;
  - [`key`](#key)(E, "default");
  - [`parent`](#parent)(Ns, E).

<a id="default_declaration"></a>The default declaration of a node E is a node D if E [is a default export site](#export_default_site) and [`value`](#value)(E, D).

<a id="default_internal"></a>A node E exports by default N either:

1. if all of:
   - [the default declaration](#default_declaration) of E is a node D;
   - [`target`](#target)(D, I);
   - [`binds`](js-walk.rofl.md#binds)(I, N) in the value;
2. if all of:
   - [the default declaration](#default_declaration) of E is a node D;
   - [`parent`](#parent)(D, I);
   - [`binds`](js-walk.rofl.md#binds)(I, N) in the type;
3. if [the default declaration](#default_declaration) of E is a node D and [`ref`](#ref)(D, N).

<a id="default_anonymous"></a>A node exports an anonymous default if [the default declaration](#default_declaration) of it is some node, unless it [has a default internal](#has_default_internal).

<a id="default_export_file"></a>A file F has the default export E if E [is a default export site](#export_default_site) and [`at`](#at)(E, F, something).

> totality, one internal name, one default per module (two in one File is
> what a collision between scanned modules would look like from here)

In the audit:

<a id="default_accounted"></a>A node E is an accounted default either:

1. if E [exports by default](#default_internal) some name;
2. if E [exports an anonymous default](#default_anonymous).

A node

- <a id="default_unaccounted"></a>is an unaccounted default if it [is a default export site](#export_default_site), unless it [is an accounted default](#default_accounted).
- <a id="default_internal_conflict"></a>has two default internals X and B if all of:
  - it [exports by default](#default_internal) X;
  - it [exports by default](#default_internal) B;
  - X differs from B.

<a id="default_conflict"></a>A file F has two default exports X and B if all of:
  - F [has the default export](#default_export_file) X;
  - F [has the default export](#default_export_file) B;
  - X differs from B.

## 5. DEPENDS, FLOWS, EVALUATES. DEPENDS: the file is named. FLOWS: a binding

> that survives erasure (both negations load-bearing, one per marker) or a
> dynamic import carrying the module object. EVALUATES: the body RUNS —
> `import './side'` executes a file and `import type {}` executes nothing,
> and both read as "depends, nothing flows".

In the code:

<a id="value_binding"></a>A site binds a value at a node Sp if all of:
  - it [binds the name](#binding) some name to some name at Sp;
  - [`target`](#target)(Sp, N);
  - [`binds`](js-walk.rofl.md#binds)(N, something) in the value.

<a id="depends"></a>A file F depends on a file T if a site I [means the file](#module_target) T and I [sits in](#site_file) F.

<a id="flows"></a>A file F takes values from a file T either:

1. if all of:
   - a site I [binds a value](#has_value_binding);
   - I [means the file](#module_target) T;
   - I [sits in](#site_file) F;
2. if all of:
   - a node I [is an import site](#import_site) of `dynamic_import`;
   - I [means the file](#module_target) T;
   - I [sits in](#site_file) F;
3. if all of:
   - a node I [is a require site](#require_site);
   - I [means the file](#module_target) T;
   - I [sits in](#site_file) F.

> A SITE RUNS ITS TARGET unless TypeScript erases it or it imports data.
> The roles merge `import type {X}` with `import {type X}`: a name bound in the
> types only is one erased either way. A site ALL of whose specifiers are
> erased evaluates nothing and one with NO specifier evaluates everything
> (`import type {} from` and `export type * from` name their module in the types). A module imported as data (section 9) is read, not run.

<a id="type_only_site"></a>A site I is type only either:

1. if I [has a specifier](#has_specifier), unless I [binds a value](#has_value_binding);
2. if I [is a reexport site](#reexport_site) of `reexport_named`, unless I [reexports a value](#reexport_value);
3. if I [is a module site](#module_site) of some form and [`type_sited`](#type_sited)(I).

A site

- <a id="runs_site"></a>runs its target if it [is a module site](#module_site) of some form and it neither [is type only](#type_only_site) nor [imports a data module](#module_is_data) of some text.
- <a id="evaluates_at"></a>evaluates T if it [runs its target](#runs_site) and it [means the file](#module_target) T.
- <a id="evaluates_unresolved"></a>evaluates a module outside the corpus if it [runs its target](#runs_site), unless it [means the file](#module_target) some file.

<a id="evaluates"></a>A file F evaluates the module T if a site I [evaluates](#evaluates_at) T and I [sits in](#site_file) F.

## 5b. THE RE-EXPORT EDGE, through a different set of markers: the export-all

> forms carry theirs on the DECLARATION with no specifier; the named forms
> carry it in both places, neither implying the other. `export {} from
> './side'` is the side-effect import's twin — measured on node: the file runs
> and nothing flows.

A node

- <a id="reexport_spec"></a>has the reexport specifier Sp if it [is a reexport site](#reexport_site) of `reexport_named` and it [has the export specifier](#export_spec) Sp.
- <a id="reexport_value_spec"></a>reexports a value at a node Sp if it [is a reexport site](#reexport_site) of `reexport_named` and [`export_value_spec`](#export_value_spec)(it, Sp).

<a id="reexport_value"></a>A node E reexports a value either:

1. if E [reexports a value at](#reexport_value_spec) some node;
2. if E [is a reexport site](#reexport_site) of `reexport_all`, unless [`type_sited`](#type_sited)(E).

A file F takes values from a file T if all of:
  - a node E [reexports a value](#reexport_value);
  - E [means the file](#module_target) T;
  - E [sits in](#site_file) F.

> the join: the resolver says which FILE, the specifier which name in it.
> What `export * from` offers is the other file's export list —
> `exports_name` in domains/cs/software/code/js/rules/js-dataflow.rofl, not a module-graph question.
> `"*"` rides the internal column unchanged: the module `export * as ns
> from './m'` offers IS m.

<a id="reexport_offers"></a>A file F reexports Internal of a file T as External if all of:
  - a node E [reexports a value at](#reexport_value_spec) a node Sp;
  - Sp [exports as](#spec_external) External;
  - Sp [exports the local](#spec_internal) Internal;
  - E [means the file](#module_target) T;
  - E [sits in](#site_file) F.

## 5c. WHICH MODULE AN INTERNAL NAME LIVES IN. `export { helper as reHelper }

> from './c'`: `helper` is c's name, not this file's. Under a declaration with
> no `source` the name lives here, under a re-export in the file resolved to,
> and an unresolved re-export is placed by SHAPE, a positive relation.

<a id="export_internal_in"></a>A node Sp has its internal in a file F either:

1. if all of:
   - a node E [has the export specifier](#export_spec) Sp;
   - [`at`](#at)(E, F, something);
   - unless E [is a reexport site](#reexport_site) of `reexport_named`;
2. if a node E [has the reexport specifier](#reexport_spec) Sp and E [resolves to the file](#resolved_import) F.

<a id="export_internal_unplaced"></a>A node has an unplaced internal of a shape Sh if a node E [has the reexport specifier](#reexport_spec) it and E [is unresolved with shape](#unresolved_import) Sh.

<a id="export_internal_elsewhere"></a>A file F exports X from a file T if all of:
  - a node E [exports](#export_binding) some name as X at a node Sp;
  - [`at`](#at)(E, F, something);
  - Sp [has its internal in](#export_internal_in) T;
  - T differs from F.

In the audit:

<a id="has_internal_home"></a>A node Sp has an internal home either:

1. if Sp [has its internal in](#export_internal_in) some file;
2. if Sp [has an unplaced internal](#export_internal_unplaced) of some shape.

<a id="export_internal_homeless"></a>A node has no internal home if some node [exports](#export_binding) some name as some name at it, unless it [has an internal home](#has_internal_home).

## 6. THE FRONTIER, AS A POSITIVE RELATION: every site is resolved or

> unresolved-with-a-shape, and `unaccounted_site` says so.

In the code:

<a id="unresolved_import"></a>A site I is unresolved with shape Sh either:

1. if [the site shape](#site_shape) of I is Sh, unless I [is resolved](js-callgraph.rofl.md#resolved_site);
2. if I [has a computed source](#site_source_computed) and Sh is `computed`.

> what a run over this corpus cannot see: a relative specifier — static,
> dynamic, re-exported or required — that names no file the corpus holds. A
> `never` over the rest holds only as far as these; a package name is not one.

<a id="unresolved_relative"></a>A file F leaves unresolved S at a line L if all of:
  - [the site shape](#site_shape) of a site I is `relative`;
  - [the source text](#site_source) of I is S;
  - I [sits in](#site_file) F;
  - I [sits at line](#site_line) L;
  - unless I [names a file of the code](#has_module_target).

In the audit:

<a id="accounted"></a>A site I is an accounted site either:

1. if I [is resolved](js-callgraph.rofl.md#resolved_site);
2. if I [is unresolved with shape](#unresolved_import) some shape.

<a id="unaccounted_site"></a>A site is an unaccounted site if it [is a module site](#module_site) of some form, unless it [is an accounted site](#accounted).

## 7. THE AUDIT — the model checked against itself; the test plants a defect

> for every row. `resolve_gap`: a shape whose verdict is `resolves` that did
> not, and is not a broken path — a builtin missing from the table.
> `site_without_kind`: the bookkeeping below is keyed on `site_kind`, so a
> site outside it leaves without moving a row, which the re-export forms did.
> Reasons are keyed on (kind, shape): per kind, one excuse satisfied every
> shape and `stale_reason` reported false rows.

A site

- <a id="resolve_gap"></a>is a resolve gap of a shape Sh if all of:
  - it [is unresolved with shape](#unresolved_import) Sh;
  - [`shape_verdict`](js-callgraph.rofl.md#shape_verdict)(Sh, `resolves`) in the main;
  - unless it [is a dangling import](#dangling_import) of some text.
- <a id="site_without_kind"></a>has no site kind if it [is a module site](#module_site) of some form, unless it [has a site kind](#has_site_kind).
- <a id="shape_conflict"></a>has two site shapes X and B if all of:
  - [the site shape](#site_shape) of it is X;
  - [the site shape](#site_shape) of it is B;
  - X differs from B.
- <a id="shape_missing"></a>has no site shape if it [has a literal source](#site_source_literal), unless it [has a shape](js-callgraph.rofl.md#has_shape).

<a id="shape_without_verdict"></a>A shape Sh has no verdict either:

1. if [the site shape](#site_shape) of some site is Sh, unless Sh [has a verdict](#has_verdict);
2. if all of:
   - some site [has a computed source](#site_source_computed);
   - Sh is `computed`;
   - unless `computed` [has a verdict](#has_verdict).

A kind K

- <a id="reason_missing"></a>lacks a reason for a shape Sh with a verdict R if all of:
  - a site I [is unresolved with shape](#unresolved_import) Sh;
  - [the site kind](#site_kind) of I is K;
  - [`shape_verdict`](js-callgraph.rofl.md#shape_verdict)(Sh, R) in the main;
  - R differs from `resolves`;
  - unless K [is unknown](#unknown_because) with Sh in `modules` of `js` because R.
- <a id="reason_unexercised"></a>has an unexercised reason R if K [is unknown](#unknown_because) with a shape Sh in `modules` of `js` because R, unless K [earns the reason](#reason_earned) R.
- <a id="reason_earned"></a>earns the reason R if all of:
  - a site I [is unresolved with shape](#unresolved_import) Sh;
  - [the site kind](#site_kind) of I is K;
  - [`shape_verdict`](js-callgraph.rofl.md#shape_verdict)(Sh, R) in the main.

## 8. THE MODULE'S OWN METADATA. `import.meta` points a module at itself;

> `meta_form` in domains/cs/software/code/js/rules/js-structure.rofl tells it from `new.target`, which
> shares the kind. `import.meta.resolve(spec)` is a specifier in a fifth place
> and NOT modelled: wiring it into `module_site` changes the relation the test
> compares site for site against node's own resolver.

In the code:

<a id="module_meta"></a>A file F has the module meta M if M [has the meta form](js-structure.rofl.md#meta_form) `import_meta` and [`at`](#at)(M, F, something).

In the audit:

## 9. IMPORT ATTRIBUTES — `with { type: "json" }` says what the module IS,

> not where. Hung off the `attributes` field, which import and export
> declarations both have. `type` is the only key ECMAScript defines; an
> unknown key is a `module_attr` row nothing reads. A module imported as data
> is NOT evaluated as code — `effect_of_module` assumes an imported module
> runs, and for these it does not. Two frontiers: an attribute whose parent is
> not a site, and one whose key or value the join could not read.
> oxc's tree: the clause is a node of its own, `with`, and its entries are the attributes; a key is a name or a string

In the code:

<a id="import_attr"></a>X carries Key holding Value if all of:
  - [`node`](#node)(X, `import_attribute`, something);
  - [`child`](#child)(X, `key`, 0, K);
  - [`attr`](#attr)(K, `name` or `value`, Key);
  - [`child`](#child)(X, `value`, 0, V);
  - [`attr`](#attr)(V, `value`, Value).

A node

- <a id="import_attr_of"></a>has the import attribute X if [`child`](#child)(it, `with_clause`, 0, W) and [`child`](#child)(W, `with_entries`, something, X).
- <a id="module_attr"></a>imports with the attribute Key holding Value if it [has the import attribute](#import_attr_of) X and X [carries](#import_attr) Key holding Value.
- <a id="module_is_data"></a>imports a data module of a text T if it [imports the module type](#module_type) T and T differs from "javascript".

In the audit:

<a id="import_attr_unsited"></a>X is unsited if [`node`](#node)(X, `import_attribute`, something), unless some node [has the import attribute](#import_attr_of) X.

<a id="import_attr_unread"></a>X is unread if [`node`](#node)(X, `import_attribute`, something), unless X [carries](#import_attr) some key holding some text.

## 10. AN EXPORT NOBODY IMPORTS. A name a file exports is used where a file of the corpus imports it from there:

> by name, as the default, or through a file that re-exports it (`export { a as b } from`, `export * from`), the use
> carried back by name. A namespace (`import * as ns`) uses the names read off it, and every name once ns is read any other way; a
> file read whole (`import()`, `require`, `export * as ns from`) has every export used. A package's entry (a target its manifest names exactly, `exports`/`source`/`main`, that is a file of
> the corpus) offers its names to the outside. What a file only uses itself is not a use of the export.
>   unused_export[code](Name, File, At, How)   At exports Name from File and no file of the corpus imports it:
>                                              `unused` nobody can, `at_home` nobody but its own file, outside its own
>                                              declaration (take the word `export` off; `unused` is code to delete),
>                                              `public` only a package's entry offers it,
>                                              `by_path` a framework reads the file by where it stands (a route, a page, a tool's config),
>                                              `read_whole` none by its name, and somebody reads the module whole, who may
>                                              take any of them (`ns[k]`, `require`, ns handed on)
>   read_whole[code](File, N)   the module File is read whole at N

In the code:

<a id="export_at"></a>`export_at`(File, Name, M) either:

1. if [`export_member`](js-callgraph.rofl.md#export_member)(File, Name, M);
2. if all of:
   - [`program`](#program)(P, File);
   - [`has`](js-jsx.rofl.md#has)(P, M) in the type;
   - [`key`](#key)(M, Name) in the type.

<a id="import_of"></a>`import_of`(T, Name) if all of:
  - a site D [has the import specifier](#import_spec) Sp;
  - Sp [imports the name](#spec_imported) Name;
  - Name differs from "*";
  - D [means the file](#module_target) T.

> `import * as ns` uses what is read off it (`ns.f`); ns read any other way (handed on, spread, `ns[k]`) uses it whole

<a id="ns_read"></a>`ns_read`(D, T, E) if all of:
  - Local [imports the namespace](js-dataflow.rofl.md#imports_ns) at a site D in File;
  - D [means the file](#module_target) T;
  - a node E [is read at the top of](js-dataflow.rofl.md#top_read) Local and File;
  - unless [`inside`](#inside)(D, E);
  - unless [`of_type_only`](#of_type_only)(E).

> (`typeof ns` in a type names the module and reads nothing of it)

<a id="of_type_only"></a>`of_type_only`(E) if [`unary`](#unary)(something, "typeof", E) in the type.

<a id="ns_key_read"></a>`ns_key_read`(E) if [`ns_read`](#ns_read)(something, something, E) and [`member`](#member)(something, E, something).

`import_of`(T, Key) if [`ns_read`](#ns_read)(something, T, E) and [`member`](#member)(something, E, Key).

<a id="whole_import"></a>`whole_import`(T) if [`read_whole`](#read_whole)(T, something).

<a id="read_whole"></a>`read_whole`(T, E) if [`ns_read`](#ns_read)(something, T, E), unless [`ns_key_read`](#ns_key_read)(E).

> `const { Promises } = await import("./pfs")` uses the names it takes apart

<a id="dyn_key"></a>`dyn_key`(I, Key) if all of:
  - a node I [is an import site](#import_site) of `dynamic_import`;
  - [`awaits`](#awaits)(X, I);
  - D [takes its value from](js-dataflow.rofl.md#decl_value) a node X;
  - D [binds the pattern](js-dataflow.rofl.md#declarator_id) R;
  - [`pattern_prop`](#pattern_prop)(R, Key, something).

<a id="dyn_taken"></a>`dyn_taken`(I) if [`dyn_key`](#dyn_key)(I, something).

`import_of`(T, Key) if [`dyn_key`](#dyn_key)(I, Key) and a site I [means the file](#module_target) T.

> and so do `const m = await import("./job")`, read at its members alone, and `(await import("./job")).run()`

<a id="dyn_read"></a>`dyn_read`(I, X) if all of:
  - a node I [is an import site](#import_site) of `dynamic_import`;
  - [`awaits`](#awaits)(X, I);
  - [`member`](#member)(something, X, something).

`dyn_read`(I, E) if all of:
  - a node I [is an import site](#import_site) of `dynamic_import`;
  - [`awaits`](#awaits)(X, I);
  - a node D [binds](js-dataflow.rofl.md#binder) Name to a node X in File;
  - D [is read by its name](js-dataflow.rofl.md#binder_read) Name in File at a node E;
  - unless [`inside`](#inside)(D, E).

`dyn_key`(I, Key) if all of:
  - [`dyn_read`](#dyn_read)(I, E);
  - [`member`](#member)(something, E, Key);
  - unless [`dyn_else`](#dyn_else)(I).

<a id="dyn_else"></a>`dyn_else`(I) if [`dyn_read`](#dyn_read)(I, E), unless [`read_at_key`](#read_at_key)(E).

<a id="read_at_key"></a>`read_at_key`(E) if [`dyn_read`](#dyn_read)(something, E) and [`member`](#member)(something, E, something).

`read_whole`(T, I) either:

1. if all of:
   - a node I [is an import site](#import_site) of `dynamic_import`;
   - I [means the file](#module_target) T;
   - unless [`dyn_taken`](#dyn_taken)(I);
2. if a node I [is a require site](#require_site) and I [means the file](#module_target) T;
3. if all of:
   - a node I [is a reexport site](#reexport_site) of `reexport_named`;
   - I [has the export specifier](#export_spec) Sp;
   - Sp [exports the local](#spec_internal) "*";
   - I [means the file](#module_target) T.

> a re-export hands the name it offers back to the file it names

<a id="reexport_name"></a>`reexport_name`(F, Ext, T, Int) if all of:
  - a node E [is a reexport site](#reexport_site) of `reexport_named`;
  - E [has the export specifier](#export_spec) Sp;
  - Sp [exports as](#spec_external) Ext;
  - Sp [exports the local](#spec_internal) Int;
  - Int differs from "*";
  - E [means the file](#module_target) T;
  - E [sits in](#site_file) a file F.

<a id="reexport_whole"></a>`reexport_whole`(F, T) if all of:
  - a node E [is a reexport site](#reexport_site) of `reexport_all`;
  - E [means the file](#module_target) T;
  - E [sits in](#site_file) a file F.

<a id="entry_file"></a>`entry_file`(T) if all of:
  - [`pkg_target`](#pkg_target)(something, Sub, something, P);
  - N is the number of segments of Sub split by "*";
  - N is 1;
  - [`bare_probe`](#bare_probe)(X, something);
  - a file T is concat(P, X);
  - some directory [holds the file](#file_at) some text being T.

<a id="export_used"></a>`export_used`(T, Name, `corpus`) if [`import_of`](#import_of)(T, Name).

> an entry offers every name it exports, and every name but the default of a file it re-exports whole

<a id="offers_all"></a>`offers_all`(F) if [`entry_file`](#entry_file)(F).

`offers_all`(T) if [`offers_all`](#offers_all)(F) and [`reexport_whole`](#reexport_whole)(F, T).

`export_used`(F, Name, `public`) if [`entry_file`](#entry_file)(F) and [`export_at`](#export_at)(F, Name, something).

`export_used`(T, Name, `public`) if all of:
  - [`offers_all`](#offers_all)(F);
  - [`reexport_whole`](#reexport_whole)(F, T);
  - [`export_at`](#export_at)(T, Name, something);
  - Name differs from "default".

`export_used`(T, Int, How) if [`export_used`](#export_used)(F, Ext, How) and [`reexport_name`](#reexport_name)(F, Ext, T, Int).

`export_used`(T, Name, How) if all of:
  - [`export_used`](#export_used)(F, Name, How);
  - [`reexport_whole`](#reexport_whole)(F, T);
  - Name differs from "default".

<a id="used_by_corpus"></a>`used_by_corpus`(F, Name) either:

1. if [`used_by_name`](#used_by_name)(F, Name);
2. if [`whole_import`](#whole_import)(F) and [`export_at`](#export_at)(F, Name, something).

<a id="used_by_outside"></a>`used_by_outside`(F, Name) if [`export_used`](#export_used)(F, Name, `public`).

<a id="unused_export"></a>`unused_export`(Name, File, At, N) either:

1. if all of:
   - [`offered_to_none`](#offered_to_none)(Name, File, At);
   - N is `unused`;
   - unless [`used_at_home`](#used_at_home)(At);
   - unless [`taken_by_path`](#taken_by_path)(File, Name);
2. if all of:
   - [`offered_to_none`](#offered_to_none)(Name, File, At);
   - [`used_at_home`](#used_at_home)(At);
   - N is `at_home`;
   - unless [`taken_by_path`](#taken_by_path)(File, Name);
3. if all of:
   - [`offered_to_none`](#offered_to_none)(Name, File, At);
   - [`taken_by_path`](#taken_by_path)(File, Name);
   - N is `by_path`.

> A FILE A FRAMEWORK READS BY WHERE IT STANDS, and nobody imports: `app/x/route.ts` of Next exports GET, a route of React Router its loader.
>   by_folder(Fw, Dir, Kind)   every file under a folder Dir; by_name(Fw, Dir, Base, Kind) the files named Base there; takes_name(Kind, Name)
>   fw_import(Fw, Seg)         the framework is in use where a file imports a package whose first part is Seg

`fw_import` lists:

| arg 1 | arg 2 |
|---|---|
| `next` | "next" |
| `router` | "react-router" |
| `router` | "@react-router" |
| `router` | "@remix-run" |

`by_folder` lists:

| arg 1 | arg 2 | arg 3 |
|---|---|---|
| `next` | "pages" | `next_page` |
| `router` | "routes" | `route` |

`by_name` lists:

| arg 1 | arg 2 | arg 3 | arg 4 |
|---|---|---|---|
| `next` | "app" | "page" | `next_page` |
| `next` | "app" | "layout" | `next_page` |
| `next` | "app" | "template" | `next_page` |
| `next` | "app" | "default" | `next_page` |
| `next` | "app" | "loading" | `next_page` |
| `next` | "app" | "error" | `next_page` |
| `next` | "app" | "global-error" | `next_page` |
| `next` | "app" | "not-found" | `next_page` |
| `next` | "app" | "route" | `next_route` |
| `next` | "app" | "sitemap" | `next_page` |
| `next` | "app" | "robots" | `next_page` |
| `next` | "app" | "manifest" | `next_page` |
| `next` | "app" | "icon" | `next_page` |
| `next` | "app" | "apple-icon" | `next_page` |
| `next` | "app" | "opengraph-image" | `next_page` |
| `next` | "app" | "twitter-image" | `next_page` |
| `router` | "app" | "root" | `route` |
| `router` | "app" | "entry.server" | `entry` |
| `router` | "app" | "routes" | `entry` |

<a id="takes_name"></a>`takes_name` lists:

| arg 1 | arg 2 |
|---|---|
| `next_page` | "default" |
| `next_page` | "metadata" |
| `next_page` | "generateMetadata" |
| `next_page` | "viewport" |
| `next_page` | "generateViewport" |
| `next_page` | "generateStaticParams" |
| `next_page` | "getServerSideProps" |
| `next_page` | "getStaticProps" |
| `next_page` | "getStaticPaths" |
| `next_page` | "alt" |
| `next_page` | "size" |
| `next_page` | "contentType" |
| `next_page` | "generateImageMetadata" |
| `next_page` | "generateSitemaps" |

In the main:

`takes_name`(E, N) either:

1. if [`next_segment`](#next_segment)(N) and E is `next_page`;
2. if [`next_segment`](#next_segment)(N) and E is `next_route`.

`takes_name` lists:

| arg 1 | arg 2 |
|---|---|
| `next_route` | "generateStaticParams" |

`next_segment` includes "dynamic", "dynamicParams", "revalidate", "fetchCache", "runtime", "preferredRegion", "maxDuration", "config".

`takes_name` lists:

| arg 1 | arg 2 |
|---|---|
| `next_route` | "GET" |
| `next_route` | "POST" |
| `next_route` | "PUT" |
| `next_route` | "PATCH" |
| `next_route` | "DELETE" |
| `next_route` | "HEAD" |
| `next_route` | "OPTIONS" |
| `route` | "default" |
| `route` | "loader" |
| `route` | "action" |
| `route` | "clientLoader" |
| `route` | "clientAction" |
| `route` | "meta" |
| `route` | "links" |
| `route` | "headers" |
| `route` | "handle" |
| `route` | "shouldRevalidate" |
| `route` | "ErrorBoundary" |
| `route` | "HydrateFallback" |
| `route` | "Layout" |
| `route` | "middleware" |
| `route` | "clientMiddleware" |
| `route` | "unstable_middleware" |
| `entry` | "default" |
| `entry` | "handleDataRequest" |
| `entry` | "handleError" |
| `entry` | "streamTimeout" |

In the code:

<a id="fw_used"></a>`fw_used`(Fw) if all of:
  - a module S [is an external module](js-dataflow.rofl.md#external_module);
  - Seg is the segment 0 of S split by "/";
  - [`fw_import`](#fw_import)(Fw, Seg).

Declared as facts:

- <a id="fw_import"></a>`fw_import` — rows in this file
- <a id="by_folder"></a>`by_folder` — rows in this file
- <a id="by_name"></a>`by_name` — rows in this file
- <a id="next_segment"></a>`next_segment` — rows in this file

> (only the files that offer what nobody takes are looked at, part by part of their paths)

<a id="offers_path"></a>`offers_path`(F) if [`offered_to_none`](#offered_to_none)(something, F, something).

<a id="path_part"></a>`path_part`(F, E, G) either:

1. if [`offers_path`](#offers_path)(F), G is the segment 0 of F split by "/", and E is 0;
2. if all of:
   - [`path_part`](#path_part)(F, K, something);
   - N is the number of segments of F split by "/";
   - E is K + 1;
   - E < N;
   - G is the segment E of F split by "/".

<a id="path_last"></a>`path_last`(F, L) if [`path_part`](#path_part)(F, K, L), N is the number of segments of F split by "/", and K is N - 1.

`code_ext` includes "ts", "tsx", "js", "jsx", "mjs", "mts".

In the main:

<a id="written_base"></a>`written_base`(L, B) if all of:
  - [`by_name`](#by_name)(something, something, B, something);
  - [`code_ext`](#code_ext)(X);
  - L is concat(B, concat(".", X)).

In the code:

<a id="taken_by_path"></a>`taken_by_path`(F, Name) either:

1. if all of:
   - [`fw_used`](#fw_used)(Fw);
   - [`by_folder`](#by_folder)(Fw, Dir, Kind);
   - [`path_part`](#path_part)(F, something, Dir);
   - [`takes_name`](#takes_name)(Kind, Name);
   - [`offered_to_none`](#offered_to_none)(Name, F, something);
2. if all of:
   - [`fw_used`](#fw_used)(Fw);
   - [`by_name`](#by_name)(Fw, Dir, B, Kind);
   - [`written_base`](#written_base)(L, B);
   - [`path_last`](#path_last)(F, L);
   - [`path_part`](#path_part)(F, something, Dir);
   - [`takes_name`](#takes_name)(Kind, Name);
   - [`offered_to_none`](#offered_to_none)(Name, F, something).

Declared as facts:

- <a id="code_ext"></a>`code_ext` — rows in this file

> (`vitest.config.ts`, `source.config.ts`: the tool of that name reads its default)

`taken_by_path`(F, "default") if all of:
  - [`offered_to_none`](#offered_to_none)("default", F, something);
  - [`path_last`](#path_last)(F, L);
  - N is the number of segments of L split by ".";
  - N is 3;
  - C is the segment 1 of L split by ".";
  - C is "config".

<a id="offered_to_none"></a>`offered_to_none`(Name, File, At) if all of:
  - [`export_at`](#export_at)(File, Name, At);
  - unless [`used_by_corpus`](#used_by_corpus)(File, Name);
  - unless [`used_by_outside`](#used_by_outside)(File, Name).

> the name At is written by in its own file: `renamed` of `export { renamed as b }`, else the one it is offered by

<a id="home_value"></a>`home_value`(At, File, V) if [`offered_to_none`](#offered_to_none)(something, File, At) and [`value`](#value)(At, V).

<a id="home_name"></a>`home_name`(At, File, V, L) either:

1. if [`home_value`](#home_value)(At, File, V) and [`ref`](#ref)(V, L);
2. if [`home_value`](#home_value)(At, File, V) and V [answers to](js-callgraph.rofl.md#fn_name) L;
3. if all of:
   - [`home_value`](#home_value)(At, File, V);
   - [`key`](#key)(At, L);
   - unless [`ref`](#ref)(V, something).

<a id="used_at_home"></a>`used_at_home`(At) either:

1. if all of:
   - [`home_name`](#home_name)(At, File, V, L);
   - a node E [is read at the top of](js-dataflow.rofl.md#top_read) a name L and File;
   - [`ref`](#ref)(E, L);
   - [`parent`](#parent)(D, V);
   - unless [`inside`](#inside)(D, E);
2. if all of:
   - [`offered_to_none`](#offered_to_none)(L, File, At);
   - [`value`](#value)(At, V) in the type;
   - [`ref`](#ref)(E, L) in the type;
   - [`at`](#at)(E, File, something);
   - [`parent`](#parent)(D, V);
   - unless [`inside`](#inside)(D, E).

`unused_export`(Name, File, At, N) either:

1. if all of:
   - [`export_at`](#export_at)(File, Name, At);
   - [`used_by_outside`](#used_by_outside)(File, Name);
   - N is `public`;
   - unless [`used_by_corpus`](#used_by_corpus)(File, Name);
2. if all of:
   - [`whole_import`](#whole_import)(File);
   - [`export_at`](#export_at)(File, Name, At);
   - N is `read_whole`;
   - unless [`used_by_name`](#used_by_name)(File, Name).

<a id="used_by_name"></a>`used_by_name`(File, Name) if [`export_used`](#export_used)(File, Name, `corpus`).

> 1 trailing comments on rule lines are not carried over.


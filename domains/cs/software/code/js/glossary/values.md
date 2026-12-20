# Values: arguments, objects, literals

Ask first the ready word for what a call is handed: `sends[field]("fetch", Call, Path, Value)` gives each field two
deep (`method`, `headers.Accept`, `body.title`; a FormData's `append`, `JSON.stringify(o)` read as o's fields), each
at its line, with each literal it may be and where its value is made (js-fields.rofl). What every call of a
function hands one parameter: `passes[field]("at", "index", Call, Value)`, the same way. Where a setting or an
environment variable is read and where its value goes: `config_use[taint]("STORAGE_LOCAL_PATH", Read, Use)`. Write the rules below only for what it does not say.

- `arg_at[flow](Site, I, A)`: argument I (from 0) of a call is node A.
- `member_value[flow](O, Key, V)`: object O has Key with value V (an object literal, a spread, an assignment, a
  `defineProperty`).
- `literal[value](N, V)`: node N is the literal V (a string, a number, `true`, `null`).
- `lit_of[flow](E, V)`: the literal E evaluates to through the flow (a constant, a concatenation).
- `node_of[flow](E, N)`: the node whose value E may hold (a variable to what was assigned to it).

The method of every `fetch` that gives one:

    method(C, M) :- api_at[effect](C, "fetch", ""), arg_at[flow](C, 1, O), member_value[flow](O, "method", V),
                    literal[value](V, M).

2 rows: TTDStreamFetch.ts:101 `"POST"`, PublishLibrary.tsx:318 `"post"`. The fields of an options object are
`member_value[flow](O, Key, _)` (headers, body, signal, cache...). The keys a FormData is filled with:

    form(C, Key) :- member_call[flow](C, _, "append"), arg_at[flow](C, 0, K), literal[value](K, Key).

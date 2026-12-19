# Writes of a field

Ask first the ready word: `writes_field[field]("isDeleted", true, Site)` is every write of the field with that value,
`o.k = v` and `{ k: v }` alike, the value followed through the flow (js-fields.rofl).

- `obj_prop[code](O, P, V)`: object literal O has property P with value node V; `key_name[code](P, Key)` its name.
- `member_value[flow](O, Key, V)`: the same and every other way a field gets a value ([values.md](values.md)).
- `assign_op[code](A, L, R)`: an assignment `L = R`; `member[value](L, Obj, Key)` when L is `obj.Key`.

Where `isDeleted` is set to `true` (an update object passed to `mutateElement`, a spread copy):

    deleted(O) :- obj_prop[code](O, P, V), key_name[code](P, "isDeleted"), literal[value](V, true).

18 objects on excalidraw, each at its line (actionDeleteSelected.tsx:80, restore.ts:160, delta.ts:760, ...).

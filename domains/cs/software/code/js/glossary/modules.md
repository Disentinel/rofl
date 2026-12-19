# Modules: exports and imports

Ask first the ready word: `unused_export[code](Name, "src/utils.ts", At, How)` is each export of a file no file imports,
through barrels and re-exports (How `unused`, or `public` where only a package's entry offers it).

- `exports_name[code](F, Name, File)`: File exports Name, defined by node F.
- `imports_name[code](Local, Name, Decl, File)`: File imports Name (as Local).
- `export_spec[code](E, Spec)`, `import_local[code](Local, Decl, File)`: the import and export statements.

The exports of a file no other file imports:

    unused(Name) :- exports_name[code](_, Name, "common/src/utils.ts"), not imported(Name).
    imported(Name) :- imports_name[code](_, Name, _, File), File != "common/src/utils.ts".

14 names on excalidraw (`setFeatureFlag`, `isPrimitive`, `safelyParseJSON`, ...). Tests left out of the scan
count as no importer.

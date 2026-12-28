"""python3 scanners/model_asked.py MODEL_FILE...: who names a relation of the model outside of it, `named_outside(P, B, Who)`, Who
`use` (a script, a library, a guide, another model) or `test` (examples/). What the model writes of itself, its rendered docs, the
goldens and the ledgers are no readers. A name in book `main` counts as a call `p(`; any other as `p[b]`."""
import re, subprocess, sys

model = set(sys.argv[1:])
SKIP = re.compile(r"^(facts/(goldens|findings|worklist|features)|node_modules/|docs/(releases/|review))|/js/docs/|/(lint|met)\.rofl$|-phrases\.rofl$|^models/engine/(model-|defects)|\.(png|svg|lock|json|tgz)$")
word = re.compile(r"\b([a-z]\w*)(?:\[([a-z_]\w*)\])?\(")
made, seen = set(), {}
for f in model:
    for m in word.finditer(open(f, encoding="utf8").read()):
        made.add((m[1], m[2] or "main"))
for f in subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout.split("\n"):
    if not f or f in model or SKIP.search(f):
        continue
    try:
        text = open(f, encoding="utf8").read()
    except (UnicodeDecodeError, FileNotFoundError, IsADirectoryError):
        continue
    who = "test" if f.startswith("examples/") else "use"
    for m in re.finditer(r"\b([a-z]\w*)(?:\[([a-z_]\w*)\])?(?=\(|[`'\", ]|$)", text, re.M):
        q = (m[1], m[2] or "main")
        if q in made and (m[2] or (f.endswith(".rofl") and text[m.end():m.end() + 1] == "(")):
            seen.setdefault((q, who), f)
print("edb(named_outside).")
for ((p, b), who), f in sorted(seen.items()):
    print(f'named_outside({p}, {b}, {who}, "{f}").')

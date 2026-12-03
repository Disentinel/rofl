# The samples of scripts/stacks.sh: how many threads worked in each, and where the main thread worked alone, what it did.
import collections, re, sys

IDLE = re.compile(r'futex|syscall|park|[Cc]ondvar|wait|nanosleep|epoll|lll_lock')
KINDS = [('putting heads', 'put_many|put_new'), ('witnesses', 'support_many|support_of'), ('disk wall', 'disk_bytes'),
         ('naming premises', 'name_prems'), ('derived_by', 'write_derived_by|defer_derived'),
         ('walls', 'charge_row|memory_met|note_heap'), ('concluding, rest', 'pages_conclude_many|conclude_put|concluded'),
         ('filing news', r'pages\.rs:file|idset|by_rel'), ('solving on main', 'pages_solve|solve_ro|pages_leaf'),
         ('closures', 'vforests|vclosure|forest'), ('loading', 'load_files|add_facts|load_program|load_each'),
         ('keeping', 'keep|kept'), ('answering', 'answers|answer'), ('lower stage cuts', 'volumes|lower_stage')]

def frames(lines):
    out = []
    for l in lines:
        m = re.search(r'#\d+\s+(?:0x[0-9a-f]+ in )?(.*?) \(\) at rofl/src/(\S+?):\d+', l)
        if m:
            out.append(re.sub(r'<.*', '', m.group(1)) + '@' + m.group(2))
    return out

samples, alone, busy = 0, 0, collections.Counter()
kinds, rest = collections.Counter(), collections.Counter()
for s in open(sys.argv[1]).read().split('===='):
    threads = re.split(r'^Thread ', s, flags=re.M)[1:]
    if not threads:
        continue
    samples += 1
    n, main = 0, None
    for t in threads:
        lines = [l for l in t.splitlines() if l.startswith('#')]
        idle = bool(IDLE.search(' '.join(lines[:5])))
        if t.startswith('1 '):
            main = (lines, idle)
        n += not idle
    busy[n] += 1
    if main and not main[1] and n == 1:
        alone += 1
        j = ' '.join(frames(main[0]))
        for name, pat in KINDS:
            if re.search(pat, j):
                kinds[name] += 1
                break
        else:
            kinds['other'] += 1
            rest[' < '.join(frames(main[0])[:3])] += 1
print(f'{samples} samples; threads working: ' + ', '.join(f'{k}: {v}' for k, v in sorted(busy.items())))
print(f'main thread alone in {alone} ({100 * alone / max(samples, 1):.0f}%), doing:')
for k, v in kinds.most_common():
    print(f'  {v:5d} {100 * v / max(alone, 1):5.1f}%  {k}')
for k, v in rest.most_common(10):
    print(f'        {v} {k}')

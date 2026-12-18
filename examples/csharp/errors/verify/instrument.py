# instrument.py SRC DST — copies the fixture, each handler's body opened by a call of Trace.Caught(file, line of the
# `catch`, what it took) on the line of its `{`, so that every line keeps its number; a handler that names nothing it
# took is given a name.
import os, re, sys
src, dst = sys.argv[1], sys.argv[2]
for d, _, fs in os.walk(src):
    for f in fs:
        if not f.endswith('.cs'):
            continue
        rel = os.path.relpath(os.path.join(d, f), src)
        lines = open(os.path.join(d, f)).read().split('\n')
        for i, l in enumerate(lines[:-1]):
            if re.match(r'\s*catch\b', l) and lines[i + 1].strip() == '{':
                m = re.match(r'\s*catch\s*\(\s*[\w.<>]+\s+(\w+)\s*\)', l)
                if m:
                    name = m.group(1)
                else:
                    name = '__took'
                    l = re.sub(r'catch\s*\(\s*([\w.<>]+)\s*\)', r'catch (\1 __took)', l)
                    l = re.sub(r'catch\s*$', 'catch (System.Exception __took)', l)
                    lines[i] = l
                lines[i + 1] += ' Trace.Caught("%s", %d, %s);' % (rel, i + 1, name)
        os.makedirs(os.path.dirname(os.path.join(dst, rel)), exist_ok=True)
        open(os.path.join(dst, rel), 'w').write('\n'.join(lines))

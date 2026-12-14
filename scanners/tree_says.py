#!/usr/bin/env python3
"""The facts models/process/mgmt/tree.rofl reads: says(F, W) for each word of its write_off/3, with in_dir(F, D), and
tracked(P) for each path of its oss_file/2 that git tracks.   usage: scanners/tree_says.py [REPO]"""
import json, os, re, subprocess, sys

repo = sys.argv[1] if len(sys.argv) > 1 else '.'
model = open(os.path.join(os.path.dirname(__file__), '..', 'models/process/mgmt/tree.rofl')).read()
git = lambda *a: subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True).stdout.split('\n')
q = json.dumps
print('edb(says). edb(tracked). edb(in_dir).')
for w in sorted(set(re.findall(r'^write_off\("((?:[^"\\]|\\.)*)"', model, re.M))):
    for f in filter(None, git('grep', '-l', '-i', '-F', w)):
        print(f'says({q(f)}, {q(w)}).  in_dir({q(f)}, {q(os.path.dirname(f))}).')
tracked = set(git('ls-files'))
for p in re.findall(r'^oss_file\(\w+, "([^"]+)"\)', model, re.M):
    if p in tracked:
        print(f'tracked({q(p)}).')

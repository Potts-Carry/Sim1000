# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
import json, subprocess, sys
shard, of = int(sys.argv[1]), int(sys.argv[2])
faults = json.load(open('.github/trial/faults.txt', encoding='utf-8'))[shard - 1::of]
def test(crates):
    c = ['cargo', 'test', '--locked', '--no-fail-fast', '--lib'] + [x for n in crates for x in ('-p', n)]
    return subprocess.run(c, capture_output=True, text=True, encoding='utf-8')
r = test(['sim1000-aircraft', 'sim1000-simulate'])
print('without a fault', 'passes' if r.returncode == 0 else 'FAILS ' + r.stdout[-2000:] + r.stderr[-2000:], flush=True)
if r.returncode: sys.exit(1)
wrong = []
for name, path, a, b, more, crates in faults:
    s = open(path, encoding='utf-8', newline='').read()
    assert s.count(a) == 1, name
    t = s.replace(a, b)
    for x, y in more: t = t.replace(x, y, 1)
    try: open(path, 'w', encoding='utf-8', newline='').write(t); r = test(crates)
    finally: open(path, 'w', encoding='utf-8', newline='').write(s)
    failed = [l.split()[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
    ok = bool(failed) and 'could not compile' not in r.stderr
    if not ok: wrong.append(name)
    print('caught' if ok else 'NOT CAUGHT', '|', name, '|', ', '.join(failed), '' if ok else r.stderr[-900:], flush=True)
print(len(faults), 'faults, wrong:', wrong); sys.exit(bool(wrong))

"""faults.py LIST: puts each fault into the tree, one at a time, and says whether the tests of its package fail."""
import pathlib, subprocess, sys
def tests(package):
    out = subprocess.run(['cargo', 'test', '--locked', '-q', '-p', package], capture_output=True, text=True)
    log = out.stdout + out.stderr
    if 'test result: FAILED' in log: return 'caught', log
    if 'overflowed its stack' in log: return 'caught by the stack', log
    if out.returncode == 0: return 'MISSED', log
    return 'no build', log
lines = [[c.replace('<T>', '\t').replace('\\n', '\n') for c in l.rstrip('\n').split('\t')] for l in open(sys.argv[1], encoding='utf8', newline='') if l.strip()]
for package in sorted({l[0] for l in lines}):
    said, log = tests(package)
    print('without a fault:', package, 'passes' if said == 'MISSED' else 'FAILS\n' + log, flush=True)
    if said != 'MISSED': sys.exit(1)
for package, file, old, new in lines:
    path = pathlib.Path('crates') / package / 'src' / file
    keep = path.read_bytes(); text = keep.decode('utf8')
    if text.count(old) != 1: print(f'not applied ({text.count(old)}): {package} {old}', flush=True); continue
    path.write_bytes(text.replace(old, new).encode('utf8'))
    said, log = tests(package)
    path.write_bytes(keep)
    print(f'{said}: {package} {old} -> {new}', flush=True)
    if said == 'no build': print('\n'.join(log.splitlines()[-25:]), flush=True)

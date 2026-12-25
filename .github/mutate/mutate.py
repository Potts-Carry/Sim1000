"""mutate.py ROOT RESULT CRATE..: one small change at a time in each source line, and whether a test sees it."""
import re, subprocess, sys, os, glob
root, result, *crates = sys.argv[1:]
swaps = [(r' <= ', ' < '), (r' >= ', ' > '), (r'(?<![-<]) < (?!=)', ' <= '), (r'(?<![-=>]) > (?!=)', ' >= '),
         (r' == ', ' != '), (r' != ', ' == '), (r' \+ ', ' - '), (r'(?<!=) - ', ' + '), (r' \* ', ' / '), (r' / ', ' * '),
         (r' && ', ' || '), (r' \|\| ', ' && '), (r'\.max\(', '.min('), (r'\.min\(', '.max('),
         (r'\bsaturating_add\(1\)', 'saturating_add(2)'), (r'\bsaturating_sub\(1\)', 'saturating_sub(0)'), (r'(?<=[ (])-(?=[a-z])', '')]
done = set()
if os.path.exists(result):
    done = {l.split('\t')[1] for l in open(result, encoding='utf-8')}
out = open(result, 'a', encoding='utf-8')
packages = [x for c in crates for x in ('-p', os.path.basename(c))]
for c in crates:
    for path in sorted(glob.glob(f'{root}/{c}/src/**/*.rs', recursive=True)):
        path = path.replace('\\', '/')
        if not re.search(os.environ.get('MUTATE_ONLY', '.'), path) or '/tests' in path or path.endswith('seen.rs'): continue
        text = open(path, encoding='utf-8', newline='').read()
        lines = text.split('\n')
        for n, line in enumerate(lines):
            if line.strip().startswith('//') or 'fn ' in line and '->' in line and '{' not in line: continue
            for pattern, to in swaps:
                for m in re.finditer(pattern, line):
                    new = line[:m.start()] + to + line[m.end():]
                    key = f'{path[len(root)+1:]}:{n+1}:{m.start()} {line.strip()} => {new.strip()}'
                    if key in done or re.search(r'(impl|dyn|Fn|<\'|where)', line) and '+' in m.group(): continue
                    open(path, 'w', encoding='utf-8', newline='').write('\n'.join(lines[:n] + [new] + lines[n+1:]))
                    try:
                        r = subprocess.run(['cargo', *os.environ.get('MUTATE_ARGS', '').split(), 'test', '-q', '--lib', *packages], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=170)
                        text_out = r.stdout + r.stderr
                        verdict = 'MISSED' if r.returncode == 0 else 'seen' if 'test result: FAILED' in text_out else 'no build'
                    except subprocess.TimeoutExpired: verdict = 'seen (endless)'
                    finally: open(path, 'w', encoding='utf-8', newline='').write(text)
                    out.write(f'{verdict}\t{key}\n'); out.flush()

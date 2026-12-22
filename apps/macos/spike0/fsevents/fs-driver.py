# Creates a synthetic repository, runs git actions while fs-watch logs, and reports latency and event counts.
# Run: python3 -I fs-driver.py <workdir> <fs-watch binary> <latency>
import os, subprocess, sys, time, shutil

work, watch, latency = sys.argv[1], sys.argv[2], sys.argv[3]
repo = os.path.join(work, 'repo')
log = os.path.join(work, 'events.log')
env = dict(os.environ, GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_SYSTEM='/dev/null', GIT_AUTHOR_NAME='t', GIT_AUTHOR_EMAIL='t@t', GIT_COMMITTER_NAME='t', GIT_COMMITTER_EMAIL='t@t')

def git(*a, **k):
    return subprocess.run(['git', '-C', repo, '-c', 'core.fsmonitor=false', '-c', 'gc.auto=0', '-c', 'maintenance.auto=false', *a], env=dict(env, **k.get('env', {})), capture_output=True, text=True)

if os.path.exists(repo): shutil.rmtree(repo)
os.makedirs(repo)
subprocess.run(['git', 'init', '-q', '-b', 'main', repo], env=env)
t = time.time()
for d in range(300):
    p = os.path.join(repo, 'src', f'dir{d:03d}')
    os.makedirs(p)
    for f in range(100):
        with open(os.path.join(p, f'file{f:03d}.txt'), 'w') as fh: fh.write(f'{d} {f}\n' * 5)
print(f'created 30000 files in {time.time()-t:.1f}s')
t = time.time(); git('add', '-A'); git('commit', '-q', '-m', 'init'); print(f'initial add and commit {time.time()-t:.1f}s')

out = open(log, 'w')
proc = subprocess.Popen([watch, repo, latency], stdout=out, stderr=subprocess.STDOUT)
time.sleep(1.5)

marks = []
def action(label, fn, settle=1.2):
    start = time.time(); fn(); end = time.time()
    marks.append((label, start, end)); time.sleep(settle)

tracked = os.path.join(repo, 'src', 'dir001', 'file001.txt')
action('modify tracked file', lambda: open(tracked, 'a').write('x\n'))
action('create untracked file', lambda: open(os.path.join(repo, 'new.txt'), 'w').write('n\n'))
action('git add', lambda: git('add', 'src/dir001/file001.txt'))
action('git commit', lambda: git('commit', '-q', '-m', 'c2'))
action('git status (default, may refresh the index)', lambda: git('status', '--porcelain=v2', '--branch'))
action('git status 5x (default)', lambda: [git('status', '--porcelain=v2', '--branch') for _ in range(5)])
action('git status 5x (optional locks off)', lambda: [git('status', '--porcelain=v2', '--branch', env={'GIT_OPTIONAL_LOCKS': '0'}) for _ in range(5)])
action('git checkout -b topic', lambda: git('checkout', '-q', '-b', 'topic'))
action('git switch main (nothing differs)', lambda: git('switch', '-q', 'main'))
def many():
    git('checkout', '-q', '-b', 'wide')
    for d in range(5):
        for f in range(100):
            with open(os.path.join(repo, 'src', f'dir{d:03d}', f'file{f:03d}.txt'), 'a') as fh: fh.write('y\n')
    git('commit', '-q', '-a', '-m', 'wide'); git('switch', '-q', 'main')
action('branch switch that rewrites 500 files', many, 2.0)
action('git fetch (no remote, local only: git log)', lambda: git('log', '--oneline', '-n', '50'))

time.sleep(1); proc.terminate(); proc.wait(); out.close()
events = []
for line in open(log):
    p = line.split(' ', 2)
    if len(p) == 3 and p[0].replace('.', '').isdigit(): events.append((float(p[0]), p[2].strip()))
print(f'\n{len(events)} events in total, latency setting {latency}s\n')
print(f'{"action":48} {"first event":>12} {"events":>7} {".git":>6} {"tree":>6}  .git paths')
for label, start, end in marks:
    window = [e for e in events if start <= e[0] <= end + 1.1]
    first = (min(e[0] for e in window) - start) * 1000 if window else None
    g = [e for e in window if '/.git/' in e[1] or e[1].endswith('/.git')]
    names = sorted({e[1].split('/.git/')[-1].split('/')[0] if '/.git/' in e[1] else '.git' for e in g})
    print(f'{label:48} {("%.0f ms" % first) if first is not None else "none":>12} {len(window):>7} {len(g):>6} {len(window)-len(g):>6}  {",".join(names)[:60]}')

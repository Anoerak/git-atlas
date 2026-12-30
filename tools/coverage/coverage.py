#!/usr/bin/env python3
"""Keeps the coverage of each app in docs/coverage.json and the table in README.md in step with it.

  coverage.py record PLATFORM LCOV --tool TEXT [--files-total N] [--group-regex RE] [--only-under PREFIX]
                                                                   read an LCOV file, store the totals, rewrite the table;
                                                                   RE has one group that names the part a file belongs to;
                                                                   only files whose path starts with PREFIX are counted
  coverage.py render                                               rewrite the table from docs/coverage.json
  coverage.py check                                                fail when the table is not what docs/coverage.json says

Run it with python3 -I. Standard library only.
"""
import argparse
import datetime
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
DATA = os.path.join(ROOT, 'docs', 'coverage.json')
README = os.path.join(ROOT, 'README.md')
START, END = '<!-- coverage:start -->', '<!-- coverage:end -->'

MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

# platform id, name in the table, command that measures it, what its parts are
PLATFORMS = [
    ('vscode', 'VS Code extension', 'make vscode-coverage', 'folder'),
    ('macos', 'macOS app', 'make macos-coverage', 'folder'),
    ('linux', 'Linux app', 'make linux-coverage', 'crate'),
    ('zed', 'Zed extension', None, None),
]
NO_TESTS = {'zed'}


def parse_lcov(text, group=None, only_under=None):
    """Sums the records of an LCOV file: lines, functions and branches found and hit, and the number of files.

    With a compiled regex, the lines of each file are also counted for the part that the regex names in its first group."""
    totals = {'LF': 0, 'LH': 0, 'FNF': 0, 'FNH': 0, 'BRF': 0, 'BRH': 0}
    files = 0
    parts = {}
    part = None
    skip = False
    for line in text.splitlines():
        key, _, value = line.partition(':')
        if key == 'SF':
            skip = bool(only_under) and not value.startswith(only_under)
            if not skip:
                files += 1
                found = group.search(value) if group else None
                part = found.group(1) if found else 'other'
        elif key in totals and not skip:
            totals[key] += int(value)
            if group and key in ('LF', 'LH'):
                parts.setdefault(part, {'LF': 0, 'LH': 0})[key] += int(value)
    return totals, files, {name: percent(p['LH'], p['LF']) for name, p in sorted(parts.items()) if p['LF']}


def percent(hit, found):
    return round(100.0 * hit / found, 1) if found else None


def git_state():
    def run(*args):
        return subprocess.run(['git', '-C', ROOT, *args], capture_output=True, text=True, check=True).stdout.strip()
    try:
        commit = run('rev-parse', '--short', 'HEAD')
        # The two files this tool writes do not make the tree dirty.
        dirty = bool(run('status', '--porcelain', '--untracked-files=no', '--', '.', ':!README.md', ':!docs/coverage.json'))
    except (OSError, subprocess.CalledProcessError):
        return 'unknown'
    return commit + ('+' if dirty else '')


def load():
    if not os.path.exists(DATA):
        return {'platforms': {}}
    with open(DATA, encoding='utf-8') as handle:
        return json.load(handle)


def write_atomic(path, text):
    temp = path + '.tmp'
    with open(temp, 'w', encoding='utf-8') as handle:
        handle.write(text)
    os.replace(temp, path)


def cell(value):
    return '-' if value is None else f'{value:.1f}%'


def sources(entry):
    if entry.get('files_total'):
        return f"{entry['files']} of {entry['files_total']} files, those the tests load"
    return f"{entry['files']} files"


def table(data):
    rows = ['| App | Lines | Functions | Branches | Source files | Measured |', '| --- | ---: | ---: | ---: | --- | --- |']
    for key, name, command, _ in PLATFORMS:
        entry = data.get('platforms', {}).get(key)
        if key in NO_TESTS:
            rows.append(f'| {name} | no tests yet | | | | |')
        elif not entry:
            rows.append(f'| {name} | not measured yet | | | | `{command}` |')
        else:
            day = datetime.date.fromisoformat(entry['date'])
            when = f'{day.day} {MONTHS[day.month - 1]} {day.year}'
            rows.append(f"| {name} | {cell(entry['lines'])} | {cell(entry['functions'])} | {cell(entry['branches'])} "
                        f"| {sources(entry)} | {when}, `{entry['commit']}`, {entry['tool']} |")
    return '\n'.join(rows)


def parts_lines(data):
    lines = []
    for key, name, _, label in PLATFORMS:
        parts = (data.get('platforms', {}).get(key) or {}).get('parts')
        if parts:
            lines.append(f'- {name}, by {label}: ' + ', '.join(f'`{part}` {cell(value)}' for part, value in parts.items()))
    return ('\n\nShare of lines by part:\n\n' + '\n'.join(lines)) if lines else ''


def render_into(readme, data):
    block = f'{START}\n{table(data)}{parts_lines(data)}\n{END}'
    pattern = re.compile(re.escape(START) + r'.*?' + re.escape(END), re.S)
    if not pattern.search(readme):
        raise SystemExit(f'README.md has no {START} and {END} markers')
    return pattern.sub(lambda _: block, readme, count=1)


def read_readme():
    with open(README, encoding='utf-8') as handle:
        return handle.read()


def record(args):
    keys = [key for key, _, _, _ in PLATFORMS]
    if args.platform not in keys or args.platform in NO_TESTS:
        raise SystemExit(f'platform must be one of: {", ".join(k for k in keys if k not in NO_TESTS)}')
    with open(args.lcov, encoding='utf-8') as handle:
        totals, files, parts = parse_lcov(handle.read(), re.compile(args.group_regex) if args.group_regex else None, args.only_under)
    if not files or not totals['LF']:
        raise SystemExit(f'{args.lcov} holds no coverage data')
    data = load()
    data.setdefault('platforms', {})[args.platform] = {
        'lines': percent(totals['LH'], totals['LF']),
        'functions': percent(totals['FNH'], totals['FNF']),
        'branches': percent(totals['BRH'], totals['BRF']),
        'files': files,
        'files_total': args.files_total,
        'parts': parts or None,
        'tool': args.tool,
        'commit': git_state(),
        'date': datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
    }
    write_atomic(DATA, json.dumps(data, indent=2, ensure_ascii=False) + '\n')
    write_atomic(README, render_into(read_readme(), data))
    entry = data['platforms'][args.platform]
    print(f"{args.platform}: lines {cell(entry['lines'])}, functions {cell(entry['functions'])}, branches {cell(entry['branches'])}")


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest='command', required=True)
    one = sub.add_parser('record')
    one.add_argument('platform')
    one.add_argument('lcov')
    one.add_argument('--tool', required=True)
    one.add_argument('--files-total', type=int)
    one.add_argument('--group-regex')
    one.add_argument('--only-under')
    sub.add_parser('render')
    sub.add_parser('check')
    args = parser.parse_args(argv)
    if args.command == 'record':
        record(args)
    elif args.command == 'render':
        write_atomic(README, render_into(read_readme(), load()))
    else:
        current = read_readme()
        if render_into(current, load()) != current:
            raise SystemExit('The coverage table in README.md is not what docs/coverage.json says. Run: python3 -I tools/coverage/coverage.py render')
        print('The coverage table matches docs/coverage.json')


if __name__ == '__main__':
    main(sys.argv[1:])

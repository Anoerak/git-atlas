#!/usr/bin/env python3
"""Tests of coverage.py. Run: python3 -I tools/coverage/test_coverage.py"""
import contextlib
import importlib.util
import io
import json
import os
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('coverage_tool', os.path.join(HERE, 'coverage.py'))
tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tool)

LCOV = """TN:
SF:/src/a.ts
FNF:4
FNH:3
LF:10
LH:9
BRF:6
BRH:3
end_of_record
SF:/src/b.ts
FNF:1
FNH:1
LF:10
LH:10
BRF:0
BRH:0
end_of_record
"""

ENTRY = {'lines': 95.0, 'functions': 80.0, 'branches': None, 'files': 2, 'files_total': 5, 'tool': 'Node v1', 'commit': 'abc1234', 'date': '2026-12-30'}
README = f'# Title\n\n{tool.START}\nold\n{tool.END}\n\nafter\n'


class Coverage(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.readme = os.path.join(self.dir.name, 'README.md')
        self.data = os.path.join(self.dir.name, 'coverage.json')
        tool.README, tool.DATA = self.readme, self.data

    def test_parse_sums_every_record(self):
        totals, files, parts = tool.parse_lcov(LCOV)
        self.assertEqual(files, 2)
        self.assertEqual(parts, {})
        self.assertEqual((totals['LF'], totals['LH'], totals['FNF'], totals['FNH'], totals['BRF'], totals['BRH']), (20, 19, 5, 4, 6, 3))

    def test_parse_names_the_part_of_each_file(self):
        _, _, parts = tool.parse_lcov(LCOV, tool.re.compile(r'/src/([ab])\.ts'))
        self.assertEqual(parts, {'a': 90.0, 'b': 100.0})
        _, _, parts = tool.parse_lcov(LCOV, tool.re.compile(r'/nothing/(x)'))
        self.assertEqual(parts, {'other': 95.0})

    def test_parse_counts_only_the_files_under_a_prefix(self):
        totals, files, _ = tool.parse_lcov(LCOV, only_under='/src/b')
        self.assertEqual((files, totals['LF'], totals['LH'], totals['FNF']), (1, 10, 10, 1))
        totals, files, _ = tool.parse_lcov(LCOV, only_under='/elsewhere/')
        self.assertEqual((files, totals['LF']), (0, 0))

    def test_percent_has_one_decimal_and_none_without_data(self):
        self.assertEqual(tool.percent(19, 20), 95.0)
        self.assertEqual(tool.percent(1, 3), 33.3)
        self.assertIsNone(tool.percent(0, 0))

    def test_table_rows_for_measured_missing_and_untested(self):
        text = tool.table({'platforms': {'vscode': ENTRY}})
        self.assertIn('| VS Code extension | 95.0% | 80.0% | - | 2 of 5 files, those the tests load | 30 Dec 2026, `abc1234`, Node v1 |', text)
        self.assertIn('| macOS app | not measured yet | | | | `make macos-coverage` |', text)
        self.assertIn('| Zed extension | no tests yet |', text)

    def test_parts_are_listed_under_the_table(self):
        entry = dict(ENTRY, parts={'core': 99.0, 'host': 50.5})
        text = tool.render_into(README, {'platforms': {'vscode': entry}})
        self.assertIn('- VS Code extension, by folder: `core` 99.0%, `host` 50.5%', text)
        self.assertNotIn('Share of lines by part', tool.render_into(README, {'platforms': {'vscode': ENTRY}}))

    def test_render_replaces_only_the_marked_section_and_is_stable(self):
        once = tool.render_into(README, {'platforms': {'vscode': ENTRY}})
        self.assertTrue(once.startswith('# Title\n\n' + tool.START))
        self.assertTrue(once.endswith(tool.END + '\n\nafter\n'))
        self.assertNotIn('\nold\n', once)
        self.assertEqual(tool.render_into(once, {'platforms': {'vscode': ENTRY}}), once)

    def test_render_without_markers_stops(self):
        with self.assertRaises(SystemExit):
            tool.render_into('# no markers\n', {})

    def run_main(self, *argv):
        with contextlib.redirect_stdout(io.StringIO()):
            tool.main(list(argv))

    def test_record_writes_the_data_and_the_table_and_check_agrees(self):
        with open(self.readme, 'w', encoding='utf-8') as handle:
            handle.write(README)
        lcov = os.path.join(self.dir.name, 'lcov.info')
        with open(lcov, 'w', encoding='utf-8') as handle:
            handle.write(LCOV)
        self.run_main('record', 'linux', lcov, '--tool', 'rustc 1', '--files-total', '9', '--group-regex', r'/src/([ab])\.ts')
        with open(self.data, encoding='utf-8') as handle:
            stored = json.load(handle)['platforms']['linux']
        self.assertEqual((stored['lines'], stored['functions'], stored['branches'], stored['files'], stored['files_total']), (95.0, 80.0, 50.0, 2, 9))
        self.assertEqual(stored['parts'], {'a': 90.0, 'b': 100.0})
        self.run_main('check')
        with open(self.readme, 'a', encoding='utf-8') as handle:
            handle.write('x')
        with open(self.readme, encoding='utf-8') as handle:
            drifted = handle.read().replace('95.0%', '99.0%')
        with open(self.readme, 'w', encoding='utf-8') as handle:
            handle.write(drifted)
        with self.assertRaises(SystemExit):
            self.run_main('check')

    def test_record_refuses_an_empty_report_and_a_platform_without_tests(self):
        empty = os.path.join(self.dir.name, 'empty.info')
        with open(empty, 'w', encoding='utf-8') as handle:
            handle.write('TN:\n')
        with self.assertRaises(SystemExit):
            self.run_main('record', 'vscode', empty, '--tool', 'x')
        with self.assertRaises(SystemExit):
            self.run_main('record', 'zed', empty, '--tool', 'x')


if __name__ == '__main__':
    unittest.main()

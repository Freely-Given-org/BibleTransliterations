#!/usr/bin/env python3
"""Compare Python and freshly built Rust on a command table's Replace column.

Write a trial copy, leaving comments, line endings, and other fields intact.
The original command table is never overwritten. The copy is for inspection:
its H tags still describe the original Hebrew input.
"""
import argparse
import csv
import importlib.util
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'Python'))
import BibleTransliterations as bt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input', type=Path)
    parser.add_argument('--rust-library', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    parser.add_argument('--baseline-json', type=Path,
                        help='Optional previously captured rows with line/source/before fields')
    args = parser.parse_args()
    paths = [args.input.resolve(), args.output.resolve(), args.report.resolve()]
    if len(set(paths)) != len(paths):
        parser.error('Input, output, and report must be separate files')

    spec = importlib.util.spec_from_file_location('bible_transliterations', args.rust_library.resolve())
    rust = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(rust)
    bt.load_transliteration_table('Hebrew')
    baseline = {}
    if args.baseline_json:
        baseline = {row['line']: row for row in json.loads(args.baseline_json.read_text(encoding='utf-8'))}

    source_bytes = args.input.read_bytes()
    lines = source_bytes.decode('utf-8').splitlines(keepends=True)
    headers = lines[0].lstrip('\ufeff').rstrip('\r\n').split('\t')
    search_index, replace_index = headers.index('Search'), headers.index('Replace')
    report = []
    checked_rows = 0
    for line_number, line in enumerate(lines[1:], 2):
        body = line.rstrip('\r\n')
        if not body or body.startswith('#'):
            continue
        fields = body.split('\t')
        if len(fields) <= replace_index:
            raise ValueError(f'Line {line_number}: missing Replace column')
        original = fields[replace_index]
        checked_rows += 1
        if not any('א' <= c <= 'ת' for c in original):
            if rust.transliterate_Hebrew(original) != original:
                raise AssertionError(f'Line {line_number}: non-Hebrew text changed')
            continue
        search = fields[search_index]
        capitalise = bool(search) and search[0].isupper()
        python_result = bt.transliterate_Hebrew(original, capitalise_hebrew=capitalise)
        rust_result = rust.transliterate_Hebrew(original, capitalise_hebrew=capitalise)
        if python_result != rust_result:
            raise AssertionError(f'Line {line_number}: Python {python_result!r} != Rust {rust_result!r}')
        if any('\u0590' <= c <= '\u05ff' for c in python_result):
            raise AssertionError(f'Line {line_number}: Hebrew remains in {python_result!r}')
        old = baseline.get(line_number)
        if old and old['source'] != original:
            raise ValueError(f'Line {line_number}: baseline source differs')
        before = old['before'] if old else ''
        report.append((line_number, search, original, before, python_result, rust_result,
                       str(before != python_result) if old else ''))
        fields[replace_index] = python_result
        lines[line_number - 1] = '\t'.join(fields) + line[len(body):]

    # Finish all validation before producing either output.
    if args.input.read_bytes() != source_bytes:
        raise RuntimeError('Input changed during validation')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(''.join(lines).encode('utf-8'))
    with args.report.open('w', encoding='utf-8', newline='') as target:
        writer = csv.writer(target, delimiter='\t', lineterminator='\n')
        writer.writerow(('Line', 'Search', 'Hebrew', 'Before', 'Python', 'Rust', 'Changed'))
        writer.writerows(report)
    print(f'Validated {checked_rows:,} Replace entries; {len(report):,} Hebrew entries agree in Python and Rust.')
    if baseline:
        print(f'{sum(row[-1] == "True" for row in report):,} Hebrew entries changed from baseline.')
    print(f'Trial table: {args.output}\nReport: {args.report}')


if __name__ == '__main__':
    main()

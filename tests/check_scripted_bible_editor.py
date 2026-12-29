#!/usr/bin/env python3
"""Test the actual editor executable with an OET names table and temporary ESFM.

Only temporary files are written. Loading the entire command table checks for
leftover Hebrew in every H-tagged replacement, including unused commands.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--editor', type=Path, required=True)
    parser.add_argument('--command-table', type=Path, required=True)
    args = parser.parse_args()
    cases = (
        ('NEH', 3, 18, 'Bavvai Bavai', 'Bavvay Bavvay'),
        ('EZR', 2, 57, 'Pochereth Pokereth', 'Pokeret Pokeret'),
        ('JDG', 7, 10, 'Purah', 'Purāh'),
        ('NUM', 26, 5, 'Pallu the_Palluite[s]', 'Pallūʼ the_Palluʼī'),
    )
    with tempfile.TemporaryDirectory(prefix='transliteration-editor-') as folder:
        root = Path(folder)
        (root / 'input').mkdir()
        control = root / 'ScriptedBibleEditor.control.toml'
        control.write_text(
            'title = "Hebrew transliteration regression test"\n'
            'inputFolder = "input"\n'
            'inputFilenameTemplate = "BBB_gloss.ESFM"\n'
            'outputFolder = "output"\n'
            'outputFilenameTemplate = "OET-LV_BBB.ESFM"\n'
            'clearOutputFolder = false\n'
            'createOutputFolder = true\n'
            'insertSBEditorRemLine = false\n'
            '[commandTables]\n'
            f'restoreNames = {json.dumps(str(args.command_table.resolve()))}\n',
            encoding='utf-8',
        )
        expected = {}
        for book, chapter, verse, before, after in cases:
            prefix = f'\\id {book}\n\\c {chapter}\n\\v {verse} '
            (root / 'input' / f'{book}_gloss.ESFM').write_text(prefix + before + '\n', encoding='utf-8')
            expected[book] = prefix + after + '\n'
        result = subprocess.run([str(args.editor.resolve()), str(control), '-qe'],
                                capture_output=True, text=True, encoding='utf-8', check=True)
        if 'Critical:' in result.stderr or 'left-overs' in result.stdout:
            raise AssertionError(f'Editor reported transliteration errors:\n{result.stdout}{result.stderr}')
        for book, text in expected.items():
            actual = (root / 'output' / f'OET-LV_{book}.ESFM').read_text(encoding='utf-8')
            if actual != text:
                raise AssertionError(f'{book}: expected {text!r}, got {actual!r}')
    print('Editor integration passed: all names loaded without leftover Hebrew; '
          'Bavvai/Bavai, Pochereth/Pokereth, Purah, and Pallu/Palluite[s] replaced correctly.')


if __name__ == '__main__':
    main()

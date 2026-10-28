"""Shared Hebrew regression cases (also executed by cargo test)."""
import csv
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'Python'))
import BibleTransliterations as bt


class HebrewTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        bt.load_transliteration_table('Hebrew')

    def test_regressions(self):
        with (ROOT / 'tests/hebrew_regressions.tsv').open(encoding='utf-8') as source:
            for row in csv.DictReader(source, delimiter='\t'):
                for capitalise, expected in ((False, row['lower']), (True, row['capitalised'])):
                    with self.subTest(hebrew=row['hebrew'], capitalise=capitalise):
                        self.assertEqual(bt.transliterate_Hebrew(row['hebrew'], capitalise), expected)

    def test_lexical_table(self):
        with (ROOT / 'sourceTables/HebrewQamatsQatan.tsv').open(encoding='utf-8') as source:
            rows = list(csv.DictReader(source, delimiter='\t'))
        self.assertEqual(len(rows), len(bt.hebrew_qamats_qatan_words), 'Duplicate lexical keys')
        for row in rows:
            word = row['hbo']
            with self.subTest(word=word):
                self.assertEqual(word, bt._hebrew_word_key(word))
                self.assertTrue(all(0 <= index < word.count('ָ')
                                    for index in bt.hebrew_qamats_qatan_words[word]))
                marked = bt._mark_hebrew_qamats_qatan(word)
                self.assertIn('ׇ', marked)
                self.assertEqual(bt._mark_hebrew_qamats_qatan(marked), marked)
                self.assertEqual(bt.transliterate_Hebrew(word), bt.transliterate_Hebrew(marked))

    def test_genesis_passage(self):
        expected = [word for word in bt.Expected_Gen_1_result_words if word]
        self.assertEqual(bt.transliterate_Hebrew(bt.Genesis_1).split(), expected)


if __name__ == '__main__':
    unittest.main()

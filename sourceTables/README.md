# Bible Transliterations Source Tables

These are the main tables for the Biblical Hebrew
and Koine Greek transliterations to English.

`Hebrew.tsv` and `Greek.tsv` are TSV files with original-language characters
in the named source column and English transliteration in the `en` column.
Other columns contain metadata and comments.
We have tried to include both NFD and NFC forms
in the tables so that both will work.

We are open to extending these to other major and minor languages --
just submit a merge request.

We use the IETF BCP47 language tags --
see https://en.wikipedia.org/wiki/IETF_language_tag.

## Hebrew qamats qatan words

`HebrewQamatsQatan.tsv` records attested short **o** vowels in word forms where
ordinary U+05B8 qamats does not distinguish **a** from **o**. It is shared by
Python and Rust, and currently covers 43 forms encountered in the OET names
table (including `כָּל` in Col-hozeh).

- `hbo`: the whole pointed word, using ordinary qamats. Within each consonant
  cluster, vowel points, dagesh, and shin/sin dots are sorted by code point.
  Accents, meteg, rafe, extraordinary dots, and word joiners are omitted from
  this lookup key. No consonants or vowel points are discarded.
- `qamats`: comma-separated, zero-based indexes among the word's qamats vowels
  that should be short **o**. For example, `יָרָבְעָם` has index `1`, preserving
  the first and last long **a** vowels.
- `reference`: the Strong number in the evidence source.
- `name`: a familiar name for human review; it is not used by the algorithm.

The forms were checked against the explicit U+05C7 spellings in
[Open Scriptures Hebrew Bible Project, HebrewStrong.xml](https://github.com/openscriptures/HebrewLexicon/blob/master/HebrewStrong.xml).
Credit: Open Scriptures Hebrew Bible Project, distributed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); Strong's original
dictionary text is public domain. Only the relevant word forms and reference
identifiers are represented here. There is no runtime dependency on that project.
For the grammatical distinction, see
[Gesenius, §9u–v](https://en.wikisource.org/wiki/Gesenius%27_Hebrew_Grammar/9).

Add only verified complete forms. Do not add generic substring substitutions
such as `ָCְ` → `oC`: a following shewa can be vocal after long **a**.
Add regression cases in `tests/hebrew_regressions.tsv` with independently checked
lowercase and capitalised results, then run both test suites. Cargo automatically
rebuilds the embedded Rust data when either Hebrew table changes.

# Bible Transliterations

[![Licence](https://img.shields.io/github/license/Freely-Given-org/BibleTransliterations?label=licence)](https://github.com/Freely-Given-org/BibleTransliterations/blob/main/LICENSE)

**A modern-Unicode scheme for transliterating Biblical Hebrew and Koine Greek, aimed at non-academic, English-speaking users**

As well as providing our recommended transliteration tables in various forms,
we will also aim to provide
small software library packages with transliteration functions.

## Background

There are a large number of transliteration schemes for taking Hebrew and Greek words
(which use two different alphabetic systems)
and displaying them in English/Roman letters so they are more readable/pronounceable
by those who are not readers of Hebrew or Greek themselves.

Many of those schemes pre-date modern Unicode characters and
many are aimed at academic/university-level readers.

Here we aim to propose a modern Unicode scheme that may be
more readable/intuitive for the average Bible reader
who hasn't studied the original Biblical languages.
For example, we propose using the vowels with macrons
for the long vowels (e.g., ā for long a).
We plan to repurpose letters with ligatures (rather than diacritics)
to represent different consonants, etc., (e.g., using ᶄ rather than say ǩ or ḳ).
We will also make other changes and simplifications
such as switching from traditionally using **ph** to using **f**
for the single Greek letter _phi_ (ɸ).

## Biblical Hebrew

Hebrew (and also Aramaic) is a right-to-left language,
but transliterations will be left-to-right.
There are twenty-two Hebrew consonants
(English has twenty-one consonant letters)
plus some special forms used for a few letters when in the final position in a word.
Fluent Hebrew readers are quite used to reading text
consisting of only these consonant letters,
e.g., without (most) vowels even being marked.
Of course, as a language that is many thousands of years old,
Hebrew lettering and pronounciation have both changed over the millenia,
including some consonants being repurposed to indicate vowels.
Later again, small marks (pointing) were made above, below, and even inside
the Hebrew consonant letters.
Our transliteration scheme will include both consonants and vowels
as we are used to in modern English spelling.

Hebrew does not have UPPERCASE or CAPITAL letters at the beginning
of sentences or names (nor even for God or YHWH, by the way).
Our transliteration scheme (aimed at English readers)
will use the minimum of capital letters as we're used to,
i.e., we will use them at the start of sentences
and for proper names
(but not necessarily for god -- this is nothing to do with respect or lack of it,
simply trying to represent the original Hebrew as much as normal/non-religious
English conventions will allow).

### Some references

There's many more -- just use your search engine!

https://en.wikipedia.org/wiki/Hebrew_alphabet
https://www.chabad.org/library/article_cdo/aid/4069287/jewish/The-Hebrew-Alphabet.htm
https://brill.com/fileasset/downloads_static/static_fonts_scholarlyhebrewtransliteration.pdf
https://www.crivoice.org/terms/transliteration.html
https://bible.org/netbible/index.htm?hebrewtl.htm

### Qamats qatan and names

The vowel mark `ָ` can represent either long **a** or short **o**. Ordinary
pointed text often does not distinguish them; changing every qamats before
shewa to **o** would corrupt words such as Darius (`דָּרְיָוֶשׁ`).
Both implementations use [a shared list of attested word forms](sourceTables/HebrewQamatsQatan.tsv)
to resolve known short **o** vowels before applying the character table.
Explicit qamats qatan (`ׇ`, U+05C7) also produces short `o`. The existing
short-vowel processing then removes a following silent shewa.

Examples with `capitalise_hebrew=True`:

| Hebrew | Previous output | Corrected output | Simplified reader spelling |
| --- | --- | --- | --- |
| עָתְנִיאֵל | ˊĀtənīʼēl | ˊOtnīʼēl | Otniel |
| קָרְחִי | Qārəḩī | Qorḩī | Korhi |
| מָרְדְּכַי | Mārəddəkay | Mordəkay | Mordekai |
| גָּלְיַת | Gāləyat | Golyat | Golyat |

The library still returns the project's existing detailed transliteration;
the last column illustrates a possible downstream simplification. This fix
does not change the public APIs or introduce a new display style.
Cantillation and meteg marks are removed before character-table matching,
so they cannot interrupt vowel combinations such as hiriq + yod (`ִי` → `ī`).
The consonantal vav in Bavvai (`בַּוַּי`) is also handled.
Pointed pe with holam or qubuts is handled in either Unicode point order:
`פֹּכֶרֶת` / `פֹּכֶרֶת` → `Pokeret` and `פֻּרָה` / `פֻּרָה` → `Purāh`.
The dagesh belongs to the consonant and must not survive as a Hebrew mark
after the vowel has been transliterated.

This is conservative lexical disambiguation, not a complete Hebrew pronunciation
analyser. Only listed whole word forms are inferred, including components
separated by spaces, hyphens, or maqaf. Attached prefixes and inflected forms
need their own entries; unlisted ambiguous qamats retain `ā`. For an unlisted
short **o**, supply explicit U+05C7 or add a verified form to the shared list.
The [source-table documentation](sourceTables/README.md) describes its format
and evidence.

### Testing Python and Rust

From the repository root:

```sh
python3 -m unittest discover -s tests -v
cargo test --manifest-path Rust/Cargo.toml --locked
```

Both suites use [the same Hebrew regression cases](tests/hebrew_regressions.tsv),
covering the reported names, explicit qamats qatan, long **a** counterexamples,
accents, point order, successive shewas, capitalization, compounds, HTML,
aliases, word joiners, and word boundaries. They also validate the lexical
table and the Genesis passage; Rust retains its Greek and other existing tests.
Edit `Rust/lib.src.rs`, not `Rust/src/lib.rs`: the latter is regenerated by
`Rust/build_static_tables.py`, also run automatically by Cargo.

To test an OET command table against both implementations, first build the Rust
Python extension with the Python interpreter used to run the checker. On Linux:

```sh
PYO3_PYTHON=python3 cargo build --manifest-path Rust/Cargo.toml --locked
python3 tests/check_name_table.py \
  /srv/FreelyGiven/OpenEnglishTranslation--OET/scripts/ScriptedOTUpdates/restoreNames.commandTable.tsv \
  --rust-library Rust/target/debug/libbible_transliterations.so \
  --output derivedFiles/restoreNames.transliterated.commandTable.tsv \
  --report derivedFiles/restoreNames.transliteration-report.tsv
```

The checker capitalizes according to `Search`, checks Python/Rust agreement and
absence of leftover Hebrew, and writes a trial copy with only `Replace` fields
changed. It preserves comments, other fields, and line endings. It never
overwrites the input. The trial copy is for review: its original `H` tags are
retained, so it should not replace the production command table.
The report contains every active Hebrew replacement, with both results. An
optional `--baseline-json` adds earlier outputs and change indicators; each
baseline record must contain `line`, `source`, and `before` fields. The saved
2026-10-28 trial checked 2,782 active Hebrew replacements and found 60 changed
entries, including the two Bavvai/Bavai entries that previously failed in Python.

### Rebuilding applications that use the Rust library

Rust applications such as ScriptedBibleEditor embed this library and its tables
in their executable. Rebuilding this library alone, or reinstalling its Python
extension, does not update an existing editor executable. Rebuild the consuming
application after changing the library or its data tables:

```sh
cargo build --release --manifest-path ../ScriptedBibleEditor/Rust/scripted_bible_editor/Cargo.toml
```

Any outer makefile must also make that executable depend on this crate's Rust
sources, build script, table generator, Cargo manifest/lockfile, and
`sourceTables/*.tsv` (including `HebrewQamatsQatan.tsv`). Otherwise Make can rerun
the Bible-editing stage with an old executable without ever invoking Cargo.
Cargo checks its dependency graph only when the build command actually runs.

To check the executable actually used by the OET makefile, including loading
the full current names table, run:

```sh
python3 tests/check_scripted_bible_editor.py \
  --editor ../ScriptedBibleEditor/Rust/scripted_bible_editor/target/release/scripted_bible_editor \
  --command-table ../OpenEnglishTranslation--OET/scripts/ScriptedOTUpdates/restoreNames.commandTable.tsv
```

This integration check uses temporary ESFM files for Nehemiah 3:18, Ezra 2:57,
and Judges 7:10. It rejects leftover Hebrew diagnostics and verifies the five
reported replacements. It does not regenerate or clear the OET output folders.

## Koine Greek

The Greek used to write the "New Testament" manuscripts
was the every-day, household Greek of the day.
The New Testament was written around two-thousand years ago,
and has changed since then like all languages.
It now contains seventeen consonants and seven vowels,
plus (like Hebrew) some special forms used for a few letters when in the final position in a word.
These days both UPPERCASE (CAPITAL) and lowercase letters
are regularly used, although they weren't originally.

### Some references

There's many more -- just use your search engine!

https://en.wikipedia.org/wiki/Koine_Greek
https://greekforall.com/learn-biblical-greek-grammar/biblical-greek-alphabet/

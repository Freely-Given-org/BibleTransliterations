# Bible Transliterations Derived Files

Apart from this ReadMe,
none of the files in this folder should be manually edited.
They are derived from the tables in the _sourceTables_ folder or from trial
inputs processed with those tables.

`restoreNames.transliterated.commandTable.tsv` is a review copy of the OET
names table with transliterated `Replace` entries. Its `H` flags are preserved
from the input, so it is not a replacement production command table.
`restoreNames.transliteration-report.tsv` records Python/Rust agreement and,
when a baseline was supplied, before/after results. See the root README for
the command to regenerate these files. The original OET table is left intact.

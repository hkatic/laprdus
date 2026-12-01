---
paths:
  - "src/common/languages/pl/**"
  - "data/pl/**"
  - "tools/formant/polish*"
  - "examples/polish_*.rs"
---
# Polish

Written on 2026-12-01 for the branch `lang-pl` (Polish as the fifth language, from `dev` on 2026-11-30). Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file. The rules, their sources and their examples are in "4b. Polish" of `docs/formant.md`; the work, its order and the questions for the Polish tester in `TODO.md` ("Polish").

## Working on Polish

The maintainer's decisions of 2026-11-30, standing until they say otherwise:

- **The target is the exemplary norm** (norma wzorcowa) of standard Polish. Base every rule and every word on the sources below and name the source in the code comment and in `docs/formant.md` (4b). Never write a stress, a reading or a rule from memory. Where the sources give two variants as equally correct, code one, say which and why in the comment, and put the other on the tester's list in `TODO.md`; a variant WSJP or WSPP marks as colloquial (pot.) is never the one coded.
- **Sources**: WSJP (wsjp.pl, *Wielki słownik języka polskiego PAN*, by its entry number, and *Zasady opracowania WSJP PAN* 2.5 for the notation of its pronunciations); B. Dunaj, "Zasady poprawnej wymowy polskiej", *Język Polski* 86/3 (2006), by its sections; the Rada Języka Polskiego's *Zasady pisowni i interpunkcji polskiej* (2026; abbreviations 6.1-6.3, acronyms 7, numbers, dates and hours 11, letter names 7.1); the ZPE lesson on stress and the University of Gdańsk's advice; the PWN language advice; SGJP for every word form (its Morfeusz 2 dump, `C:\Users\hrvoj\laprdus-sources\polish\sgjp\sgjp-20261115.tab`); wordfreq for frequencies; the Unicode CLDR 49 Polish data; WikiPron only as a cross-check; Jassem 1992 and Nowak 2006 for the vowel y. Not sources: forums, general web pages, memory.
- **WSJP by script**: `tools/formant/polish_wsjp.py lookup <words.txt> <out.tsv>` fetches each entry once, two seconds apart, and keeps the pages in `C:\Users\hrvoj\laprdus-sources\polish\wsjp\cache`; only the pronunciation and the stress facts are taken, with the entry named.
- **The other four languages must not move.** Polish lives in `src/common/languages/pl/` and uses no other language's folder; a change to shared code goes in as a hook whose default is the old behaviour, and is checked with the old/new comparison of the frozen corpus and `tests/golden/hooks.jsonl` (`bash build/golden/compare.sh`; never `golden.py record`): every rendering of hr, sr, bs and sl the same.
- **The Polish tester** (named by role only) gets the NVDA add-on, the SAPI5 installer and the Android APK. Their reports go into `ISSUES.md` and `TODO.md` before work on them starts; their description of how a word sounds is the specification, and where it departs from the dictionaries, follow it and say so.

## Where things are

- `frontend.rs` (`process()`, the alphabet, capitals and acronyms, the announcements, the sound of a letter alone), `phonemize.rs` (letters to phones, voicing: Dunaj 2006), `stress.rs` (the place of the stress and its classes of exceptions), `lexicon.rs` (the notation `'`, `-`, `=`, `*`; `HAND_ENTRIES`, each with its source), `words.rs` (letter, symbol and character names; clitics, prepositions, set phrases), `numerals.rs` and `nouns.rs` (numerals and their agreement, ordinals, dates, hours, telephone numbers, units and currencies), `abbreviations.rs` (`Rules::rewrite_text`: abbreviations, Roman numerals), `rules.rs`, `tests.rs` (a table per rule with its source).
- `tables/` (sorted lines, read with `text::table`): `onsets.txt`, `codas.txt`, `short.txt` (`polish_words.py capitals`), `mobile_guard.txt` (`stress`), `numerals.txt`, `ordinals.txt`, `nouns.txt`, `prepositions.txt`, `units.txt` (`numbers`), `ika_stems.txt` and `wsjp.txt` (`wsjp`: WSJP's readings where the rules read otherwise, every SGJP form, each line with its WSJP entry); each written by `tools/formant/polish_words.py` from SGJP, wordfreq and the WSJP lookups: edit the generator, not the table. `HAND_ENTRIES` win over `wsjp.txt`.
- `data/pl/emoji.json`: the CLDR's Polish names for speech of the bundled emoji (`polish_words.py emoji`), staged as `emoji_pl.json` by `cargo xtask data` and shipped by every platform.
- The six phones of Polish (`Y`, `Wn`, `Jn`, `SoftS`, `SoftZ`, `DzPl`) are at the end of `Ph` in `src/common/formant/phones.rs`; the recorded voices make units for y, ś, ź and dz on first use (`concatenative/unit_bank.rs`, `examples/recorded_units.rs`).
- `examples/polish_phones.rs` prints the phones of sentences (`--ipa` for the cross-check), `examples/polish_numbers.rs` how a sentence's numbers and abbreviations are read.

## Checking

```bash
cargo test --release -p laprdus --lib languages::pl
cargo test --release --test formant polish
cargo test --release --test recorded polish
echo "Dzień dobry, jak się masz?" | cargo run --release --example polish_phones
echo "Mam 21 lat, ur. 7.10.2005 r." | cargo run --release --example polish_numbers
python -X utf8 tools/formant/polish_words.py crosscheck <pol_latn_broad.tsv>
```

## The platforms

Every platform speaks Polish: the C API (index 4, `pl-PL`), the CLI (`-L pl`), the SAPI5 token "Laprdus Polish" (0x0415), the NVDA driver's Language setting and its automatic language switching, the global plugin's speech filter (`LAPRDUS_LANGUAGES`), Android (`Language.kt`, 90 system voices), Apple (90 provider voices) and Speech Dispatcher (`pl-PL` in `laprdus.conf`; the packages do not make Laprdus the default module for Polish). The interfaces are in Polish too: the installer (Inno Setup's `Polish.isl` and the `polish.*` messages), the Configurator (the `LANG_POLISH` string table), the NVDA add-on (`locale/pl/LC_MESSAGES/nvda.po` and the manual `addon/doc/pl/readme.md`), Android (`values-pl`), Apple (`pl` in `Localizable.xcstrings`). They are a first translation, for the Polish tester to review.

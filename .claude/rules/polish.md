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
- **Spelled by letter names only** (the maintainer's standing rule of 2026-12-02, `.claude/rules/spelling.md`): Polish returns false from `Rules::letter_sounds()`, its letters are named in both spelling modes, and the screens hide the switch while Polish is selected. The names are the tester's list (be, gie, ka, wu, zet, żet, ziet, cie; v is written *fau* as SGJP spells it and read [faw], the tester's *fał*; `words.rs`), which SGJP and the RJP give too; ó stays *o kreskowane* until the tester answers (RHVoice says *u kreska*).
- **RHVoice's Polish rules count as the tester's specification** (the tester wrote them with a colleague and asked for them to be ported, 2026-12-02): `RHVoice/polish-src` (`g2p.foma`, `spell.foma`, `checktrans-tests.ini`) and the dictionary `userdict/src/dict.txt` of `RHVoice/Polish`, LGPL 2.1 or later, re-implemented in Rust, never copied. Each class is checked on every SGJP form, old against new, and against WSJP; where WSJP gives a reading it wins, and the difference goes on the tester's list. On the Mac the sources and the research data are in `~/git/laprdus-sources/polish/` (`rhvoice/`, `sgjp/`, `wsjp/`, `tools/moved.py`).
- **The Polish tester** (named by role only) gets the NVDA add-on, the SAPI5 installer and the Android APK. Their reports go into `ISSUES.md` and `TODO.md` before work on them starts; their description of how a word sounds is the specification, and where it departs from the dictionaries, follow it and say so.

## Where things are

- `apart.rs` (RHVoice's classes of two letters that are two sounds: hard si and zi, dz, dź, dż and rz across a prefix, mar-z, mier-z, super-z; each narrowed where SGJP showed it catching Polish words), read by `units()` of `phonemize.rs`, which forms no digraph across such a letter and takes no softness from its i.
- `frontend.rs` (`process()`, the alphabet, capitals and acronyms (WSJP's readings, the `/i` initialisms of RHVoice's list in any case), the announcements, the sound of a letter alone), `phonemize.rs` (letters to phones, voicing: Dunaj 2006), `stress.rs` (the place of the stress and its classes of exceptions), `lexicon.rs` (the notation `'`, `-`, `=`, `*`; `HAND_ENTRIES`, each with its source), `words.rs` (letter, symbol and character names; clitics, prepositions, set phrases), `numerals.rs` and `nouns.rs` (numerals and their agreement, ordinals, dates, hours, telephone numbers, units and currencies), `abbreviations.rs` (`Rules::rewrite_text`: abbreviations, Roman numerals), `rules.rs`, `tests.rs` (a table per rule with its source).
- `tables/` (sorted lines, read with `text::table`): `onsets.txt`, `codas.txt`, `short.txt` (`polish_words.py capitals`), `mobile_guard.txt` (`stress`), `numerals.txt`, `ordinals.txt`, `nouns.txt`, `prepositions.txt`, `units.txt` (`numbers`), `ika_stems.txt` and `wsjp.txt` (`wsjp`: WSJP's readings where the rules read otherwise, every SGJP form, each line with its WSJP entry); each written by `tools/formant/polish_words.py` from SGJP, wordfreq and the WSJP lookups: edit the generator, not the table. `HAND_ENTRIES` win over `wsjp.txt`.
- `data/pl/emoji.json`: the CLDR's Polish names for speech of the bundled emoji (`polish_words.py emoji`), staged as `emoji_pl.json` by `cargo xtask data` and shipped by every platform.
- The six phones of Polish (`Y`, `Wn`, `Jn`, `SoftS`, `SoftZ`, `DzPl`) are at the end of `Ph` in `src/common/formant/phones.rs`; the recorded voices make units for y, ś, ź and dz on first use (`concatenative/unit_bank.rs`, `examples/recorded_units.rs`; dormant since the recorded voices do not speak Polish, see "The platforms").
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

Every platform speaks Polish: the C API (index 4, `pl-PL`), the CLI (`-L pl`), the SAPI5 tokens of the 13 voices that speak it (0x0415, `Laprdus_500_pl_zvonko` "Laprdus Janusz - Polish" ...; the drivers write them), the NVDA driver's Language setting and its automatic language switching, the global plugin's speech filter (`LAPRDUS_LANGUAGES`), Android (`Language.kt`, 77 system voices, 13 of them Polish), Apple (77 provider voices) and Speech Dispatcher (`pl-PL` in `laprdus.conf`, 13 Polish lines of LIST VOICES; the packages do not make Laprdus the default module for Polish). The interfaces are in Polish too: the installer (Inno Setup's `Polish.isl` and the `polish.*` messages), the Configurator (the `LANG_POLISH` string table), the NVDA add-on (`locale/pl/LC_MESSAGES/nvda.po` and the manual `addon/doc/pl/readme.md`), Android (`values-pl`), Apple (`pl` in `Localizable.xcstrings`). They are a first translation, for the Polish tester to review.

**Voices by language** (merged from `dev` on 2026-12-01, the maintainer's decisions): the formant voices speak Polish under Polish names, Zvonko as **Janusz**, Stojan as **Franciszek**, Mirsad as **Piotr** (the name arrays in `src/common/languages/{hr,sr,bs}/formant/mod.rs`); the singing presets under their own names; the recorded voices Josip, Detence, Baba and Đedo do not speak Polish, and Zvonko (Janusz) stands in for them (`voice::stand_in()`). Their Polish units of step 12 (y, ś, ź, dz in `concatenative/unit_bank.rs`) stay in the code, dormant: they are heard only from recordings loaded without a voice id (`Engine::load_recordings*`), as `tests/recorded.rs::recorded_voices_have_the_polish_sounds` does. 13 voices in Polish, 77 in all (17 in Croatian, Serbian and Bosnian since Vlado was removed on 2026-12-01; the second merge from `dev`). **Dictionaries by language** (the second merge): `data/pl/emoji.json` is staged as `emoji_pl.json` by `cargo xtask data`'s rule for a language's own files, which the installer, the NVDA add-on and `cargo xtask install` ship by their globs (Apple lists it by name); a `data/pl/dictionary.json` or `spelling.json` would ship as `internal_pl.json` or `spelling_pl.json`, a layer for Polish alone, before the one for every language. An entry's `languages` key (`DictionaryEntry::languages`, `apply_in`) holds in every layer of `Engine::preprocess`, the user's and the bundled, of the language and for every language; the 26 bundled entries of `internal.json` keep `["hr", "sr", "bs", "sl"]`, so Polish does not read them.

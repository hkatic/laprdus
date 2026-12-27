---
paths:
  - "src/common/languages/en/**"
  - "data/en/**"
  - "tools/english/**"
  - "examples/english_phones.rs"
  - "docs/english.md"
---
# English (en-US, en-GB, en-AU)

`docs/english.md` is the full description: the three reference accents, the lexicon and its counts, the rules and the source of every one, the sounds and the melody of each accent, the measurements, what is provisional, the listening set and the questions for native listeners. Read it before a change. What is here is what breaks easily.

## The rules of this language

- **Written from English sources alone.** Nothing is copied, adapted, tuned or routed from another language's folder: not its phones, letter-to-sound rules, stress, timing or melody. English has its own `Ph::En...` rows (`en/phones.rs`), its own vowel values per accent (`en/acoustics.rs`) and its own `Realization` (`en/realization.rs`). The "English words in Croatian text" of `languages/{hr,sr,bs}/english.rs` and `tools/formant/english_words.py` are another thing and are not used.
- **Three reference accents, each justified on its own**: General American, contemporary Standard Southern British, General Australian. They are not claims about how a country speaks. British and Australian English are never "American without r" or a shift of pitch: each accent's vowels, connected speech and tunes have their own sources (`docs/english.md`, "The accents", "The melody").
- **A value has a source beside it, or the word *provisional*.** The sources are peer-reviewed papers, theses, university pages and dictionaries, read in the saved copy (table and page in the comment). Not sources: an AI's answer, another synthesizer, an automatic transcript, the system voice, a phoneme recognizer or Whisper, all of which are diagnostics only; and memory. Where the sources differ or vary, the choice is written down as a choice.
- **Open data only.** The lexicon is CMUdict (BSD), Britfone (MIT), Wiktionary through Wiktextract (CC BY-SA 4.0) and VarCon; emoji names are CLDR's (Unicode licence). Restricted material (AusTalk, Buckeye, commercial dictionaries) is a lookup reference at most, nothing of it in the repository.
- **Never invent a pronunciation to raise a count.** A form is verified (two sources of the accent agree), confirmed or single-source, derived from another accent, or predicted by the rules, and the tables and reports keep the five apart. "Unresolved" is never written as verified.
- **The voices are Michael (zvonko), John (stojan) and Chris (mirsad)**, the only voices an English lists, in each accent (`Voice::names`; `PRESET_LANGUAGES` leaves English out, and the recorded voices do not speak it). Their profiles are not retuned for English.
- **Letters by name alone**: `letter_sounds()` is false, so spelling never uses sounds and the settings screens hide the switch for an English. z is zee in American, zed in British and Australian English.
- **Native listeners have not heard it.** Do not write that it is checked by ear or that a native speaker approved it.

## Identity (persisted: do not change)

| | en-US | en-GB | en-AU |
|---|---|---|---|
| `Language` | `EnglishUs` | `EnglishGb` | `EnglishAu` |
| `code()` | en-US | en-GB | en-AU |
| `short_code()` (platform keys: SAPI5, Android, Apple, settings) | en_us | en_gb | en_au |
| `dictionary_code()` (file names: `user_en.json`, `emoji_en.json`, `accents_en.json`) | en | en | en |
| LCID | 0x0409 | 0x0809 | 0x0C09 |
| SAPI5 token number (`tokens.rs`) | 7 | 8 | 9 |

- **English without a region** (`Language::resolve()`, C API `laprdus_resolve_language()`): the English chosen in the settings, else the system's region if it is US, GB (or UK) or AU, else en-US (the maintainer's order of 2026-12-08). English with another region goes to the nearest reference accent by `english_of_region()`'s table, an unvalidated choice that says so. Android's `Language.fromTag()` mirrors it, and a unit test reads the Rust table.
- **One set of dictionaries for the three accents**: an entry may name its accents (`"languages": ["en-GB", "en-AU"]`), and the tag `en` means all three (`Language::tagged()`, `for_language()` in `dictionary/mod.rs`); the tags count in a hand-edited file that is not JSON too, of which the entries that can be read are kept (2026-12-15, with I-63; `a_hand_edited_language_file_keeps_its_tags`). `uses_shared_dictionaries()` is false: the Croatian dictionaries for every language never reach English.
- **Existing installations follow the system**, as for every language: nothing is migrated.

## How it is connected

- **The order of a clause**: `text.rs` (abbreviations written out before the clause splitter sees their period) → `reading/` and `numerals.rs` (`Grammar::read_text`: phone numbers, dates, times, money, then numbers alone; the shared converter's South Slavic rules never run) → clauses → `frontend::process()`: `read_items()` (tokens, the lexicon, endings, compounds, the rules; heteronyms by their clause; weak forms) → `connect()` (linking r, the tap, the glottal stop) → `shift_teen()` → `build()` (stress, the nucleus, the accents of the melody).
- **The lexicon is generated**: `tables/lexicon.txt` by `tools/english/lexicon.py`, `tables/rules.txt` by `tools/english/g2p.py`; never edit them by hand. A word of one accent by hand goes into `tools/english/accents.tsv` with its sources (V, S or D), a heteronym's use into `heteronyms.tsv`. The notation is in `en/dia.rs` and `tools/english/dia.py`: **change the two together**.
- **The pipeline**, from a folder SOURCES with `cmudict/`, `britfone/`, `varcon/`, `wiktextract/wiktionary.tsv` (`lexicon.py` names the files and pins their sha256): `lexicon.py SOURCES`, rebuild `english_phones`, `wiktionary.py check SOURCES/wiktextract/wiktionary.tsv --engine target/release/examples/english_phones --write --report tools/english/reports`, `lexicon.py` again, rebuild, `lexicon.py --check`, `g2p.py`, rebuild, `g2p.py --check --engine ...`, `verify.py SOURCES --engine ...`. Run until nothing changes. The repo's scripts import `dia.py`: run them with plain `python3`, not `-I`.
- **`examples/english_phones.rs`** is the tools' door to the engine (`--texts`, `--forms`, `--map`, `--rules`, `--known`): its output format is read by `verify.py`, `wiktionary.py`, `g2p.py`, `coverage.py`, `matrix.py` and `listening.py`.
- **The verification tables are pinned**: `the_verification_tables_are_what_the_engine_says` (`en/tests.rs`) asserts the engine's trace for every row of `verification/en_*.tsv`. A change that moves a row fails it: rerun `verify.py`, read every row that moved, and commit the tables with the change.
- **Mixed case is lossless**: the parts of a token always join back to it, character for character (`tokens.rs`, `the_parts_of_a_token_join_back_to_it`: 20,000 random tokens). Case is the only sign of where the words of BVIAccessibility begin; it is kept until the token is split.
- **Focus** comes from the engine's focus mark (`text::marks::mark_focus_after()`), which the engine writes for an emphasized word of any markup: SSML's `<emphasis>`, SAPI's `<emph>`, a voice tag (`speak_styled()` in `engine.rs`; `.claude/rules/markup.md`), never from capital letters.
- **The Australian high rise** is a continuation tune, never the end of a statement or a short item (`english_lists_go_on_and_the_australian_rise_is_never_a_sentences_end`).
- **NVDA**: the add-on's speech filter gives English text no spaced dates and, at the punctuation level "none", writes a date's slashes as hyphens and a telephone number's plus as the word (`globalPlugins/laprdus/_english.py`, vectors in `tests/nvda/english_text.tsv`, checked by both the add-on's and the engine's tests).
- **Shared code** touched for English (`Sound.zero`, `Sound.spectrum`, `noise_for`, `for_language()`, `Language::tagged()`, `language_bit` as u16) runs for no other language: every such change is checked with `golden.py render` and `diff` against the baseline for hr, sr, bs and sl (and pl and es on `lang-wip`), which must list nothing.

## Checks

```bash
cargo test --release -p laprdus --lib languages::en      # the front end, the tables, the sounds as the builder gets them
cargo test --release --test formant english              # the audio: letters, emoji, stress, murmurs, melody
python3 tools/english/verify.py SOURCES --engine target/release/examples/english_phones
python3 -I tools/english/matrix.py HELDOUT --engine target/release/examples/english_phones
python3 tools/english/listening.py                       # the listening set (numpy for the pitch)
```

`tools/english/coverage.py fetch` downloads the held-out pages (Wikimedia, CC BY-SA); they are not checked in.

---
paths:
  - "src/common/languages/es/**"
  - "src/common/formant/realization.rs"
  - "data/es/**"
  - "tools/formant/spanish*"
  - "examples/spanish_phones.rs"
  - "docs/spanish.md"
---
# Latin American Spanish (es-419)

`docs/spanish.md` is the full description: the profile, the sources of every value, the measurements, the regional log, the known gaps and the listening set. Read it before a change. What is here is what breaks easily.

## The rules of this language

- **Written from Spanish sources alone.** Nothing is copied, adapted or routed from the `hr`, `sr`, `bs`, `sl` (or `pl`) folders, and their phones are not used: Spanish has the `Ph::Es...` phones, whose rows are in `es/phones.rs`.
- **A value has a source next to it, or the word *provisional*.** Do not average dialects: Lima (F1, F2), Tijuana (F3 of i, e, a), Mexico City and DIMEx100 (durations, allophones), Peru (voice onset times) and Colombia (our own figures) stand side by side.
- **The voices' profiles are not retuned for Spanish** (`languages/<code>/formant/mod.rs`): base pitch, timbre and tempo are theirs.
- **One profile**: seseo, yeísmo, [x], [n] before a pause, s kept. Regional differences are logged in section 8 of `docs/spanish.md`, never made into a rule without a listener and a source.
- **Spanish is spoken by the three formant voices alone** (Mateo, Gabriel, Rafael). The recorded voices have a closed list, the singing presets too (`PRESET_LANGUAGES` in `src/common/voice.rs`); for both the stand-in, Zvonko, speaks.
- Native speakers have not reviewed it. Do not write that it is supported or checked by ear.

## How it is connected

- **`Realization`** (`src/common/formant/realization.rs`): Spanish implements durations, segments, velar place, opening, levels and melody in `es/realization.rs` and `es/prosody.rs`. `Utterance::realized_by` names the language, and `Rules::realization()` defaults to `None`. The old path of `ClauseBuilder` runs untouched without it: every other language must stay sample for sample what it was (compare renderings with a build of the commit before, all voices and settings).
- **Hooks of `Rules`**, whose defaults change nothing: `normalize()`, `rewrite_text()`, `letter_sounds()` (false: letters by name alone), `uses_shared_dictionaries()` (false: the Croatian ones for every language do not reach Spanish), and of `Grammar`: `read_text()`, `cardinal()`. `LanguageWords::shares_letter_names()` is false, so *jota, ese, uve* stay out of the other languages.
- **Order**: `text.rs` (NFC, abbreviations, a space before a glued ¿ or ¡) → `reading.rs` / `numerals.rs` → clauses → `phonemize.rs` → `syllables.rs` → `stress.rs` → `allophones.rs` (over the whole breath group, so *un vaso* and *la vaca* need no rule).
- **The r sounds**: one contact for the tap, two or three for the trill at every rate; no contact or opening under 10 ms, because the control tracks are averaged over five frames of 2 ms. The trill takes its excess from the vowels beside it.
- **Numbers** follow CLDR es-419 (point decimal, comma thousands); several countries write them the other way round.
- **User entries**: `accents_es.json`, or `accents.json` with `"language": "es"` (an apostrophe before the stressed vowel, or the accent). An entry without a language is South Slavic notation and does not apply.

## Open towards `lang-pl`

Both branches take language index 4 and SAPI token number 5, and hosts save token keys. The order has to be settled before either ships. The hooks above have the names `lang-pl` uses where it has the same concept. The settings screens' switch for letter sounds stays visible in Spanish until the merge brings the machinery to hide it.

## Checking a change

```bash
cargo test --release --lib es::                 # text to IPA, numbers
cargo test --release --test formant             # audio, with the contact counts and the stress cue
cargo run --release --example spanish_phones -- "¿Cómo está Rafael?"
python tools/formant/spanish_listening.py       # the listening set, in build/spanish-listening
```

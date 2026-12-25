---
paths:
  - "src/common/markup/**"
  - "src/common/engine.rs"
  - "src/common/prosody/mod.rs"
  - "src/common/text/frontend/utterance.rs"
  - "src/platform/windows/sapi5/src/runs.rs"
  - "src/platform/windows/nvda/addon/globalPlugins/laprdus/_voiceTags.py"
  - "src/platform/apple/Laprdus/Shared/SSMLParser.swift"
  - "src/platform/linux/speechd/**"
  - "tests/markup.rs"
  - "tests/word_pause.rs"
---
# Voice tags, SSML and the pause between words

Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

The maintainer's request of 2026-12-22; it ships in 2.0. For the user: 4.4, 4.10 and 4.11 of `docs/laprdus.md` and of the add-on's four manuals, with every tag and element. **A text without tags or SSML, with the word pause at 0, gives the samples it gave before**: check a change here with the golden corpus, old build against new.

The maintainer's decisions: the numbers of the tags are the Laprdus sliders' (0-100, 50 normal), not Eloquence's; the word pause stands between every two written words, but not after a preposition without a vowel and not inside an abbreviation; only a whole `<speak>` document is SSML; a text may ask for any Laprdus voice.

## The engine (`src/common/markup/`)

- `ssml.rs` and `tags.rs` turn a text into `Piece`s (a text with its `Style`, a pause, a phrase boundary); `passage.rs` puts pieces that belong to one sentence together again; `Engine::speak_styled()` speaks them and leaves the user's own settings, language and voice as they were, also after a stop or an error.
- **`Markup`** is what the host knows of its text. `Auto`: SSML if the text is a whole `<speak>` document (`ssml::is_document()`), else read as written; for a host without a flag for SSML (Android, the command line, `laprdus_synthesize()`). `Plain`: never SSML; for a screen reader's text, which may be the source of a page. `Ssml`: always, whole or not, with the line breaks kept; for Speech Dispatcher.
- **`TextOptions::continues`**: the text goes on the utterance of the call before it, so its voice tags still hold (NVDA's items of one `speak()`, SAPI's runs of one `Speak`, the parts of an Apple request).
- **`HostLocks`**: a "Force" switch makes the engine ignore SSML's rate, pitch, volume or language too, since they are the application's. Tags work all the same: the user switched them on.
- **A change of rate, pitch or emphasis does not cut the sentence.** The passage is one text with a `STYLE_MARK` wherever the style changes (moved to the edge of the word, also over the separator of a number or a file name: `is_one_word()`), so numbers, dictionaries, context rules and the melody see the sentence whole. Another voice, language or way of reading begins a new passage, and in spelled text every change does. A singing preset's song goes on over all of them (`Manner::sings_on`). (`STYLE_MARK` is U+FDD5 where English is: U+FDD3 is the English focus mark.)
- **Where the marks go after the conversion**: the dictionaries and the number reader get the text without marks, and `with_marks()` puts each back before what its word has become. Where several words were converted together, `share()` converts the words before the mark by themselves and looks for them ("25" in *dvadeset pet eura*); until 2026-12-22 it divided the words by proportion, and `<emphasis>25</emphasis> €` emphasized *dvadeset*.
- **Every change of style costs a formant voice about 55 ms**, with a dip of about 20 ms, since the parts are rendered one after another; the recorded voices almost nothing. A tag that sets what holds already (`vb50`) is such a change too.
- **English has an accent of its own for the word a sentence is about** (`FOCUS_MARK`, `.claude/rules/english.md`), so in an English piece every emphasis above the normal becomes that mark before its words (`speak_styled()` in `engine.rs`, `marks::mark_focus_after()`), whether it came from SSML, SAPI or a voice tag; the style itself then changes nothing. A reduced or flat one stays a style.
- **Polish, Spanish and English have front ends of their own**, which carry the style of a word and the pause between words themselves (`read()` of each; `finish_utterance()` does it for the others and for Polish). A phone's neighbours in their realizations are `Utterance::before()` and `after()`, which end at such a pause. There is no voice tag for their languages (`` `lhr `` to `` `lsl `` only).
- **Another voice** is rendered by a synthesizer of its own, kept for the next time (`Engine::swap_voice()`, `others`). Its recordings come from the data directory of `set_voice()` or, where there is none (Android's assets), from `Engine::set_voice_loader()`. Where they cannot be read, the voice in use speaks.
- **SSML never fails.** An unknown element has its text spoken, a stray closing tag is passed over, a `<` that begins no tag is text; the parser goes through the text once, without recursion. The values are those of `SSMLParser.swift`: change the two together. An unsigned percentage is a multiplier (NVDA, VoiceOver, SSML 1.1), a signed one a change, and so is a bare number with a sign ("+10", which is not SSML). A pitch in hertz is measured against the voice that speaks there, and one without a sign replaces the pitch around it. A date whose `format` is no order of day, month and year is read as it is written (`date_text()` in `mod.rs`, which SAPI5's date context uses too): until 2026-12-23 (I-94) one that names the year twice, `ymy`, cut eight digits as ten, and the panic cost the whole utterance.

### Voice tags

Eloquence's names (`vs`, `vb`, `vf`, `vh`, `vr`, `vy`, `vv`, `v1`-`v8`, `p`, `ts`, `0`-`4`), with our language codes (`lhr`, `lsr`, `lbs`, `lsl`); the table is at the top of `tags.rs`. `VoiceParams::voice_tags`, off by default, `speech.voice_tags` in `settings.json`.

- A tag is a tag only where a word could begin and end (`may_precede()`, `tag_at()`); everything else with a backquote stays text, so program code is read as before.
- `vh` is our head size, so more is a higher voice; Eloquence's goes the other way. `vv` is a share of the user's volume, so no text gets louder than the user set. A voice tag resets the values before it.
- A tag holds to the end of the utterance. IBM's engine keeps it for good; here a web page cannot change the voice until the next restart. NVDA's say all sends every line as an utterance, so there a tag holds to the end of its line.
- `vg`, `ty`, `da` and `pp` are Eloquence's for what Laprdus has no setting of, and are passed over.
- **Never put a real tag into a text of the user interface or an announcement**: with the tags on it is carried out, not read.

## The platforms

| Platform | SSML | Voice tags |
|----------|------|------------|
| C API | `laprdus_synthesize_streaming_ex()` with `LAPRDUS_TEXT_AUTO`, `_PLAIN`, `_SSML`, `_CONTINUES`; the older functions are `AUTO`. `laprdus_set_host_locks()` | `laprdus_set_voice_tags()`, `laprdus_get_voice_tags()` |
| SAPI5 | sapi.dll reads the SSML itself and hands the driver fragments with an `SPVSTATE`, so the driver has no parser and never looks for `<speak>` (`runs.rs`) | `settings.json` |
| NVDA | Never: NVDA sends plain text and commands; always `PLAIN` | NVDA's own setting `voiceTags`; carried past NVDA, see below |
| Speech Dispatcher | A text message is always `Ssml` (`message_text()`); characters and keys are literal | `settings.json`, and `SymbolsPreproc "none"` in `speechd.conf`, see below |
| Android | `Auto`; the force switches are the locks; another voice's recordings come from the APK's assets (`voice_loader()` in `native/src/lib.rs`) | DataStore `voice_tags` |
| Apple | `SSMLParser.swift`; a document with something it does not know goes to the engine whole | `voice_tags` in the app group |
| Command line | `Auto`; `--plain` reads the document as it is written | `--voice-tags`, or `settings.json` |

- **NVDA takes the backquote out of every text before a synthesizer sees it** (it names it at the level "most", a space below that). With the tags on, the global plugin's speech filter writes the backquote of every valid tag as U+2035 (`carried_tags()` in `_voiceTags.py`), which no table of NVDA names and the engine takes for a backquote (`CARRIED_BACKQUOTE`). It knows what a valid tag is by the rules of `tags.rs`: **change the two together**; `tests/nvda/test_global_plugin.py` and `tests.rs` share their examples. For NVDA's SAPI5 driver with a Laprdus voice the filter follows `speech.voice_tags`.
- **A text of one character is spelled by the NVDA driver and begins no utterance in the engine**, so the text after it does not `continue`: until 2026-12-22 it did, and had the tags of the utterance before.
- **Speech Dispatcher takes the backquote out before a module sees the text** (0.12.0, tried in a container of Debian 13): with its default `SymbolsPreproc "char"` it is a space at the punctuation levels none and some and its name at most and all, SSML clients included. With `"none"` the tags arrive at every level, but the server names no punctuation any more. Nothing in the module can change that, so the manuals say it.
- **SAPI5** (`styled()` in `runs.rs`): `EmphAdj`; `LangID` only where it names another language than the first text's (.NET names the system's language for every text), by `Language::from_lcid()`, which knows every id Windows has for the four languages (Serbian is 0x241A or 0x281A today, not the 0x081A of the tokens; I-132); `Context` for `number_digit` and dates. The text of a tag SAPI does not know is the tag itself and is no longer spoken.
- **Apple keeps its Swift parser for what VoiceOver sends.** Handing everything to the engine was tried on every request of `LaprdusTests`: 37 of 41 gave the same samples, and VoiceOver must not change. `SSMLParser.needsEngine(for:)` sends only documents with emphasis, `sub`, digits, dates, a voice by name, gender or age, a range, a pitch in semitones or hertz, or CDATA. **The system rewrites a document before any voice gets it** (`AVSpeechUtterance(ssmlRepresentation:)`, seen on macOS 27.3): the text of an `<emphasis>` without a `level` is taken out, with Apple's own voices too, so the word is missing whatever the extension does; with `level="moderate"`, `strong` or `reduced` it arrives whole. The markup a request came with is in the extension's log (`request:`).
- **Android**: a request without a sound (a document with a mark alone) must still call `callback.start()` and `done()`, or the client waits for its end.
- Spelled text has no tags and no SSML; in `<say-as interpret-as="characters">` a tag is spelled, and those before it still hold.

## The pause between words

`PauseSettings::word_pause_ms`, 0-2000 ms, 0 by default, the same length at every rate, like the other pauses. `pauses.words` in `settings.json`, `laprdus_set_word_pause()`, `--word-pauses`, `word_pause` on Android and Apple, `pauseBetweenWords` in NVDA (its own setting, not taken from the file).

- `finish_utterance()` (`text/frontend/utterance.rs`), shared by every language, marks the phone a pause stands before (`Phone::word_pause`), so the language folders know nothing of it. None after a word without a vowel of its own (s, k; Slovenian v, z, h), before a word attached to the one before it, or inside an abbreviation. A number read as several words has it between them.
- The clause stays one utterance: the melody goes on over the pauses. `Utterance::before()` and `after()` hide the neighbour on the other side of a pause, so stops close and release as at the edge of a clause and nothing assimilates across it (*bez zuba*, not *bezuba*).
- A shorter pause that stands there already (a date's, a comma's) is lengthened to it, not added to. Between two texts `Engine::last_pause` does that: how long it has been silent, or `None` where no pause is added (the beginning of an utterance, behind a `<break>`, a `p` tag or a spelled character). **A host that plays a silence of its own must say so**, or the pause is added to it: `note_host_pause()`, `laprdus_note_host_pause()`; `None` or -1 for a length to be kept exactly (NVDA's BreakCommand, SAPI's silence, a `<break>` on Apple), the length for one that a longer word pause may lengthen (Apple's phrase boundary).
- Not for the singing presets, nor inside the name of a spelled character or between spelled characters. What SSML or a tag spells is one of the words: the pause stands before and behind it.
- **Its sliders are finer than those of the other pauses** (the maintainer's request of 2026-12-22): a pause of a few milliseconds between words is heard, and the engine follows it (a formant voice in frames of 2 ms). Android and Apple move in positions 0-76, 5 ms each up to 200 ms and 50 ms each from there to 2000, so that a screen reader's swipes stay few: `SettingFormat.wordPause()` / `wordPausePosition()` and `VoiceCatalog.wordPause(position:)` / `wordPausePosition(milliseconds:)`, the same numbers, changed together; the setting stays milliseconds. NVDA (`_WORD_PAUSE_STEP`) and the Configurator (`Slider::steps()`) move by 5 ms, with Page Up and Page Down by 50. In NVDA every step is spoken, in milliseconds, since 2026-12-24 (I-107; `.claude/rules/windows.md`, "The pauses are read in milliseconds"). `settings.json`, the C API and `--word-pauses` take any millisecond.

## Tests

`cargo test --release -p laprdus --lib markup`, `--test markup`, `--test word_pause`; the C API's, the command line's and Speech Dispatcher's own; `test_voice_tags` and `test_pause_between_words` of `tests/nvda/test_driver.py`, `test_voice_tags` of `tests/nvda/test_global_plugin.py`; `tests/windows/test_sapi5_driver.py`; Android's instrumented markup tests; `MarkupTests` of `LaprdusTests`. JAWS is not covered: what it sends is known from other engines' notes only, a fragment for each word with a bookmark between them.

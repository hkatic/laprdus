# Laprdus project instructions

Read `CLAUDE.md` for the project architecture, build rules, and testing guidance.
The details of each area (Slovenian, numbers and dates, the voices' sound, spelling,
streaming, Windows, Android, Apple, Linux, the CLI) are in `.claude/rules/*.md`; `CLAUDE.md`
lists them, and the `paths:` at the top of each says which files it covers. Read the one
for your area before you change it.

## User's standing testing preference

On this user's Mac, when changes are ready for the user to test, build, install,
and launch the updated native Laprdus app on **both the Mac and the physical
iPhone**. The user explicitly requested this workflow on 8 October 2026 and
asked that it persist across sessions. Do not stop after building the CLI or
an Android APK, and do not ask the user to repeat this deployment request.

- Use `src/platform/apple/Laprdus/Laprdus.xcodeproj`, scheme `Laprdus`, and the existing
  automatic signing configuration. Build the app and its `LaprdusVoices`
  extension from the current working tree.
- Update the existing Mac installation at `/Applications/Laprdus.app`, quit
  the previous instance, and launch the updated copy.
- Discover the currently available physical iPhone with `xcrun devicectl list
  devices`; build for iOS hardware, install in place, and launch
  `com.hrvojekatic.Laprdus` with `--terminate-existing`.
- Preserve settings and dictionaries: do not uninstall the app or clear its
  containers as part of a routine update.
- Verify the builds, installation, and launch. If the iPhone is disconnected
  or locked, finish the Mac deployment and report the specific remaining
  device action. Never report an unverified launch as successful.

This preference applies to Laprdus development and yields to a later explicit
instruction from the user.

## Testing on the Linux machine

On this user's Linux computer (Arch Linux, with the screen reader Linda) the user
tests by ear. Asked for on 28 December 2026, for every session from then on: after
finished work the newest add-on for Linda **and** the newest Speech Dispatcher version
are installed there, and a text file says what to listen to. Do not ask again and do
not wait to be asked. It holds for all work that changes what is heard or used on
Linux: the engine, the dictionaries, the voices, the add-on, the Speech Dispatcher
module, and an accent queue too.

### Installing

1. Commit first, on the branch that is checked out, so that the build has a name.
2. `scripts/linux-test-build.sh --build` builds both into `dist/linux-test`.
3. Test what was built: `test_addon.py`, `test_driver.py`, `test_same_as_nvda.py` and
   `test_in_linda.py` of `tests/linda/`, each with the package of `dist/linux-test` as its
   argument, `tests/linda/test_linux_test_build.py`, and
   `cargo test --release -p laprdus-speechd`. They can run at the same time.
4. Only when all pass: `scripts/linux-test-build.sh --install`. It needs no password and
   restarts Speech Dispatcher. `--back` brings the version before back.

**Never start, stop or restart Linda**: it is the user's screen reader. The user restarts
it, and hears the new version from then on. Only this script writes into
`~/.config/linda`, and only the add-on's own folder.

### The test file

`~/Documents/Projects/Laprdus/Laprdus test <YYYY-MM-DD>.txt` (with a number behind the
date for a second one that day), plain text, UTF-8, in Croatian. **A grandmother and a
child must be able to follow it**: short sentences, everyday words, one thing in one test,
no terms of the trade. It is read with a screen reader: every text to be heard stands
alone on its line.

    TEST 2
    Pročitaj ovaj red:
    Prodana je 21 torta.
    Trebaš čuti:
    Prodana je dvadeset jedna torta.
    Odgovor:
    Oznaka: I-230

- The second line is written the way the first is spoken, so the user compares two lines
  by ear. A test of something to be done has `Napravi ovo:` and `Treba biti ovako:`.
- `Oznaka` is the issue or the item of `TODO.md`, for you; with `slovenski` or `srpski`
  behind it the pair is Slovenian or Serbian. Such tests stand in a part of their own.
- It begins with how to restart Linda and how to answer. The user's Linda speaks English
  for its own buttons and has the punctuation off (28 December 2026; look at
  `~/.config/linda/nvda.ini`, which is only read): name the buttons as they are heard.
- Nothing the user has confirmed is asked again, and that Linda speaks after its restart is no test
  (the user, 30 December 2026: "već nekoliko puta rekao da da").
- What goes in: every issue of `ISSUES.md` that waits for confirmation and can be heard or
  tried on this computer, what the new work changed, and the tests left empty the last
  time. What needs Windows, a Mac or a phone, or has nothing to hear, stays out.
- Before the user gets it: `python3 tests/linda/test_in_linda.py --listen FILE PACKAGE`
  speaks every pair through Linda in a sandbox and fails where a line would not be heard
  as it is written below it.

### The answers

When the user says that the file is filled in, read it. The answers are free words
(*radi, da, ok, ne radi, ne* ...).

- It works: the issue leaves `ISSUES.md` and `TODO.md`, and a confirmed accent goes into
  `tests/accents/confirmed.txt`. An issue with several tests, or with something left for
  another platform or tester, leaves only when all of it is confirmed; until then its
  entry says what is.
- It does not work: the issue goes back to "Open" with the user's own words, and is
  worked on.
- Left empty: it stays, and is in the next file.
- Not clear: ask.

Never change a file the user has filled in; the next one is a new file. Commit, push and
merge as "Branches" in `CLAUDE.md` says.

## Accent queues

The default way to correct accents, in every language and regional variant. The
user starts it with **"Process all accents"** or **"Obradi sve naglaske"**; the
two mean the same.

### The queues

- Each language directory, `src/common/languages/<code>/`, has one UTF-8
  `ACCENT_QUEUE.md`. Variants that share a directory have one each, with the
  variant's tag in the name: `ACCENT_QUEUE.en-GB.md`.
- Entries are the lines under `## Pending`. HTML comments and examples are never
  entries; keep them outside Pending.
- A new language or variant gets an empty queue. Reuse an existing queue and
  keep every pending entry.

### An entry

    marked form | optional context sentences | optional notes

- The user enters the desired word or form once. Do not ask for the wrong
  pronunciation or a second spelling.
- A capital letter marks the start of the stressed syllable. A doubled vowel in
  that syllable can mark explicit length; a single vowel does not prescribe
  shortness. Preserve real capitals and doubled letters. If the spelling or
  meaning is ambiguous, use the context and the existing language sources; do
  not guess.
- After the first bar: one or more ordinary sentences ending in a period,
  question mark or exclamation mark. After an optional second bar: notes such as
  short, rising, falling, or a grammatical label. A line with no context needs
  no bar. A different form or intended reading has its own line.
- Convert the shorthand into the language's existing representation. For
  Croatian, Serbian and Bosnian that is the notation of
  `src/common/text/frontend/notation.rs`: `restoRaanu`, rising, is
  `restor/a:nu`. For Slovenian it is that of `src/common/languages/sl/lexicon.rs`.
  The bars of a queue are not the `|` of that notation.
- Polish: the notation, the hand entries (each with its source) and the stress
  classes are in `lexicon.rs` and `stress.rs` of `src/common/languages/pl/`; the
  tables are generated. Read `.claude/rules/polish.md` first. `cargo run
  --release --example polish_phones < sentences.txt` prints the reading.
- English: a queue for each accent (`en-US`, `en-GB`, `en-AU`), and an entry
  changes that accent alone. The lexicon is generated: a word goes into
  `tools/english/accents.tsv` with its accents and source, never into
  `src/common/languages/en/tables/` by hand. Read `.claude/rules/english.md`
  first. `cargo run --release --example english_phones -- --locale en-GB "far
  away"` prints the reading.
- Spanish: one queue, because es-419 is one profile for every region. The stress
  follows the spelling, by the rules of `src/common/languages/es/stress.rs`;
  there is no built-in word list. Read `.claude/rules/spanish.md` first. `cargo
  run --release --example spanish_phones < sentences.txt` prints the reading.
- Apply only distinctions relevant to the language or variant. Do not copy
  Croatian accent categories into other languages.

### Processing

1. Read the actual Pending entries in every language and variant queue of the
   current checkout, including older entries and entries that are not in the Git
   diff. Ignore comments and examples. If all queues are empty, report that and
   change nothing.
2. Before editing, check what the engine already does with ordinary, unmarked
   input. For Croatian, Serbian and Bosnian also look the word and its family up
   in the sources of `tools/formant/stress_words.py` (its `check` lists where the
   engine differs from the speakers and the dictionaries), so that the whole
   family is corrected at once and the user need not find its other words. A bare lemma includes its applicable inflections: check cases, number,
   conjugations and accent shifts as relevant. An explicit form or context
   narrows the scope. The words formed from it (its adjective, the feminine,
   the abstract noun, its verb: *zatvor*, *zatvorski*, *zatvorenica*) are
   corrected in the same run, without asking, where the language's trusted
   sources show that the engine has them otherwise. Such a word follows the
   sources, or the user's mark where that departs from them (*laboraToorij*,
   so *laboratórijski*); where the Croatian sources disagree, Školski rječnik
   decides; a word they do not have stays and is named in the report.
   Distinguish parts of speech and grammatical readings even when the spelling
   is identical; do not force a difference where none is supported.
3. Make the smallest language-specific correction the evidence supports, in the
   existing lexicon or rules when possible. Croatian, Serbian and Bosnian have
   the same accents (the user, 26 December 2026), in ekavian, ikavian and
   ijekavian spelling: an entry of any of the three queues, and the words formed
   from its word, hold in all three, unless the user writes that it is for one
   language alone. No length after the accent, unless the user marks one. Do not
   refactor or change other shared rules without approval; shared are the
   code outside the language's directory and the rules `hr`, `sr` and `bs` hold
   in three copies.
   Process large lists in manageable batches. If an entry is blocked, leave it
   and continue with the others.
4. Run targeted tests with ordinary spellings and sentences, not the shorthand.
   Verify all forms the entry covers and both sides of any contextual contrast
   it could affect. `cargo run --release --example slovenian_stress -- hr <
   sentences.txt` prints the accents (`hr`, `sr`, `bs`; no argument for
   Slovenian) of the front end alone, without the bundled pronunciation
   dictionary. The tests are in `cargo test --release -p laprdus --lib`. Do not
   claim that a front end test proves what an installed voice sounds like. If
   the reported speech differs from clean test output, leave the entry pending
   and report the discrepancy. For Croatian, Serbian and Bosnian add the word with
   its confirmed forms to `tests/accents/confirmed.txt`, which keeps later changes
   from moving it again.
5. Re-read each queue before updating it. Remove only the exact pending lines
   whose full scope was verified, from the same file. Keep ambiguous, failed,
   partially verified and newly added entries, the examples and unrelated edits.
   Report briefly, by language, what was verified and what remains.

Commit, push and merge as "Branches" in `CLAUDE.md` says (the user, 25 December
2026; until then a run was not committed unless asked). Do not run unrelated
platform builds unless the user asks. For such a run this comes before the
testing preference above and before "Post-Change Rebuild Automation" in
`CLAUDE.md`: no app is built or installed, except on the Linux machine, where the user
hears the corrected words after "Testing on the Linux machine" above. When something was
corrected, the report says that the voices installed elsewhere keep the old accents until
a new build is installed.

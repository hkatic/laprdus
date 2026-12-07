# TODO

The work planned and in progress, and the questions waiting for an answer.
The bugs themselves are described in [ISSUES.md](ISSUES.md).

- A done item gets `[x]` and its commit.
- It is removed, with its entry in ISSUES.md, once it is confirmed.

## Polish: the intonation (2026-12-07)

The maintainer's report of 2026-12-07 (I-33): the Polish voice's intonation is slightly low and less natural than in the other languages; it should sound like native Polish, not Croatian melody, timing or phonetics. Slovenian only as a benchmark inside the engine; no blanket pitch offset; names, ids, timbre and settings unchanged; nothing sent to testers (committed, pushed, merged into `lang-wip` and built for the devices at the maintainer's word).

Sources:
- Grabe and Karpiński 2003 (15th ICPhS): the nuclear contours of Polish declaratives, wh-questions, yes/no questions with and without czy (Table 1).
- Żygis, Pape, Jesus and Jaskuła 2014 (Speech Prosody 7): the final vowel of a polar question and a statement.
- Measured native speech: FLEURS's Polish dev set (243 recordings of 129 sentences by men; CC BY 4.0), Olaf of Lingua Libre (10 words; CC BY-SA).

In order:

1. [x] Measured: the median, range, start and rate of Polish match the native men; the end of statements does not (-5.9 against -2.0 semitones under the median), words said alone fall 9-10 semitones, wh-questions rise (4b of `docs/formant.md`)
2. [x] `Utterance::melody` and `languages/pl/melody.rs`: the Polish statement fall 1.0, exclamation 1.22, falling wh-questions (a question word alone keeps its rise); the tests; the documents (5e43f5f)
3. [x] An old/new run of `golden.py`: hr, sr, bs, sl and the hooks identical (68,863 of 68,863); the corpus read in Polish moved in 8,895 of 9,066 texts, all 30,682 Polish renderings at their old length; `cargo test --release --workspace --locked` 369 passed
4. [x] The listening set (`build/polish-listening/LISTENING.md`, 30 pairs, FLEURS and Lingua Libre recordings, the variants 0.5-2.0) for the maintainer and the Polish tester; not yet listened to by anyone
5. [x] `lang-pl` pushed, merged into `lang-wip`
6. [x] Build 57 (d8ffee9) on the Mac, the iPhone and the S22: see `lang-wip`, items 8 and 9
7. [ ] I-34, `godz.` after a number: a separate change

Questions:
- For the maintainer and the Polish tester: does a statement end naturally and sound finished; which fall of `build/polish-listening/variants/` (0.5, 1.0, 1.5, 2.0) sounds most Polish?
- For the Polish tester: Grabe and Karpiński found 38.9 % of wh-questions rising (two of six speakers always). Does Kiedy wracasz? sound right falling, or should it rise?
- For the Polish tester: Durand et al. 2002 (cited by Grabe and Karpiński) describe a rise at the start of czy-questions as well as at the end; ours rises at the end only. Is the start of Czy to jest twój klient? natural?
- For the Polish tester: Polish exclamations were not measured; is To jest twój klient! natural?

## Spanish: the report of 2026-12-07 (I-27 to I-32)

A Spanish-speaking contributor's report on GitHub issue 1, relayed by the maintainer with the order of the work: evidence first, then small independent changes, each measured against native words. Committed on `lang-es-419` and merged into `lang-wip` at the maintainer's request (2026-12-07). The figures are in `docs/spanish.md`, section 7.

1. [x] Evidence: a native reference for every reported example, and the A/B rows of `tools/formant/spanish_contrasts.py` (A to G and the melody P, three voices, rates 1.0 and 1.7): 51318c6.
2. [x] I-27 f, j, ch: the f row and its slow onset; a velar's place from the glide after it: 51318c6.
3. [x] I-29 and I-31, the g of *gn*, the k of *cua*: `Realization::context()`, a hook whose default changes nothing. hr, sr, bs and sl were compared old/new: 22 renderings, all the same samples: 51318c6.
4. [x] I-28 the tap of a cluster at fast rates: a contact floor of 14 ms: 51318c6.
5. [x] I-30 the d of *dr*: no vowel between an approximant and the tap: 51318c6.
6. [x] I-32 the hard *ca*: the breath and the rise of the vowel after k: 51318c6.
7. [x] The melody: peaks and lows measured on 168 read sentences of OpenSLR 72, 73 and 75, the high held until 110 ms before the next accent, a question with a question word ending lower. The voice's median stays (110.8 → 110.5 Hz): 51318c6.
8. [x] Checks: `cargo test --release --workspace --locked`, the Spanish suites and clippy pass; the NVDA driver test on the Mac has the same four failures with the baseline library as with the new one: 51318c6.

The second look, the same day, at the maintainer's request to make sure that every point of the report is done. Each point was measured again against the native words and the 168 read sentences (`docs/spanish.md`, section 7, "a second look"; `tools/formant/spanish_native.py`):

9. [x] I-32 s: after a voiced sound it rises over 30 % of its length, and it always falls over 30 %, as in the read sentences, with a dip before the vowel after it; its top stays; a phoneme recognizer hears it as often as before: de511d1.
10. [x] I-32 t: the burst is highest at 5-8 kHz, as in the native words, at the same level: de511d1.
11. [x] I-32 k: the burst before a and o 2 dB lower, to the native level; the "narrow burst" withdrawn (a measure over 1-10.5 kHz): de511d1.
12. [x] Measured again and left: p (no clean native measurement), the tap of *gr, br* at rate 1.0, the d of *dr* (the "50 against 30 ms" withdrawn), j and f at the head of a word: de511d1.
13. [x] Checks: hr, sr, bs and sl render as before (57 renderings); the Spanish unit and audio tests and the workspace tests pass; Whisper over the 168 sentences and a phoneme recognizer on s, t, k: de511d1.

Open:
- A listener from Panama and one from another region, for rows A to P. Nobody has been contacted.
- NVDA removes ¿ at the usual punctuation levels, so *Juan ¿cuándo vienes?* is read as a yes/no question (`docs/spanish.md`, section 9). Before any change, look in NVDA at what reaches the driver.
- f, s and t above 8 kHz; the burst of d, unmeasured, shares t's.
- k where no a stands next to it (*coche, cuna, poco, rico*) is heard as t or p by a phoneme recognizer, before this round as now (`docs/spanish.md`, section 9): measure the transitions and the burst against native words; nobody has reported it.
- The end of a yes/no question varies by region (section 8): no change without listeners.

## Polish and Spanish in one build: `lang-wip` (2026-12-03)

The maintainer's request of 2026-12-03: both languages in progress in one build, so that they can be tested without changing branches. The rules are in `CLAUDE.md`, "Branches".

1. [x] `lang-es-419` (ed02349) merged into a branch from `lang-pl` (74f3421): six languages, 80 voices by language (17, 17, 17, 13, 13, 3), Polish before Spanish, the letter-sounds switch hidden for both, build 54 (9b3c600). The audio is the one of the branches: 77,039 renderings of hr, sr, bs and sl as at 4fc253b, 408,960 of Polish as on `lang-pl`, 389,048 of Spanish as on `lang-es-419`, none different (text, spelling, announcements, with and without a user's dictionaries). The tests of the engine, the C API, the CLI and the Speech Dispatcher module pass, the 341 unit tests of Android and the 62 of Apple (simulator), the Python tests that run on the Mac; of the NVDA driver test the four cases fail that fail on the Mac without this work too. Not run before this commit: the Windows tests.
2. [x] Build 54 on the Mac, the iPhone and the S22. The Mac lists Janusz, Franciszek, Piotr (pl_PL) and Mateo, Gabriel, Rafael (es_419), and each speaks through `say`. On the S22 the eight classes that do not need the screen pass (64 tests), the crash log empty, the settings unchanged. Nobody has listened to Spanish in VoiceOver, TalkBack or NVDA yet.
3. [x] "Build and test" by hand for `lang-wip`: all six jobs pass at 50a06bc, the SAPI5 and NVDA driver tests (64-bit and 32-bit), the Configurator test and the unit tests of `tokens.rs` on Windows among them. The first run (2d4427d) failed on one stale count in the Configurator test (50a06bc).
4. [x] The Spanish round of 2026-12-07 (I-27 to I-32, 659d244) merged (ce73e75), build 55 (a261e92). Conflicts in `ISSUES.md` and `TODO.md` only, both sides kept. hr, sr, bs, sl and Polish render as before the merge (42 renderings: the three formant voices in five languages at rates 1.0 and 2.0, Josip, Detence, Đedo and a singing preset in hr, sr and bs); Spanish as on `lang-es-419` (the 384 rows of `tools/formant/spanish_contrasts.py`). `cargo test --release --workspace --locked` passes (392 tests). "Build and test" by hand for a261e92: all six jobs pass, the Windows programs, the NVDA add-on and the installer among them.
5. [x] Build 55 on the Mac, the iPhone and the S22. The Mac's notarized build 54 is kept in `build/previous-Laprdus-build54.app`; the Mac lists Mateo, Gabriel and Rafael (es_419) from the new extension, and Mateo speaks through `say`. On the S22 the app starts, the crash log is empty and TalkBack's engine is still Laprdus; the instrumented tests were not run, because no Android code changed. Before an Apple build the staged dictionaries must be those of `lang-wip` (`cargo xtask data`): the project names `emoji_pl.json`, and Gradle had taken the folder of `lang-es-419` for up to date. Nobody has listened to the round yet.
6. [x] The second look at the Spanish report (s, t, k: de511d1, tracking 41709b1) merged (d187b1e) without conflicts, build 56 (b519d34). hr, sr, bs, sl and Polish render as before the merge (69 renderings: Zvonko, Stojan, Mirsad and Orguljaš in all five, Josip in hr, sr and bs); Spanish as on `lang-es-419` (18 renderings). `cargo test --release --workspace --locked` passes (392 tests). "Build and test" by hand for b519d34: all six jobs pass.
7. [x] Build 56 on the Mac, the iPhone and the S22. The Mac lists Mateo, Gabriel and Rafael (es_419), and Mateo speaks through `say`. On the S22 the app starts, the crash log is empty and TalkBack's engine is still Laprdus; the instrumented tests were not run, because no Android code changed. Nobody has listened to the round yet.
8. [x] The end of a Polish statement (I-33, 5e43f5f, tracking df24847) merged (8f470e1), build 57 (d8ffee9). Conflicts in `src/common/prosody/mod.rs` (`Utterance` keeps both hooks, `realized_by` and `melody`), `ISSUES.md` and `TODO.md` (both sides kept). Rendered by `golden.py` through the C API libraries: hr, sr, bs, sl (68,863 renderings with the hooks) and Spanish (30,682) as before the merge, Polish as on `lang-pl` (30,682). `cargo test --release --workspace --locked` passes (395 tests). "Build and test" by hand for d8ffee9: all six jobs pass.
9. [x] Build 57 on the Mac, the iPhone and the S22. The Mac's Janusz (`say`) ends *To jest twój klient.* at 102 Hz (build 56: 83) and *Kiedy wracasz?* falling, at 100 Hz. On the S22 the app starts, the crash log is empty and TalkBack's engine is still Laprdus; the instrumented tests were not run, because no Android code changed. Nobody has listened to the round yet.

## Polish: the tester's second report (2026-12-02)

The Polish tester's second report (I-25), relayed by the maintainer in Croatian; the same report has the Slovenian l (I-24). In English: "In words that call for softening, with li, ni, ti, di, si, zi, the softening is sometimes not quite pronounced; it happens at random. Also klient is stressed wrong and its li is not softened at all: not kljent but something like kljient, with a soft l that is not quite the Croatian lj." The maintainer: "I don't speak Polish, so check out resources."

Decisions:
- The maintainer's scope: soft l, t, d before i, the soft si and zi of WSJP's hyphen class, and a check of ń ś ź ć dź. p, b, m, w, f, k, g, ch, r before i are measured only, reported, and turned into a question for the tester.
- klient: the tester's build is not known, so both the soft l and the stress are checked against real speech.
- 2026-12-02, after the comparison with eSpeak NG: p, b, m, f, w before i are softened too, once other trusted sources confirm it (I-26; the maintainer: "Yep, but also check other trusted Polish sources to confirm correctness").
- In the approved plan: `Ph::LPl`, a clear l of Polish's own; a `palatalized` mark on a phone, set by the Polish front end alone, which the builder renders as a raised F2 and F3 and a palatal onset of the vowel after it.
- 2026-12-02, after build 51, the maintainer: "I don't see any difference in the word klient. Re-read the tester's message and compare with eSpeak's phoneme pronunciations as I told you. Don't do just partial work." I-25 reopened: every syllable of the report against eSpeak NG's phonemes, with Olaf as the check of real speech; eSpeak's rule for the vowel after a soft consonant, its ń and its i, and real speech where eSpeak has nothing (the soft l) or is a design of its own (the levels).
- 2026-12-02, after build 52, the maintainer: "there's still wrong pronunciation of klient comparing to other Polish synths." I-25 reopened again: klient segment by segment against RHVoice (the tester's own synthesizer, its Polish voices run in a container), eSpeak NG, Zosia and Olaf, melody and lengths included, not only the formants; a difference every reference shares is carried over for Polish, one where they disagree is left and reported.

Sources:
- Stolarski 2010, "Palatalization of consonants in Polish before /i/ and /j/": palatalization before i is obligatory; F2 of l 1584 Hz before a, o, e, u, 1820 before j, 1980 before i.
- Jassem 1973: [lʲ] about 2200 Hz, [ʎ] about 2400 Hz. Kosiel 1970: the l at 1550-1750 Hz.
- WSJP, *Zasady opracowania* § 2.5: the hyphen marks a softened (zmiękczona) consonant, not a soft one: sinus [s-inus], cito [c-ito], zirytowany [z-irytowany].
- Nowak 2006: F2 of a vowel after a palatalized consonant about 270 Hz higher (front vowels), up to 407 Hz after the palatals (back vowels).
- PolFon (after Maciołek and Tambor 2012): [lʲ] lis, [tʲ] tir, gratis, and pʲ bʲ mʲ fʲ vʲ kʲ gʲ xʲ rʲ.
- Measured: Apple's Zosia; Janusz. The male speakers of Lingua Libre (Olaf, KaMan, Poemat) are listed, but Wikimedia refused the downloads on 2026-12-02 ("Too many requests", HTTP 429): to be fetched later, slowly.

In order:

1. [x] The measurements: Zosia against Janusz, class by class (the table in "The clear l and the softened consonants", 4b of `docs/formant.md`; 4516be6)
2. [x] The clear Polish l: `Ph::LPl`, F2 1380 Hz (4516be6)
3. [x] l, t, d before i; the hard si, zi; ń ś ź ć dź: `Phone::palatalized`, set by `soften()`; a raised l and a palatal vowel onset in the builder (4516be6). ś and š measured as far apart as in Zosia: no change
4. [x] klient: the soft l, and the stress against Zosia's pitch: kli-jent, peak on kli, unchanged (4516be6)
5. [x] Tests, documents; an old/new run of `golden.py`: all 68,207 renderings of hr, sr, bs and sl and the 656 of the hooks the same; the corpus read in Polish moves in 6,026 of 13,005 (4516be6). The WikiPron cross-check folds ʲ; not run (`pol_latn_broad.tsv` is not on the Mac)
6. [x] Builds on the Mac, the iPhone and the S22: build 50 installed on all three, `lang-pl` pushed. The Mac's Janusz (VoiceOver) measured: the l of klient and lis 1650-1730 Hz, las 1340-1360. On the S22 the eight classes that do not need the screen pass (63 tests); with the phone unlocked, at the maintainer's request, `SettingsScreenAccessibilityTest` passes (29); `TalkBackSpeechTest` failed twice on "no spelling switch", because the phone is set to Polish, whose screen hides the switch: the test now speaks Croatian for its run while the chosen language is spelled by names and puts the language back. Then it passes but for one toggle back not saved within 5 s after the long walk; `spellingSwitchFollowsItsState` alone passes twice. The phone's settings end as they were (Polish, forced). These two classes run only when the maintainer asks (2026-12-02: they take time)
7. [x] Lingua Libre's male speakers (Olaf, KaMan, Poemat), fetched slowly on the second try (in `~/git/laprdus-sources/polish/lingualibre/` with `FILES.txt`): they confirm build 50 on a man's voice (Olaf's softened l half way from his a to his i, as Janusz's; t, s before i high from the onset; the frictions of s, ś, š); no change to the engine. The measurements are in 4b of `docs/formant.md`
8. [x] eSpeak NG 1.52.0's Polish compared at the maintainer's request (53f59ff): its front end is no model (kljent, a soft ź in zip, no soft l); its sounds agree with ours but for the i after p and f
9. [x] p, b, m, f, w before i (I-26, 3111153): Stolarski 2010 and the *Encyklopedia języka polskiego* 1991 confirm it (the sources and measurements in "The softened labials (I-26)", 4b of `docs/formant.md`); `soften()` marks them, the i after them and a j after any softened consonant start at their own F2. An old/new run of `golden.py`: all 68,207 renderings of hr, sr, bs and sl and the 656 of the hooks the same; the corpus read in Polish moves in 2,355 of 13,005
10. [x] Build 51 on the Mac, the iPhone and the S22, `lang-pl` pushed. The Mac's Janusz (VoiceOver, `say`): the i of pić and film at 2140-2160 Hz from the onset, the j of pies at 2126. On the S22 the eight classes that do not need the screen pass (63 tests), the crash log empty
11. [x] The soft syllables as eSpeak NG builds them (I-25, second round; c74528e): measured in eSpeak, build 51 and Olaf with `tools/formant/softness.py` (the tables in "The soft consonants as eSpeak NG builds them", 4b of `docs/formant.md`). Build 51 left the i after t, d, dź flat and after s, z, ć high for one frame, its ń was the Croatian nj, its i the Croatian one. Now: eSpeak's rule for the vowel after ń ś ź ć dź and a softened t d s z (half the way to 2700 Hz, 400-600 Hz up, F3 200 up, linear over 50 ms), ń ś ź ć dź marked before i too, a Polish ń (`NjPl`, its murmur at the i) and a Polish i (`IPl`, 2350 Hz: Olaf 2349, eSpeak 2320), the i after the soft l rising from it without a peak (Olaf), the l and ń at Olaf's levels. An old/new run of `golden.py` against build 51: all 68,207 renderings of hr, sr, bs and sl and the 656 of the hooks the same; the corpus read in Polish moves in 9,424 of 13,005
12. [x] Build 52 on the Mac, the iPhone and the S22, `lang-pl` pushed. The Mac's Janusz (VoiceOver's voice, through `say`): the i of tir, sito, zima, cisza, dziki 280-470 Hz over its own at the onset and falling back, the i of nic level at 2345 Hz, klient's soft l at 1710-1760 Hz rising into its i at 2300 (build 51: +60-170 Hz for one frame, nic's murmur at 1720). On the S22 the eight classes that do not need the screen pass (63 tests), the crash log empty
13. [x] klient against the other Polish synthesizers (I-25, third round; 620bf8c): RHVoice's Polish voices in a container (the recipe in `tools/formant/lone_words.py`), Olaf, KaMan, Zosia, eSpeak NG, and Demenko et al. 2007 for the peak (the tables in "The melody of a word said alone, the final n and the j of klient", 4b of `docs/formant.md`). The last accent of a statement falls in its stressed syllable from a peak early in it, a word said alone starts high; the final nasal of a statement twice as long; the j after the Polish i a glide toward the next vowel. An old/new run of `golden.py` against build 52: hr, sr, bs, sl (68,207 renderings) and the hooks (656) identical; Polish moved in 731 of 733 numbers, 8,900 of 9,066 texts, 886 of 907 names, 1,857 of 2,299 spelled texts (the letter names em, en, eń: nasal 65-80 to 120-150 ms, RHVoice 160-230)
14. [x] Build 53 on the Mac, the iPhone and the S22, `lang-pl` pushed. The Mac's Janusz (`say`) peaks at 5 % of klient, 10 % of lato, 13 % of ulica, klient's n 105 ms. On the S22 the eight classes that do not need the screen pass (63 tests), the crash log empty

Questions:
- For the Polish tester: examples of the words where the softening comes and goes (speed is not the cause: at rates 0.5 to 2 the softening holds in a sentence; only at rate 2 with acceleration 2, an i of 20 ms, is it short). Build 52 builds ti, di, si, zi, ci, dzi, ni as eSpeak NG does: does li, ni, ti, di, si, zi sound soft now, and klient as kljient? Build 53 also says single words with RHVoice's melody (high from the start, falling in the stressed syllable): does the stress of klient, lato, ulica, pianino sound where it is?
- For the Polish tester: p, b, m, f, w before i are softened now (I-26); k, g, ch, r before i are not (the maintainer's scope; after k and ch the i is high from the start in ours as in Zosia's and Olaf's). Do pi, bi, mi, wi, fi sound right now, and do ki, gi, chi, ri sound hard?
- For the Polish tester: klienta has WSJP's stress on -jen-, where the pitch of Apple's Zosia and of KaMan (Lingua Libre) falls from the i of kli; KaMan's loudest and longest stretch is the e of -jen-. Is klienta right?

## Latin American Spanish, es-419 (2026-12-03)

The maintainer's request of 2026-12-03: an initial Latin American Spanish for the formant voices, written from scratch from Spanish sources, on the local branch `lang-es-419` (from `dev` at 4fc253b). GitHub issue 1 is the background. Zvonko is Mateo in Spanish, Stojan Gabriel, Mirsad Rafael. The details are in `docs/spanish.md` and `.claude/rules/spanish.md`.

Decisions:
- The maintainer's: every platform is wired in this round; one local commit per verified step; no push, no installation, no release.
- The singing presets and the recorded voices do not speak Spanish: the stand-in, Zvonko (Mateo), speaks for them.
- After every step that touches shared code, 77,039 renderings in hr, sr, bs and sl are compared with those of 4fc253b.

In order:

1. [x] The baseline: the workspace tests pass at 4fc253b; its renderings are kept outside the repository.
2. [x] The Spanish phones, apart from every other language's: c863848.
3. [x] The language, the names and the voices: a50b54f.
4. [x] The shared hooks, with defaults that change nothing (done before 3, which needs them): 019d882.
5. [x] The front end: syllables, stress, sounds, sandhi; `examples/spanish_phones.rs`: a50b54f.
6. [x] The acoustics and the melody, through `formant/realization.rs` (74ca61e, the stress test 2878d69). Contact counts of the tap and the trill at 1x, 2x and 3x are in `tests/formant.rs`. F3 of o and u and the levels of several consonants are measured on 13 Colombian men of OpenSLR 72. Whisper (small) reads 25 sentences with a character error of 3.4, 2.5 and 3.0 % (Mateo, Gabriel, Rafael) at 1x, eSpeak's es-419 with 4.0 %; the same sentences served to find faults, so they are no held-out test, and a recognizer is no listener. Every figure is in `docs/spanish.md`, section 7.
7. [x] Numbers, signs, letters, abbreviations: a50b54f.
8. [x] The user's accent entries and the emoji names (`data/es/emoji.json`, CLDR es-419 and es; Unicode License V3, whose notice is in the file; made by `tools/formant/spanish_emoji.py`): 9264680.
9. [x] The CLI and the C API: help, the refusal text, the header's comments, tests of real audio: 868a3af.
10. [x] The platforms. Nothing is installed, so no platform is called supported yet: the checks below are tests and builds.
    - [x] NVDA and SAPI5 (e71a48a): the language list, the date filter, the four manuals and `docs/laprdus.md`, the add-on's description. The NVDA driver test runs on the Mac against the C API library: every Spanish case passes; the four cases that fail there fail at 4fc253b too. The Windows crates and their tests pass clippy for `x86_64-pc-windows-msvc`, and `windres` compiles both `.rc` files. Not run: the Windows tests themselves, NVDA and SAPI5 on Windows.
    - [x] Android (deec67d): the codes (`spa-419` at the framework's boundary, as libcore's `Locale.getISO3Country()` gives it), the names in four interface languages, the samples, 67 system voices. The 340 unit tests, lint (no errors), the debug build and the build of the instrumented tests pass, and the APK carries `emoji_es.json`. Not run: the instrumented tests, TalkBack and the phone, because nothing is installed.
    - [x] Apple (96a9fbc): the language list, 67 system voices, the names in four interface languages, the demo text, `emoji_es.json` in both targets, the component version 131331 (above `lang-pl`'s 131330). The 61 unit tests pass in an iPhone simulator; both targets type-check for macOS with `swiftc`. No macOS app was built, because Xcode registers a built app with the system and could replace the installed voices. Open: whether VoiceOver and Spoken Content offer a voice whose language is `es-419` under the Spanish regions (es-MX, es-PA), which only an installation shows.
    - [x] Linux (6c7fa31): `laprdus.conf`, the package descriptions, the tarball's README. The module lists Mateo, Gabriel and Rafael for `es` and for any Spanish region. Its tests pass, and the binary, driven over its own protocol on the Mac, speaks es, es-MX and es-PA. Laprdus is not made the default module for Spanish. Not run: Speech Dispatcher itself, Orca, the packages (no distribution build was asked for).
11. [x] The documents (`docs/spanish.md`, `.claude/rules/spanish.md`, the counts in `CLAUDE.md`), the listening set (20 examples, `tools/formant/spanish_listening.py`) and the measuring script `tools/formant/spanish_corpus.py`: 311eb97.
12. [x] The fixed numbers of the languages in the SAPI5 token keys, Spanish 6: 16c6085. The 64 keys of the other languages are the same; clippy passes for `x86_64-pc-windows-msvc`. Not run: the unit tests of `tokens.rs`, which need Windows.
13. [x] Amounts of money with one point and three digits are thousands (`$1.500` had been *uno punto quinientos pesos*); the header and `docs/spanish.md` say how the dictionaries for every language apply: 5ef4a3a.
14. [x] Faults of the first version of the amounts, found while 13 was checked: the minus of `-$1,500` was not spoken, `$5 millones` was *cinco pesos millones*, *balboas, lempiras, córdobas* counted as feminine: 59485e4.
15. [x] The open questions on reading, decided by the Spanish sources at the maintainer's request (DPD "números", "fraccionarios", "acento"): `1.500 kg` and `1.500 personas` stay decimals, `$0.50` is *cincuenta centavos*, `1/2 taza` *media taza*: ed02349. Two readings depart from the DPD and stay: `$1.500` (decided with the maintainer) and `1,500` as thousands (CLDR es-419).

The maintainer's decisions of 2026-12-03, on Polish and the release (suggested at the maintainer's request, approved):

- **Token numbers**: Polish keeps 5, Spanish takes 6, and a language's number no longer follows from its place in the list, so either language can ship first or alone.
- **What ships in 2.1** is decided at the freeze: a language ships when its native listeners have accepted it. Spanish needs one listener from Panama and one from another region; otherwise it goes into the version after.
- **The branches** (the maintainer's request of later that day, in place of the merge order first agreed): `lang-wip` has Polish and Spanish for testing; each language is worked on in its own branch; the rules are in `CLAUDE.md`, "Branches". If both ship, `lang-wip` goes into `dev`; if one does, its own branch goes.
- **At the merge into `lang-wip`** (done): Polish is in `token_number()` with 5; the Apple component version (`Config/LaprdusVoices-Info.plist`) is 131332, above the two branches' numbers.
- **The letter-sounds switch** is hidden with Spanish on `lang-wip`, through `Language::spells_by_sound()`; on `lang-es-419` alone it stays visible and does nothing. Hiding it is a condition for shipping Spanish. If Spanish ships without Polish, the switch's part of `lang-pl` (96f0e37, 5be161d) is needed first: ask the maintainer before porting it.

The maintainer's decisions of 2026-12-03, on reading:

- **The number locale**: the point is the decimal sign and the comma groups thousands (CLDR es-419), as Mexico and Panama write. No setting for the region before someone asks. In an amount of money one point before exactly three digits is thousands.
- **A user's `user.json` for every language applies to Spanish**; entries a host adds with `laprdus_append_dictionary()` do not (none of our programs calls it), and accent entries without a language do not.

Questions for native listeners (Panama and at least one other region; nobody has been contacted): the listening set in `docs/spanish.md`, section 10, and the regional differences in section 8, first of all the *j*, the final *n* and *s*. The sample sentences in the Android and Apple apps need a review too.

Not done, by decision or for want of a source: `docs/spanish.md`, section 9. The largest is the reading of brand names and English words (*Facebook*, *Google*): a `data/es/dictionary.json` would be its place.

The emoji dictionaries of Croatian and Slovenian come from CLDR too and carry no licence notice (older than Spanish, left alone; found 2026-12-03).

## Slovenian: the clear l (2026-12-02)

A tester's report of 2026-12-02 (I-24), relayed by the maintainer in Croatian. In English: "Slovenian has a small bug: zaposlenost, zaposlenosti. In live speech the l is soft as well; surely in more words. RHVoice can do it, Laprdus cannot. Maybe Slovenian has another realization of a soft l: check." The same report has the Polish soft consonants, which are on `lang-pl` (I-25).

Decisions:
- The maintainer's: it goes on `beta`, then into `dev` and `lang-pl`.
- In the approved plan: a phone of its own, a clear l for Slovenian, with its values from measurements. Croatian, Serbian and Bosnian keep their l.

Sources:
- Slovenski pravopis 2001, § 636-637: the l is never a hard l.
- SP's only softened l: an optional one for lj at the end of a word or before a consonant (polj, poljski; "tu se izgovarja tudi le navadni l").
- No acoustic measurement of the Slovenian l was found. Measured: Apple's Tina, and the Slovenian words of Lingua Libre; Recasens 2012 (in Kochetov 2026, JIPA 56) for the clear l of male speakers.

In order:

1. [x] The measurements; the phone, the front end, the tests and the documents: 2f5f1c0.
   - `Ph::ClearL`: F2 1450 Hz, coloured more by the vowel after it. Boštjan's l: ala 1110 → 1360 Hz, zelena 1220 → 1600, lep 1270 → 1710 (Tina on a man's scale: 1410, 1540-1770, 1735).
   - The letter name *el* had been [ɛw], read like a participle (HTML ended in "ew"). It has its l now (SP 2001, the entry *l*: [èl]).
   - `cargo test --release --workspace` passes.
   - An old/new run of `golden.py` differs in 4,197 of 68,207 renderings, all Slovenian: formant 2,889, spelled 856, names 267, digits 185. Croatian, Serbian, Bosnian and Josip are sample for sample what they were.
2. [x] Merge `beta` into `dev` (d45fe5f: only the Android version in conflict, 2.1.0 with build 47) and `dev` into `lang-pl` (8b826ed: the phone enum, `ClearL` after the Polish phones, the notation arrays, the Polish ones too, and the tracking files; build 49). The workspace tests pass on both. "Build and test" and "Linux packages" pass on `beta` (2f5f1c0).
3. [x] Builds on the Mac, the iPhone and the S22.
   - They are build 49 of `lang-pl`, which has the clear l too: the devices had `lang-pl`'s build 48, with Polish, and Android refuses a lower build.
   - The Mac app in `/Applications`: Boštjan through `say` has F2 1340-1370 Hz in the l of *ala*.
   - The iPhone has 2.1.0 (49); the S22 has 49, starts with an empty crash log, and TalkBack's engine is set back.
   - The instrumented tests on the S22: the 63 tests that need no screen pass (speech service, end to end, Slovenian, Polish, separate engines, storage migration, Direct Boot).
   - The 32 tests of the settings screen and TalkBack failed with "No compose hierarchies found": the phone was locked and dozing. Run again with the phone unlocked, on build 50 of `lang-pl` (which has this fix): `SettingsScreenAccessibilityTest` passes (29), and `TalkBackSpeechTest` (3) after a fix of the test on `lang-pl` (93a4481: it failed because the phone is set to Polish, whose screen has no letter-sounds switch). These two classes run only when the maintainer asks (2026-12-02: they take time).

Questions:
- For the Slovenian tester: kralj, polj, poljski keep the plain l, which SP 2001 allows. Should they have the softened l that SP also allows?
- For the maintainer (found on the way, not reported): in Slovenian, letters spelled by their names (not the default) are read as words. A spelled l is "éu", f is "éf" with a long close é, where SP 2001 has èl, èf (short, open, and an l). Inside an abbreviation (HTML) they are right. The fix is in the engine's spelling, shared by every language (gated to Slovenian). Should it be fixed?

## Polish: the tester's first report (2026-12-02)

The Polish tester's first report on the first Polish build (I-19 to I-22), relayed by the maintainer, written in Croatian. In English: "It stresses well. Spelling in Polish goes with a vowel: we do not use our schwa: be, gie, ka, fał. z is zet. The whole alphabet: a, ą, be, ce, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, ku (q), er, es, eś (ś), te, u, fał (v), wu (w), iks, igrek, zet, żet (ż), ziet (ź), cie (ć). Abbreviations are read with these letter names too. You can port the rules of RHVoice. You will need the softening before i (li, ni, zi, ti, si), which has exceptions: zip stays zip, it does not become źip." Everything goes on `lang-pl`.

The maintainer's decisions of 2026-12-02:
- Letters spelled by their sounds suit only languages spelled phonemically (Croatian, Serbian, Bosnian, Slovenian). Polish, and any such language later (English), is spelled by letter names only, and the switch is hidden while that language is the selected one. A standing rule, written into `CLAUDE.md`.
- Port every class of RHVoice's Polish rules (`RHVoice/polish-src`, LGPL 2.1 or later; written by the tester and a colleague, so they count as the tester's specification), each checked on every SGJP form and against WSJP.
- The answer to the questions for the tester: "For now, apply the rules from RHVoice. Afterwards, we'll see."

In order:

1. [x] The engine: no letter sounds for Polish (`Rules::letter_sounds()`, `Language::spells_by_sound()`, C API `laprdus_language_spells_by_sound()`), the tests (I-19): 96f0e37. `cargo test --release --workspace` passes (20 suites). An old/new run of `golden.py` against `lang-pl` at 88f0799: all 68,863 renderings of hr, sr, bs and sl the same
2. [x] RHVoice's classes: si and zi without softening (I-20); dz, dzi, dż and rz across a prefix, qu, x, przy- (I-21): 343c262. In `apart.rs`, with the lexicon's WSJP and RHVoice words. Every SGJP form old against new: 18,622 forms of 931 lemmas moved, every lemma read, RHVoice's patterns narrowed where they caught Polish words. RHVoice's own transcription tests: 227 of 259 the same (126 before); the rest are voicing, which its tests leave out, and the readings where WSJP or the tester decide otherwise. The Polish tests pass; an old/new run of `golden.py`: all 68,863 renderings of hr, sr, bs and sl the same. The WSJP lookups of this round are in `laprdus-sources/polish/wsjp/round*-2026-12-02.tsv` on the Mac: `wsjp.txt` should take them at its next generation on Windows
3. [x] Acronyms read as words, lowercase initialisms (I-22): 28299c7. DNA, CIA, NGO, SSO, DOC, DOTM by letters, PFRON a word; RHVoice's `/i` list in any case, without the words and abbreviations of SGJP; mBank, mObywatel. The Polish tests pass
4. [x] The settings screens hide the switch while Polish is selected: NVDA, the Configurator, Android, Apple; the five NVDA manuals: 5be161d, build 47. NVDA: `supportedSettings` per language, the open panel follows at once (`updateDriverSettings`, read in NVDA 2019.3, 2023.3.4 and today's source), the switch's spec registered and its value loaded and saved while hidden; the driver tests pass on the Mac (the four known Mac-only failures of `test_user_dictionaries_by_language` aside). The Configurator: hidden under a Polish interface; type-checked and clippy-clean for `x86_64-pc-windows-msvc` on the Mac, not built or run on Windows (`test_configurator_language.py` checks it there). Android: unit tests, lint, both APKs; on the S22 the speech classes pass (`polishLettersAreNamedWithLetterSoundsOn` included) except `aSlovenianUserEntryAppliesInSlovenianOnly` after another speech class (I-23, not of this round); the screen tests wait for the phone to be unlocked. Apple: 62 unit tests on the Mac. The CLI's `-m` help
5. [x] The standing rule in `CLAUDE.md`, `.claude/rules/spelling.md` and `polish.md`; `docs/formant.md` 4b: (this commit), with the screens' part in `windows.md`, `android.md`, `apple.md` and the CLI's `-m` and `-L` rows in `cli.md`
6. [x] The maintainer's answer, RHVoice's readings (I-20 to I-22): 0c69891. RHVoice's contexts as written in `apart.rs`, the narrowing of 343c262 undone (nasilicie, Silicki, wyssij, Krzesisław, marksizuj, Simiński, Roziński, Zinkiewicz, Zimecki hard; zimitować, przedzimie, nadziarno as RHVoice reads them); q is ku outside the kf words of RHVoice's list (quiz "kuuis", quad, tequila, sequel; the 76 q rows of `wsjp.txt` dropped, and `polish_words.py` leaves WSJP's q readings, statua and zimitować out: `RHVOICE_DECIDES`, `RHVOICE_DECIDES_ENTRIES`); statua "statuwa"; klie with its j anywhere; xie anywhere; ó "u kreska" (the five manuals too); the names of an acronym keep their own sounds (USB "u-es-be"); itd., itp., etc., odp., doc. by their letters; CIA by the Polish names, as before. The noun zip, Zipf, Zipper, Zipser stay hard by the tester's word, against RHVoice; every form of zipać and zipnąć is soft. RHVoice's transducer (`g2p.foma` compiled with foma; the tools in `laprdus-sources/polish/tools/rhvoice/` on the Mac) read the 937,230 SGJP forms with a letter its classes decide: 4,096 read otherwise in Laprdus (7,513 before), each by a cause written in 4b of `docs/formant.md` (Dunaj's nasal before l and au, eu; RHVoice's own list; WSJP's splits beyond its rules and its loans); 3,469 forms moved, each to RHVoice's reading. The Polish tests pass; nothing outside `src/common/languages/pl/` changed in the engine
7. [x] Builds on the Mac, the iPhone and the S22 (build 48); the instrumented tests on the S22: (this commit). The Mac app in `/Applications` (the system lists Janusz and Zvonko from it), the iPhone app, the debug and test APKs on the S22. On the S22, by `am instrument`: PolishSpeechInstrumentedTest 3, SlovenianSpeechInstrumentedTest 2, LaprdusTTSServiceInstrumentedTest 19, LaprdusTTSEngineEndToEndTest 6, SeparateEnginesInstrumentedTest 7, SettingsScreenAccessibilityTest 29, TalkBackSpeechTest 3, ExampleInstrumentedTest 1 (the storage and migration classes left out); the crash log empty, TalkBack's engine restored. The two screen tests of step 4 (`spellingSwitch_isNotShownWhilePolishIsChosen`, `...IsFollowedFromTheSystem`), which ran for the first time, looked for the spelling speed slider's title as text, where it is the slider's content description: fixed. `aSlovenianUserEntryAppliesInSlovenianOnly` passed this time after the other speech classes; I-23 stays open for `beta`

Questions:
- For the Polish tester: see "Questions waiting for an answer".
- I-23 (Android, found by this round's tests): to be fixed on `beta`.

## Slovenian: ć and đ when spelled, Hrvoje and Katić (2026-12-02)

The maintainer's fourth request of 2026-12-02 (I-17, I-18). It goes on `beta`, then into `dev` and `lang-pl`.

Decisions:
- With letters as sounds (the default), a spelled or typed ć is "mehki ć", the ć by its sound. With letter names it stays "mehki če" (Slovenski pravopis § 7).
- đ the same way, "mehki đ" (by names "mehki dže"): the maintainer's answer.
- In running text a lone ć or đ and the letters of a word (Katić, Đurić) are read as before.
- Hrvoje is Hŕvoje and Katić Kátić, in every form. They are whole forms in the hand entries, because Sloleks has neither. "Hrvoje is always stressed at first syllable" (the maintainer's answer), so the stem hŕvoj* covers any other form.

In order:

1. [x] The engine, the tests and the documents: ca6cc60. `cargo test --release --workspace` and `test_manuals.py` pass. An old/new run of `golden.py` differs only in Slovenian: 67 spelled texts with ć in sound mode, and "Hrvoje je krompir"
2. [x] Build 46 on the Mac, the iPhone and the S22: installed on all three. The Mac's voice extension runs from `/Applications`, and the S22's app starts with an empty crash log
3. [x] Merge `beta` into `dev` (4e342eb: only the Android version in conflict, 2.1.0 with build 46) and `dev` into `lang-pl` (7b374ed: the five NVDA manuals in conflict, where `lang-pl` adds the Polish foreign letters; the Polish manual got the ć sentence too, Claude's wording for the Polish tester to check). The workspace tests pass on both
4. [x] The maintainer's answers: đ is "mehki đ", and Hrvoje is on the first syllable in every form (Hrvoji, Hrvojih, Hrvojema, Hrvojetov had still been on the second): 9b981e3. The workspace tests and `test_manuals.py` pass. An old/new run of `golden.py` differs in 14 of 68,207 renderings, all spelled Slovenian texts with đ in sound mode. CI's first run on `beta` (3020624) failed in the Android job on a download (Gradle's foojay plugin); `dev` passed with the same code
5. [x] Build 46 again on the Mac, the iPhone and the S22 (the same number: a follow-up of the same round), installed on all three; merged into `dev` (5590bbb, no conflict) and `lang-pl` (88f0799: the five NVDA manuals again, the Polish one with ć and đ too). The workspace tests pass on both. "Build and test" and "Linux packages" pass on `beta` (e32f279, after a rerun of the Android job, which failed on a download of Gradle's KSP plugin) and `dev` (5590bbb)

Questions:
- For the Polish tester: the Polish manual's sentence on ć and đ in Slovenian is Claude's wording.

## Restore default next to every slider (2026-12-02)

The maintainer's third report of 2026-12-02 (I-16): on Android the buttons that restore a slider's default seemed to be gone, and on both Android and Apple the button is to be next to each slider. It goes on `beta`, then into `dev` and `lang-pl`.

Decisions (Claude's, in the approved plan):
- The button is the stop right after its slider, and is named for its setting: the texts Apple already has ("Vrati zadanu brzinu", "Vrati podrazumevanu brzinu", "Obnovi privzeto hitrost govora").
- It is disabled (dimmed) while the slider is at its default.
- The slider keeps its "Restore default" action as well.

In order:

1. [x] Android: the button a TalkBack stop, named, after every slider: 5a43204
2. [x] Apple: the button in the slider's row; the lists at the ends of the sections go: 2557adb
3. [x] Documents: 37083e1
4. [x] The devices. Build 45: on the S22 the unit tests, lint and all 87 instrumented tests pass, and TalkBack says "Vrati zadanu brzinu, Gumb" after the rate slider. The 61 Apple tests pass in a simulator; on the Mac the AX tree has every slider followed by its named button, and the rate's button works. Installed on the Mac and the iPhone
5. [x] Merge `beta` into `dev` (15d5515: only the Android version in conflict, 2.1.0 with build 45) and `dev` into `lang-pl` (2bb1897: `.claude/rules/android.md` in conflict; the 16 strings in `values-pl` are the Apple app's Polish texts). On `lang-pl` the Android build, unit tests and lint, and the 61 Apple tests pass. "Build and test" passes on `beta` (b4d2a27) and `dev` (15d5515)

Questions:
- For the maintainer: listen with TalkBack and VoiceOver. After every slider, the next stop is its button ("Vrati zadanu brzinu"), and it says "onemogućeno" or "zatamnjeno" at the default. Is the button wanted as a stop even at the default, or should it be hidden there?
- For the Polish tester: the restore buttons say "Przywróć domyślne tempo mowy" and "Przywróć domyślną pauzę po zdaniach", Apple's texts, while Android's titles say "Szybkość mowy" and "Przerwa po zdaniu". Which words are right?

## Midrange, and the sliders in percent (2026-12-02)

The maintainer's second request of 2026-12-02. A user wants to adjust the middle frequencies too, so there are now three bands. The maintainer also reported that the sliders announced their internal values (I-15). It goes on `beta`, then into `dev` and `lang-pl`.

The maintainer's decisions:
- The three bands are named so that they cannot be confused:
  - en: Bass, Midrange, Treble;
  - hr, sr: Niski tonovi, Srednji tonovi, Visoki tonovi (Bas is renamed);
  - sl: Nizki toni, Srednji toni, Visoki toni.
- Every slider of a settings screen is a position from 0 to 100 %, and so is what the screen reader says. For rate, pitch and acceleration, 50 % is normal (1.0), 0 % the lowest and 100 % the highest the voice allows (a geometric scale).
- The pauses stay in milliseconds.
- Acceleration keeps the top rate in words per minute after its percentage.
- The settings are stored as before (multipliers), so saved settings carry over. The CLI and `settings.json` keep multipliers.

The midrange is a peak of ±12 dB at 1 kHz, two octaves wide (half the gain at 500 Hz and 2 kHz), between the shelves at 200 Hz and 4 kHz. At 50 no filter runs. In order:

1. [x] Midrange and the slider scale: the engine: f39305c
2. [x] Midrange: the C API and the CLI: 2b7b7f2
3. [x] Configurator: midrange; the sliders in percent, also what the screen reader says (I-15): 06ae128
4. [x] NVDA: midrange: 58ad3cc
5. [x] Android: midrange; rate, pitch and acceleration in percent (I-15): 03bd1ae
6. [x] Apple: midrange; rate, pitch and acceleration in percent; one slider row (I-15): 658387e
7. [x] Documents: 7d9513e; two comments that named an Apple `SliderScale` 111401a
8. [x] The local rebuild and the devices. `cargo test --release --workspace` passes, and `golden.py check` gives 68,207 of 68,207 renderings identical to efd43e3 (a midrange of 50 runs no filter). The CLI's `--mid` 0 and 100 change the sound. The Configurator is checked with clippy for Windows on the Mac; its Python test, with the sliders' MSAA values, runs in CI. Build 44: on the S22 the 340 unit tests, lint and all 83 instrumented tests pass, and TalkBack says the sliders in percent ("77 %" for the saved rate). On the Mac and the iPhone, build 44 is installed; the 61 Apple tests pass in a simulator, and the Mac lists the Laprdus voices. CI's first run found two faults in the tests themselves: `test_driver.py` compared seven settings after the volume with eight, and `test_configurator_language.py` could not print č to a cp1252 console (946ca17)
9. [x] Merge `beta` into `dev` (abb1f2d: only the Android version, 2.1.0 with build 44, in conflict) and `dev` into `lang-pl` (9fc87f5: 7 files in conflict, all of this round; in Polish "Tony średnie", "%d%% (do %d słów/min)", the Apple strings, the `.po` and the NVDA manual, Claude's wording for the Polish tester to check; on the Mac its cargo, Android, Apple and NVDA tests pass). "Build and test" and "Linux packages" pass on `beta` (946ca17), after a rerun of two jobs that failed on downloads (Gradle's KSP plugin, Ubuntu's arm64 mirror)

Questions:
- For the maintainer:
  - Narrator: NVDA and JAWS read the Configurator's sliders from MSAA, where each has the text next to it as its value. Narrator goes through UI Automation's trackbar proxy, which may ignore that value and read the raw position. Please check it by hand.
  - Listen with TalkBack and VoiceOver: the rate, pitch and acceleration say percentages now. The test on the S22 heard them; VoiceOver is untested.
  - A formant voice's rate moves ×1.149 a step of 5 % on Android and Apple; before, it moved 0.05x. In the Configurator an arrow key moves 1 % (×1.028). Is the 5 % step fine enough on the phones?
  - The Configurator's rate and pitch have the formant voices' range, because a SAPI5 program chooses the voice. For Josip and the voices derived from him, everything below 25 % is half speed and everything above 75 % double.

## Fixes of 2026-12-02

The maintainer's report of 2026-12-02: the Android app crashed at every start after "Voices by language" (I-10). The fix was to be checked on the phone with the old settings, through the Direct Boot migration, and the upgrade from earlier betas and 1.0 checked on every platform. That check found I-11 to I-14. Everything goes on `beta`, then into `dev` and `lang-pl`. In order:

1. [x] Android: the crash at every start (I-10), the saved voice in the voice dialog (I-11), `JniContractTest`, and two instrumented tests that had never run: e40c7ae
2. [x] Apple: the saved voice in the voice picker (I-11): d3bb3ed
3. [x] SAPI5: the tokens of 1.0 and of the betas (I-12), the voice's methods catch a panic (I-14): fbc18a6
4. [x] NVDA: voice dictionaries follow the voices' names (I-13): fbc18a6; the test's output on Windows a5437c6
5. [x] Build 43 on the S22, the Mac and the iPhone. On the Mac `say` speaks Josip, Zvonko, Krešimir and Boštjan. On the S22, with the maintainer's saved settings: all 82 instrumented tests; the migration from credential-encrypted storage, plain and stopped at each of the eight crash points; a reboot into it, locked (the service on the defaults, TalkBack speaking through it) and unlocked (the settings back, spoken with at once). No crash anywhere
6. [x] Merge `beta` into `dev` (9c1777c, and 2818700 for a5437c6) and `dev` into `lang-pl` (183ab9b, and 7399872 for a5437c6: 8 files in conflict, all of this round; on `lang-pl` also `LaprdusPolish` of the first Polish test builds in `OLD_TOKENS`, the installer and the add-on, 24 pairs, the Apple string in Polish, and the Polish names in the voice dictionary tests). "Build and test" passes on `beta` and `dev`; the first run on `beta` stopped at the new test, which printed Đ to a cp1252 console (a5437c6)

Questions:
- For the maintainer: the Windows parts (I-12, I-13, I-14) are tested by CI and by models of NVDA. The installer's `MoveDefaultVoice` and the add-on in a real NVDA are to be checked by hand (see "To confirm" in ISSUES.md).

## The second request of 2026-12-01

The maintainer's request of 2026-12-01, after "Voices by language": fix the add-on's install tasks (I-9), remove Vlado, make Đedo of Josip, give every kind of dictionary a global file and one per language (user and bundled, chosen in every dictionary editor), and add bass and treble on every platform with more Laprdus settings in NVDA's voice settings. All of it goes on `beta` (2.0) by the maintainer's decision, although `beta` takes fixes only, then into `dev` and `lang-pl`. Decisions: a saved `vlado` is Josip; Đedo is derived from Josip (base pitch 0.75, Male, Senior) and stays native Serbian; the user's dictionaries win over the bundled ones (pronunciation: user language, user global, bundled language, bundled global); NVDA gets Bass, Treble, Volume boost, letter sounds, numbers as digits, the sentence, comma and newline pauses and the spelling speed as its own settings, taken once from `settings.json`; bass and treble 0-100, 50 leaves the sound exactly as it is, a shelf at 200 Hz and at 4 kHz from -12 to +12 dB. In order:

1. [x] NVDA: the install tasks work on NVDA's real configuration (I-9): ab1f1f8
2. [x] Vlado removed (recordings, data, registry); Đedo made of Josip: e4f3910
3. [x] Platforms: a saved Vlado is Josip: e4f3910 (with 2)
4. [x] Documents: Vlado removed, Đedo made of Josip: 6e559bb
5. [x] Dictionaries by language: the engine: 5fda8ec
6. [x] Dictionaries by language: the C API: 0457906
7. [x] Dictionaries by language: NVDA: 8fa7b8c
8. [x] Dictionaries by language: the Configurator: 85ee5b7
9. [x] Dictionaries by language: Android: b656876
10. [x] Dictionaries by language: Apple: 9f46093 (built by CI only)
11. [x] Dictionaries by language: documents: 98f7c84 (with 18)
12. [x] Bass and treble: the engine: a2b4387
13. [x] Bass and treble: the C API and the CLI: 39bef51
14. [x] Bass and treble: the Configurator: 7107aff
15. [x] NVDA: bass, treble, volume boost, reading and spelling settings: a718ded
16. [x] Bass and treble: Android: 13848ff
17. [x] Bass and treble: Apple: 3131a3c (built by CI only)
18. [x] Bass and treble and the NVDA settings: documents: 98f7c84
19. [x] The full local rebuild (2026-12-01): `cargo xtask data`, `windows`, `windows-legacy`; `cargo test --release --workspace` (20 suites, every one passed) and `cargo fmt --check`; the NVDA add-on and the SAPI5 installer; every Python test of `tests/nvda` and `tests/windows` with a 64-bit Python (the SAPI5 driver test on x64 and on the legacy x64 driver, the legacy imports, the installer's languages); the Android unit tests, lint, the debug APK and the instrumented tests compiled. The old/new comparison against the library of 7aa979f (frozen corpus and hooks): every rendering the same but those of Vlado (now Josip) and of Đedo (now made of Josip). Not done: the APK on the phone; the Apple app (CI); Linux (CI)
20. [x] Merge `beta` into `dev` (526c55d) and `dev` into `lang-pl`: first "Voices by language" (9608c5b, Polish strings a354278), then this round (29d82c8, Polish strings ee2c206); 17 voices in hr, sr and bs, 13 in sl and pl, 77 system voices on `lang-pl`. The old/new comparisons on `lang-pl`: the first changed only Josip in Slovenian (now Zvonko), the second only Vlado (now Josip) and Đedo (now made of Josip). The Polish texts of both are Claude's: a check by the Polish tester

Questions:
- For the maintainer: Đedo is now Josip's recordings: by ear, his pitch, his tempo and his s in hr, sr and bs.
- For the maintainer: four of the nine new NVDA settings have no access key in English (Volume boost, Treble, Pause after a comma, Spelling speed: only a, f, j, k, q, w, y and z are free in NVDA's voice settings); is that acceptable?
- For the maintainer: NVDA's "reset to factory defaults" also forgets that the settings were taken from `settings.json`, so they are taken again on the next start.
- For the maintainer: should the Configurator say that NVDA takes these settings from its own voice settings?

## Voices by language (2026-12-01)

The maintainer's request of 2026-12-01 changes the rule "every voice speaks every language". The formant voices are named per language (zvonko: Zvonko hr, Milorad sr, Senad bs, Boštjan sl; stojan: Krešimir hr, Stojan sr, Enes bs, Matjaž sl; mirsad: Ante hr, Aleksandar sr, Mirsad bs, Jernej sl; Polish on `lang-pl`: Janusz, Franciszek, Piotr); Josip, Vlado, Detence, Baba and Đedo speak hr, sr and bs only; the singing presets stay in every language with one name. A recorded voice asked for a language it does not speak is stood in for by Zvonko for that stretch; an explicit change of language in a settings screen switches the voice to Zvonko. It goes on `beta` by the maintainer's decision, although `beta` takes fixes only, and is merged into `dev` and `lang-pl` afterwards. In order:

1. [x] Engine: names per language, the languages of a voice, Zvonko standing in: bb6977f
2. [x] C API: a voice's name in a language, whether it speaks it, the voice speaking now: cfe22a2
3. [x] CLI and Speech Dispatcher: the voices of each language with their names: ca8b0d1
4. [x] SAPI5: one token per voice and language ("Laprdus Krešimir - Croatian", 67 tokens), written by the driver's registration: 8931e5a
5. [x] Configurator: no voice choice (SAPI5 programs choose the voice by token): 32b8244
6. [x] NVDA: the voice list follows the Language setting at once: f17e1d4
7. [x] Android: the voice list follows the language; 67 system voices: 6a2a7b1
8. [x] Apple: the same (built by CI only): 75d5ce4
9. [x] Manuals and documents: 3d6ecd8
10. [x] The full local rebuild (2026-12-01): `cargo xtask data`, `windows`, `windows-legacy`; `cargo test --release --workspace` (every suite); the NVDA add-on and the SAPI5 installer; every Python test of `tests/nvda` and `tests/windows` with a 64-bit Python (no 32-bit Python on this machine: the workflow runs those), the SAPI5 driver test on x64 and legacy x64, the legacy imports; the Android unit tests, lint and the debug APK, the instrumented tests compiled. The old/new comparison against the library of ba57827 (frozen corpus and hooks): every rendering the same but Josip in Slovenian, now Zvonko's. Not done: the APK on the phone (its Laprdus is signed with another key: installing means uninstalling it, the maintainer's decision); the Apple app (CI); Linux (CI)
11. [x] Merge `beta` into `dev` (7d4e9c3, de6ea30) and `dev` into `lang-pl`: 9608c5b (37 files in conflict, resolved), with Polish names (Janusz, Franciszek, Piotr) and the recorded voices left out of Polish; the Polish manual, catalog, `voice_stood_in` and Apple string of the round: a354278. 80 voices in all (step 19 of "Polish" below)

Questions:
- With 13 to 18 tokens per language, which token does SAPI pick on a `<lang>` tag? Zvonko's are listed first and marked `VendorPreferred`; to be checked by hand after installing.
- For the maintainer: by ear and by hand, the voice list of NVDA's voice settings changing with the Language combo (and Josip giving way to Boštjan for Slovenian), the SAPI5 voice names, the Configurator's note in place of the voice choice.
- For the maintainer: install the debug APK on the phone (uninstalling the Laprdus signed with the other key first)?
- For the maintainer: the Slovenian texts of the manual, the Configurator's note and the Android string are Claude's translations; a check by the Slovenian listener?

## The round of 2026-11-26

In the order the maintainer asked for:

1. [x] Slovenian clock times, the listener's second answers (I-1, I-2): b915469
2. [x] Croatian accents of the tester's 38 words (I-3): 3f91015
3. [x] Android: TalkBack's deleted character (I-4): e63237e
   - [ ] On the phone: install the debug APK, delete characters with TalkBack in a text field, and read in `SpeechRequestLog` what TalkBack sends (the phone was not connected on 2026-11-26)
4. [x] "šok" read "šokej": whole-word dictionary entries next to č, ć, đ, š, ž (I-5): 9a0852f
5. [x] MP3, MP4, MPEG4, ID3 never ordinals; `MP3 128 kbps` (I-6, I-7): 530a91e
6. [x] HSignal, ESignal (I-8): 3278496
7. [x] The full local rebuild of 3278496 (2026-11-26): dist/ for Windows and the legacy build, the NVDA add-on, the SAPI5 installer (both launched), the debug APK; every Python test of tests/nvda and tests/windows passed

## Polish (branch `lang-pl`, from `dev` on 2026-11-30)

Polish as the fifth language, for a first build that goes to the Polish tester (NVDA add-on, SAPI5 installer, Android APK). The maintainer's decisions of 2026-11-30: the interfaces and the manual are translated into Polish for the first build; numeral agreement in every case, abbreviations, tables from SGJP and Polish sounds for the recorded voices come before anything is sent; commits stay local on the branch (replaced on 2026-12-02: `lang-pl` is pushed after each round, `.claude/rules/polish.md`); WSJP may be looked up by script (slowly, cached, facts only). The sources and the design are in `C:\Users\hrvoj\laprdus-sources\polish\` (`design\final-design.md`). One commit per step:

0. [x] The old/new comparison: `tools/golden/golden.py render` and `diff`, the hooks corpus `tests/golden/hooks.jsonl`, the base library of `dev` at ba57827 in `build/golden/base` (`bash build/golden/compare.sh`): c1910f8
1. [x] `Language::Polish` and the skeleton of `src/common/languages/pl/`; the tests that count the languages; the letter names of a language that does not share them (`LanguageWords::shares_letter_names`: the hooks corpus showed a user's spelling entry "zet" or "gie" read as a letter's name in the other four languages): e6cb1f7
2. [x] Hooks in the shared front end: the alphabet of a language (`Alphabet`: its own letters, vowels, foreign letters, the syllabic r, the sound of a letter alone), `LanguageWords::spells_out`, `spelling_letter`, `preposition_leans_on`; the words of the screen readers' announcements (`Rules::announcements`: NVDA's "duże", TalkBack's "wielka litera" and "Usunięto"); the text of a request normalized by its language before anything reads it (`Rules::normalize`: Polish letters written with combining marks); `Utterance::slovenian` renamed `accent_weak_words`. Polish capitals: a word or an acronym by the tables `onsets.txt`, `codas.txt` and `short.txt` (`tools/formant/polish_words.py capitals`, from SGJP and wordfreq) and the pronunciations WSJP gives acronyms (GOPR, TOPR, EFTA as words, OSP by its letters). For step 10: WSJP gives AIDS as [ajts] and lacks IRL and ISS; for step 11: NVDA sends a capital Ó as "duże u kreska" (its symbol table names ó "u kreska"), the PWN advice of 24.05.2012 names ż "żet" or "zet z kropką" and ó "o z kreską" or "o kreskowane": 78fcce5
3. [x] Hooks in the engine and the numbers: dictionary entries by language (`DictionaryEntry::languages`, the JSON key `"languages"`; the 26 bundled entries are for hr, sr, bs, sl, a user's entry without the key for every language), the scale words of each language (`Numerals::scales`; Polish milion to kwadrylion on the long scale, WSJP and SGJP) and the genitive plural after a number that ends in jeden (`Numerals::plural_after_compound_one`: dwadzieścia jeden milionów). Left to the steps that use them: the language's own rewriting pass (step 10, the abbreviations), the currency, telephone, date and clock hooks (steps 8 and 9). For step 9: the 26-digit Polish account number (NRB) written together is read as a number of kwadrylions: 183ee53
4. [x] Six phones: `Y` [ɨ] (F1 and F2 from Jassem 1992 and Nowak 2006, by their differences from i; F3 and F4 those of e, which neither study measures), the nasal glides `Wn` and `Jn` (W and J with the nose open), `SoftS`, `SoftZ`, `DzPl` (copies of the ś, ź and dz of the other languages, so that those stay as they are; ź with the friction of ž). The recorded voices play them on i, u, j, š, ž and c until step 12. The phoneme recognizer was not rebuilt for this step: y rests on the published measurements and the tester's ear: e9fd1d6
5. [x] Letter-to-sound rules and the voicing of a clause by Dunaj 2006 (`pl/phonemize.rs`; a table of his examples, section by section, in `pl/tests.rs`): ą and ę by the next sound, a final ę oral; the soft consonants and the i that marks them; a j after a consonant before a vowel (pjasek, bjologja, arji) and after a vowel before i (moji, but poinformować); au and eu diphthongs in loans, two vowels after na-, za-, nie-, prze- and in laurka, -eusz, -eum, neutr-; ń as [j̃] before a fricative and j + nasal before a stop; ŋ before k and g; w and rz devoiced after a voiceless consonant; regressive voicing across the clause, final devoicing before a pause, a vowel or a sonorant (also over a final sonorant: romantysm, jatł), a preposition keeping its voicing before its host. The lexicon's notation (`pl/lexicon.rs`: `'`, `-`, `spelling=reading`, `*`) and the user's entries with `"language": "pl"`. `examples/polish_phones.rs` prints the phones of sentences. Choices among Dunaj's equal variants, for the tester: kjedy (not a soft k), a final ń as ń, j + nasal before a stop after ń (kojncowy, not końcowy), ŋ in panienka, a voiced preposition before a vowel (bez okna, z ojcem). For step 13: the C API header and the editors of the accent entries (Windows, Android, Apple) list the languages hr, sr, bs, sl and need pl: f36385a
6. [x] Stress, clitics, accentual groups (`pl/stress.rs`, the hand entries of `pl/lexicon.rs`, a test table with the source of every row): the loans in -ika/-yka and persons in -ik/-yk on the third syllable from the end in the forms as long as the nominative or genitive (the stems the sources name; the dictionaries' list comes with step 7); the host of a mobile ending stressed as a word of its own (pisaliśmy, czytałbym, napisalibyśmy, żebyśmy, jeśliby), not the nouns and adverbs that end so (`tables/mobile_guard.txt` from SGJP: żałoby, specjaliście); -kroć; the numerals of 400 to 900; the words of Dunaj § 19 as WSJP gives them first (prezydent, uniwersytet, rzeczpospolita, ryzyko, kinderbal on the third syllable from the end; komitet, nauka, okolica, wicemistrz, arcymistrz on the second; menu [meni], jury [żiri], foyer, atelier, aperitif, ahoj, eksmąż on the last). Groups after the PWN advice (Czesak 2004 after Jadacka 1999; Kłosińska 2018; Bańko 2007): a one-syllable word after nie (NIE wiem), a one-syllable pronoun after a preposition (DO nas, koŁO nas), the set phrases (NA wieś, ZA mąż); a noun after a preposition keeps its stress. For the tester: Dunaj and WSJP disagree on komitet, nauka, okolica, wicemistrz (WSJP followed); jury's ü is read as i; secondary stress is not made (ZPE: przyrodoznawstwo): a444cda
7. [x] Tools and data: SGJP tables, the WSJP cache, the cross-check. Done (518f820): `tools/formant/polish_wsjp.py` (cached lookups; a missing page skipped, network errors retried, output written as it goes), `polish_words.py crosscheck` against WikiPron's broad transcriptions (`examples/polish_phones.rs --ipa`): 22,007 of the 22,842 words of Zipf 3 or more have the same phones; most of the rest are variants the norm gives as equal (ń or [j̃] before s, ŋ in native -nk-, -zm with s, jatł) or words that need their WSJP readings (nadzór, odznaka, ceremonia [ceremońja], zignorować [z-ignorować], budżet [bud-żet], English loans). Two rules it found, with WSJP's readings: the loans in -izm, -ista, -oid without the j (ateista, egoizm, android), a final double consonant as one (boss, grill). The tables from WSJP (`polish_words.py wsjp`): of the 2,391 words looked up (`laprdus-sources/polish/wsjp/lookup-candidates.tsv`), 455 have a pronunciation; where it reads the word otherwise than the rules, 105 stems in -ika/-yka and -ik/-yk go to `tables/ika_stems.txt` (the class rule then takes every form as long as the nominative: krytyka, krytyki, krytyką) and 104 words to `tables/wsjp.txt` in their 1,341 SGJP forms (weekend=łikend, keyboardu=kibordu, z-ignoruję, przymar-zła, neutron with WSJP's diphthong), each line with its WSJP entry; the hand entries win. A reading without a stress mark keeps the stress rules (marznęliśmy). pięćdziesiąt, sześćdziesiąt, dziewięćdziesiąt are hand entries without the ć (WSJP; the rules made a long dź). Left out: audiometria (WSJP's reading lacks the t). Vlado's PHONEME_DZ.wav (the maintainer's question of step 12): measured, its friction lies between his z and ž and nearest his č, his recordings have nothing above 5 kHz, so it is no clear [dz] and stays unused, as the maintainer decided for that case. For the tester: w after kr, tr (krwawy, trwały: WikiPron f, WSJP silent)
8. [x] Numerals and their agreement (`pl/numerals.rs`, `pl/nouns.rs`; tables from SGJP by `polish_words.py numbers`: `numerals.txt` the forms of every numeral by case, gender, collective or not, agreeing or governing, `nouns.txt` 59,043 noun forms with class, number and cases, `prepositions.txt` the cases each preposition takes, `units.txt` the nouns of the units): 1 as the adjective jeden in its noun's gender and case; 2 to 4 with the nominative plural, dwaj with a personal nominative and dwóch with its genitive; dwoje, pięcioro with dzieci, drzwi; 5 and up and the compounds in jeden governing the genitive plural; every numeral word declined in the case of the preposition and the noun, jeden inside a compound not (dwudziestu jeden); groups of three digits with spaces (not nine digits in three groups, a telephone number); the units and currencies of the RJP rules 6.1 (zł, gr, PLN, €, $, £, %, °C, km, kg ...) and tys., mln, mld, in the preposition's case; an amount with a decimal part in złote and grosze. `examples/polish_numbers.rs` prints how a sentence's numbers are read. For the tester: 1,5 read as jeden przecinek pięć (półtora?), 12,50 € as dwanaście przecinek pięćdziesiąt euro (the shared currency reader; euro and centy?), z 5 zł in the genitive (from) and not the instrumental (with), a number after a verb in the nominative (zapłaciłem 1 zł: jeden złoty, not jednego złotego): 4bc7ebc
9. [x] Ordinals, dates, times, telephone numbers (`pl/numerals.rs`; `ordinals.txt` from SGJP: the ordinals and the months): an ordinal with a period before a noun in its gender, number and case (trzecie miejsce, w dwudziestym pierwszym wieku), the tens and ones declining and the hundreds and thousands before them cardinals, round numbers one word (setny, tysięczny, dwutysięczny); hours as the feminine ordinal in the preposition's case (o siódmej trzydzieści, od ósmej do szesnastej trzydzieści, o 8.30), :00 unsaid; dates with the day and year in the genitive and the month by name, the nominative after jest, dziś (Dziś jest pierwszy grudnia), r. as roku; years before r. or rok and after a month or rok, in their case (w dwa tysiące dwudziestym szóstym roku); lata 90. as lata dziewięćdziesiąte; nine-digit numbers (123 456 789, 123-456-789, written together) and landlines (22 123 45 67) in their groups with the comma pause. For the tester: :00 unsaid (o piętnastej, not piętnasta zero zero), the second decade after i (w latach 80. i 90.: the second is read as a cardinal): 3b963ea
10. [x] Abbreviations, acronyms, Roman numerals (`pl/abbreviations.rs` through the language's own rewriting pass, `Rules::rewrite_text`, after the dictionaries and before the numbers; the other languages leave the text as it is): 44 abbreviations, each with its source (the RJP rules 6.1-6.3 or WSJP's entry, whose notes say an abbreviation of a noun is read in the case the sentence asks for): np., tzn., itd., m.in., ds., p.n.e. ... unchanged, ul., prof., dr, ks., nr, godz. ... in the preposition's case (na ulicy, z profesorem, do profesora), dr before a woman's name unchanged (RJP 6.1 D), tzw. and św. agreeing with the word after them, ok. as około before a number or quantity word; the nouns' and adjectives' forms from SGJP. Roman numerals as ordinals before the nouns they count, after them and after a name (w dwudziestym wieku, XX w., druga wojna światowa, rozdział trzeci, Jana Pawła drugiego); a lone I only so. AIDS read [ajts] (WSJP). For the tester: a title before a name with no preposition stays in the nominative (Spotkanie prof. Nowaka: profesor Nowaka); p., s., a., o., pt., ur., zm., wyd. are ambiguous and left as written: de94cfd
11. [x] Spelling, symbol names, emoji: the letter names checked against SGJP (all 27 are its nouns), RJP 7.1 (jot, zet, żet) and the PWN advice of 24.05.2012 (ó o kreskowane, ż żet; v as SGJP's fau); the digits, punctuation and symbols spelled by the RJP's names of the marks (kropka, przecinek, łącznik, ukośnik ...) and NVDA's Polish symbol table for the rest; `data/pl/emoji.json`, the 1,121 emoji of the bundled set named by the CLDR's Polish annotations for speech (`polish_words.py emoji`), staged as `emoji_pl.json` by `cargo xtask data`. For steps 13-16: the installer, the NVDA add-on, Android, Apple and `tools/xtask/src/install.rs` (`DICTIONARIES`) must ship `emoji_pl.json`. For the tester: NVDA sends a capital Ó as "duże u kreska" (its table names ó "u kreska"), which is read as text: 6a055c1
12. [x] The recorded voices: derived units for y, ś, ź, dz (`UnitId`, `Derived` and `UnitBank::unit_of` in `concatenative/unit_bank.rs`, made on first use, so the other languages pay nothing): y from the e with its spectrum scaled by 0.85 (Josip's e 440/2033 Hz and Vlado's 413/2066 come to about 365/1750, the published y; the recordings named Y are i's, 245/2688 and 330/2274), ś and ź from the friction of ć and đ after an 8 ms burst, dz from the closure of d and the strong friction of z; a unit shorter than 20 ms falls back to i, š, ž, c. `examples/recorded_units.rs` prints them. For the tester: Josip's ź has only 25 ms of friction; dż and dź share the đ recording. For the maintainer: Vlado's unused PHONEME_DZ.wav (pack it as a recording of dz?): b44d683
13. [x] C API, CLI, SAPI5 installer, Configurator: the header's language comments (5 languages, index 4 Polish), the CLI's `-L pl`; the installer's sixth language (Inno Setup's own `Polish.isl` and the 11 Laprdus messages as `polish.*`), the token "Laprdus Polish" (0x0415, Language "pl") for 32 and 64 bits in `IsCurrentToken`, `emoji_pl.json`; the Configurator's Polish string table (all 99 strings; the percent `50%` and the decimal comma of CLDR 49 pl), Polish in the accent entry's language list and in every table, Windows's pl and pl-PL and the tag "pl" to the Polish table. Two Polish labels were shortened to fit their controls ("Pauza po wierszu:", "do %d słów/min"). For step 17: the Polish installer and Configurator texts are a first translation for the tester to review
14. [x] NVDA add-on: Polish is the fifth entry of the Language setting (`LANGUAGES`, the tag `pol`), automatic language switching takes it, the global plugin's speech filter counts it as a Laprdus language (`LAPRDUS_LANGUAGES`: through SAPI5 a Polish stretch goes to Laprdus Polish), the Laprdus menu goes before NVDA's Polish "Pomoc", and `sconstruct` packs `emoji_pl.json`. NVDA's Polish symbol table keeps a period between digits at every level (its "decimal point" row), so no period needs carrying. Tests: `test_polish` of `tests/nvda/test_driver.py`, the Polish stretches of `test_global_plugin.py`. For the tester: NVDA 2019.3's Polish table drops a hyphen below the level "most" (2023.3.4 and later preserve it)
15. [x] Android: `Language.POLISH` (pl, pol, polish, polski; pl-PL, POL), 90 system voices `<id>-pl`, `onIsLanguageAvailable` and `CheckVoiceDataActivity` (pol-POL), `emoji_pl.json` from the assets, the Language setting and the accent entry's language list, Polish sample texts, `locales_config.xml`, and the app's interface in Polish (`values-pl`, all 146 strings, a first translation; a dash after the percentages of the voice quality descriptions, which lint read as placeholders). Unit tests 317, lint 0 errors, the debug APK; the instrumented tests compile, `PolishSpeechInstrumentedTest` (keyboard echo: kropka, przecinek, małpa, wu) waits for the phone
16. [x] Apple and Linux sources: Apple's Language picker and system voices come from the engine (90 provider voices, the audio component version 131328 = 2.1.0 so the system reloads the list), Polish in the accent entry's languages, `emoji_pl.json` in both targets, the Polish sample text, `pl` in the catalog (every key, a first translation) and in knownRegions; nothing built or tested on a Mac. Linux: `emoji_pl.json` in `cargo xtask install`, `pl-PL` in `laprdus.conf`, the packages' descriptions, the package test; Speech Dispatcher's LIST VOICES and SET LANGUAGE take Polish from the engine (new test). By the maintainer's decision of 2026-12-01 the packages do not make Laprdus the default module for Polish (most Polish users have a voice of their own already)
17. [x] Interface translations into Polish: the NVDA add-on's catalog (`locale/pl`, NVDA's own Polish terms: Język, Modulacja, Pomoc; access keys free of NVDA's Polish voice settings) and its manual (`addon/doc/pl/readme.md`, translated from the English with the labels of NVDA, the add-on, the Configurator, the installer and the app); the description names Polish in `buildVars.py` and the four catalogs; Polish in the four other manuals (letter names, the accent notation, the SAPI5 voice, 90 system voices, `spd-say -l pl`). The installer and the Configurator came with step 13, Android with 15, Apple with 16. All are a first translation for the tester to review (the list goes into the tester's files of step 18)
18. [x] Documents, the full local rebuild, the tester's files: "4b. Polish" in `docs/formant.md` (the rules, their sources, the WSJP tables) and its sources, the topic file `.claude/rules/polish.md` (the maintainer's rules for working on Polish), `CLAUDE.md`. Rebuilt on 2026-12-01: `cargo xtask data`, `windows`, `windows-legacy`, the NVDA add-on (`laprdus-2.1.0.nvda-addon`, with the Polish catalog, manual and emoji names), the installer (`Laprdus_SAPI5_Setup_2.1.0.exe`), the Android debug APK; `cargo test --release --workspace` (20 suites), every Python test of `tests/nvda` and `tests/windows`, the Android unit tests, the old/new comparison (every rendering of hr, sr, bs, sl the same). The tester's files, in English by the maintainer's choice: `Documents\Projects\Laprdus\Polish Testers Feedback\Laprdus - Polish first build - Questions.txt` (what to listen to, 19 questions on the variants) and `... - Translation review.txt`. Not done: the APK on the maintainer's phone (its Laprdus 2.0.0 is signed with another key, so installing means uninstalling it first: the maintainer's decision) and `PolishSpeechInstrumentedTest` there; the Apple app, which is built on a Mac
19. [x] Voices by language, merged from `dev` (de6ea30, the round of 2026-12-01): 9608c5b. By the maintainer's decisions: the formant voices are named in Polish, Zvonko **Janusz**, Stojan **Franciszek**, Mirsad **Piotr** (`Language::COUNT` 5); the singing presets speak Polish under their own names; the recorded voices do not speak Polish and Zvonko (Janusz) stands in for them, so their Polish units of step 12 stay in the code, dormant (`recorded_voices_have_the_polish_sounds` hears them from recordings loaded without a voice id, and checks that Josip chosen by id is spoken by Zvonko). 13 voices in Polish, 80 in all: the SAPI5 tokens the drivers write (`Laprdus_500_pl_zvonko` "Laprdus Janusz - Polish"; the installer's "Laprdus Polish" token of step 13 is gone, joins the old tokens it removes, and a default voice on it moves to Janusz, in Windows and in NVDA's SAPI5 settings), the Android and Apple system voices (the Apple component version 131329, above lang-pl's 131328 and dev's 131074), Speech Dispatcher's LIST VOICES (`laprdus.conf` documents MALE1 alone for pl-PL). The Configurator lost its voice choice in Polish too, with a Polish `IDS_VOICE_NOTE`; its Test button speaks through Janusz's token. Lang-pl's per-entry `languages` key and golden tooling stay, with dev's golden sets and rows. The Polish strings of the round (the manual, the catalog's description and changelog, `voice_stood_in`, the Apple language picker's hint): a354278. Checked on 2026-12-01: `cargo fmt --check`, `cargo test --release --workspace` (20 suites, 353 tests), `cargo xtask windows`, the NVDA add-on (`scons legacy=0`: the legacy build was not made in this worktree), `test_driver.py` (99 checks), `test_manuals.py` (102, five manuals), `test_python37.py`, `test_global_plugin.py` (191), `test_configurator_language.py` (188), `test_sapi5_driver.py` (46, 64-bit Python, Polish tokens included); the Android unit tests (319, 5 skipped), lint (0 errors) and the instrumented tests compiled (they wait for the phone); the old/new comparison against the library of ba57827 (`golden.py render` and `diff`, every set and the hooks): 79,707 of 79,789 renderings the same, the 82 others the hooks of Josip in Slovenian, now Zvonko's, as on `dev`. Not updated: `docs/laprdus.md`, `docs/dev.md`, `readme.md` and the 2.0 changelogs, which `lang-pl` never extended to Polish, keep dev's 67 voices. For the tester: the Polish voice names and the new Polish texts
20. [x] The second request of 2026-12-01, merged from `dev` (526c55d): 29d82c8. Vlado is gone (a saved `vlado` is Josip, Đedo is made of Josip and stays native Serbian), so 17 voices in hr, sr and bs and 13 in sl and pl, 77 SAPI5 tokens (the ranks after Josip moved up by one: `Laprdus_506_pl_stojan`, `Laprdus_507_pl_mirsad`), Android and Apple system voices (the Apple component version 131330, above 131329 and dev's 131075) and LIST VOICES lines; `recorded_voices_have_the_polish_sounds` loads Josip.bin alone; nothing of `lang-pl` brings Vlado back (the golden sets are dev's). Dictionaries by language: the per-entry `languages` key holds in every pronunciation layer (user-language, user-global, bundled-language, bundled-global), the Polish rewriting pass after them, the 26 bundled entries still for hr, sr, bs and sl; `data/pl/emoji.json` is staged as `emoji_pl.json` by the new rule and shipped by the installer's, the add-on's and `cargo xtask install`'s globs (Apple by name); a `data/pl/dictionary.json` or `spelling.json` would ship as `internal_pl.json` or `spelling_pl.json`, a layer for Polish alone before the one for every language, which is how such entries should apply (there are none today: the Polish readings live in its front end and tables). Bass and treble and NVDA's own settings: dev's code with Polish strings. The Polish strings of the round (the manual, the catalog's description, changelog and 15 setting labels, the Configurator's table with "Tony &niskie:", "Tony &wysokie:", "&Język:", `values-pl`, the Apple strings) and the tests of the round that counted four languages: ee2c206. Checked on 2026-12-01: `cargo fmt --check`, `cargo test --release --workspace` (20 suites, 365 tests), `cargo xtask windows`, the NVDA add-on (`scons legacy=0`), `test_driver.py` (120 checks), `test_manuals.py` (102, five manuals), `test_install_tasks.py` (22), `test_python37.py`, `test_global_plugin.py` (191), `test_configurator_language.py` (198), `test_sapi5_driver.py` (46, 64-bit Python); the Android unit tests (334, 5 skipped), lint (0 errors) and the instrumented tests compiled; the old/new comparison against `lang-pl` at 681cac0 (`build/golden/base-681cac0`, both rendered with that commit's `golden.py` so that Vlado's and Đedo's sets are there): 68,866 of 79,789 renderings the same, the 10,923 others Vlado's (9,063 Serbian and 1,134 Bosnian of `recorded`, 363 of `voices`) and Đedo's (363 of `voices`), every hook the same. Not done: the dictionary editors (Configurator `dictionary.rs`, Android `DictionaryJson`, Apple `DictionaryStore`) still drop an entry's `languages` key when they save a file, which a hand-written user entry may carry; keeping it needs a field and its pass-through in each editor's entry dialogs. For the tester: "Tony niskie" and "Tony wysokie" for bass and treble, and only one access key among the new NVDA settings ("Czytaj liczby cyfra po cy&frze": NVDA's Polish voice panel leaves b, f, q, v, x free)

Not on this machine after 2026-11-28: `build/measure/venv` with the phoneme recognizer (torch, transformers, a 1.2 GB model). It is rebuilt before step 4; without it the new sounds rest on the tester's ear alone.

The tests `tests/dsp_against_cpp.rs`, `tests/frontend_against_cpp.rs` and `tests/numbers_against_cpp.rs` pass here without checking anything (the C++ dumps are not on this machine), so the comparison of step 0 is what guards Croatian, Serbian, Bosnian and Slovenian.

## Later

- Rerunning `tools/formant/english_words.py` drops *control* from the English table shared by hr, sr and bs, because the Croatian lexicon now overrides it. Serbian and Bosnian would then read it on the first syllable too. Decide before the next rerun.

## Questions waiting for an answer

- **For the Slovenian listener (next round):**
  - `ob 8:00 do 9:00` is read "ob osmih do devete". Should it be "ob osmih do devetih", like `ob 8:30–9:00`?
  - Should "nič pet" also go after od, pred, po and med? Today `od 8:05` is "od osme in pet minut" and `pred 10:05` "pred deseto in pet minut". The maintainer asked to change only *do* for now.
  - `od 8:05 do 16:00` is read "od osmih in pet minut do šestnajstih".
- **For the Polish tester (their first report, 2026-12-02):** the maintainer answered the first questions on 2026-12-02: "for now, apply the rules from RHVoice; afterwards, we'll see". To listen to, where RHVoice and WSJP read otherwise and Laprdus follows RHVoice for now:
  - q as "ku" (quiz "kuuis", quad, tequila, sequel, Iraq "iraku"); quasi, quorum, aqua with "kf", as RHVoice's list has them.
  - statua "statuwa", stressed on "tu" (WSJP: [stAtua]).
  - zimitować with ź (WSJP: [z-imitować]); silosowy and silosować with ś (RHVoice's list has only the noun silos; WSJP [s-ilos]); ubezimiennić with a hard z but nieubezimiennić with ź (RHVoice's bez- rule).
  - itd., itp., etc., odp., doc. by their letters ("i-te-de"; the RJP reads "i tak dalej").
  - ó named "u kreska"; USB "u-es-be".
  - The noun zip, and the names Zipf, Zipper, Zipser, are hard, by your word, though RHVoice softens every zip-; the verb zipać keeps ź, also in "w zipie", which is spelled like the verb's zipie.
  - The sentences about Polish in 4.7 of the Polish manual (letters always by their names, the switch not shown, ó "u kreska") are Claude's wording: are they right?
- **For the maintainer:**
  - Croatian: four words follow the tester against HJP, each stressed one syllable after HJP's rising accent: instrumént (HJP instrùment), pauzíra (paùzīrām), pozícija (pòzīcija), umétanje (ùmetānje). Keep them, or ask the tester again?
  - Croatian: *kraj* is long now (HJP krȃj, the noun), also where it is the preposition, which HJP has short (krȁj kuće).
  - Croatian: *control* is stressed on its first syllable now, but its *c* is still read [ts] ("tsontrol"), as the English words keep the voices' letter sounds. Should it be "kontrol"?
  - Where was MP3 (or MP4, ID3) heard as an ordinal: which app, and what exact text?
  - ESignal: after the fix, is the stress on "si" right by ear?

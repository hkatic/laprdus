# TODO

The work planned and in progress, and the questions waiting for an answer.
The bugs themselves are described in [ISSUES.md](ISSUES.md).

- A done item gets `[x]` and its commit.
- It is removed, with its entry in ISSUES.md, once it is confirmed.

## Waiting until the nightly builds run

They do not run yet: steps on the maintainer's side are open, and they are not a priority now (the maintainer, 2026-12-24). These fixes are committed and can only be checked then:

- The step "The add-on for the NVDA add-on store" passes (I-116).
- At the second night, the first is still on the page (I-113).
- With the Apple secrets: the build reaches the testers' groups (I-105), and "Re-run failed jobs" of a night whose upload went through (I-102).

## The listening test (2026-12-26)

The maintainer goes through the fixes that wait for a confirmation with a text file of sentences and what is to be heard. Each sentence was put through the text processing of the installed NVDA first, which showed five faults:

1. [x] *Koristim iOS 18.2.* (I-193; the commit of this entry)
2. [x] *Pridem ob 5.* (I-194; the commit of this entry)
3. [x] Slovenian decimals in NVDA (I-195; the commit of this entry)
4. [x] The signs NVDA takes away (I-196; the commit of this entry)
5. [x] The words NVDA splits (I-197; the commit of this entry)

- [ ] Remove from both files what the maintainer confirms

Left for later:

- [ ] Once, on GitHub on 2026-12-26 (32-bit Python, run 51901174766), closing the NVDA driver waited the whole 10 seconds for a player that hung, instead of giving up after one (`test_terminate_while_speaking`). Not repeated in some 3,300 closings here, 2,500 of them 32-bit, and no lock found that could do it. The test now prints where every thread stands when a closing takes over 3 seconds: look there if it comes back
- [ ] *„Pizza“ - 8 €* in NVDA with the punctuation off is *minus osam eura* (see I-196)
- [ ] Two capitals and more with an ending written on to them (*SMSova, HDZa, USBom*) are read as a word by the engine and split in the wrong place by NVDA. The spelling with a hyphen (*SMS-ova*) is right

## A fourteenth code review of `beta` (2026-12-26)

Twenty findings, I-173 to I-192. Each was confirmed before anything was changed: seventeen on the old engine, and I-178, I-191 and I-192 by reading the code. The maintainer decided two of them the same day: ranges of three digits (I-189) and the entries of the user's dictionary (I-191).

In order:

1. [x] *36 točka 6.*, a fault of I-170 (I-173; the commit of this entry)
2. [x] *s 1 stavkom* (I-174; the commit of this entry)
3. [x] *s 1 retkom i 1 stupcem* (I-175; the commit of this entry)
4. [x] *2 obavijesti* (I-176; the commit of this entry)
5. [x] *Instaliranje 1 dodatka* (I-177; the commit of this entry)
6. [x] The offset of a time zone in the NVDA add-on (I-178; the commit of this entry)
7. [x] *0x80070005* (I-179; the commit of this entry)
8. [x] *Soba za 2 s doručkom* (I-180; the commit of this entry)
9. [x] *Od 1. radim* (I-181; the commit of this entry)
10. [x] *s 24. na 25. prosinca* (I-182; the commit of this entry)
11. [x] *od 1 €*, *za 1 min* (I-183; the commit of this entry)
12. [x] *3. po veličini* (I-184; the commit of this entry)
13. [x] *u 5. min* (I-185; the commit of this entry)
14. [x] *2 kolege*, *1 oko*, *51 lipa* (I-186; the commit of this entry)
15. [x] *90-ih, 10-ak, 5-ero* (I-187; the commit of this entry)
16. [x] *Pobijedili su 3–1* (I-188; the commit of this entry)
17. [x] *200-250 ml* (I-189; the commit of this entry)
18. [x] *Napravio sam to sam* (I-190; the commit of this entry)
19. [x] The user's dictionary entries are plain text (I-191; the commit of this entry)
20. [x] The log of the Apple speech extension (I-192; the commit of this entry)

A question for the Slovenian tester:

- [ ] A number from 3 on before an abbreviated unit is plain (*do 5 kg* do pet kg, *s 5 min* s pet min), while the words written out decline (*do 5 kilogramov* do petih). Should the abbreviations too? Since I-183 only 1 and 2 do (*od 1 min* od ene min)

Left for later, read as before this round:

- [ ] *Nema 1 lista*, *Brisanje 1 snimka*: the noun is also a feminine nominative, so *jedna*
- [ ] *Bila je 1. na cilju*: an ordinal before a preposition is the cardinal
- [ ] *1–4* as a result is *jedan do četiri*

## The accent queue of 25 December (2026-12-25)

- [x] The 162 lines of the Croatian queue, in Serbian and Bosnian too, and the spellings of two words told apart by the sentence (I-171; 7f22fe3a)
- [x] *luka* long but for the onion, *šuma* short but for the noise and the verb, *kod* long after *bar, QR, PIN, PUK* (I-172; 79cc3b91, and *kod* at the end of a sentence in the commit after it)

## A thirteenth code review of `beta` (2026-12-25)

Fourteen findings, I-155 to I-168, each confirmed on the old engine before anything was changed; I-169 was found on the way. The fixes of the numbers were then read by reviewers of their own, three times, and what they found was fixed with them.

In order:

1. [x] Anniversaries and places over a thousand: *1700. godišnjica* (I-155; the commit of this entry)
2. [x] Clock times with a hyphen: *8:30-16:00* (I-156; the commit of this entry)
3. [x] Ordinals behind the part of a law: *Stavak 1. primjenjuje se* (I-157; the commit of this entry)
4. [x] *godina* behind a year: *školska 2023./2024. godina* (I-158; the commit of this entry)
5. [x] Nouns that look like verbs: *bez 1 krumpira* (I-159; the commit of this entry)
6. [x] 1 and 2 behind *igrač, uređaj, ekran* (I-160; the commit of this entry)
7. [x] A unit before a dash or an arrow: *22 °C→24 °C* (I-161; the commit of this entry)
8. [x] A date behind what is measured: *Temperature od 5.3. do 10.3.* (I-162; the commit of this entry)
9. [x] Several classes with letters: *5. a i 5. b razreda* (I-163; the commit of this entry)
10. [x] Several seasons: *2019./20. i 2020./21.* (I-164; the commit of this entry)
11. [x] The gender in a Slovenian range with a decimal: *2-2,5 metrov* (I-165; the commit of this entry)
12. [x] *za 1-1,5 godinu* (I-166; the commit of this entry)
13. [x] The unit on both numbers: *10%-20%* (I-167; the commit of this entry)
14. [x] `cargo xtask install` with `CARGO_BUILD_TARGET` (I-168; the commit of this entry)
15. [x] *1. problem*, *1. tim*, found on the way (I-169; the commit of this entry)

16. [x] *Članak 5.* at the end of a sentence is *članak peti* too, the maintainer's answer to the question of this round (I-170; the commit of this entry)

Left for later, read as before this round:

- [ ] A hyphen with a blank on one side is *minus*: *16:00 -17:00*
- [ ] *u stupcu 2. redu 1.*: labels that are not in the list
- [ ] *Zauzeo je 1050. mjesto*: a place over a thousand without a preposition is still a year
- [ ] *Točke od 3.1. do 3.5.*: sections behind *od* are dates
- [ ] The offset of a time zone is *minus pet*: *2026-11-11T11:09-05:00*
- [ ] A unit on both numbers with their thousands set off: *1.000 °C–1.200 °C*

Polish, found in the merge of 2026-12-25 and not done; it needs Polish sources first (`languages/pl/numerals.rs`):

- [ ] Ranges with a hyphen or an en dash say nothing between the two: *8:30-16:00* is *ósma trzydzieści-szesnaście*, *8:30–16:00*, *10%-20%*, *5 °C–10 °C*, *1.10.-31.12.2026* (I-156, I-167)
- [ ] A date without a year: *5.10. o 18:00* is *pięć kropka dziesięć* (I-162)
- [ ] Several seasons: *w sezonie 2019/20 i 2020/21* (I-164)
- [ ] *art. 5 ust. 2 ustawy* is *art. pięcioro ust. dwie ustawy* (I-157)

## A twelfth code review of `beta` (2026-12-25)

Twelve findings, I-142 to I-153, all in the reading of numbers and each confirmed on the old engine before anything was changed; I-154 was found on the way.

In order:

1. [x] Versions, marks and sections read as dates: *iOS 18.2.* (I-142; the commit of this entry)
2. [x] File names: *125.pdf* (I-143; the commit of this entry)
3. [x] Years before a small letter: *1995. osnovan* (I-144; the commit of this entry)
4. [x] Ranges with a decimal: *0,5-1 ml* (I-145; the commit of this entry)
5. [x] Steps in small letters: *1. otvorite* (I-146; the commit of this entry)
6. [x] Ordinals with commas: *1., 2. i 3. razred* (I-147; the commit of this entry)
7. [x] Ordinals with a slash: *2023./2024.* (I-148; the commit of this entry)
8. [x] 1 and 2 before a verb, *1. dio* (I-149; the commit of this entry)
9. [x] IP addresses: *192.168.100.200* (I-150; the commit of this entry)
10. [x] *krajem 19. i početkom 20. stoljeća* (I-151; the commit of this entry)
11. [x] Classes with a letter: *3. b razreda* (I-152; the commit of this entry)
12. [x] *€5–10* (I-153; the commit of this entry)
13. [x] *2. dana*, found on the way (I-154; the commit of this entry)

Left for later:

- [ ] A range of prices with a scale behind it: *$5–10 milijuna* (I-153)
- [ ] A program's version whose name is not in the list, at the end of a sentence (I-142)

Polish, found in the merge of 2026-12-25 and not done: versions, file names and IP addresses came with the shared code (I-142, I-143, I-150), the rest is grammar of the language's own (`languages/pl/numerals.rs`) and needs Polish sources first.

- [ ] Ranges: *0,5-1 ml* is *zero przecinek pięć-jeden ml*, *5–10 €* *pięć – dziesięć euro*, *€5–10* *pięć euro – dziesięć* (I-145, I-153)
- [ ] The number of a step: *1. otwórz aplikację* is *pierwszy otwórz* (I-146)
- [ ] Ordinals with commas and slashes: *1., 2. i 3. klasa* is *jeden., drugi i trzecia klasa*, *2023./2024.* (I-147, I-148)
- [ ] *Pod koniec 19. i na początku 20. wieku* is *dziewiętnasty i na początku dwudziestego wieku* (I-151)
- [ ] *Uczniowie 3. b klasy* is *trzeci b klasy* (I-152)

## An eleventh code review of `beta` (2026-12-25)

Seven findings, I-135 to I-141, each confirmed on the old engine before anything was changed. I-136 was confirmed by reading the code.

In order:

1. [x] Decimals with a leading zero: *0.005 mg* (I-135; the commit of this entry)
2. [x] The Configurator and a dictionary that is not UTF-8 (I-136; the commit of this entry)
3. [x] Thousands before a dash, a unit or a degree sign: *10.000–15.000 kuna* (I-137; the commit of this entry)
4. [x] Ranges of ordinals with one period: *5-7. listopada* (I-138; the commit of this entry)
5. [x] *2-3x dnevno*, *2-3-dnevni* (I-139; the commit of this entry)
6. [x] The gender in ranges from 1 to 5 or more: *1-6 igrača* (I-140; the commit of this entry)
7. [x] The words formed from *dijeta* (I-141; the commit of this entry)

## A tenth code review of `beta` (2026-12-25)

Twelve findings, I-123 to I-134, each confirmed before anything is changed.

In order:

1. [x] *-ije-* of two syllables: *Dimitrijević*, *Kijev*, *popijena* (I-123; the commit of this entry)
2. [x] Neuter nouns in *-e*: *21. stoljeće* (I-124; the commit of this entry)
3. [x] Ranges that begin with 1: *1-2 dana* (I-125; the commit of this entry)
4. [x] Ranges of ordinals with a blank before the hyphen: *10. - 15. svibnja* (I-126; the commit of this entry)
5. [x] Fractions: *1/2 žličice* (I-127; the commit of this entry)
6. [x] Slovenian *ob 1 šoli* (I-131; the commit of this entry)
7. [x] Invisible characters inside a word (I-128; the commit of this entry)
8. [x] Letters written with a combining mark (I-129; the commit of this entry)
9. [x] Letters of neighbouring languages: *Erdoğan* (I-130; the commit of this entry)
10. [x] SAPI5: the language ids of Serbian (I-132; the commit of this entry)
11. [x] The CLI and arguments that are not UTF-8 (I-133; the commit of this entry)
12. [x] Android: a slider moved twice quickly (I-134; the commit of this entry)

## Prices still read wrongly (2026-12-24)

Found in the review of the prices behind a dash or in brackets (I-106, confirmed).

1. [x] Prices written *8,- €* (I-108; 07ab5c20)
2. [x] A price or a number behind a telephone number (I-109; 07ab5c20)
3. [x] Numbers in typographic quotation marks (I-118, found on the way; 37fdceaa)
4. [x] A telephone number wholly in brackets (I-119, found on the way; 37fdceaa)
5. [x] A telephone number whose plus sign the screen reader took, behind *tel.* (I-120, found on the way; 309843e7)
6. [x] A number behind or before a no-break space (I-121, found on the way; 4a9116b1)

To check by ear (the maintainer), in NVDA with the punctuation level "none" or "some":
- *Kava 8,- €*, *Cijena: 1.250,- €*, *Cijena: 8,- € - 10,- €* (I-108).
- *Taksi +385 91 234 5678 - 20 €*, *Nazovi +385 91 234 5678 - 24 sata dnevno*, *Taksi 091 234 5678 - 20 €* (I-109).
- *„Kava 8 €“*, *„7. listopada“*, *„1. mjesto“* (I-118).
- *Ivan (091 234 5678)* (I-119).
- *Tel. +385 91 234 5678* with NVDA's punctuation level "none" (I-120).
- With a narrow no-break space (U+202F) for each blank, since NVDA sends an ordinary blank for U+00A0: *do 7. listopada*, *u 1. razredu*, *za 2 kuće*, *ima 1 000 000 ljudi*, *Nazovi 091 234 5678* (I-121).

## The tests

1. [x] The dark mode test hides the access keys before its first picture (I-122; the commit of this entry)

## A ninth code review of `beta` (2026-12-24)

Two findings, I-115 and I-116, and I-117, found on the way. I-115 (NVDA and a `settings.json` that cannot be read once) and I-117 (the test of the Configurator's dark mode) are confirmed and removed: I-115 at the maintainer's request with the configuration and synthesizer code of the installed NVDA 2026.3.3, I-117 by "Build and test" on GitHub.

1. [x] A failed question to GitHub or the storage deletes and replaces no add-on of the NVDA add-on store (I-116; 0f6f01e6)

## An eighth code review of `beta` (2026-12-24)

Five findings, I-110 to I-114. Only digit by digit does anything sound different (I-111).

In order:

1. [x] Digit by digit, a dash before a number is not a minus (I-111; the commit of this entry)
2. [x] A dictionary with a letter that is not UTF-8 keeps its other entries and is reported (I-114; the commit of this entry)
3. [x] A SAPI5 voice does not miss settings saved while it reads them, and no reader finds a file half written (I-112; the commit of this entry)
4. [x] Android: an unforced rate or pitch of 1.0 reads as normal (I-110; 3a503570). The same rule for iPhone and Mac was taken out again: there was never a 1.0 for them (the commit of this note)
5. [x] A failed reading of the nights' list ends the nightly's step (I-113; the commit of this entry)

To check by hand (the maintainer):
- On an Android phone: an update over 1.0 with the rate moved and not forced (I-110).
- Digit by digit: *Radno vrijeme 8:00 - 16:00*, *20 - 30*, *Temperatura -5* (I-111).
- The Configurator: save the settings and a dictionary while a SAPI5 voice speaks (I-112).

## A seventh code review of `beta` (2026-12-24)

Eight findings of a review of `beta`, each confirmed before anything was changed: I-97 to I-104, and what the sixth of them showed of the nightly's groups, I-105. Only the prices of I-98 sound different.

In order:

1. [x] NVDA: the engine is destroyed only when the speech thread has ended (I-97; the commit of this entry)
2. [x] A dash after a price is not a minus (I-98; the commit of this entry)
3. [x] After a panic the engine puts the user's voice, language and settings back (I-99; the commit of this entry)
4. [x] The length of a long silence does not run over (I-100; the commit of this entry)
5. [x] The Linux packages are built from the tarball just made (I-101; the commit of this entry)
6. [x] A nightly can be repeated after its TestFlight upload (I-102), and its build goes to the groups the variable names (I-105; the commit of this entry)
7. [x] A passing fault of App Store Connect does not end the nightly (I-103; the commit of this entry)
8. [x] macOS: the installed removal script removes its own installation (I-104; the commit of this entry)

To check by hand (the maintainer):
- NVDA: reset the configuration (NVDA+Ctrl+R), exit, and change the synthesizer, in the middle of a long text at a slow rate (I-97).
- *Karta 20 € - (novo)* and *Stanje 20 €-* (I-98).
- On the Mac: `./install.sh ~/laprdus-test` of the tarball, then the removal command it prints (I-104); the Linux packages with an older `laprdus-*.tar.xz` in `dist/linux-packages/` (I-101).

## A sixth code review of `beta` (2026-12-23)

Two findings of a review of `beta`, each reproduced before anything was changed: I-94 and I-95, and what the first of them showed of the Speech Dispatcher module, I-96. Nothing that works today changes: a text without SSML does not reach the code of I-94, every command line of the repository's packages, scripts and workflows is taken as before, and the module answers a session of its protocol with the bytes it answered with before.

In order:

1. [x] An SSML date in a format that is no order of a date is read as it is written (I-94; the commit of this entry)
2. [x] `cargo xtask` refuses what is not an option of the step, takes `--name=value`, and the Windows steps hand `--locked` to Cargo (I-95; the commit of this entry)
3. [x] The Speech Dispatcher module catches a panic of the engine and goes on with the next message, with an engine made anew (I-96; the commit of this entry). It was a question here; the maintainer's answer of the same day: add it

To check by hand (the maintainer):
- On Windows, `cargo xtask windows --locked` and `cargo xtask windows-legacy --locked` build as before.
- A Linux package builds and installs as before.
- On Linux, Orca or `spd-say -o laprdus` speaks as before, a stop in the middle of a long text too (I-96).

## A fifth code review of `beta` (2026-12-23)

Three findings of a review of `beta`, each reproduced before anything was changed: I-91 to I-93. As in the four rounds below, nothing that works today changes: every rendering of the golden corpus is the same before and after, and with the emoji on only the texts the fix is for moved.

In order:

1. [x] The build steps take what Cargo built from the folder Cargo names (I-91; the commit of this entry)
2. [x] The emoji step leaves the text's own spaces alone (I-92; the commit of this entry)
3. [x] Slovenian: the clause marks are noncharacters (I-93; the commit of this entry)

To check by hand on Windows (the maintainer):
- `cargo xtask windows` and `cargo xtask windows-legacy` stage the programs in `dist/` as before.
- NVDA in Excel with the emoji switched on: a cell's contents, a pause, its address.

## The third accent queue of 2026-12-23

The maintainer's Croatian queue: 55 lines, and the related words named after the report (I-86), for Serbian and Bosnian too. The other queues are empty.

Decisions (the maintainer's, 2026-12-23):
- Against the dictionaries, as marked: *kȃt*, *tígar*, *máfija*, *náučnik*, *fantázija*, *mafijáš*. The plural *katovi* stays short.
- *distanca* has a short *a*, distànca, in every case.
- Words related to a corrected one are always corrected too, after trusted sources (`AGENTS.md`, "Accent queues").
- A Croatian accent goes into Serbian and Bosnian too, unless it is written for one language alone (`AGENTS.md`).

1. [x] The words in every form, and the readings by the clause (I-86; the commit of this entry)
2. [x] The same in Serbian and Bosnian, with the metres and grams of I-81 (the commit of this entry)
3. [x] The Croatian tester's lists of 8 to 17 December (I-35, I-43, I-48, I-49, I-51 to I-53, I-57, I-58, I-76) in Serbian and Bosnian, by the maintainer's answer (I-87; the commit of this entry)
4. [x] The words of October and of 26 November (I-3) in Serbian and Bosnian, by the maintainer's answer, some 490 entries (I-88; the commit of this entry)
5. [ ] The maintainer's check by ear
6. [x] Serbian: *rekao*, *rekla* no longer have the accent of *reka*; *izrekao* and its like in the three languages (I-89; the commit of this entry)
7. [x] *lepeza* on the second syllable, long; *leptir*, *beležiti*, *mlekar* and the words formed from them (I-90; the commit of this entry)

## The settings on the iPhone, Liquid Glass and dark mode (2026-12-23)

The maintainer's request, for 2.0: find out why the Settings tab on the iPhone lags or needs so much scrolling with VoiceOver, compare it with Apple's guidelines and other apps, make the app's screens as quick as possible; Liquid Glass; and the app dark where the system is dark, on every platform.

Decisions (the maintainer's, 2026-12-23):
- The settings few people change go to screens of their own, "More voice settings" (what it holds on Android) and "Reading pauses".
- No explanation under each control: one short note for a group. VoiceOver goes on reading the full explanation as the hint.

There is no setting for dark mode in the app: Apple advises against one, and every platform follows the system.

In order:

1. [x] Apple: the settings on three screens, the notes, Liquid Glass on the Speak button (I-83; the commit of this entry)
2. [x] Android: the window behind the screens is dark in dark mode too, so nothing light flashes before the first screen (the commit of this entry)
3. [x] Windows: what was still light in the Configurator's dark mode, high contrast, and a switch while a dialog is open (I-84); the installer (the commit of this entry)
4. [ ] The maintainer's check with VoiceOver on the iPhone: the scrolling, and whether the notes below the groups are wanted as stops

## Voice tags, SSML and a pause between words (2026-12-22)

The maintainer's request, for 2.0 (the changelogs list it there): voice tags in the text written with a backquote, as in Eloquence, with a switch in every settings screen, off by default; SSML everywhere, with nothing to switch on; then a new setting, the pause between words. Nothing may change for a text without them.

Decisions (the maintainer's, 2026-12-22):
- The numbers of the tags are those of the Laprdus sliders, 0-100 with 50 as normal, not Eloquence's.
- The pause between words stands between every two written words, but not after a preposition without a vowel (s, k; Slovenian v, z, h) and not inside an abbreviation.
- Only a text that is a whole `<speak>` document is SSML.
- Tags and `<voice>` may change to any Laprdus voice for a part of a text.

In order:

1. [x] The engine: SSML, and other voices inside a text (the commit of this entry). A sentence stays whole over a change of rate, pitch or emphasis: its words, numbers and dictionary entries are read as without the change
2. [x] The engine: the voice tags (the commit of this entry; `speech.voice_tags` in `settings.json`)
3. [x] The C API and the command-line program
4. [x] SAPI5 and Speech Dispatcher (SAPI reads SSML itself, so its driver honours more of what SAPI hands it: emphasis, a language, digits, dates)
5. [x] The pause between words: the engine, the C API and the command-line program; SAPI5 and Speech Dispatcher have it from `settings.json`. The words before and after it keep the sounds they have alone (*bez zuba*, not *bezuba*), and the melody of the sentence goes on over it. The formant voices counted the pause as a part of the first syllable of a word that begins with a vowel (*auto*), so its accent came too early; corrected in the commit of this sentence
6. [x] The NVDA add-on, with both settings: NVDA takes the backquote out of the text, so the add-on's speech filter has to carry the tags past it
7. [x] Android, with both settings
8. [x] Apple, with both settings. What VoiceOver sends stays with `SSMLParser.swift`, whose audio is sample for sample what it was; a document with more in it (emphasis, a replacement, digits, dates, another voice) is read by the engine
9. [x] The Configurator, with both settings. The dialog keeps its height, the rows of the pauses and the options stand closer; its test runs on Windows only
10. [x] The documents: the user guide and the add-on's four manuals (4.4, 4.10, 4.11), the changelogs, the developer guide and `.claude/rules/markup.md`
11. [x] The pause between words in steps of 5 ms (the commit of this entry). Android and Apple moved it by 50 ms, NVDA and the Configurator by 10, far too coarse for a silence between words. On Android and Apple the slider goes by 5 ms up to 200 ms and by 50 ms above, so that it stays short for a screen reader; the engine took any millisecond already
12. [x] A second check of the whole, with two independent reviews (I-80; the commit of this entry)
13. [ ] The maintainer's check by ear: emphasis, the melody over a change in the middle of a sentence, the pause between words at several rates, the tags under NVDA; and JAWS, which no test of ours runs

## The feedback folder (2026-12-17)

The maintainer's folder again, in Croatian. New: the Croatian tester's sixth list, 95 words (I-76, Croatian only), and two words for the dictionary, *emoji* and *One UI* (I-77). The Slovenian files are as they were, and no earlier question has an answer.

Decisions (the maintainer's, 2026-12-17):
- *navodi*, *navode* with no sign in the sentence are the verb (nàvodi); the noun (návodi) where the sentence shows it.
- A verb the list marks in one form that has the dictionaries' shift to the first syllable (*dovršena*, *potvrđeno*, *ponovljenih*, *zadrže*, *sadrži*) follows the dictionaries in its other shifting forms too (dòvršim, zàdržan); the infinitive, the past and the command stay. *otvoreno* stayed otvòreno, as marked, until the maintainer's answer of 2026-12-23 (I-85).
- *krumpir*, *limun*, *plafon*, *nivo*, marked in the nominative alone: the first syllable in every case (krùmpira, lìmuna), against the dictionaries' krumpíra, limúna.
- *emoji* and *One UI* go into the dictionary for every language, as the technical words of I-46.

In order:

1. [x] Croatian: the sixth list and *navodi* by context (I-76; the commit of this entry). Every word of the list is read as marked; 446 spellings and 2,320 sentences of hr500k move, all of the list and its families; Serbian, Bosnian and Slovenian as before
2. [x] *emoji* and *One UI* in the bundled dictionary, *emodži* on its o in every form (I-77; the commit of this entry). The Slovenian `forms.txt` regenerated: one form shorter, 96,217
3. [x] Questions for the testers in their folders (`pitanja_2026-12-17.txt`): eleven new ones for the Croatian tester and the ten of 15 December again; *emódži* and One UI for the Slovenian tester, and the twelve earlier ones again
4. [x] The full check and an independent review: the workspace tests (366), the front end old against new over 104,931 spellings in the four languages and 24,763 sentences, every golden hash old against new (119 of 68,207 renderings differ, each in a line with a word of the round). The review found commands and "let us" forms read as the present, and cues of *navodi* that fired on surnames, adverbs and nouns; fixed, with its sentences in the test. Left for the tester's answer: a command after its object or an adverb (*Tipku zadrži dvije sekunde*) is read as the present

## Android: a message after an action on a dictionary entry (2026-12-16)

The maintainer's request of 2026-12-16, after trying the dictionary screens with TalkBack: a short message that an entry was saved, changed, deleted or whatever was done, by Android's guidelines. It is new, not a fix, but the maintainer wants it in 2.0 as well (2026-12-16: a missing piece for accessibility), so it is on `beta` and goes from there into `dev`, then into `lang-pl` (with the Polish texts), `lang-en`, `lang-es-419` and `lang-wip`.

Decisions: a Material snackbar on the list screen, not a toast (Android's guidance for feedback inside the app); four texts, "Entry added", "Entry saved", "Entry duplicated", "Entry deleted", without the entry's word, so that no language has to decline it; the deletion keeps its confirmation dialog and gets no Undo.

1. [x] The view model's notice, the snackbar, the texts in en, hr, sr and sl, the changelogs, `.claude/rules/android.md`
2. [x] On the S22 (2026-12-16, `lang-wip` with this change): the unit tests (363), lint, `DictionaryListScreenTest` (6), `SettingsScreenAccessibilityTest` (29) and `LaprdusTTSEngineEndToEndTest` (7) pass. TalkBack said "Entry duplicated" and "Entry deleted" but lost "Entry added" and "Entry saved" when its focus moved to the list: the message now waits for the screen to settle (`SETTLE_MS`), and all four are spoken
3. [x] A message is not shown again after another entry was opened. The list screen leaves the composition while its message is on screen and cannot report it shown, so it came again on the way back (read from the code, not heard): opening an entry, or the screen of a new one, now ends the notice (`DictionaryViewModel.setEditingEntry()`). The unit tests (354 on `beta`) pass; not tried on the phone
4. [ ] The maintainer's check by ear

## Android: a dictionary written while the speech service was stopped (2026-12-16)

I-23, found by the instrumented tests of 2026-12-02 on `lang-pl` and kept open for `beta`. It goes on `beta`, then into `dev`, `lang-pl`, `lang-en`, `lang-es-419` and `lang-wip`.

1. [x] The engine keeps what it read its dictionaries from and reads them again when a file was written or the switch changed since; the service checks when it starts again (I-23): 310c9b9
2. [x] The unit tests, lint and both APKs; on the S22 the speech classes by `am instrument`, `aSlovenianUserEntryAppliesInSlovenianOnly` after the Slovenian and Polish ones: 2026-12-16, from `lang-wip` (670bebd) on the Linux laptop. Unit tests 356 of 356, lint without errors; on the S22 the Slovenian, Polish and end-to-end classes in that order 12 of 12, the six other non-UI classes 59 of 59. The two UI classes were not run. The app on the S22 was uninstalled and installed anew for it (the laptop's debug key is not the Mac's), so it is signed with the laptop's key now

## A fourth code review of `beta` (2026-12-16)

Two findings of a review of `beta`, each checked against the code: I-74 and I-75. As in the three rounds below, nothing that works today changes: every rendering of the golden corpus is the same before and after.

Decision (2026-12-16): `Engine::set_params()` goes on leaving the pauses after clauses to their setters (I-74). The other way to make the getters and the speech agree, `set_params()` setting those pauses too, would put a C host's pauses back to the defaults at every `laprdus_set_voice_params()`.

In order:

1. [x] The pause getters answer the pauses that are spoken, also after the parameters were set in one call (I-74): 825c1e6
2. [x] NVDA: no Laprdus menu on the sign-in screen and other secure screens (I-75)

To check by hand on Windows (the maintainer):
- NVDA on the sign-in screen, with the settings copied to it (NVDA's General settings, "Use currently saved settings during sign-in and on secure screens"): the NVDA menu has no Laprdus submenu, and Laprdus speaks as before. In the ordinary session the submenu is there and both items work.

## A third code review of `beta` (2026-12-15)

Seven findings of a review of the whole of `beta`, each checked against the code: I-67 to I-73. The maintainer's word: fix all, and make sure nothing breaks. As in the two rounds below, every fix only adds tolerance: a file that is read right today is read the same way, and the audio of the golden corpus is the same before and after.

Decision (2026-12-15): a switch of `settings.json` under NVDA (I-73) is read as I-66 reads a number. A real `true` or `false` is itself; text that plainly says so (`"true"`, `"false"`, `"1"`, `"0"`, `"yes"`, `"no"`, `"on"`, `"off"`) and a number are taken, so what turns a switch on under NVDA today still does; anything else is the default. The review had proposed a real boolean alone.

In order:

1. [x] A spelling entry that reads like an announcement is spoken as text, and no longer ends the host (I-67): 58e0d35
2. [x] A `settings.json` that is there is never written by a reading (I-68): 930a707
3. [x] The user's dictionaries also where no `settings.json` can be written: the engine, SAPI5, the command-line program (I-69): 8e6a7c5
4. [x] The Configurator's dictionary editor reads the keys the engine reads: `character`, `pronunciation`, `emoji`, `text` (I-70): 08364c0
5. [x] The Configurator's dictionary editor reads `\uXXXX` (I-71): 37ca7c9
6. [x] A commented-out key inside an accent lexicon entry is a comment (I-72): 9b40412
7. [x] NVDA: a switch of the wrong kind reads as its default (I-73): a19929e

To check by hand on Windows (the maintainer):
- The Configurator's dictionary editor with a `spelling.json` written as the manual shows (`character`, `pronunciation`): the entries are listed, and still there after a save.
- NVDA with `"force": {"speed": "false"}` in `settings.json`: NVDA's rate slider works.

## A second code review of `beta` (2026-12-15)

A review of the three fixes below found three faults in them, each checked against the code: I-64, I-65, I-66. As before, every fix only adds tolerance: a file that is read today is read the same way.

Decisions (the maintainer's, 2026-12-15):
- A dictionary that is JSON but for `//` and `/* */` comments is read whole and not reported, like one with trailing commas. `settings.json` stays as it is: a comment there still means the defaults.
- The Configurator's own dictionary reader, which the review did not cover, finds the entries with the engine's scanner in the same round.

In order:

1. [x] A slip in one dictionary entry costs that entry, not every entry after it (I-64): a507227
2. [x] Comments in a dictionary; the Configurator reads the entries as the engine does (I-65): 1911ec3
3. [x] NVDA: a value of the wrong kind in `settings.json` costs only itself (I-66): 7435aba

## A code review of `beta` (2026-12-15)

Three findings of a code review, each checked against the code: I-61, I-62, I-63. The maintainer's word: fix all three, each in the way that cannot break the programs or what users have. So every fix only adds tolerance: a build or a file that works today behaves as before.

In order:

1. [x] The voice files are packed without a key; a key that is still named gets a warning (I-61): 00c2e1a
2. [x] NVDA: the user's dictionaries also without a readable `settings.json` (I-62): 6b6a9b3
3. [x] A hand-edited dictionary keeps its entries: trailing commas forgiven, a broken file read entry by entry as in 1.0, and a report of such a file (I-63): c6ec3d2

## The feedback folder (2026-12-15)

The maintainer's folder again, in Croatian. New: the Croatian tester's list of about 150 words (I-58, Croatian only); the Slovenian tester's *samodokončanje* (I-59); the general note that app names are stressed on the middle syllable (I-60). The other Slovenian files are empty, and no earlier question has an answer.

Decisions (the maintainer's, 2026-12-15):
- *oblika* always oblíka; *pojave* the verb only next to "se"; *plaća* long as verb and noun; *uključi*, *isključi* the command unless the sentence shows the third person.
- As before: on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; build 64 from `lang-wip` on the Mac, the S22 and the iPhone; the six branches pushed.

In order:

1. [x] Croatian: the fifth list, the names and the readings by context (I-58): d5303e8
2. [x] Slovenian: compounds of samo- (I-59): ddca916
3. [x] App names in the four languages (I-60): 4e2cb90
4. [x] Questions for the testers in their folders (`pitanja_2026-12-15.txt`)
5. [x] The full check, an independent review, the merges, build 64 on the devices, the push
   - [x] An independent review of the three: 14 readings that had become worse, all fixed before the commits but the river's Amazonu and Amazonom (I-60); their sentences are in the tests
   - [x] `beta`: the workspace tests (349, none failed); the front end over 131,000 spellings, old (252664d) against new: 708 move in Croatian, 7 in Serbian and Bosnian (the app names), 41 in Slovenian; the golden corpus: 100 of 68,207 renderings differ, 37 Croatian and 3 Slovenian lines, each with a word of the three issues
   - [x] The merges, without conflicts: `beta` into `dev` (1bb553f), `dev` into `lang-pl` (5de2976), `lang-en` (109a089) and `lang-es-419` (0bff556), those into `lang-wip` (372818f, the same patch as `dev`'s); the workspace tests pass on each (349, 397, 416, 375 and 489)
   - [x] Build 64 from `lang-wip` (3e7844b) on the Mac (/Applications, the app and the extension at 64) and the S22 (versionCode 64, an empty crash log; the nine non-UI instrumented classes pass one by one, 70 tests); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 49481443279, 49481443142, 49481501585), "Linux packages" on `beta` and `dev` (49481443307, 49481446817)
   - [x] Build 64 on the iPhone (2.1.0 build 64), once it was unlocked
6. [x] The maintainer's report on build 64, the same day: the bare *dokument* still on the wrong syllable. *dokumènt* and *eksponènt* like their other forms; *element* stays èlement (the maintainer's decision; I-58): c733b0f
   - [x] The merges without conflicts; the workspace tests pass on `beta` (349) and `lang-wip` (489); of 131,000 spellings, old against new, only *dokument* and *eksponent* move, in Croatian alone
   - [x] Build 65 from `lang-wip` (8981a29) on the Mac, the S22 (versionCode 65, an empty crash log; the nine non-UI instrumented classes pass, 70 tests) and the iPhone (2.1.0 build 65); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 49497698911, 49497699971, 49497697939, the last on its second attempt: a download of the Android job had failed), "Linux packages" on `beta` and `dev` (49497698909, 49497699908)

## The feedback folder (2026-12-11, evening)

The Croatian tester's `accentuation.txt` was replaced in the evening by three words: ``napretka, ``napredak and pa``keta, long, in every form (I-57, Croatian only). Nothing else in the folder is new: the general notes are empty, the Slovenian notes are this morning's (I-47, I-55, I-56), and no question of 2026-12-09, 2026-12-10 or 2026-12-11 has an answer yet.

Decisions (the maintainer's, 2026-12-11, evening):
- The bare *paket* stays pàket, as in HJP and Školski rječnik; the other forms are pakéta at the tester's word.
- As before: on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; build 63 from `lang-wip` on the Mac, the iPhone and the S22; the six branches pushed.

In order:

1. [x] Croatian: napredak in every form, long on the first syllable; paket's forms with an ending, long on the second; pakètić and nàpredovati by the dictionaries (I-57): 82e2c2f
2. [x] The questions file of 2026-12-11 for the Croatian tester: the three words added, with pakètić and nàpredovati (items 14 to 16 of an evening section; no question, the maintainer decided paket)
3. [x] The full check (workspace tests, the front end and the golden corpus old against new), the merges, build 63 on the devices, the push
   - [x] `beta`: the workspace tests (344, none failed); the front end over 23,852 words, old against new: only paketi, paketima and paketom move (the list has no other form of the words), in Croatian; the golden corpus old against new, every set: no rendering changed (its one form of the words, *napreduje*, was right before)
   - [x] The merges, without conflicts but for `ISSUES.md` on `lang-pl` (its open I-34 and I-23 kept): `beta` into `dev` (dc149b7; the two differ in the version files of 2.1.0 alone), `dev` into `lang-pl` (31afd24), `lang-en` (b4fae4e) and `lang-es-419` (e55c432), those into `lang-wip` (a35cdc0, 77a4820, 673ed8d). Each branch's change to `src` and `docs` is `beta`'s, line for line. The workspace tests: `lang-pl` 392, `lang-en` 410, `lang-es-419` 370, `lang-wip` 483, none failed
   - [x] Build 63 from `lang-wip` (cfbc9d9) on the Mac (/Applications, the app and the extension at 63, the extension registered from there, the new entries in its binary), the iPhone (2.1.0 build 63) and the S22 (versionCode 63, an empty crash log; the nine non-UI instrumented classes pass one by one, 70 tests); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 48869832554, 48869832099, 48869835970), "Linux packages" on `beta` and `dev` (48869832556, 48869831777). On `dev` both had first failed on the network (the Gradle plugin foojay-resolver-convention; an Ubuntu mirror in the middle of a sync, "File has unexpected size") and passed when their failed jobs were run again

## The feedback folder (2026-12-11)

The maintainer's folder again, in Croatian. New: the maintainer's note that "1 minute" is read *jedno minute* (I-50, hr, sr, bs); the Croatian tester's fourth list, and the words they heard wrong while Laprdus read them the questions file (I-51); their answers of 2026-12-10: pročitati, buust and PiiSii, ljubimica as they are (questions 10, 11, 16), the technical words in their case forms too (12, I-54), *prav* before a noun the adjective prȃva (13, I-53), pozornost right (17), vremena and imena by number (I-52); the Slovenian tester's two notes: an r more Slavic than Spanish or Italian, in every Slavic language, without losing it again (I-55), and a long a a little shorter in Slovenian (I-56). The Slovenian questions of 2026-12-09 and 2026-12-10 have no answers yet.

Decisions (the maintainer's, 2026-12-11):
- The new r in every Slavic language: Croatian, Serbian, Bosnian and Slovenian on `beta`, Polish through the merge; Spanish and English keep theirs.
- oblici: the plural only (oblíci, oblícima, oblíke); the singular stays òblik.
- As before: everything on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; the Croatian list is Croatian only; build 62 from `lang-wip` on the Mac, the iPhone and the S22; the six branches pushed once the tests and the merge proofs pass.

In order:

1. [x] hr, sr, bs: one before a feminine noun in -e, 1 minute (I-50): b50a7d6
2. [x] Croatian: the tester's fourth list and the words of answer 17 (I-51): 2d1f0ac
3. [x] Croatian: vremena and imena, the plural and the genitive singular (I-52): 5f3cf45
4. [x] Croatian: prava, pravo before a noun the adjective (I-53): 1fc0f93
5. [x] The technical words in their case forms (I-54): e232efe
6. [x] The r of the Slavic languages (I-55): d6763bd
7. [x] Slovenian: the long a (I-56): d6763bd
8. [x] Documents; questions for the testers in their folders (`pitanja_2026-12-11.txt`, with listening files in `zvuk_2026-12-11/`: the r before and after, and an A/B of one tap or a short trill at the start of a word after a vowel): d6763bd
9. [x] The full check, an independent review, the merges, build 62 on the devices, the push
   - [x] An independent review of I-50 to I-54: six findings, all fixed in ed95db8 (the neuters in -đe, -će, -ce and Serbian 1 minuti; padežem and the imperative dopuni; vremena after a word of quantity and ona; pravo je with a predicate, imati and governing nouns; the Slovenian verb overja)
   - [x] The workspace tests on `beta` pass; the golden corpus, old (e232efe) against new: Josip's 9,066 renderings unchanged, every hr, sr and bs difference has an r in its spoken words (dolar, tri, četiri and razmak count), and the Slovenian ones without an r come from the long a alone (250 of 1,493 rendered by a build without the shorter a: all equal to old)
   - [x] An independent review of I-55 and I-56: no fault in the code; fixed in ddaaaa4: a lone letter R after a vowel (Slovenian "veliki R", "Obrisano R") had the shortest r and now has the word-start form; the acoustic test's "still a contact" could pass on a stop's dip, so the segments of each r are tested in `builder.rs`; the docs' lengths of táta and téta were the words', and not every rendering with an r changed
   - [x] The merges: `beta` into `dev` (9b2db72; the two differ in the version files of 2.1.0 alone), `dev` into `lang-pl` (5549013), `lang-en` (84aa3b4) and `lang-es-419` (be6de39), those into `lang-wip` (0c609b2, 71d5ff8, 87d1889). Conflicts: the bundled dictionary on `lang-pl` and `lang-en` (beta's new entries take the branch's `languages` key, for Croatian, Serbian, Bosnian and Slovenian); the test module at the end of `formant/builder.rs` on `lang-pl` (its Polish nasal test and beta's r test, now one module); and the gate of the long a: `lang-pl` and `lang-en` have a flag on `Utterance` for each feature in place of `slovenian`, so there the long a is gated by `short_long_a`, which the Slovenian front end sets. The workspace tests pass: `lang-pl` 391, `lang-en` 409, `lang-es-419` 369, `lang-wip` 482. Polish changes only where an r stands at the start of a word or before a consonant (Robert, rower, bardzo, park; every sentence without one is the same); Spanish (24 renderings) and English (63, the three accents) render as before; `lang-wip` renders the 68,207 renderings of the golden corpus as `beta` does, and its change equals `dev`'s file by file but for the flag, the test module, the dictionary's `languages` and the two tracking files
   - [x] Build 62 from `lang-wip` (b0117b8) on the Mac (/Applications, the app and the extension at 62, the extension registered from there), the iPhone (2.1.0 build 62; installed later the same day, when the maintainer had it back on the network) and the S22 (versionCode 62, an empty crash log; the nine non-UI instrumented classes pass one by one, 70 tests); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 48761091435, 48761091675, 48761090263), "Linux packages" on `beta` and `dev` (48761091414, 48761091545)

## The maintainer's word (2026-12-10, evening)

The maintainer confirmed ljubìmica, short (question 16 of the Croatian tester's file), and asked for pozornost on the second syllable, long (I-49). On `beta`, then into `dev`, the three language branches and `lang-wip`, and pushed; no new build number (the maintainer's decision).

In order:

1. [x] Croatian: pozornost and nepozornost in every form, and pozornica by the dictionaries (I-49): b681a45; the Croatian tester confirmed it on 2026-12-10 (answer 17)
2. [x] The workspace tests, the merges, the push
   - [x] Tests: beta 335, lang-pl 383, lang-en 401, lang-es-419 361, lang-wip 474, all passed; the front end over 23,852 words reads every other word as before, in hr, sr and bs
   - [x] Merges without conflicts: dev 4f80052, lang-pl 3954d4f, lang-en 4059722, lang-es-419 3403494, lang-wip ec056bc, c7309f2, 36a57dc; each branch's change to src and docs is beta's, line for line
   - [x] No build: the maintainer's decision; the devices keep build 61

## The feedback folder (2026-12-10, afternoon)

The Croatian tester's list was replaced in the afternoon by two words: ljubimci and narudžba, every form (I-48, Croatian only). Nothing else in the folder is new: the questions of 2026-12-09 (Slovenian, 7 to 12) and 2026-12-10 (both testers) have no answers yet, and the Slovenian list is the app names of I-47.

The maintainer's decisions of the morning hold: Croatian only, on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; build 61 from `lang-wip` on the Mac, the iPhone and the S22.

In order:

1. [x] Croatian: ljubimac and narudžba in every form, and the feminine ljubimica and narudžbenica by the dictionaries (I-48): 0ec6daf
2. [x] The questions file of 2026-12-10 for the Croatian tester: the two words added (items 14 and 15), and ljubimica asked (16); the morning's questions of both testers listed below: 5fc84e5
3. [x] The full check (workspace tests, the golden corpus old against new), the merges, build 61 on the devices, the push
   - [x] Build 61 from `lang-wip` (f3d9bfd) on the Mac (/Applications, the app and the extension at 61, the extension registered from there), the iPhone (2.1.0 build 61) and the S22 (versionCode 61, an empty crash log; the seven non-UI instrumented classes pass one by one, 45 tests); `lang-pl` (382), `lang-en` (400) and `lang-es-419` (360) pass the workspace tests; the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 48572959627, 48572962476, 48573065810), "Linux packages" on `beta` and `dev` (48572959623, 48572962966)
   - Found on the way: run together in one `am instrument` call, the seven classes fail `LaprdusTTSEngineEndToEndTest.aSlovenianUserEntryAppliesInSlovenianOnly` ("the entry of user_sl.json is not applied in Slovenian"), twice in a row; alone and with its own class it passes. State left by an earlier class; not looked into

## The feedback folder (2026-12-10)

The maintainer's folder again, in Croatian. New: a Croatian tester's third list of accents, copied texts with about 110 marked words and a list of 32 (I-43, Croatian only); fourteen pronunciations of technical words for the bundled dictionary, for every language (I-46); the Croatian tester's answers of 2026-12-09 (zec is long enough; HRT in capitals is the broadcaster, I-45); the Slovenian tester's report that app names are stressed on the middle syllable (I-47). Found on the way: nijedan read "njedan" (I-44). The Slovenian questions of 2026-12-09 are not answered yet.

Decisions (the maintainer's, 2026-12-10):
- Slovenian app names: the named ones, every name the bundled dictionary rewrites, and about 20 other common app names, each with the stress of its English pronunciation; Slovenian only.
- nijedan: the sounds fixed in Croatian, Serbian and Bosnian; Croatian takes the tester's stress, Serbian and Bosnian their dictionaries'.
- As on 2026-12-09: everything on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; the Croatian list is Croatian only; build 60 from `lang-wip` on the Mac, the iPhone and the S22.

In order:

1. [x] Croatian: the tester's third list, every form of each word (I-43): 2f02db9
2. [x] nijedan in Croatian, Serbian and Bosnian (I-44): 2f02db9
3. [x] HRT in capitals spelled, in Croatian (I-45): d4011bd
4. [x] The fourteen technical words in the bundled dictionary (I-46): 4c574cb
5. [x] Slovenian app names (I-47): cb169ee
6. [x] Documents; questions for the testers in their folders (`pitanja_2026-12-10.txt`): 25f0151
7. [x] The full check, an independent review, the merges, build 60 on the devices, the push
   - [x] An independent review of the round: five findings, all fixed in 930b0dd (second commands after i, samo, molim vas read as the present; nijednu; the twins of napad, pravo, tragedija, svjetonazor; Windows, the possessives of Google and YouTube; this file's commits). Found with it: the dictionary's Vindous had made Slovenian Windows meni the verb
   - [x] The golden corpus, old against new: every difference is a word of the round (Croatian: the list, HRT, nijedan; Serbian and Bosnian: the dictionary's boost and iPhone; Slovenian: the app names and the same two)
   - [x] The merges: `beta` into `dev` (28506b0; the two differ in the version files of 2.1.0 alone), `dev` into `lang-pl` (03a9bf4), `lang-en` (d9f5afe) and `lang-es-419` (39be4e4), those into `lang-wip` (fb88f13, b04c561, 0842dea). On `lang-pl`, `lang-en` and `lang-wip` the fourteen technical words carry `"languages"`: hr, sr, bs, sl like every bundled entry there (tested in Polish and English); `lang-es-419` has no such field, and every bundled entry is Spanish too there, as before. `lang-wip`'s change equals `dev`'s file by file but for the conflict resolutions and the two branch tests; every branch passes the workspace tests; `lang-wip` renders hr, sr, bs, sl as `beta` does (golden corpus, every set)
   - [x] Build 60 from `lang-wip` (718661d) on the Mac (/Applications, the app and the extension at 60, the extension registered from there), the iPhone (2.1.0 build 60) and the S22 (versionCode 60; the non-UI instrumented classes pass); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 48533796126, 48533796203, 48534482102; on `beta` the Android job had first failed to download the Gradle plugin foojay-resolver-convention and passed when run again), "Linux packages" on `beta` and `dev` (48533796200, 48533796197)

## The feedback folder (2026-12-09)

The maintainer's folder of testers' feedback and notes (outside the repository), in Croatian. New: a Croatian tester's accents (I-35), the maintainer's rule that letter case must not change the stress, in every language (I-36, I-41), and the Slovenian tester's report of 2026-12-09 (I-37 to I-40). The folder's general notes repeat I-4 to I-8, fixed on 2026-11-26.

Decisions (the maintainer's, 2026-12-09):
- A word that is only a name reads as the name in small letters and in all capitals too; a word that is also a common word keeps the common word in small letters and is the name with a capital inside a sentence, as today.
- The general notes are the old reports: check them again, and log on the phone what TalkBack sends when a character is deleted.
- Everything goes on `beta`, then `beta` into `dev`, `dev` into `lang-pl`, `lang-en` and `lang-es-419`, and those into `lang-wip`; build 59 from `lang-wip` on the Mac, the iPhone and the S22; every branch pushed once the tests and the merge proofs pass.
- The Croatian list is Croatian only (the folder's rule); Serbian and Bosnian are unchanged.

In order:

1. [x] Croatian: započeto, otključan, zaključan, heroj, zec, zečevi (I-35): 5ad51d7
2. [x] Names in any case: Croatian, Serbian, Bosnian (I-36): 06d640f
3. [x] Slovenian: naglasi (I-37): 7537d87
4. [x] Slovenian: dvopičje, podpičje (I-38): 7537d87
5. [x] Slovenian: the syllabic r (I-39): 56ada59
6. [x] Slovenian: OptiLEX and the rest of Sloleks; the homographs (I-40). Sources compared on Fran before one wins; Sloleks's hand-checked entries are never overridden wholesale: 6632754
   - [x] OptiLEX's stress in the network-accented forms it covers (Fran: 105 of 120 for OptiLEX)
   - [x] The homographs audited; the top 100 read one way only go to the tester (no rule this round)
   - [x] The sounds audited: OptiLEX's schwa not taken; the genitive plural in -l (del, pravil) stays [l], asked
7. [x] Names in any case: Slovenian (I-41), before 6, whose Fran checks were still running; it takes OptiLEX's common words from the PDF: 7db7b06
   Found with it: words in capitals with a syllabic r were spelled letter by letter in every language (I-42): 8611710
8. [ ] The general notes again (I-4 to I-8): šok, HSignal, MP3; on the S22, what TalkBack sends for Backspace and Delete
   - [x] I-5 to I-8 hold on the current code (their tests pass; HSignal "ha sìgnal", ESignal "e sìgnal")
   - [x] Samsung's TalkBack 16.0.01.0, read from its APK: Google's templates and its own "Izbrisano: %s", "Besedilo »%s« je izbrisano", now recognized: 6cffbf6
   - [ ] Log on the phone what it sends for Backspace and Delete in hr, sr, bs, sl (the phone was locked)
9. [x] Documents; questions for the testers in their folders (`pitanja_2026-12-09.txt` in the Slovenian and the Croatian folder): 39ed0ad
10. [x] The full check, the merges, build 59 on the devices, the push
   - [x] `beta`: workspace tests (327), the NVDA driver through the runner (all but the 4 checks that need %APPDATA%), Windows-target clippy (one old warning), the golden corpus of hr, sr, bs, sl unchanged by 9baaee8
   - [x] An independent review of the round: five findings, all fixed in 9baaee8 (trije/štirje before a masculine plural, a deleted period after Izbrisano:, the homograph audit without č/š/ž, capitalized lemmas in the merge, the generator's mirror of -išče)
   - [x] The merges: `beta` into `dev` (1b75ab4; the engine, tools, tests, data and documents of the two are identical, they differ in the version files of 2.1.0 alone), `dev` into `lang-pl` (810c778), `lang-en` (44dc653) and `lang-es-419` (d5232dc), and those into `lang-wip` (6102b65, 2139869, c060692). Each branch: the workspace tests (`lang-pl` 375, `lang-en` 393, `lang-es-419` 353, `lang-wip` 466, none failed), its own language's renderings as before the merge, hr, sr, bs and sl's as on `beta`; `lang-wip`'s change from the merges is `beta`'s change to `dev`, file for file, except the deletion matcher of `engine.rs` (with `lang-en`'s language argument) and the order of TODO.md; the NVDA driver through the runner on `lang-wip` (262 checks, the 4 that need %APPDATA% fail on the Mac)
   - [x] Build 59 from `lang-wip` (fc677cc) on the Mac (/Applications, the app and the extension at 59, the extension registered from there), the iPhone (2.1.0 build 59) and the S22 (versionCode 59); the six branches pushed; "Build and test" passed on `beta`, `dev` and `lang-wip` (runs 48422546310, 48422545939, 48422642146), "Linux packages" on `beta` and `dev` (48422546372, 48422545936)

## Polish: the intonation (2026-12-07)

The maintainer's report of 2026-12-07 (I-33): the Polish voice's intonation is slightly low and less natural than in the other languages; it should sound like native Polish, not Croatian melody, timing or phonetics. Slovenian only as a benchmark inside the engine; no blanket pitch offset; names, ids, timbre and settings unchanged; nothing installed or sent to testers in this round (committed, pushed and merged into `lang-wip` at the maintainer's word).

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
6. [ ] Builds on the devices: only when the maintainer asks (not in this round)
7. [ ] I-34, `godz.` after a number: a separate change

Questions:
- For the maintainer and the Polish tester: does a statement end naturally and sound finished; which fall of `build/polish-listening/variants/` (0.5, 1.0, 1.5, 2.0) sounds most Polish?
- For the Polish tester: Grabe and Karpiński found 38.9 % of wh-questions rising (two of six speakers always). Does Kiedy wracasz? sound right falling, or should it rise?
- For the Polish tester: Durand et al. 2002 (cited by Grabe and Karpiński) describe a rise at the start of czy-questions as well as at the end; ours rises at the end only. Is the start of Czy to jest twój klient? natural?
- For the Polish tester: Polish exclamations were not measured; is To jest twój klient! natural?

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
- I-23 (Android, found by this round's tests): fixed on `beta` (310c9b9); its tests passed on the S22 on 2026-12-16.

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

- **For the Croatian tester** (asked on 2026-12-15, `Croatian Testers Feedback/pitanja_2026-12-15.txt`), all I-58 but the last:
  - The bare citat as before (cìtat, citáta): right, or citát?
  - toliko, ukoliko on the first syllable too, like koliko?
  - napísan beside nàpišem, or nàpisan? The presents razmíšljam, nastúpam, pristúpam, osvjèžim? ìstaknem beside istàknuti?
  - planovi short beside the long plan? prézimena or prezimèna? profíli (the dictionaries) or profìli (the list)?
  - mog, mom, tvog, tvom, svog long along with svom?
  - poziva the verb short (HJP pòzīva) beside the long póziva of the noun?
  - naći, poći, ući, izaći, primiti, usporediti, preglednica, which the list does not have?
  - Android on the second syllable, as in the dictionaries? Other app names? (I-60)
- **For the Slovenian tester** (asked on 2026-12-15, `Slovenian Testers Feedback/pitanja_2026-12-15.txt`, with the questions of 2026-12-10 again):
  - Android on the second syllable, as SSKJ² has it? podcast with an open o, as eSSKJ's pôdkast? Other app names? (I-60)
- **For the Slovenian tester** (asked on 2026-12-10, `Slovenian Testers Feedback/pitanja_2026-12-10.txt`):
  - Copilot: with its c, as now, Kopilot, or Kopajlot? (I-47)
  - iOS and macOS on the last syllable, as English and now, or on the first? (I-47)
  - Telegram opening a sentence: the telegram, as now, or always the app with a capital? (I-47)
  - WinTalker on the second syllable, Vintóker, as the maintainer asked, or on the first? (I-47)
  - Other app names stressed on the wrong syllable? (I-47)
- **For the Slovenian tester** (asked on 2026-12-09, `Slovenian Testers Feedback/pitanja_2026-12-09.txt`):
  - The 11,408 words with two accents (najlépši, mèdnárodno): the stronger part the second, as now, or the first, as dvópičje and pòdpičje (I-38)?
  - The final l of a genitive plural (del, pravil, vozil, šol): [l], as now and in Sloleks, or [u̯], as OptiLEX writes it? SSKJ² and SP say nothing (I-40).
  - The 100 commonest homographs read one way only (model, zlato, sedel, voda, nalog, sveta, srca ...): which need context, and by what (I-40)?
  - podpičje and dvopičje as the tester wrote them, against SSKJ²/SP's two accents and eSSKJ's podpíčje: confirm (I-38).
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

# Known issues

Bugs reported by testers or found by the maintainer, and where each stands.
The work on them is planned in [TODO.md](TODO.md).

- An entry stays under **Open** until its fix is committed.
- It then moves to **Fixed, waiting for confirmation**, with the commit.
- It is removed once a tester or the maintainer confirms the fix.

Testers are named by role only.

## Open

### I-34 Polish: godz. after a number is read as godzina whatever the number

- **Where:** Polish, the abbreviations and units (`abbreviations.rs`, `nouns.rs`, `tables/units.txt`)
- **Reported:** found on 2026-12-07 while checking I-33's paragraph.
- **Was:** `3 godz.` is read *trzy godzina*, `po 3 godz.` *po trzy godzina*, `5 godz. pracy` *pięć godzina pracy*, `ok. 3 godz.` *około trzy godzina*; the full word agrees (`ok. 3 godzin` *około trzech godzin*, `3 godziny`), and so do `min.` and `km` (`5 min.` *pięć minut*, `ok. 3 km` *około trzech kilometrów*). `o godz. 14:30` is right (*o godzinie czternastej trzydzieści*).
- **Wanted:** `godz.` after a number in the number's case and agreement, as the units are (the forms from SGJP, the abbreviation from the RJP's *Zasady pisowni*, 6.1-6.3). Not fixed: a separate change from I-33.

### I-235 What the review of the add-on for Linda showed about the NVDA add-on

- **Where:** the NVDA add-on for Windows; found in its code, not yet tried in NVDA on Windows
- **Reported:** the review of the add-on for Linda, 2026-12-28, whose driver has none of these any more
- **Pauses:** they are fed as zero bytes, which NVDA's `wasapi.cpp` takes out at the start of an item ("Trim leading silence in speech audio"). So the pause after a spelled character, the pause between words and the pause of a voice tag are probably lost where an item begins with them
- **The settings ring:** after a configuration profile that changes only the language, it goes on with the voices of the language before
- **A saved setting that is out of range:** NVDA takes another synthesizer, and the driver it gave up can save the defaults over the user's other settings
- **Text marked as German:** its dates, times and addresses lose their periods, because the sample `0.0` alone does not show that table's rules for them
- **Mended since:** the last spoken text, the speech viewer and braille with the filter's own characters, and Slovenian text with the automatic language switching off (I-283)

### I-324 With the punctuation off a screen reader takes the signs of amounts away

- **Where:** Linda and the NVDA add-on with the punctuation off; every other program reads them (I-275)
- **Reported:** the check of the listening test in Linda, 2026-12-29
- **What:** *65 m²* is *šezdeset pet em*, *CO₂* is *co*, *1½ šalice* is *jedan jedna polovina*, *5-3=2* is *pet tri dva*: the screen reader leaves the sign out, or puts its own word for it, before Laprdus gets the text
- **Waits for:** the maintainer's decision (`TODO.md`). The add-on follows the rule that the user's punctuation level decides which signs are named. The signs of units and fractions could be carried past it, as ° is

## Fixed, waiting for confirmation

### I-323 The generator of the jat table wrote another file in every run

- **Where:** `tools/formant/jat_words.py`; the test `the_three_languages_have_one_set_of_accents`
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** of two forms used equally often it took whichever a set gave first, so a real change could not be seen in the diff; and the test left out `tables/stress.txt`
- **Now:** the same file every time, made anew with it (four rows, no accent changes), and the test compares that table too
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-322 *Hm* was spelled

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *Hm, ne znam* was *ha em, ne znam*
- **Now:** *hm, hmm, mhm* and *hm-hm* are hummed; *HM* in capitals is spelled
- **Tests:** `single_letters_and_small_words` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Hm, ne znam*

### I-321 *John, Mann* and *Bonn* with a syllable at their end

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the rule for *bicikl* and *njutn* gave them one: *johən, manən*
- **Now:** not behind *n* and *h*
- **Tests:** `ije_is_one_syllable_only_where_it_is_jat` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *John*, *Thomas Mann*

### I-320 *Plan A nije uspio* sounded like *Plan a nije uspio*

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a capital *A, O, I, U* inside a sentence was the small word, without an accent and written on to the next one
- **Now:** a letter, in quotation marks too (*tipka „A“*), unless the sentence is in capitals or a title, or a preposition fits there (*Odaberite U redu*)
- **Tests:** `single_letters_and_small_words` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Plan A nije uspio*, *Vitamin A je važan*

### I-319 An accent entry with *q, w, x* or *y* was accepted and never used

- **Where:** the user's accent dictionary, every language
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the front ends write these letters as *k, v, ks, i* before they look a word up, and the entry kept them: *wikiped/i:ja* did nothing, and nothing said so
- **Now:** the entry is rewritten the same way
- **Tests:** `a_users_entry_with_a_foreign_letter_is_found` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: an entry for *Wikipedija* with another accent

### I-318 *S te strane* and Slovenian *z že obstoječim* with a letter for the preposition

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** before a small word the preposition was read as a letter, *es te strane*, and so was a Slovenian capital behind a dash: *Ljubljana - V četrtek* was *vé četrtek*
- **Now:** it leans on *te, po, do* and *i bez*, in Slovenian on *že, še, le, te, po, na novo* and on *in, ali* before another preposition; *S je slovo* and *z² = 4* stay letters. One written on to a mark is a letter too (*-s*, *5 m/s*), but not behind a mark of emphasis or of a list (*\*\*V soboto\*\**, *-s mlijekom*)
- **Tests:** `single_letters_and_small_words` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *S te strane je bolje*; by the Slovenian tester: *z že obstoječim omrežjem*

### I-317 *Prijemni, najrazvijeniji, Julijeta* with a syllable too few

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** their *ije* was taken for the long jat of *mlijeko* (*prjemni*); in *osmijeh, nijem, Srijem, trijem*, which have it, it was two syllables
- **Now:** by the ekavian twins in hrLex and srLex 1.3: *prijem-* and the participles of *viti* have none, those four do
- **Tests:** `ije_is_one_syllable_only_where_it_is_jat` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Prijemni ispit*, *najrazvijenije zemlje*, *osmijeh*

### I-316 EBRD, OECD, ADSL and ISBN were read as words

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** an abbreviation of four or five capitals that begins with a vowel was never spelled
- **Now:** it is, when no vowel follows and the language has no such word (*OBRT, USKRS*, Slovenian *ODPRT*); *AIDS, OEBS*, English *APPS, EARTH* and an *OHHH* stay words
- **Tests:** `abbreviations_that_begin_with_a_vowel_are_spelled` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *EBRD i OECD*, *Obrtnički OBRT*

### I-315 The prepositions *s, z, k* were not heard before the same sound

- **Where:** every platform; all four languages, most of all Slovenian, where *s* and *z* stand there by the rules
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** two equal consonants over the border of a preposition were one short one, so nothing was left of a preposition that is that consonant alone: *Cijena je porasla s 17 na 18 eura* sounded exactly like *porasla 17 na 18*, *Izberi datoteko s seznama* like *Izberi datoteko seznama*, and *pod tim uvjetima* like *po tim uvjetima*. In 46,000 Slovenian sentences of the corpus SUK that happens in every 28th
- **Now:** in Croatian, Serbian and Bosnian *s* is *sa* before s, š, z, ž and *k* is *ka* before k, g, as the orthography has them; everywhere else the two are one long consonant (Slovenski pravopis 2001, § 689: *s sinom* [s:ínom])
- **Tests:** `a_preposition_is_not_lost_in_the_consonant_behind_it` (`src/common/languages/tests.rs`), `a_long_consonant_over_the_border_of_a_word_is_heard` (`tests/formant.rs`, `tests/recorded.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Cijena je porasla s 17 na 18 eura*, *Dolazim iz sela*; by the Slovenian tester: *Izberi datoteko s seznama*, *pod tem imenom*

### I-314 Faults of the scripts that install on Linux

- **Where:** `scripts/linux-test-build.sh`; the scripts of the Debian, RPM and Arch packages and of the tarball
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** installing the same test build twice made `--back` bring back that same build; an `AddModule "laprdus"` line that was commented out counted as an entry, so the languages were not set; and where the last line of Laprdus' block in `speechd.conf` was missing, the removal deleted the user's own settings behind it
- **Now:** the version before is kept, a comment is no entry, and only the lines Laprdus has written are removed
- **Checked:** the old scripts and the new over 180 kinds of `speechd.conf`: they differ in exactly these cases
- **Tests:** `tests/linda/test_linux_test_build.py`, `tests/linux/test_install_scripts.sh`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-313 The name of a key was spelled

- **Where:** Linux, a program that sends a key to Speech Dispatcher (`spd-say -k`); Orca and Linda do not
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *control_x* was spelled letter by letter, sign by sign, for six seconds
- **Now:** the name is read, and a single letter at its end is spelled
- **Tests:** `a_key_is_its_name_and_the_sign_it_ends_with`, `the_name_of_a_key_is_spoken_and_its_sign_spelled` (`src/platform/linux/speechd/src/main.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: `spd-say -o laprdus -l hr -k control_x`

### I-312 Orca took Josip for a page in Croatian, not Zvonko

- **Where:** Linux, Orca with a page or a text that names its language, where the user has chosen no voice for it
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** Orca takes the first voice listed for the language, and that was Josip
- **Now:** the default voice is listed first, Zvonko under his name in each language
- **Tests:** `the_voice_list_names_each_voice_in_its_languages` (`src/platform/linux/speechd/src/main.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: Orca on a Croatian page

### I-311 A full disk silenced Speech Dispatcher

- **Where:** Linux, Speech Dispatcher
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a line that could not be written to the log ended the module in the middle of a message, and Speech Dispatcher spoke on with another one
- **Now:** the line is lost, the speech goes on
- **Tests:** `a_log_that_cannot_be_written_costs_no_message` (`src/platform/linux/speechd/tests/log.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-310 The command-line program cut off the end of what it said

- **Where:** Linux, and probably Windows and the Mac
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** without a final period the last 50 to 100 ms were lost (*Dobar da*), and the first 23 ms were played at twice the speed; a line about a dropped stream stood on standard error after every text; `laprdus -l | head -5` ended in a panic; a message named the option *-1* for `--head-size`; an empty input file ended the program without a word
- **Now:** a short silence goes behind the sound, 200 ms on Linux and 100 ms elsewhere, less what the speech has itself; the rest is mended too
- **Checked:** eight texts in a private sound server: 0 to 1 ms are missing. The program ends up to a quarter of a second later
- **Tests:** `src/platform/cli/src/main.rs`, `src/platform/cli/tests/cli.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: `laprdus "Dobar dan"` without a period; on Windows and the Mac too

### I-309 A nightly APK that does not verify would have passed

- **Where:** `.github/workflows/build.yml`
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** `apksigner verify` stood before a pipe in a shell without `pipefail`, so its failure was lost
- **Now:** its output goes into a file, and its failure ends the step
- **Fixed in:** the commit of this entry
- **To confirm:** once the nightly builds run

### I-308 Slovenian *(1.234,56)* was read in two halves

- **Where:** every platform; Slovenian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a number with its thousands and its decimals in brackets, or before a unit without a blank (*1.234,56kg*), was *ena pika dvesto štiriintrideset vejica šestinpetdeset*
- **Now:** it is the number it is without them
- **Tests:** `slovenian_grouped_decimals_in_brackets_and_before_a_unit`
- **Fixed in:** the commit of this entry
- **To confirm:** by the Slovenian tester

### I-307 *Papa Franjo 21.4.2025.* was the twenty-first pope of that name

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *Papa Franjo 21.4.2025. preminuo je* was *dvadeset prvi četiri točka dvije tisuće dvadeset pet*
- **Now:** the date is read as a date
- **Tests:** `a_date_behind_the_name_of_a_ruler`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Papa Franjo 21.4.2025. preminuo je.*

### I-306 A colon behind a number spoiled it

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *bilo ih je 10.000: 6.000 žena* was *deset točka nula nula nula*, *Cijena 20 EUR: niska* spelled *E U R*, *Sastanak u 14.45: dvorana 3* had no time: any colon was taken for that of a time
- **Now:** only a colon with a digit right behind it is one
- **Tests:** `a_colon_right_behind_a_number`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Cijena 20 EUR: niska*

### I-305 A number behind a quotation mark or a bullet did not agree with its noun

- **Where:** every platform; Slovenian, and a range in the other three
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *»Imam 10 000 evrov.«* was *deset nič nič nič*, *• Dodaj 2 žlici* had *dva*: the word behind the mark had a capital and was taken for a name inside a sentence
- **Now:** a quotation mark, a bracket, a bullet and a dash open a sentence as its beginning does
- **Tests:** `a_mark_that_opens_a_sentence_before_a_number`
- **Fixed in:** the commit of this entry
- **To confirm:** by the Slovenian tester: *• Dodaj 2 žlici*

### I-304 A Cyrillic word with a capital before a number was a name

- **Where:** every platform; Serbian, Bosnian and Croatian in Cyrillic
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** only a Latin capital was made small, so *У Београду 10 000 људи* was *deset nula nula nula*, *У Загребу 2 особе* had *dva*, and *Пут А1* the conjunction *a*
- **Now:** a Cyrillic capital says no more than a Latin one, and stands before a designation's number as one
- **Tests:** `a_cyrillic_capital_before_a_number`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *У Београду 10 000 људи*

### I-303 *Od 5 000 do 10 000* was *deset nula nula nula*

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the digit at the end of an earlier number was taken for a telephone number's, so the thousands of the second number were read as three zeros; so in *Između 500 i 1 000* and *+10 000 ljudi*
- **Now:** *deset tisuća*. A number that begins with a country (*+385 91 234 5678*) is a telephone number as before
- **Tests:** `thousands_behind_another_number`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Od 5 000 do 10 000 kuna*

### I-302 A panic while an engine is made could end the speech service of Android

- **Where:** `src/platform/android/native`; against the rule in `CLAUDE.md` that the JNI functions catch panics
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** `nativeCreate` made the engine outside the guard that catches a panic. No way to set one off is known
- **Now:** `nativeCreate` gives the handle that names no engine; `nativeSetVoice`, `nativeSetLanguage` and `nativeGetNominalWpm`, which looked a name up outside the guard, answer as for an unknown one
- **Tests:** `a_panic_while_an_engine_is_made_gives_no_handle` (`src/platform/android/native/src/lib.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-301 *injektor* and *podžanr* with one sound for two

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *nj* and *dž* over the border of two parts of a word were one sound
- **Now:** two, in *injekt-, konjekt-, podžanr, odžaliti, odžvakati*
- **Tests:** `injektor_and_podzanr_have_two_consonants_in_the_middle` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *injektor*

### I-300 Manuals and rules that said otherwise than the programs

- **Where:** `docs/laprdus.md`, `docs/dev.md`, `docs/formant.md`, the manuals of the NVDA add-on, `readme.md`, `.claude/rules/`, two skills
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the command-line program was said to have a pause of its own for a question and an exclamation mark, an entry of an Android dictionary to be deleted by swiping it, the accent dictionary to be for the formant voices alone, and *1.317* to be read with *točka*; examples named voices and functions that are gone
- **Now:** they say what the programs do
- **Tests:** none; every place was compared with the code
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-299 *Znaš li gdje je?* had the melody of a question with *gdje*

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the voice fell at the end, as in *Gdje je?*, and in *Ne zna li?* the peak was on *ne*
- **Now:** a question with *li* before the question word rises, with its peak on the word before *li*
- **Tests:** `a_question_with_li_asks_for_yes_or_no` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Znaš li gdje je ključ?*

### I-298 An entry of one sign was written into the word beside it

- **Where:** the user's pronunciation dictionary
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** with *&* as *end*, *H&M* was *Hendm*
- **Now:** a sign's reading stands apart: *H end M*
- **Tests:** `src/common/dictionary/pronunciation.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-297 The Linux tarball could not be updated while the module ran

- **Where:** Linux, the release tarball; the packages were right
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** installed again while Speech Dispatcher spoke with Laprdus, `install.sh` ended at *Text file busy*, with the new voices beside the old module. It also ended halfway where `ldconfig` is not in the PATH (Debian's `su`), installed the `bin` folder it was started in, said that Speech Dispatcher was configured where nothing had been installed for it, and under another prefix the module did not find its voices. A user could not remove their own copy beside a distribution's package
- **Now:** each file is replaced, not written into, what only 1.0 had is removed, and the rest is mended too
- **Checked:** the real tarball twice in a sandbox while the module ran
- **Tests:** `tests/linux/test_install_scripts.sh`, on every push and in the package tests. On Ubuntu 26.04 the test itself failed at first, not the script: its `sleep` does not run under another name
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-296 Faults of the C API that a new host would meet

- **Where:** `src/platform/c_api`; no program of the repository met them
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** `laprdus_clear_dictionary()` left the entries of the languages; the text of a report or an error could be written over by a call for another engine; a dictionary file that was missing or broken emptied the dictionary in use; `laprdus_init_from_*()` kept the pitch and the language of the voice before it; some failures left no message, and the header said otherwise in seven places (the pitch of `laprdus_set_voice_params()` is that of the voice in use alone)
- **Now:** each function does what the header says, and the header says it
- **Tests:** `src/platform/c_api/tests/c_api.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-295 Android: the Speak button could stay silent

- **Where:** the Android app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a main screen left open behind another one that was closed had lost its player; a very short text (*da* at the highest rate) was not heard, and the button stayed on Stop
- **Now:** the player is made again, and silence fills the player's buffer behind a short text
- **Tests:** `AudioPlayerTest`
- **Fixed in:** the commit of this entry
- **To confirm:** the Speak button with *da* at the highest rate

### I-294 The dictionary editors of the phones emptied a file written by hand

- **Where:** the Android and the Apple app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** of a spelling dictionary with `character` and `pronunciation`, as the manual shows it, the editor listed nothing, and the next save left the new entry alone in the file; the same for a file with comments, a comma too many or a slip
- **Now:** they list what the engine reads, and a file that cannot be read is not written
- **Checked:** Android by its tests; the Swift code is neither compiled nor run. A file with a comma missing between two entries, which the engine reads, the Apple editor refuses to change
- **Tests:** `DictionaryRepositoryTest`, `DictionaryEntriesInstrumentedTest`, `LaprdusTests.swift`
- **Fixed in:** the commit of this entry
- **To confirm:** on the Mac: a dictionary with comments, then one with a missing comma

### I-293 Android: the entry being typed was lost

- **Where:** the dictionary screens of the Android app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** turning the phone emptied the fields, and after the system had ended the process an open entry was saved as a new one of the main dictionary; a second quick tap on Save closed the list too, and one on Add opened two forms
- **Now:** the texts, the dictionary and the open entry are kept, and a second tap does nothing. A refused entry says its reason to TalkBack
- **Tests:** `DictionaryEntryTest`, `DictionaryViewModelTest`
- **Fixed in:** the commit of this entry
- **To confirm:** with TalkBack: type an entry, turn the phone, save

### I-292 Android: a link that no app can open ended the process

- **Where:** the screen "About" of the Android app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** without a browser or an e-mail app the link ended the app and with it the speech service
- **Now:** a message says that no app can open it
- **Tests:** `AboutScreenTest`
- **Fixed in:** the commit of this entry
- **To confirm:** the e-mail link on a phone without an e-mail app

### I-291 Android: an empty text written to a file ended the speech service

- **Where:** the Android app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** an app that had an empty text written to a file got an exception in the service, whose process the screen reader's voice lives in
- **Now:** it gets a file without sound
- **Checked:** with the framework's own class for such files on a computer, not on a phone
- **Tests:** `anEmptyTextIsWrittenToAFile` (`LaprdusTTSEngineEndToEndTest`, on a phone)
- **Fixed in:** the commit of this entry
- **To confirm:** the instrumented tests on a phone

### I-290 Android: a phone set to Serbian (Latin) showed the app in English

- **Where:** the Android app
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the Serbian texts stood in a folder without a script, which Android takes for Cyrillic and does not give to a phone in Latin script
- **Now:** the build puts the same texts into a folder of the Latin script. The Apple app very probably has the same fault, not changed here: it needs a Mac to try
- **Tests:** `InterfaceLanguageTest`
- **Fixed in:** the commit of this entry
- **To confirm:** a phone set to Serbian (Latin)

### I-289 The Configurator could write the default settings over the user's

- **Where:** the Laprdus Configurator
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a `settings.json` with a slip in it was shown as the default settings, and OK wrote those over it without a word; a failed save of the settings was not reported, and a dictionary that could not be saved lost the changes
- **Now:** a message says so when the window opens, a failed save leaves the window open, and before changes to a dictionary are given up the user is asked
- **Checked:** the program is built for Windows and its resources compile; the windows have not been seen
- **Tests:** `a_file_with_a_slip_is_not_taken_for_the_defaults` (`src/platform/windows/configurator/src/settings_dialog.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** on Windows: the Configurator with a slip in `settings.json`, and with a file that is read-only

### I-288 A change in some files of the NVDA add-on packed nothing anew

- **Where:** the add-on's build (`buildVars.py`, `sconstruct`)
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** `installTasks.py`, `synthDrivers/__init__.py` and the symbol dictionaries were not among the build's sources
- **Now:** every Python file and symbol dictionary is one
- **Tests:** `tests/nvda/test_python37.py`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-287 The rate boost of version 1.0 made the speech three times as fast

- **Where:** the NVDA add-on after an update from 1.0
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the boost of 1.0 stretched only the upper half of the slider, and that of 2.0 multiplies every position by three: whoever had it on at 50 % heard triple the speed
- **Now:** the saved rate and boost are converted once, in every configuration profile, to the ones that sound the same
- **Tests:** `test_the_rate_boost_of_version_1_keeps_its_speed` (`tests/nvda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** on Windows: an update from 1.0 with the rate boost on

### I-286 A stop could be missed

- **Where:** the NVDA add-on
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a stop that came just before the player took a piece of sound did not reach it, and the rest of the clause was heard. With NVDA's audio ducking on, that moment is 150 ms long
- **Now:** the player is stopped once more behind such a piece
- **Tests:** `test_cancel` (`tests/nvda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** on Windows: quick arrowing with the audio ducking on

### I-285 Laprdus played on the system's device, not on the one chosen in NVDA

- **Where:** the NVDA add-on
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the player was made without NVDA's output device, so whoever has NVDA in the headphones heard Laprdus from the speakers
- **Now:** it is given to the player, from the place each version of NVDA keeps it in
- **Tests:** `test_the_output_device_of_nvda` (`tests/nvda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** on Windows: another output device chosen in NVDA

### I-284 Half an emoji cost the whole text

- **Where:** the NVDA add-on; Linda read a question mark in its place
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a program that cuts a name short can leave half of an emoji, which cannot be written as UTF-8, and nothing of the text was spoken
- **Now:** the half is dropped, and the rest is spoken
- **Tests:** `test_half_an_emoji_costs_no_text` (`tests/nvda/test_driver.py`), `test_indexes` (`tests/linda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-283 The user's own entries of NVDA's dictionaries for 24/7 or °C had no effect

- **Where:** the NVDA add-on and the add-on for Linda; since I-196
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the signs were rewritten before NVDA applied the user's speech dictionaries, so an entry for *24/7*, *°C* or *5.a* found another sign there
- **Now:** they are rewritten behind the dictionaries, right before the symbols. NVDA's last spoken text, its speech viewer and braille have the text as written again, and Slovenian text is treated alike with the automatic language switching off: two points of I-235
- **Checked:** with the real code of NVDA 2019.3.1, 2023.3.4, 2025.3.3 and 2026.3.3 and in Linda itself
- **Tests:** `test_user_dictionaries` (`tests/nvda/test_global_plugin.py`), `test_the_text_before_linda` (`tests/linda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** in Linda or NVDA: an entry for *24/7* in the default dictionary

### I-282 A long line of dates held NVDA for half a minute

- **Where:** the NVDA add-on and the add-on for Linda
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** for each date in a line everything before it was looked through for the word *telefon*: 30 s for 100 kB
- **Now:** the last 40 characters: 0.05 s
- **Tests:** `test_dates` (`tests/nvda/test_global_plugin.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-281 A sign that NVDA leaves out joined two numbers

- **Where:** the NVDA add-on and the add-on for Linda, with the punctuation off or at "some"
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *160×200* and *125;300* were one number of thousands (*sto šezdeset tisuća dvjesto*), *(+20 €)* was *minus dvadeset eura*, *XVI.-XVII. stoljeće*, *u 18. st., kada* and *„do 18.2.“* lost their periods, and the rules for the percent sign did not know Cyrillic
- **Now:** blanks go around such a sign, the bracket before a plus goes, and the periods are carried; the one at the end of a quotation with a sign that says so, since *„Imam ih 5.“ rekao je* is *pet*, not *peti*
- **Checked:** 64,347 lines of programs with numbers, and 154,000 lines after a second look, in the symbol tables of NVDA 2019.3.1, 2023.3.4, 2025.3.3 and 2026.3.3
- **Tests:** `test_signs` (`tests/nvda/test_global_plugin.py`), `the_carried_signs_of_a_number_are_themselves_again` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear in NVDA or Linda with the punctuation off: *Madrac 160×200 cm*, *(+20 €)*, *XVI.-XVII. stoljeće*

### I-280 Smaller faults in the numbers

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** 1 and 2 did not agree across an adjective or an abbreviation (*u jedan velikoj sobi, dva SMS poruke, dva e-poruke*), nor in a text of capitals (*POGINULE 2 OSOBE*); *od 08 do 16 sati* had *nula osam*; a name or a chain had a *do* (*Core i7-8700*, *4-2-3-1*, *Zapisnik 12-2023*); Slovenian had *v zadnjih pet letih* and *do tri dni*
- **Now:** they agree, the hour has no zero, and a name, a chain and a document's number are no ranges; the number of a label stays what it is (*broja 1 svjetskog tenisa, KORAK 2 ODABERITE*); *Do 15. pošaljite zahtjev* is *do petnaestog*; Slovenian *v zadnjih petih letih, do treh dni*. Of the numbers that SUK 1.1 has in words 1,263 of 1,478 are read as they are written there, 1,191 before
- **Tests:** `one_before_an_adjective_or_an_instrumental`, `what_is_counted_behind_an_adverb_an_abbreviation_and_a_hyphen`, `names_chains_products_and_hours`, `a_slovenian_number_in_an_oblique_case`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Imaš 2 SMS poruke*, *Radi od 08 do 16 sati*; by the Slovenian tester: *v zadnjih 5 letih*, *do 3 dni*

### I-279 *1. lipnja–31. kolovoza* with a dash that is glued to the month

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the en dash of the typesetters counted as a letter, so *lipnja–31* was one word: *jedan lipnja trideset jedan.*, a stop, *kolovoza*; *6 mjeseci–2 godine* had *dva godine*
- **Now:** a dash ends a word as the hyphen does: *prvog lipnja – trideset prvog kolovoza*, behind *od* with *do*
- **Tests:** `a_dash_written_on_to_a_word_ends_it`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *od 1. lipnja–31. kolovoza*

### I-278 Ordinals did not agree with the gender of their noun

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the last letter of the noun alone decided the ending: *Počinje 1. faza* was *prvog faza*, *na 3. poziciju* *trećem poziciju*, *u svom 2. mandatu* *drugu mandatu*, *na 2. listi* *dva listi*; Slovenian *1. naslov* *prvih naslov*, *za 1. odločitev* *za prvih odločitev*
- **Now:** the gender of the noun and the word before the number decide. Of the ordinals that the treebanks have in words, Croatian and Serbian have 552 of 565 as they are written there (505 before), Slovenian 608 of 680 (563 before)
- **Checked:** by a second look at the fix on some five million sentences of the collection OPUS, which found the nouns the rules had wrong (*komandant 5. puka, na 3. kolosijeku*); of 222 Croatian readings worse than before 49 were left, mostly of garbled text
- **Tests:** `an_ordinal_agrees_with_the_gender_of_its_noun`, `a_slovenian_ordinal_agrees_with_its_noun`, `nouns_labels_and_adverbs_that_the_agreement_leaves_alone` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Počinje 1. faza*, *na 3. poziciju*, *u svom 2. mandatu*; Slovenian *na 3. stran*

### I-277 *u 1 trenu* was *u jednu trenu*

- **Where:** every platform; Croatian, Serbian, Bosnian; since I-198
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a masculine or neuter noun in *-u* behind 1 was taken for the accusative of a feminine one where the lists did not know it: *u jednu trenu, na jednu dlanu, u jednu kinu*, and in Serbian *u jednu minutu* (a masculine *minut* there)
- **Now:** *u jednom trenu, na jednom dlanu*, Serbian *u jednom minutu*: the commonest nouns of hrLex and srLex 1.3 that were wrong are in the lists
- **Tests:** `one_before_a_masculine_or_neuter_noun_in_u`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *u 1 trenu*

### I-276 *05. siječnja* was *nula pet*, and the sentence ended behind it

- **Where:** every platform; all four languages. Clocks and programs write the day so
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *05. siječnja 2026.* was *nula pet.*, a stop, *siječnja*; *od 01. do 05. svibnja* *od nula jedan. do nula pet.*; the year behind a month in another case was a cardinal (*29. decembar 2026.*, *u srpnju 2024.*), and so was the one behind a shortened month (*5. sij 2026.*)
- **Now:** *petog siječnja dvije tisuće dvadeset šeste*, *od prvog do petog svibnja*, *u srpnju dvije tisuće dvadeset četvrte*. *U svibnju 1500 ljudi* stays a count, but a number from 1901 on behind a month is its year (*u ožujku 2007 godine*)
- **Tests:** `a_day_with_a_zero_before_the_name_of_its_month`, `the_year_behind_a_month_in_every_case`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Danas je 05. siječnja 2026.*

### I-275 Fractions, powers and other signs were passed over

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *1½ kg* was *jedan kg*, *5 µg* five grams, *65 m²* metres, *CO₂* *co*, *10 ± 2* *deset dva*; *§, –, —, …, „, ½* and twenty more were silent when spelled in Croatian, Serbian and Bosnian, and the Bosnian *€* alone was *evra* beside *2 eura*
- **Now:** *jedan i pol kg, pet mikro ge, em na kvadrat, ce o dva, plus minus* (`text/numbers/signs.rs`), and every one has its name when spelled
- **Tests:** `signs_of_amounts_are_said` (`src/common/text/numbers/signs.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear, but not in Linda or NVDA with the punctuation off (I-324): *Dodaj 1½ šalicu*, *65 m²*, *CO₂*

### I-274 A flag alone was silent, and long texts were slow with the emoji on

- **Where:** every platform, with the emoji on
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** an emoji of several characters (a flag, a woman at a computer) sent alone was spelled character by character, and none of them has a name; the search for emoji took a second for 100 KB; a character that SSML spells (`say-as`) began the song of a singing preset anew
- **Now:** such an emoji is one character; the search takes 10 ms
- **Tests:** `an_emoji_of_several_characters_is_spelled_as_one` (`src/common/engine.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: the flag 🇭🇷 alone, with the emoji on

### I-273 A tick at the end with a raised bass, and with a letter of a singing voice

- **Where:** the recorded voices with the bass above 50 %; the singing presets with a hall, most of all when spelling
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the filter's ringing and the hall were cut off at the last sound: a jump of up to a tenth of full scale
- **Now:** both fade out in the last 10 ms
- **Checked:** the last sample of a clause fell from 2,897 to 13 of 32,767, that of a spelled letter from 8,171 to 166
- **Tests:** `a_raised_bass_does_not_end_in_a_tick` (`tests/recorded.rs`), `a_singing_preset_does_not_end_in_a_click` (`src/common/engine.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: Josip with the bass at 100 %

### I-272 Josip was silent for seconds before a long line without punctuation

- **Where:** the recorded voices
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the whole line was one clause, whose time grew by the square: 5.1 s for 2,000 words. A stop had no effect meanwhile, with 6,000 words for up to 28 s
- **Now:** it is spoken in breath groups of at most 48 words, as the formant voices do, each ending as before a comma but without a pause. A group does not end in a word of one letter (*s, k, u*), which was read as a letter there
- **Checked:** 2,000 words in 2.3 s, 6,000 stopped within a tenth of a second; 7,198 renderings of shorter clauses, in every voice, are the same sample for sample
- **Tests:** `a_long_line_of_a_recorded_voice_can_be_stopped` (`tests/recorded.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: Josip with a very long sentence

### I-271 The ligatures of a PDF file were lost

- **Where:** every platform
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *ﬁlm* was *el em*, *konﬂikt* *konikt*
- **Now:** ﬁ, ﬂ, ﬀ and the others are their letters
- **Tests:** `src/common/text/characters.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-270 Three periods and marks before an emoji were read by name

- **Where:** every platform
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *Ne znam...možda* was *točka točka točka*, and *Hvala!👍* *uskličnik*
- **Now:** three periods end the clause whatever follows, and so does a mark before a sign that is no part of a word
- **Tests:** `src/common/text/clauses.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Ne znam...možda*, *Hvala!👍*

### I-269 An item did not begin a sentence

- **Where:** NVDA and Linda; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** behind another item the button *Zatvori* had the accent of *he closes* and the link *V košarico* a spelled *ve*, where both are right alone
- **Now:** an item is read as it is alone, with no pause added. The first version of this fix made a letter of a preposition before a link (*u suradnji s   poveznica   Hrvatskim savezom* had an *es*); found the same day, before any release, by comparing the readings of the manuals cut into items
- **Tests:** `an_item_of_a_screen_reader_opens_a_sentence` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear in NVDA or Linda: a button *Zatvori* reached with Tab

### I-268 A number was joined with the number of the next item

- **Where:** NVDA and Linda, which put three blanks between two items; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *stupac 2* and *350* was *stupac dvije tisuće tristo pedeset*, *Kruh*, *2*, *150 €* a price of 2,150 €, and *Rezultat 1* before a link *jedna poveznica*
- **Now:** nothing is counted, joined or declined over three blanks, a tab or a line
- **Tests:** `src/common/text/numbers/tests.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear in NVDA or Linda: a table with numbers in neighbouring columns

### I-267 The dictionary's entries for abbreviations spoiled other words

- **Where:** every platform; the bundled pronunciation dictionary
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *HR, RS, TV, MS, ZG, BG, BH, DM, TTS* and *NLO* were entries for any letter case: *www.index.hr* ended in a sentence of its own, *TV program* had the *te* unstressed, *32 ms* was *trideset dva em es* for *dvije*, and the *O* of *NLO* was the preposition
- **Now:** the engine spells them by itself, so the entries are gone; *nlo* is *NLO*
- **Tests:** `bundled_ok_and_nlo_replacements_are_case_insensitive_whole_words` (`tests/formant.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *www.index.hr*, *TV program*, *NLO je sletio*

### I-266 A message without a sound ended Orca's Say All

- **Where:** Linux, Speech Dispatcher
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a line of signs only was answered as a stopped one, at which Orca stops reading the document
- **Now:** it is answered as one that began and ended
- **Tests:** the unit tests of `src/platform/linux/speechd/src/main.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** Orca's Say All over a line of dashes

### I-265 A voice Laprdus does not have made the Speech Dispatcher module silent

- **Where:** Linux, Speech Dispatcher
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** a program that asked for a voice by a name of another module, or for *FEMALE2*, got an error for its whole block of settings, and Speech Dispatcher then sent it nothing to say
- **Now:** the voice in use stays, and the other settings of the block are taken
- **Tests:** the unit tests of `src/platform/linux/speechd/src/main.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** Orca with a voice of another module saved

### I-264 Slovenian short words in capitals were spelled

- **Where:** every platform; Slovenian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *VHOD IN IZHOD* was *vhod i-en izhod*; *OB, UR, VSTOP, VZHOD* were spelled as well
- **Now:** they are the words
- **Tests:** `short_words_in_capitals_are_words` (`src/common/languages/sl/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by the Slovenian tester: *VHOD IN IZHOD*, *VSTOP PROST*

### I-263 A month in capitals changed the words around it

- **Where:** every platform; since I-238 and I-253
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** in *ISPIT 12. TRAVNJA OD 9* the word *OD* was spelled, *JESTE LI VI SPREMNI? Prijavite se.* had *šest* for *VI*, and in Slovenian *1. Julija Novak* was *prvega julija*
- **Now:** a sentence is in capitals when most of its words are, whatever month or number stands in it; a name behind *1.* is no month
- **Tests:** `a_month_in_capitals_does_not_change_the_words_around_it` (`src/common/text/numbers/spacing.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *ISPIT 12. TRAVNJA OD 9*, *JESTE LI VI SPREMNI? Prijavite se.*

### I-262 Ranges with blanks around the dash

- **Where:** every platform; since I-237, and older for the prices
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** two blanks before the dash made a minus of it (*od 100  - 200*), and so did a share before a price (*Popust od 20% - 49,99 €*); *od 100 € - 200 €* had no *do*; *između 08 - 10* was *osam do deset*; *između 8.00 i 16.00* had a *točka*; *15. III. - 20. III.* and *1:25 000 - 1:50 000* were read as something else
- **Now:** any number of blanks, one unit or a price on both sides, and the word that goes with the preposition (*od ... do, između ... i*; Slovenian *med ... in*)
- **In NVDA and Linda** with the punctuation off *od 20% - 49,99 €* was *od dvadeset do četrdeset devet eura* after that, since they leave the percent sign out: the add-ons carry it there too (found in the check of the listening test)
- **Tests:** `a_dash_with_blanks_joins_only_what_is_a_range` (`src/common/text/numbers/spacing.rs`), `test_signs` (`tests/nvda/test_global_plugin.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *od 100 € - 200 €*, *između 08 - 10 sati*, *Popust od 20% - 49,99 €*

### I-261 *Je l' dolaziš?* with a spelled *l*

- **Where:** every platform; Croatian, Serbian, Bosnian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *je el dolaziš*
- **Now:** the *l'* is *li* without its vowel, *jel dolaziš*
- **Tests:** `the_elided_li_is_no_letter` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-260 CRM, DRM, CRC, SRT and HRK were read as words

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** three capitals with an *r* between two consonants were taken for a word with a syllabic *r*, as *TRG* is
- **Now:** they are spelled, unless the language has the word (*TRG, KRV, VRH, SMRT*): `CRC_WORDS` in `words.rs`
- **Tests:** `abbreviations_with_an_r_between_consonants_are_spelled` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *CRM sustav*, *Glavni TRG*

### I-259 A minus sign glued to another sign was lost

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *T=-5 °C* was plus five degrees, and *5-3=2* *pet tri jednako dva*
- **Now:** a minus behind *=, <, >, (* and the like is read, and so is the one of a calculation (`text/numbers/formulas.rs`). *5 - 3 = 2* with blanks is *pet minus tri = dva* too: I-106 had left it as it was, in a row of its test
- **Tests:** `src/common/text/numbers/formulas.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *T=-5 °C*; *5-3=2* where the equals sign reaches Laprdus, so not in Linda with the punctuation off (I-324)

### I-258 *br.5* and *dr.sc.* with a spoken period

- **Where:** every platform; Croatian, Serbian, Bosnian, Slovenian
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *br.5* was *be er točka pet* (*br.15* was right), *dr.sc.*, *dipl.ing.* and *str.7* had a *točka* as well: a short word behind the period was taken for the ending of a file's name
- **Now:** the period of an abbreviation is silent, with a blank behind it or without
- **Tests:** `src/common/text/clauses.rs`, `src/common/text/numbers/tests.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *br.5*, *dr.sc. Ivan Horvat*

### I-257 An address lost its period where its part was longer than five letters

- **Where:** every platform; all four languages
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** *www.zagreb.hr* was *ve ve ve*, a stop, *zagreb točka ha er*, and *ivan.horvat@gmail.com* two sentences; *.gitignore* lost its period too
- **Now:** every period inside a web or e-mail address and at the beginning of a name is read (`text/addresses.rs`)
- **Tests:** `src/common/text/addresses.rs`, `src/common/text/clauses.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *www.zagreb.hr*, *ivan.horvat@gmail.com*

### I-256 A user's entry that ignores case missed the capitals with a hook

- **Where:** every platform; the user's pronunciation dictionary, and the spelling dictionary for a letter of either case
- **Reported:** an eighteenth code review of `beta`, 2026-12-29
- **Was:** the entry *čičak* did not match *Čičak*, nor *šuma* *ŠUMA*, nor any Cyrillic word that begins with a capital, though the guide says that letter case does not matter unless the entry says so: the pattern library is built without the tables of Unicode and knew only A to Z
- **Now:** every letter matches in both cases. An entry for a part of a word no longer takes time by the square of the text either
- **Tests:** `src/common/dictionary/pronunciation.rs`
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: an entry *čičak* with another reading, and the text *Čičak*

### I-236 A long line of numbers with commas was read for seconds

- **Where:** every platform; all four languages
- **Reported:** a seventeenth code review of `beta`, 2026-12-28
- **Was:** for every comma between single digits the rules went back over all the numbers before it: 6.4 s for 100 kB of *1,5 1,5 1,5*
- **Now:** they look at no more than the numbers near it: 0.1 s
- **Checked:** the time of twenty kinds of long lines, the old build and the new on one machine
- **Tests:** `a_long_line_of_decimals_is_read_at_once` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-234 The speed and pitch of a `settings.json` written by hand were ignored

- **Where:** SAPI5, the NVDA add-on, Speech Dispatcher and the command-line program
- **Reported:** a sixteenth code review of `beta`, 2026-12-28
- **Was:** a file without `speech.inflection_level` was taken for one of version 1.0, whose speed and pitch do not count unless forced; so one of version 2.0 that only leaves that key out, as one written by hand does, had no speed and no pitch
- **Now:** it is of version 1.0 by its `version`, or without one by the old key `speech.inflection`
- **Checked:** the NVDA driver ran on Linux with the C API library in place of the DLL: the old one ignored the speed of both such files, the new one reads it
- **Tests:** `a_file_without_the_inflection_level_keeps_its_speed` (`src/common/config.rs`), `test_the_speed_of_a_file_without_the_inflection_level` (`tests/nvda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-223 A long line of letters and digits without a blank was read for seconds

- **Where:** every platform; older than 2.0's Roman numerals
- **Reported:** a sixteenth code review of `beta`, 2026-12-28
- **Was:** for every number in it the rules went back to its beginning: 1.4 s for 18 KB of hexadecimal digits
- **Now:** no word is longer than 128 bytes to the rules: 0.04 s
- **Checked:** the time of one line, the old build and the new on one machine
- **Tests:** `long_lines_of_numerals_and_letters_are_read_at_once` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-222 A long line of Roman numerals was read for seconds

- **Where:** every platform; since I-220
- **Reported:** a sixteenth code review of `beta`, 2026-12-28
- **Was:** the same for every *V* in a line of them, back over the names before it: 3.6 s for 12 KB, 1.9 s for *II II II*
- **Now:** at most eight words of a name are looked at: 0.06 and 0.08 s
- **Checked:** the time of one line, the old build and the new on one machine
- **Tests:** `long_lines_of_numerals_and_letters_are_read_at_once` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-203 A long silence before a long text with many versions

- **Where:** every platform
- **Reported:** a fifteenth code review of `beta`, 2026-12-27
- **Was:** before the first sound the whole text up to each version (*Windows 8.1*) was put through the dictionaries: 2 s for 100 KB, 8 s for 200 KB, 34 s for 400 KB, and a stop had no effect meanwhile
- **Now:** only the last eight words before each version, all in one go: 0.09 s for 400 KB
- **Checked:** the time to the first sound, the old build and the new on one machine
- **Tests:** `the_versions_of_a_long_text_are_rewritten_once` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear

### I-192 The log of the Apple speech extension could hold spoken text

- **Where:** the Apple speech extension
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** the log wrote each tag of a request whole, and the `alias` of `<sub>` is text to be spoken; a comment and a CDATA section were written too
- **Now:** a tag is written from its name and a list of attributes that ask for something (rate, pitch, volume, language and the like); of any other attribute only the name
- **Checked:** by reading; the code is built only by the workflow
- **Test:** `theLoggedMarkupHoldsNoText` (`src/platform/apple/Laprdus/LaprdusTests/LaprdusTests.swift`)
- **Fixed in:** the commit of this entry
- **To confirm:** on the Mac, that the log of a request names no text

### I-168 `cargo xtask install` with a build target of its own

- **Where:** the build steps `build`, `install` and `dist` for Linux and macOS (`tools/xtask/src/install.rs`)
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** with `CARGO_BUILD_TARGET`, or `build.target` in a Cargo configuration file, Cargo builds into `target/<target>/release`, and the steps went on looking in `target/release`: they stopped, or installed the program of an earlier build that was still there without a word
- **Now:** Cargo itself says where the files it built are (`--message-format=json-render-diagnostics`), and a file it does not name is an error. `scripts/build-all.sh` no longer looks for them itself
- **Checked:** `install` and `build` on macOS with and without `CARGO_BUILD_TARGET`: the old step failed with it, the new one installs the same tree both times; `build --universal` makes the program and the library for both architectures
- **Tests:** `built_files_are_where_cargo_says` (`tools/xtask/src/install.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** a Linux package built with `CARGO_BUILD_TARGET` set

### I-150 Spanish: an IP address read as thousands

- **Where:** the engine, Spanish. The four other languages were confirmed on 2026-12-26
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Spanish:** its reader is its own and had the same fault (*ciento noventa y dos mil ciento sesenta y ocho millones*); fixed on `lang-es-419` (`in_ip_address()` in `languages/es/reading.rs`), *$1.200.100.200* and *1.200.100.200 pesos* stay amounts. Test: `decimal_signs_and_thousands` (`languages/es/tests.rs`)
- **To confirm:** by ear, with a Spanish listener

### I-134 Android: a slider moved twice quickly could jump back

- **Where:** the settings screen of the Android app
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** the value saved first came back from the storage while the second was still being saved, and was shown; the next step started from it (found by reading the code)
- **Now:** the saved values are shown once every change is saved. A change that could not be saved is taken back on the screen, with the error
- **Checked:** without the fix the new test fails with the slider at the first value
- **Tests:** `SettingsSavesTest` (a unit test of the Android app)
- **Fixed in:** the commit of this entry
- **To confirm:** the rate slider on a phone with TalkBack, several quick steps

### I-133 The command-line program ended with a panic at an argument that is not UTF-8

- **Where:** the CLI on Linux and macOS
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** `laprdus -i $'pri\xe8a.txt'` ended with exit code 101
- **Now:** the name of a file is taken as it is; in the text, what is not UTF-8 is a character that cannot be read
- **Tests:** `cli_takes_arguments_that_are_not_utf8` (`src/platform/cli/tests/cli.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing by ear: the test runs the program itself

### I-122 The dark mode test failed where Windows shows the access keys from the start

- **Where:** `tests/windows/test_configurator_dark_mode.py` alone; the Configurator was right
- **Found:** while testing I-121, 2026-12-25
- **Was:** *unticked looks as before* and *its access key is underlined* failed. The test took its first picture of the check box for one without access keys and focus, and Windows had opened the dialog with both shown, which it does at some times and not at others
- **Now:** the test hides the two before its first picture
- **Checked:** with both switched on before that picture the old test fails in these two checks, and the new one passes all 52
- **Fixed in:** the commit of this entry
- **To confirm:** the test on the maintainer's computer, at a time when Windows shows the access keys by itself

### I-116 A failed question to GitHub could have deleted add-ons the NVDA store links to

- **Where:** the nightly builds: the step that keeps the add-ons for the NVDA add-on store
- **Reported:** a ninth code review of `beta`, 2026-12-24
- **Was:** the step asked GitHub which versions the store has and took every failure (a rate limit, a server fault) for "none", so the cleanup after 14 days would have deleted the add-ons the store links to. In the same way, any failure of the question whether the night's add-on is there already counted as "not there", and a second nightly on one day could have replaced a file whose SHA-256 the store has. Neither has happened: Laprdus was not in the store on 2026-12-24
- **Now:** both are asked before anything is uploaded or deleted. Only GitHub's "not found" for Laprdus, while the folder of all add-ons answers, is a store without it; any other failure ends the step with a message, and "Re-run failed jobs" repeats it
- **Checked:** the step's own script with stand-ins for `aws`, `gh` and `date`; GitHub's real answer today is that "not found". Not run on GitHub
- **Tests:** `test_addon` of `tests/nightly/test_nightly_list.py`, which the Apple job of "Build and test" runs
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer: the step "The add-on for the NVDA add-on store" passes and the night's add-on is in `nvda/`

### I-113 A failed reading of the nights' list would have emptied the nightly site

- **Where:** the nightly builds: the step that makes the page
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** the list of the nights before was read from the site, and any failure (a server fault, no connection) was taken for a first night. The page and the list would have been written anew with one night alone, and the folders of the other nights would have stayed in the storage for good. It has not been seen to happen
- **Now:** the step asks the storage whether the list is there. Only a missing one is a first night; one that could not be asked for or read ends the step before anything is uploaded
- **Checked:** the step's own script with stand-ins for `aws`, `python3` and `git`. Not run on GitHub
- **Tests:** `tests/nightly/test_nightly_list.py`, which the Apple job of "Build and test" runs
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer, at the second one: the earlier nights are still on the page

### I-110 Android: a rate or pitch of 1.0 that had no effect came to life in 2.0

- **Where:** Android: an update from version 1.0
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** 1.0 used the rate and pitch for screen readers only when they were forced. 2.0 multiplies the screen reader's by them, so whoever had once moved a slider in 1.0, to no effect, would have had TalkBack faster or higher after the update. `settings.json` and the NVDA add-on have had a rule for this since 2.0 was begun; Android had none
- **Now:** an unforced rate or pitch of settings that only 1.0 wrote reads as normal, and the first change of any setting makes that permanent. A forced one stays
- **Not on iPhone and Mac:** there was never a version 1.0 for them (the maintainer, 2026-12-24). 3a503570 gave them the rule too. It would only have set the rate or pitch of a tester of 2.0 back to normal, where nothing else had been changed, so it was taken out the same day. No build for the testers had it
- **Limit:** a beta of 2.0 left no mark in the settings. Where the rate or pitch is all that was ever changed in one, and is not forced, it cannot be told from 1.0's and goes back to normal once
- **Checked:** by the unit tests of Android
- **Tests:** `SettingsRepositoryTest`, `SettingsMigratorTest`
- **Fixed in:** 3a503570
- **To confirm:** the maintainer, on an Android phone: an update over 1.0 with the rate moved and not forced

### I-105 The nightly looked for a TestFlight group named after a number

- **Where:** the nightly builds: the step that gives the iPhone build to the testers' groups
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** the step put the repository's variable `TESTFLIGHT_GROUPS` into an environment variable `GROUPS`. Bash keeps that name for the ids of the user's groups and does not take it from the environment, so the script got a number for the group's name and would have ended with "no TestFlight group ['20']", and the night with it. No nightly had got that far. Found while I-102 was fixed; it was not in the review
- **Now:** the variable is `TESTFLIGHT_GROUPS` in the step too
- **Checked:** `GROUPS=foo bash -c 'echo "$GROUPS"'` prints a group's id. The step itself runs only on GitHub, with the secrets
- **Tests:** `test_workflow_variables` (`tests/nightly/test_testflight_distribute.py`): no workflow sets a variable bash keeps for itself
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer, at the first one with the Apple secrets: the build reaches the testers' groups

### I-104 macOS: the removal script left an installation outside `/usr/local` where it was

- **Where:** macOS, the command-line tools of the tarball, installed under a prefix of the user's own
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** `./install.sh ~/.local` ended with the advice to remove it with `~/.local/share/laprdus/uninstall.sh`. That script knew nothing of where it lay: it looked in `/usr/local`, removed what was installed there, if anything, said "Done", and left the installation it was asked to remove
- **Now:** the installed script removes the prefix it lies in. The copy in the tarball removes `/usr/local` as before, and a prefix given to either comes first
- **Checked:** both scripts in a temporary folder, on Windows with `cp` in place of macOS's `ditto`; not on a Mac
- **Tests:** `tests/macos/test_tarball_scripts.sh`, which the Apple job of "Build and test" runs on macOS
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, on the Mac: `./install.sh ~/laprdus-test`, then the command it prints

### I-103 One passing fault of App Store Connect ended the nightly

- **Where:** the nightly builds, `scripts/testflight_distribute.py`
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** the script asks once a minute, for up to 75 minutes, whether Apple has processed the build. A single HTTP 500 or 503, a timeout or a dropped connection among those requests ended the script, and nothing of the night was published
- **Now:** such a request is sent again after 5, 15, 30, 60 and 120 seconds. An answer that will not change (400, 401, 403, 404, 409) ends the run at once, as before. Before a request that changes something is sent again, the script looks whether the first one had arrived
- **Checked:** against a server on this machine that stands in for App Store Connect: 429, 500, 502, 503, 504, a connection dropped before and after the request was carried out, an error page cut off in the middle. App Store Connect itself was not asked
- **Tests:** `test_faults` (`tests/nightly/test_testflight_distribute.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** nobody can on purpose; the tests are the check

### I-102 A nightly that failed after its TestFlight upload could not be repaired

- **Where:** the nightly builds, the iPhone app
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** the build number is the count of the commits, and App Store Connect takes a number once, unless it could not process the build. When anything failed after the upload, neither a re-run of the failed job nor the next night with nothing new on `dev` could go through: both uploaded the same number again and were refused
- **Now:** the workflow first asks App Store Connect whether it has the build (`testflight_distribute.py --state`) and uploads only one it does not have or could not process. The distribution then goes on with the build that is there and does what is still to be done: a group that has it is passed over, a build submitted already stays so
- **Checked:** the script against the stand-in for App Store Connect of I-103: a first run, the same run again, a run after one that ended between two groups. The workflow's step runs only on GitHub, with the secrets
- **Tests:** `test_state`, `test_distribution` (`tests/nightly/test_testflight_distribute.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer, at the first one with the Apple secrets: "Re-run failed jobs" of a night whose upload went through

### I-101 The Linux packages of a new version could be built from the old version's sources

- **Where:** the build of the Linux packages in containers, `scripts/linux-packages.sh`, on a developer's machine. GitHub starts from an empty folder
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** every version's source tarball stays in `dist/linux-packages/`, and `build.sh` took the first by name. With `laprdus-2.0.0.tar.xz` still there, the packages of 2.1.0 were made from 2.0.0, and their tests passed, since they check that the package works and not which version it is
- **Now:** `linux-packages.sh` hands `build.sh` the name of the tarball it has just made, and `build.sh` builds nothing without one
- **Checked:** the two scripts with a stand-in for Docker and a tarball of an older version in the folder: the older one was taken before, the new one now. There is no Docker on this machine, so no package was built
- **Tests:** none of their own; every package build of the "Linux packages" workflow goes through the changed lines
- **Fixed in:** the commit of this entry
- **To confirm:** the workflow after the push; then the maintainer, at the next build of the packages on the Mac

### I-100 The length of a silence of more than 194 seconds ran over

- **Where:** the engine's count of a pause's samples, and the SAPI5 driver. No text through Windows' own SAPI reaches it: SAPI cuts a `<silence>` and a `<break>` at 65.5 seconds before a voice sees them (tried with 70 and 200 seconds, the same with another vendor's voice), and the engine's own pauses are shorter. Only a program that calls the driver without SAPI could
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** the length in samples was counted in 32 bits, which run over at 194.8 seconds: a silence of 200 seconds would have lasted five. The driver also made a silence whole before it handed the first of it over
- **Now:** lengths are counted in 64 bits (`samples_in()`), and a silence goes out in the pieces speech goes out in, so a stop ends it at once
- **Checked:** the 64-bit driver itself, called as such a program would: a silence of 200 seconds gives 200 seconds of audio, and an abort ends the longest one at once. The golden corpus has the same samples as before
- **Tests:** `a_long_silence_has_its_whole_length` (`src/common/lib.rs`), `a_long_silence_is_written_piece_by_piece_until_the_host_stops_it` (`src/platform/windows/sapi5/src/lib.rs`), two cases of `tests/windows/test_sapi5_driver.py`
- **Fixed in:** the commit of this entry
- **To confirm:** nothing to hear in ordinary use; the tests are the check

### I-99 After a fault in the middle of a text with markup every later text was read as that one

- **Where:** the hosts that keep the engine after a panic: the SAPI5 voices, Android, and every program that uses the C API (NVDA, Apple). No panic of the engine is known since I-94
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** SSML and voice tags change the voice and the language for as long as their text is spoken, and in spelled text the rate, pitch and volume too, and the engine put the user's own back when the text ended or was stopped. A panic passed that over. The hosts catch it and go on with the same engine, so after one faulty text in Serbian by Stojan everything was read so until the host set the voice and the language anew; one that remembers the language it set does not. The Speech Dispatcher module makes a new engine (I-96) and was not affected
- **Now:** the engine puts the voice, the language, the settings and the pauses back before the panic goes on to the host (`Engine::guarded()`), whichever call it came in, so one change serves every platform
- **Checked:** a callback that panics at the first audio of texts with another voice, another language, another rate, spelled letters and voice tags, and of the pieces a host sends: the next text and the next spelling have the samples they had before the fault. The golden corpus with the engine before and after: 68,207 renderings, none moved
- **Tests:** `after_a_panic_the_engine_is_the_users_again`, `after_a_panic_in_spelled_text_the_settings_are_back` (`src/common/engine.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** nothing to hear without a fault; the tests are the check

### I-96 A panic of the engine ended the Speech Dispatcher module

- **Where:** Linux, the Speech Dispatcher module (`sd_laprdus`): Orca and every program that speaks through Speech Dispatcher
- **Reported:** a sixth code review of `beta`, 2026-12-23, as a question; the maintainer's answer of the same day: the module should catch one. No panic of the engine is known since I-94
- **Was:** the C API, the Android library and the SAPI5 driver catch a panic of the engine; the module did not. One in the middle of a message ended the module's process, before the message's `702 END` or `703 STOP`
- **Now:** every use of the engine runs under a guard (`Module::guarded`). A message the engine panics at ends as a stopped one does, with `703 STOP` after the audio sent until then, and the lines the server sent meanwhile are carried out as after any message; a setting the engine panics at is answered as a value that cannot be used (`303`), and the settings before and after it in the block hold. The module then goes on with the next message, **with an engine made anew**: voice, language, rate, pitch, volume and pitch range as the server asked for them last, the bundled dictionaries and the user's settings and dictionaries. The engine that panicked is not kept, since it stays wherever the panic left it: in the test the server had set Slovenian, the faulty message's markup asked for Croatian, and with the engine kept every later message was read in Croatian. A stop reaches the new engine too (`Stop`, which the thread that reads the server's lines holds). The panic's own message, with its place in the sources, is on standard error as before. A panic while the module starts is answered with `399 ERR CANT INIT MODULE`; one while the engine is made anew ends the process, as every panic did
- **Checked:** the program itself, before and after the change, on one session of the protocol (settings, text messages with and without markup, a character, a key, spelling mode, a stop in the middle of a long text, the voice list, a wrong setting): the same bytes on its output. With the fault of I-94 put back into a scratch copy of the engine, the program as it was ended with status 101 after `200 OK SPEAKING` and answered nothing more; the program now answers that message with `703 STOP`, speaks the next one with the samples it had before the fault, in the language and at the rate the server had set, does so again after a second such message, and ends at `QUIT` with status 0. The new test of a panic fails with the guard alone, without the new engine
- **Tests:** `a_panic_of_the_engine_costs_the_message_it_came_in`, `a_setting_the_engine_panics_at_is_refused_and_the_rest_are_taken` (`src/platform/linux/speechd/src/main.rs`): the module's own command loop, with a channel in the server's place
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, on Linux: Orca or `spd-say -o laprdus` speaks as before, a stop in the middle of a long text too (nothing new to hear; the tests and the workflow are the check)

### I-95 `cargo xtask` passed over every argument it did not know

- **Where:** the build: every step of `cargo xtask`. The command lines of the repository's packages, scripts and workflows are taken as before; `--locked` now reaches Cargo in the two Windows steps
- **Reported:** a sixth code review of `beta`, 2026-12-23
- **Was:** a step looked for its options by their exact name and passed over everything else. `cargo xtask install --destdir=pkg --prefix=/usr`, or a mistyped `--dest-dir pkg`, went on with the defaults: it installed into `/usr/local` of the machine it ran on, as root where it was run so, and left the package's folder empty. `windows` and `windows-legacy` read no option at all, so the workflow's `cargo xtask windows --locked` built without `--locked`
- **Now:** an option's value follows it or an equals sign (`--prefix /usr`, `--prefix=/usr`). A step ends with an error, before it builds or writes anything, for an argument that is not an option of its own (`build` and `dist` take no `--prefix`), for an option without a value, with an empty one (a shell variable that is not set) or given twice, and for a value given to a flag. `windows` and `windows-legacy` take `--locked`, `--offline` and `--frozen` and hand them to Cargo, as `build`, `install` and `dist` do
- **Checked:** on macOS, `cargo xtask install --destdir=<a scratch folder> --prefix=/usr --locked` puts the tree under that folder and nothing into `/usr/local`; each refused form ends with its message and nothing built. With `--locked` the lock file is accepted as it is by the stable Cargo and by the pinned nightly with `-Zbuild-std` (a check of the engine for `x86_64-win7-windows-msvc`). The Windows steps do not build on a Mac: what they hand to Cargo has a test, and their build is the workflow's
- **Tests:** `an_options_value_follows_it_or_an_equals_sign`, `a_step_refuses_what_is_no_option_of_its`, `the_repositorys_own_command_lines_are_taken`, `the_windows_steps_hand_cargos_flags_on` (`tools/xtask/src/main.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, at the next build on Windows and of a Linux package: the steps run as before

### I-94 An SSML date whose format named the year twice was not spoken

- **Where:** every platform (the engine), for a text that is SSML; the SAPI5 voices also for a date context of SAPI (`date_ymy`)
- **Reported:** a sixth code review of `beta`, 2026-12-23
- **Was:** `<say-as interpret-as="date" format="ymy">20261225</say-as>`, and every format that names the year twice with the day or the month between them (`ydy`, `yymy`, `ymmy`), cut the eight digits as ten, and the engine panicked. The command-line program ended with an error; where a panic is caught (the C API, Android, SAPI5) nothing of the utterance was spoken; the Speech Dispatcher module caught none (I-96). With the parts written apart (`25.12.25` as `dmd`) the first of the two was taken and the last number dropped
- **Now:** a format that names a part twice with another between them is no order of a date, and the text is read as it is written. The cut itself can no longer go past the end of the text
- **Checked:** the command-line program on `ymy`, `ydy` and `yymy`: an error before, the number spoken now. Every format of up to six letters on ten texts: no panic, and the formats that are an order give the dates they gave. A text without SSML does not reach this code
- **Tests:** `no_format_of_a_date_costs_the_text` and two rows of the `say-as` test (`src/common/markup/tests.rs`), `a_date_in_no_order_is_read_as_it_is_written` (`tests/markup.rs`), a row of `what_is_asked_of_words_leaves_their_sentence_whole` (`src/platform/windows/sapi5/src/runs.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer (nothing to hear in ordinary use; the tests and the workflow are the check)

### I-93 Slovenian: a private use character in the text changed how a clause was read

- **Where:** every platform (the engine), Slovenian
- **Reported:** a fifth code review of `beta`, 2026-12-23
- **Was:** the five marks the engine puts at the end of a Slovenian clause (a clause of *da* follows, the sentence is a question or an exclamation, the clause is an address or a request) were the private use characters U+E000 to U+E004, and the front end took any of them at the end of a clause for its mark, whoever had put it there. An icon font can put such a character into the label of a button or a menu: *Meni* followed by U+E000 was read as the verb *méni* instead of the menu, *Lahko delo opravi vsak* followed by U+E001 and a period as inside a question
- **Now:** the marks are Unicode noncharacters, U+FDE8 to U+FDEC, as the shared marks of `src/common/text/marks.rs` are, and none of theirs (those count up from U+FDD0; U+FDE8 to U+FDEF is set aside for Slovenian, and is free in `dev` and the language branches too). A private use character is an unknown sign like any other: the clause is read as without it
- **Checked:** every rendering of the golden corpus old against new, 68,207, among them all 9,066 texts in Slovenian: the same hashes. The new tests fail on the code before. Nothing new to hear: Slovenian reads as it did
- **Tests:** `a_private_use_character_is_no_clause_mark` (`src/common/languages/sl/tests.rs`), the last rows of `slovenian_reads_a_word_by_the_clause_after_the_comma` (`tests/formant.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer (nothing to hear; the tests and the workflow are the check)

### I-91 The Windows programs and the Apple engine were taken from `target/` whatever folder Cargo built into

- **Where:** the build: `cargo xtask windows`, `windows-legacy`, `install` and `dist`, and the "Build the Rust engine" phase of the Apple app. Nothing changes for a build into `target/` of the repository
- **Reported:** a fifth code review of `beta`, 2026-12-23
- **Was:** after the build, `windows` and `windows-legacy` copied the driver, the CLI and the Configurator from `target/` of the repository, and `build-rust-engine.sh` took the engine's library from there. `install` and `dist` knew of `CARGO_TARGET_DIR`, but not of `build.target-dir` of a Cargo configuration file. With Cargo told to build elsewhere and an earlier build still in `target/`, the old programs were staged in `dist/`, and the installer and the NVDA add-on shipped them, without a word; with nothing there the copy failed with "No such file" and no path
- **Now:** these steps and the script ask Cargo where it builds (`cargo metadata`), so every way of naming the folder is followed. A program that is not there is named with its path
- **Checked:** on macOS, `cargo xtask install` into a scratch folder with `CARGO_TARGET_DIR` and with `CARGO_BUILD_TARGET_DIR` (the same as `build.target-dir`) set: the installed CLI and library are those of that folder; with the second the code before installed those of `target/`. The Apple script with `CARGO_TARGET_DIR` set and without. The Windows steps do not build on a Mac: their copying has a test, and the build on Windows is the workflow's
- **Tests:** `the_target_folder_is_the_one_cargo_builds_into`, `windows_programs_are_staged_from_cargos_folder` (`tools/xtask/src/main.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, at the next build on Windows: `cargo xtask windows` and `windows-legacy` stage the programs as before

### I-83 iPhone: the Settings tab scrolled slowly and had too much space between its controls

- **Where:** the Apple app
- **Reported:** the maintainer, 2026-12-23: with VoiceOver, scrolling the Settings tab with three fingers lags, or there is more space between the controls than in Apple's own Settings and other apps, so that it takes more scrolling
- **Was:** every setting was on one tab, 17 sliders and 9 switches: five screens long at the normal text size, 8.5 screens at a larger one, 8 scrolls with three fingers from the top to the end. Under most controls stood two or three lines of explanation, hidden from VoiceOver because it reads them as the hint: for a finger they were empty space. It was not lag: measured on a phone with VoiceOver on, no frame was dropped on any page. A scroll takes a quarter of a second each time, which is the system's own animation, and there were too many of them. The rows' spacing is the system's.
- **Now:** the tab has the voice, the language, the rate, pitch and volume and the switches, under two screens at the normal text size, 3 at the larger one, 2 scrolls to the end; "More voice settings" (1.6 screens, 2.5 at the larger size) and "Reading pauses" (1 and 1.4) open from it. The explanations are the hints alone, and a section has one short note below it. A step of a slider costs the processor about a third less, since fewer rows follow it. On the iPhone and iPad the name of a "Restore default" button is no longer its hint too. The Speak button has the Liquid Glass look on iOS and macOS 26 and later; the bars and controls had it already, and the app followed the system's dark mode already.
- **Checked:** the length and the scrolling on a phone with VoiceOver on, before and after; in the simulator on iOS 26.5 and 27.3 every screen in light and dark at the normal and the largest text size; every control and every restore button is a stop with its name, value and hint; every slider lands on whole steps. Not on iOS 16 to 18
- **Tests:** none of its own: the layout; `LaprdusTests` pass
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, with VoiceOver on the iPhone

### I-23 Android: a dictionary written while the speech service was not running was not heard

- **Where:** Android, the speech service
- **Reported:** found on 2026-12-02 by the instrumented tests on the S22, run in another order (on `lang-pl`): `aSlovenianUserEntryAppliesInSlovenianOnly` fails after `SlovenianSpeechInstrumentedTest` or `PolishSpeechInstrumentedTest`, and passes alone or first
- **Was:** the service reloaded the user dictionaries when `DictionaryRepository.changes` moved, but dropped the count it found when it started (`drop(1)`), and a service started again in the same process found its engine's voice loaded and did not read the dictionaries (`ensureConfiguredVoiceLoaded()`). The engine (`LaprdusTTS.service`) outlives the service. So an entry written while no client was bound (TalkBack on another engine, the app open) was not heard until the next write. The same held for the user dictionaries switch turned while the service was stopped.
- **Now:** each engine keeps what it last read its dictionaries from: the count of writes, the folder and the switch (`DictionarySource`, taken before reading, so a file written during the read is read again). `LaprdusTTS.reloadDictionariesIfStale()` reads them again when any of the three differs. The service calls it from `ensureConfiguredVoiceLoaded()` (so before the first utterance of a service started again, synchronously) and on every count of `changes`, the first included; the app's preview (`TTSViewModel`) on every count too. An engine without a voice reads nothing: its first `setVoice()` reads them. Checked on 2026-12-16 on `lang-wip` (670bebd, which has this fix), built on the Linux laptop: the unit tests, 356 of 356; lint without errors; on the S22 (Android 16) by `am instrument`, `SlovenianSpeechInstrumentedTest`, `PolishSpeechInstrumentedTest` and `LaprdusTTSEngineEndToEndTest` in that order, 12 of 12, `aSlovenianUserEntryAppliesInSlovenianOnly` and the new test among them; the six other non-UI classes, 59 of 59; no crash in the phone's log. Not run: the two UI classes (`SettingsScreenAccessibilityTest`, `TalkBackSpeechTest`), and the new test on a build without the fix. Tests: `DictionarySourceTest` (unit), `LaprdusTTSEngineEndToEndTest.anEntryWrittenWhileTheServiceIsStoppedIsHeard` (instrumented: a client, then none for two seconds, the entry written, a new client hears it without another write). `.claude/rules/android.md`, "The app and the TTS service".
- **Fixed in:** 310c9b9
- **To confirm:** the maintainer, by ear on the S22: with TalkBack on another engine, save a dictionary entry in the app, switch TalkBack to Laprdus, and the entry is heard without another save. The tests above passed

### I-74 The pause getters answered pauses that were not spoken

- **Where:** every platform (the engine); reached through the C API, by a program other than ours
- **Reported:** a fourth code review of `beta`, 2026-12-16
- **Was:** the engine kept the pauses after a sentence, a comma and a new line twice: in its parameters, which the getters answer and the pause setters start from, and in a copy, which was spoken. `Engine::set_params()`, which is meant to leave those pauses to their setters, left the copy and wrote the parameters. So after `laprdus_set_comma_pause(h, 500)` and a `laprdus_set_voice_params()`, `laprdus_get_comma_pause()` answered 100 while a comma still paused for 500 ms, and a `laprdus_set_sentence_pause()` after that put the 100 in force. None of the Laprdus programs does that: each sets its parameters one by one, or sets the pauses right after `set_params()`.
- **Now:** the pauses are kept once, in the parameters. `set_params()` takes every parameter but those three pauses, which stay as their setters left them; the spelling pause is taken, as before. The header says so at `laprdus_set_voice_params`. Nothing sounds different for a program that set no pause after such a call. Checked: on the engine before the fix both new tests fail, the engine answering 100, 100, 100 for pauses of 700, 500, 300, and they pass now; all 68,207 renderings of the golden corpus have the hash they had. Tests: `set_params_leaves_the_clause_pauses_to_their_setters` (`src/common/engine.rs`), `the_pause_getters_answer_the_pauses_that_are_spoken` (`src/platform/c_api/tests/c_api.rs`). `.claude/rules/synthesis.md`, "The pauses after clauses have setters of their own".
- **Fixed in:** 825c1e6
- **To confirm:** the maintainer (nothing new to hear: the pauses of the settings are what they were)

### I-69 Without a settings.json that can be written, the user's dictionaries were not loaded

- **Where:** Windows SAPI5, Linux (Speech Dispatcher), the command-line program, hosts of the C API
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** when there was no `settings.json` and none could be written (a configuration folder that cannot be written to), `Engine::load_user_config()` returned before it loaded the user's dictionaries, and the SAPI5 driver and the command-line program skipped them the same way: `user.json`, `spelling.json`, `emoji.json` and `accents.json` of that folder did not apply. I-62 had closed this for the NVDA add-on alone; version 1.0 had it everywhere.
- **Now:** the settings are the defaults then, and the user's dictionaries are loaded all the same. `Engine::load_user_config()` applies the configuration whatever `load_settings()` returns and still returns false when no default file could be written, so `laprdus_load_user_config()` still answers `LAPRDUS_ERROR_LOAD_FAILED` there, now with the defaults applied and the dictionaries loaded (the header says so); the SAPI5 driver's `Voice::new()` and the command-line program apply the configuration always. A host that had set a rate before a call that fails gets the default rate, as after a call that succeeds without a file. Checked: with `user.json` in a folder that cannot be written to, the command-line program before the fix speaks without the entry and now gives the audio of the same folder made writable. Test: `the_users_dictionaries_load_where_no_settings_file_can_be_written` (`src/common/engine.rs`; on Unix, where a folder can be closed to writing). `docs/dev.md`; `.claude/rules/windows.md`, "The driver's setup is every platform's"; `.claude/rules/linux.md`; both changelogs.
- **Fixed in:** 8e6a7c5
- **To confirm:** nothing to hear in ordinary use; the maintainer may leave it to the tests

### I-61 Voice files packed with a key could not be loaded

- **Where:** the build (`cargo xtask data`), the recorded voices of every platform
- **Reported:** a code review of `beta`, 2026-12-15
- **Was:** `cargo xtask data --key HEX`, or a set `LAPRDUS_PHONEME_KEY`, which the step read without saying so, packed `Josip.bin` with a key. The programs open a voice's file without one (`Engine::set_voice()`, `set_voice_from()`), so Josip, Detence, Baba and Đedo could not be chosen in any of them, and the tests of the recorded voices failed. No script, workflow or package of the repository set a key.
- **Now:** the voice files are always packed without a key; `--key` or the variable gets a warning and is ignored, so such a build gives voices that load. The other way, a key in every program, was not taken: the key would have to be the same in the data step and in every later build (Cargo, Gradle, Xcode, the packages), one mismatch would cost the four voices, and it was an XOR over the audio. The engine and the C API still read a file packed with a key when a host hands them the key (`Engine::load_recordings()`, `laprdus_init_from_file()`). Checked: with the variable set, and with `--key`, the step writes the same `Josip.bin`, byte for byte, as without.
- **Fixed in:** 00c2e1a
- **To confirm:** the maintainer (a build without a key is what it was)

### I-33 Polish: the intonation was low at the end of every statement; wh-questions rose

- **Where:** Polish, every voice (Janusz, Franciszek, Piotr; the singing presets do not use the speech melody)
- **Reported:** the maintainer, 2026-12-07: the Polish voice's intonation is slightly low and less natural than in the other Laprdus languages; it should sound like native Polish, not Polish with Croatian melody.
- **Was (measured on build 53, `lang-pl` at 74f3421):**
  - The voice as a whole is not low: on the 129 sentences of the Polish dev set of FLEURS that men read, Janusz's median pitch is 115 Hz, the 243 native recordings' 121.5 Hz, and the sentences start alike; Croatian and Slovenian sentences of the same kinds have the same median.
  - The end of every statement is: Janusz ended 5.9 semitones under his median and lay level at the bottom for 145 ms; the native men end 2.0 under theirs (the middle half -2.9 to -0.9), level for 45 ms. The fall of read Croatian (4.5 semitones), completed inside the Polish stressed syllable before the last, left the last syllable at the bottom of the range.
  - A word said alone fell 9-10 semitones to 81-85 Hz (klient's median 87 Hz; Croatian klijent 120); Olaf of Lingua Libre falls 4-7 and ends near his median.
  - Every wh-question ended going up; Grabe and Karpiński 2003 find 50 % of Polish wh-questions falling (ML), 38.9 % rising.
  - Exclamations fell to 69-70 Hz.
- **Now:**
  - `languages/pl/melody.rs` sets `Utterance::melody` (`prosody::Melody`; its default, `Melody::SHARED`, is the old values, kept by hr, sr, bs, sl): a statement falls 1.0 semitone under the level, an exclamation 1.22 (provisional), and a wh-question falls as a statement does (a question word said alone, *Co?*, keeps its rise). Yes/no questions (with czy and without), commas, the accents, the sentence start, the base pitch and every duration are as they were.
  - FLEURS sentences end 2.4 semitones under Janusz's median (-2.7 to -2.2); words said alone fall 5.4-6.6 semitones and end at 100-104 Hz (klient's median 105 Hz); Kiedy wracasz? ends falling (100 Hz, was rising to 127); the exclamation ends at 97 Hz. The same at rate 2.
  - Croatian, Serbian, Bosnian and Slovenian do not change (old/new run of `golden.py` against build 53: 68,207 renderings and the 656 hooks identical). The corpus read in Polish moved in 8,895 of 9,066 texts, 731 of 733 numbers, 885 of 907 names, 1,857 of 2,299 spelled texts; every Polish rendering has its old length.
  - Tests: `a_melody_of_its_own_sets_the_boundary_movements_2026_12_07` (`intonation.rs`), `polish_clauses_carry_the_polish_melody_2026_12_07` (`pl/tests.rs`), `polish_statements_end_as_polish_speakers_end_them_2026_12_07` (`tests/formant.rs`). The measurements, the sources and what was tried and left out are in "The end of a Polish statement and the wh-question" in 4b of `docs/formant.md`.
- **Fixed in:** 5e43f5f
- **To confirm:** the maintainer and the Polish tester, with the listening set in `build/polish-listening/` (`LISTENING.md`): do statements end naturally and finished, do wh-questions sound natural falling, which of the fall variants 0.5-2.0 sounds most Polish.

The six Spanish entries below come from one report and were mended together, each measured against native words. A second look the same day mended s, t and k and withdrew two open points. The figures are in `docs/spanish.md`, section 7. Nobody has listened to them yet. To confirm, for all six: native listeners, with the A/B rows of `tools/formant/spanish_contrasts.py`.

### I-27 Spanish: f heard as ch and as j, j as f

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *fecha* heard as "checha", *frases* as "chrases", *oficial* as "ojicial", *juego* as "fuego".
- **Was:** f had the spectrum of ch, peaking at 3-5 kHz, 10 dB weaker, and it started in 12 ms. The native f is 23.5 dB under the vowel, lies above 5 kHz and grows over 49 ms. The x of *juego* took the palatal colour of the e across the w.
- **Now:** f without friction through the formants (Klatt 1980, II F), its peaks at 6.6-8 kHz, 24 dB under the vowel, growing over 44 ms. A velar takes its place from the glide after it, so the x of *juego* is low, as in *jota*.
- **Fixed in:** 51318c6
- **To confirm:** rows A01-A11.

### I-28 Spanish: the tap of gr, br heard as l

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *gratuito* heard as "glatuito"; *breatines*.
- **Was:** at rate 1.0 the tap of a cluster already dipped as deep as the native ones (14.2 against 13.1 dB). The vowel before it had the native colour too. At rate 2.5 the dip came up to 8.4 dB, near the l's 7.0.
- **Now:** the contact of a tap is never shorter than 14 ms: at rate 2.5 the dip is 10.3 dB, and the l stays at 6.9. Rate 1.0 is unchanged.
- **Fixed in:** 51318c6
- **To confirm:** rows B01-B09, at the listener's own rate.

### I-29 Spanish: the g of gn and gm lost

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *rognes* heard as "roines"; *segmento, magnesio*.
- **Was:** the g took its place from the vowel after the nasal. It was a palatal glide after o and a (F2 about 2130 Hz), and back after i (1361).
- **Now:** a velar that closes a syllable takes its place from the vowel before it. After i, F2 is 2304 (native 2050-2240); after o, 1357 (native 930-1200).
- **Fixed in:** 51318c6
- **To confirm:** rows C01-C06.

### I-30 Spanish: the d of dr lost

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *midrange* heard as "mirange" (an English word read by Spanish rules; *madre, padre, piedra* are the controls).
- **Was:** after i, the approximant d was a glide of 47 ms, then came a vowel and then the tap. The native d and tap form one dip of 16-18 dB.
- **Now:** no vowel between an approximant and the tap. The d and the tap are one dip; the word is 30 ms shorter.
- **Fixed in:** 51318c6
- **To confirm:** rows D01-D06. The second look measured the native *dr* again: it is not shorter than ours, so the d keeps its length.

### I-31 Spanish: cua heard as coa

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *cuadro* heard as "coadro".
- **Was:** the k took its place from the a beyond the w. The voice began at F2 1100-1370 Hz, above *co-*.
- **Now:** the k takes its place from the w. F2 starts at 960-1030, under *co-* (979-1061), as in the native words (median 961).
- **Fixed in:** 51318c6
- **To confirm:** rows E01-E06.

### I-32 Spanish: a hard, glottalized ca; pa, ta, sa too prominent

- **Where:** Spanish (es-419), Mateo, Gabriel and Rafael, on every platform
- **Reported:** a Spanish-speaking contributor on GitHub issue 1, 2026-12-07, relayed by the maintainer: *ca* sounded hard; *pa, ta, sa* too prominent.
- **Was:**
  - After k the vowel came in within 10 ms (native 15), and the breath between burst and voice was 24 dB under the vowel (native 18).
  - The s stood at its top from edge to edge: it rose and fell in 16 and 14 ms (native 26 and 28 in 168 read sentences), with no dip before the vowel after it (13 dB under the vowel, native 21). Its top matched the native.
  - The burst of t lay at 3.5-3.7 kHz, where the ear is sharpest; the native bursts of 15 words have theirs at 5-8 kHz.
  - The burst of k before a and o was 2 dB over the native.
- **Now:**
  - After k a louder breath, which goes on while the vowel's voice rises over 14 ms: 13 ms to 3 dB under the top, the breath at −20 dB (51318c6).
  - The s rises and falls in 28 and 28 ms (after a pause it starts at its top, as before), dips 22 dB under the vowel before the next one, and keeps its top.
  - The burst of t is highest at 5-8 kHz, at the same level.
  - The burst of k before a and o is 15.4 dB under the vowel (native 15.7); before e, i and [w], unmeasured, it stays.
  - The k burst was not narrow after all: measured over 0.5-8 kHz, the band of the engine's friction, the native ones lie under 1.5 kHz as ours do.
  - p is not changed: its native bursts could not be measured cleanly.
- **Fixed in:** 51318c6; s, t and k in the second look, de511d1
- **To confirm:** rows F01-F10.

### I-26 Polish: p, b, m, f, w before i were hard

- **Where:** Polish, every voice
- **Reported:** the maintainer, 2026-12-02, after the comparison with eSpeak NG (4b of `docs/formant.md`, "Compared with eSpeak NG"): soften them, "but also check other trusted Polish sources to confirm correctness".
- **Was:** I-25 softened l, t, d, s, z before i and left the labials as they were (the maintainer's scope then). After p and f the i started about 300 Hz low and took 30-40 ms to reach its height (pić 1808 Hz, film 1950; its height 2140); the j of pies, fiołek rose over 40 ms. eSpeak NG, Apple's Zosia and Olaf of Lingua Libre all start the i after p and f at or near its height.
- **Sources:** Stolarski 2010, pp. 164-165 (palatalization before /i/ is obligatory; the labials are always palatalized before /i/, and before the /j/ of biały, wieś, pióro, more weakly); *Encyklopedia języka polskiego* 1991, p. 332 ("zmiękczone są s. wargowe: p' b' f' v' m'"); Jassem 2003 (labial + /j/ in wieczny, przedsiębiorstwo); PolFon after Maciołek and Tambor 2012 (pʲ bʲ mʲ fʲ vʲ).
- **Now:**
  - p, b, m, f, w are softened before i and before the j an i makes (pić, bić, miły, film, wino, pies, biały, miasto, fiołek, wiara, kwiat); a y and a written j soften nothing (być, objazd). k, g, ch, r before i are unchanged.
  - The i after them starts at its height (pić 2071-2147 Hz from the voice onset, film 2157), and a j after any softened consonant starts at its own F2 (pies 2063-2119, fiołek 2012; biały, miasto, wiara 1930-2040 against 1680-1830 before).
  - Croatian, Serbian, Bosnian and Slovenian do not change: an old/new run of `golden.py` leaves all 68,207 renderings of the four and the 656 of the hooks corpus the same; the same corpus read in Polish moves in 2,355 of 13,005.
  - Tests: `labials_before_i_are_softened_2026_12_02` of `pl/tests.rs`; `polish_soft_consonants_are_heard` of `tests/formant.rs` (pik and pies against Croatian pik and pjes).
- **Fixed in:** 3111153
- **To confirm:** the Polish tester: pić, bić, miły, film, wino, pies, biały, miasto, wiara, with Janusz, Franciszek or Piotr.

### I-25 Polish: l, t, d and the hard s, z before i were not softened; klient

- **Where:** Polish, every voice
- **Reported:** the Polish tester, 2026-12-02, relayed by the maintainer in Croatian: "In words that call for softening, with li, ni, ti, di, si, zi, the softening is sometimes not quite pronounced. I cannot give an exact example: it happens at random. Also klient is stressed wrong, and its li is not softened at all. It must not be kljent but something like kljient, with a soft l that is not quite the Croatian lj."
- **Was:**
  - Polish had no palatalized consonants. li, ti, di were the plain l, t, d before i. The hard si and zi of `apart.rs` (sinus, zip) were the plain s and z, where WSJP writes them softened, [s-inus], [z-ip] (*Zasady opracowania* § 2.5). ni, si, zi, ci, dzi are the Croatian ɲ, ɕ, ʑ, tɕ, dʑ, and the vowel after ś and ć left the palatal F2 within 20 ms.
  - The l was the dark Croatian one. Janusz's F2 in the l was 1040-1210 Hz before a, o, u, e and 1260-1330 Hz before i. Stolarski 2010 (20 speakers, both sexes) has 1584 Hz before a, o, e, u and 1980 Hz before i.
  - klient is read kl'ijEnt since 343c262 (WSJP: [klijent]). The first Polish build said kljent, in one syllable.
- **Now:**
  - Polish has a clear l of its own (`Ph::LPl`): F2 1270-1470 Hz before a, o, u, e (Apple's Polish voice Zosia on a man's scale: 1240-1325).
  - l, t, d, and the hard s, z, are softened before i and before the j an i makes (lis, klient, tir, radio, sinus, zip); a j written as j softens nothing (zjazd). The softened l is at 1640-1720 Hz: clearly above the plain l, and under the lj (1800), which the tester said it is not.
  - After a softened consonant, and after ń, ś, ź, ć, dź, the vowel starts at a palatal F2 and leaves it over up to 60 ms. That is also at rates 2 and 3, where it is 30 and 20 ms long.
  - klient is kli-jent with its pitch peak on kli, as Zosia says it; klienta keeps WSJP's stress on -jen-.
  - Measured and left as they are, by the maintainer's scope: p, f before i (the i starts about 300 Hz low and takes 30 ms to reach its height; Zosia's is at full height within 10-20 ms), k, ch before i (high from the start), ś against š (as far apart as in Zosia).
  - Croatian, Serbian, Bosnian and Slovenian do not change: an old/new run of `golden.py` leaves all 68,207 renderings of the four and the 656 of the hooks corpus the same; the same corpus read in Polish moves in 6,026 of 13,005.
  - Tests: `l_t_d_s_z_before_i_are_softened_2026_12_02` of `pl/tests.rs`, `polish_soft_consonants_are_heard` of `tests/formant.rs`.
- **Fixed in:** 4516be6
- **Reopened:** the maintainer, 2026-12-02, on build 51: "I don't see any difference in the word klient. Re-read the tester's message and compare with eSpeak's phoneme pronunciations." Measured against eSpeak NG (`tools/formant/softness.py`): the i after t, d, dź was flat (-30 to +60 Hz at its onset), after s, z, ć high for one frame (95-255 Hz), where eSpeak's starts 300-350 Hz over its own and falls back over 30-45 ms; our ń was the Croatian nj (murmur 1720 Hz), eSpeak's has its murmur at the i (2250-2340); our i lay at 2090-2170 Hz, eSpeak's at 2320 and Olaf's (Lingua Libre) at 2349.
- **Now (second round):**
  - The vowel after ń, ś, ź, ć, dź and a softened t, d, s, z starts as eSpeak's does (its `AdjustFormants()`: half the way to 2700 Hz, 400-600 Hz over its own F2), F3 200 Hz up, and goes back linearly over 50 ms: the i of ti, di, si, zi, ci, dzi starts 260-570 Hz high, the a, e, o, u 440-700.
  - ń, ś, ź, ć, dź are marked before i too. Polish has an ń of its own (`Ph::NjPl`, its murmur at the i's F2: the i of ni is level, as eSpeak's) and an i of its own (`Ph::IPl`, F2 2350 Hz).
  - The i after the soft l (klient, lis, linia) rises from the l (1670-1740 Hz) into the i, as Olaf's does; eSpeak has no soft l. The l and ń are at Olaf's levels (1-8 and 0-5 dB under the vowel).
  - In a sentence, in the three voices, the onsets hold at rates 0.5 to 2.
  - Croatian, Serbian, Bosnian and Slovenian do not change: an old/new run of `golden.py` against build 51 leaves all 68,207 renderings of the four and the 656 of the hooks corpus the same; the same corpus read in Polish moves in 9,424 of 13,005.
  - Tests: `soft_consonants_are_marked_before_i_too_2026_12_02` of `pl/tests.rs`; `polish_soft_syllables_are_built_as_espeak_builds_them` of `tests/formant.rs`.
- **Fixed again in:** c74528e
- **Reopened again:** the maintainer, 2026-12-02, on build 52: "there's still wrong pronunciation of klient comparing to other Polish synths". Compared segment by segment with RHVoice's Polish voices (the tester's synthesizer; Natan, Michał, Cezary), Olaf, KaMan and Zosia: our pitch rose in the i of kli and fell on -jent (theirs is highest at the l and falls through the i), the j between i and e was a constriction (F2 falling to 2120 Hz, F3 rising to 3040) where theirs is the passage from the i to the e, and the final n lasted 52 ms (theirs 90-130). With the peak late and a long e under the fall, "jent" sounded stressed. The melody was every Polish word's when said alone: the fall landed on the syllable after the stress.
- **Now (third round):**
  - The last accent of a Polish statement peaks a fifth of the way through its syllable and falls within its stressed vowel, and a word said alone starts high (Demenko et al. 2007: the peak in the first third of the syllable before a phrase's end; RHVoice; Olaf). The pitch peak of lato, ulica, klient, pianino moved from 30-60 % of the word to 4-15 %. Questions, commas and the accents before the last one are unchanged.
  - A nasal after the last vowel of a statement is twice as long: klient's n 105 ms (RHVoice 115-130, Olaf 90).
  - The j right after the Polish i is a glide from the i toward the next vowel: klient's j at F2 2190, F3 2800 Hz, between the i and the e.
  - Croatian, Serbian, Bosnian and Slovenian do not change (old/new run of `golden.py` against build 52: 68,207 renderings and the 656 hooks identical; Polish moved in 731 of 733 numbers, 8,900 of 9,066 texts, 886 of 907 names, 1,857 of 2,299 spelled texts).
  - Tests: the falling nucleus in `intonation.rs`, the glide and the final nasal in `builder.rs`, `polish_words_said_alone_fall_in_their_stressed_syllable_2026_12_03` in `tests/formant.rs`.
- **Fixed again in:** 620bf8c
- **To confirm:** the maintainer: klient, lato, ulica, pianino, ten against RHVoice and eSpeak NG; the Polish tester: klient, and the melody of single words (does the stress sound where it is?), and whether the softening still comes and goes, with examples.

### I-22 Polish: some acronyms were read as words

- **Where:** Polish, every voice
- **Reported:** the Polish tester, 2026-12-02 ("Abbreviations are read with these letter names too"), and RHVoice's Polish dictionary
- **Was:** DNA, CIA, NGO, SSO were read as words; usb, nvda, pzu in small letters too.
- **Now:**
  - DNA, CIA, NGO, SSO, DOC, DOTM are read by their letters in capitals, and PFRON as "pefron" (WSJP).
  - The initialisms of RHVoice's Polish list are read by their letters in small letters too: usb, nvda, pzu, hdmi, onz, cpu, lte, usd. Not dna (a form of dno).
  - mBank and mObywatel are read with "em".
  - One stress on the last letter, the tester's names.
  - By the maintainer's answer of 2026-12-02 ("for now, apply the rules from RHVoice"): the names keep their own sounds, as RHVoice joins them (USB "u-es-be", not "u-ez-be"); itd., itp., etc., odp. and doc. are read by their letters, as RHVoice's list has them (the RJP: i tak dalej, i tym podobne); CIA by the Polish names, as RHVoice (WSJP has the English ones).
  - Test: `a_word_in_capitals_is_a_word_or_an_acronym` of `pl/tests.rs`.
- **Fixed in:** 28299c7; the answer: 0c69891
- **To confirm:** the Polish tester: DNA, CIA, NGO, usb, USB, nvda, pzu, PFRON, mBank, itd., odp.

### I-20 Polish: softening before i where Polish has none

- **Where:** Polish, every voice
- **Reported:** the Polish tester, 2026-12-02 (the softening before i "has exceptions: zip stays zip, it does not become źip")
- **Was:** si, zi, ci, ni were always soft: zip, sinus, sigma, sim, silikon, epsilon, Zimbabwe, zidentyfikowany, zintegrowany, mozilla, Zanzibar were read with ś or ź.
- **Now:**
  - The classes of RHVoice's Polish rules where si and zi stay hard, in `apart.rs`: sinus, cosinus, sigma, silikon, sim, singiel, aksis, eliksir, epsilon, fortissimo, pepsi, sizal; zi before a consonant at the head of a word (zidentyfikować, zintegrować, ziścić, Zimbabwe, zin), bez- and dez- before i, roz-igrany, mozilla, muezin, Zanzibar, nazir.
  - The noun zip is hard, by the tester's word; the verb zipać keeps ź (zipie: a question for the tester), and so do zima and its family.
  - Each class was checked on all 5 million SGJP forms, old against new. Where WSJP gives the reading it agrees ([s-inus], [kos-inus], [s-ilikon], [s-im], [z-iścić], [z-integrować], [bez-imjenny], [dez-integracja] ...).
  - By the maintainer's answer of 2026-12-02 ("for now, apply the rules from RHVoice"), RHVoice's contexts as written: the narrowing of 343c262 is undone, so nasilicie, Silicki, wyssij, Krzesisław, marksizuj, Simiński, Roziński, Zinkiewicz, Zimecki are hard, and zimitować keeps ź (zim before i) against WSJP's [z-imitować]. The noun zip and the names Zipf, Zipper, Zipser stay hard, by the tester's word; every form of zipać and zipnąć is soft, as in RHVoice.
  - Checked against RHVoice itself (its `g2p.foma` compiled with foma, on the 937,230 SGJP forms with a letter its classes decide): every difference has its cause, in 4b of `docs/formant.md`.
  - Test: `the_rules_of_rhvoice` of `pl/tests.rs`.
- **Fixed in:** 343c262; the answer: 0c69891
- **To confirm:** the Polish tester: zip, sinus, sigma, silikon, Zimbabwe, zidentyfikowany, zintegrowany, mozilla, Zanzibar; zima, ziemia, siano still soft.

### I-21 Polish: two letters across a prefix read as one sound

- **Where:** Polish, every voice
- **Reported:** found while porting RHVoice's Polish rules at the tester's request, 2026-12-02
- **Was:** odznaka, nadzór, nadzwyczajny, podzespół, odzew with the affricate dz; nadżerka, odżywka, budżet with dż; nadziemny, podziębić with dź; rz as ż in zamarza, mierzi, superzdrowy, erzac; qu in quasi, aqua as k and u; faksie with a j; przyimek with a j.
- **Now:**
  - The two sounds where RHVoice's rules and WSJP have them:
    - od-, (po)nad-, pod-, przed- before z (odznaka, nadzór, podzbiór, podzespół, przedzawałowy);
    - d-ź in podziemny, nadziemny, śródziemny, odziębić, odziomek (przedzimie and nadziarno one dź since the answer, as RHVoice reads them);
    - d-ż in budżet, odżywka, podżegać, nadżerka, skądże (not menadżer);
    - r-z in -marz- before l, ł, n and in prefixed -marzać (zamarzać, rozmarzać, przymarzać), mierzić, obmierzły, erzac, superzdrowy.
  - przyimek has no j. designer and franchising are read by WSJP; siesta, sitar, sirtaki, silos, maksimum, Sidney, Murzasichle by RHVoice's list.
  - By the maintainer's answer of 2026-12-02 ("for now, apply the rules from RHVoice"): q is ku everywhere (quiz "kuuis", quad, Quebec, tequila, Iraq), but quasi, qui, quo, quorum and aqu- (aqua, aquapark) are kf, as RHVoice's list has them; a u before the a or y that ends a word has a w after it (statua "statuwa", stressed on "tu"); the i of klie has a j after it (klient "klijent"); x before ie is kś anywhere (dixieland); RHVoice's contexts as written (Kaczmarza and Superze r-z, odzwonić d-z, nadbudżetowy d-ż).
  - Checked on every SGJP form, old against new, and against RHVoice itself: every difference has its cause, in 4b of `docs/formant.md`.
  - Test: `the_rules_of_rhvoice` of `pl/tests.rs`.
- **Fixed in:** 343c262; the answer: 0c69891
- **To confirm:** the Polish tester: odznaka, nadzór, podzespół, budżet, nadżerka, odżywka, nadziemny, zamarza, superzdrowy, quasi, quiz, klient, statua.

### I-19 Polish: letters were spelled by their sounds

- **Where:** Polish, spelling and typing, the screen readers' capital and deletion announcements, a lone letter in running text; every platform
- **Reported:** the Polish tester, 2026-12-02 ("Spelling in Polish goes with a vowel: we do not use our schwa. That means: be, gie, ka, fał ... z is zet.")
- **Was:** with letters as sounds, the default, Polish letters were spelled "bə", "gə", "zə".
- **Now:**
  - Polish is spelled by the letter names in both spelling modes (`Rules::letter_sounds()`, false for Polish): a, ą, be, ce, ..., zet, żet, ziet, cie. The same for typed characters, NVDA's "duże B", TalkBack's "Usunięto z", and a lone letter in running text ("Plan B": be).
  - The other four languages keep the switch; an old/new run of `golden.py` left all 68,863 of their renderings the same.
  - The settings screens do not show the switch while Polish is the language chosen (NVDA's voice settings, Android, Apple) or the interface's language (the Configurator), and keep its value for the other languages: 5be161d. The five NVDA manuals say so in 4.7.
  - Tests: `polish_letters_are_named_in_both_spelling_modes` of `tests/formant.rs`, `only_a_phonemic_spelling_is_spelled_by_sounds` of the C API tests.
- **Fixed in:** 96f0e37
- **To confirm:** the Polish tester, with "Spell letters by their sounds" on or off: spell or type b, g, z, w; they are be, gie, zet, wu.

### I-16 The restore-default buttons were not next to the sliders

- **Where:** the settings screens of Android and Apple
- **Reported:** the maintainer, 2026-12-02 ("buttons for setting each slider value to default settings are gone"; "The button to restore default value should be next to each slider for both platforms")
- **Was:**
  - Android: a restore button was drawn after each slider, but TalkBack never stopped on it (its semantics were cleared, and it had no name). The default could be restored only through the slider's action in TalkBack's actions menu. This was so since build 35 (0e3da38, 2026-11-07), which made the restore an action to save stops.
  - Apple: each slider had a VoiceOver action, and the visible "Restore default" buttons were listed together at the end of the Speech and Reading Pauses sections, far from their sliders.
- **Wanted:** on both platforms, a restore button right next to every slider, the next stop after it
- **Now:**
  - Android: the button after every slider is a TalkBack stop of its own, named for its setting ("Vrati zadanu brzinu, Gumb"), and disabled while the slider is at its default ("Vrati zadanu visinu, Gumb, onemogućeno"). The slider keeps its "Vrati zadano (50 %)" action.
  - Apple: the button is in the slider's row, right after the slider, named the same, and dimmed at the default; the lists at the ends of the sections are gone. The slider keeps its VoiceOver action.
  - Both platforms use the same 16 texts.
  - Tests: `SettingsScreenAccessibilityTest` (each slider followed by its button, enabled away from the default, its platform node) and `TalkBackSpeechTest` (the stop after every slider speaks its button), all 87 instrumented tests on the S22; on the Mac, through the AX API, every slider followed by its named button, which one step of the rate enables and which brings back 50 %.
- **Fixed in:** 5a43204 (Android), 2557adb (Apple), 37083e1 (documents)
- **To confirm:** the maintainer, with TalkBack on the phone and VoiceOver on the iPhone or the Mac: swipe past the rate slider; the next stop is "Vrati zadanu brzinu", dimmed when the rate is at 50 %, and activating it brings the rate back to 50 %.

### I-15 Sliders showed and announced internal values

- **Where:** the settings screens of Android, Apple and the Windows Configurator
- **Reported:** the maintainer, 2026-12-02 ("their internal value is spoken, rather than percentage")
- **Was:**
  - Android and Apple showed and announced rate, pitch and acceleration as multipliers: "1,0x", and "1,0x (do 350 riječi/min)" for acceleration.
  - The Configurator's trackbars gave a screen reader their raw position: "100" for a rate of 1.0x, "250" for 2.5x. The value was written beside them in a separate label.
  - Apple wrote its percentages "50%" in every language, while Android and the Configurator write "50 %" in Croatian and Slovenian. Its pause sliders had no "Restore default" action, unlike every other slider.
- **Now:**
  - Every slider of the three is a position from 0 to 100 %, and the screen reader says the percentage written next to it; the pauses keep their milliseconds. For rate, pitch and acceleration 50 % is 1.0, 0 % and 100 % the ends of the range, each half geometric (`params::slider_value()` / `slider_position()`, mirrored in Kotlin and Swift). The settings stay multipliers, so saved ones carry over (1.5 on a formant voice is 65 %), and the CLI and `settings.json` keep the numbers.
  - The acceleration keeps its top rate after the percentage ("50 % (do 350 riječi/min)").
  - The Configurator gives each trackbar the text next to it as its MSAA value (Dynamic Annotation) and steps of 1 % and 10 % (pauses 10 ms and 200 ms); an untouched slider keeps its setting exactly.
  - Apple has one localized percent format and one row type, so the pauses have "Restore default" too.
  - Tests: the scale in the engine, Kotlin and Swift; the Configurator's positions and, in `test_configurator_language.py`, the sliders' MSAA values; `SettingsScreenAccessibilityTest` and `TalkBackSpeechTest` on the S22 (TalkBack says "77 %" for the saved rate); `LaprdusTests` in a simulator.
- **Fixed in:** 06ae128 (Configurator), 03bd1ae (Android), 658387e (Apple); the scale f39305c
- **To confirm:** the Configurator is confirmed (2026-12-26). On Android with TalkBack and on the Mac and iPhone with VoiceOver, the rate, pitch and acceleration say percentages

### I-10 Android: the app and the speech service crashed at every start

- **Where:** Android, build 42 (since 6a2a7b1 of 2026-12-01; never released)
- **Reported:** the maintainer, 2026-12-02 ("crashes the app and makes it totally useless")
- **Was:** the app closed as it started, and so did the speech service whenever TalkBack connected to it, also on the lock screen. The log: `NoSuchMethodError: no non-static method "Lcom/hrvojekatic/laprdus/tts/VoiceInfo;.<init>(…FLjava/lang/String;Z)V"` from `nativeGetVoiceInfo`.
- **Cause:** `VoiceInfo` got a ninth constructor parameter (`names`), and the JNI library still called the constructor with eight. Kotlin makes no shorter constructor for a parameter with a default. The call left the exception pending, and Kotlin threw it from `getAllVoices()`. A `NoSuchMethodError` is an `Error`, which `catch (Exception)` does not catch, so it ended the process. Vlado's removal was not the cause. Nothing caught it: the JVM unit tests never load the native library, and the instrumented tests of that round were compiled but never run on a phone.
- **Now:**
  - `nativeGetVoiceInfo` passes the names as a `Map` to the full constructor (`VOICE_INFO_CONSTRUCTOR`), so `nativeGetVoiceNames` is gone.
  - A JNI call that fails logs its exception, clears it and returns its failure value.
  - `JniContractTest` (a unit test, run in CI) checks the constructor, the sink method and every native method against `lib.rs`. It fails on the old signature.
  - Checked on the S22 with the settings build 42 had saved (Slovenian, Force language, volume boost, user dictionaries):
    - the app, the settings screen and the voice dialog work;
    - TalkBack speaks through Laprdus, and the service returns 64 voices;
    - the crash log stays empty;
    - all 82 instrumented tests pass, and they leave the phone's settings as they were.
  - The upgrade from builds 10 and earlier, on the S22 with the same settings at their old, credential-encrypted place:
    - the migration moves all 15 settings and a user dictionary, also when the process is stopped at any of the eight steps of `MigrationCrashPoint` and started again;
    - after a reboot, before the first unlock, the service starts on the defaults and TalkBack speaks through it on the lock screen;
    - at the unlock the settings come back, byte for byte, and the service speaks with them at once (Slovenian, rate 1.25);
    - the crash log stays empty throughout.
  - Two instrumented tests of 2026-12-01 failed on their first run on the phone, and are fixed:
    - `aSlovenianUserEntryAppliesInSlovenianOnly` did not switch "Force language" off;
    - `everySlider_reachesTalkBackWithItsName` still counted 13 sliders, without bass and treble.
- **Fixed in:** e40c7ae
- **To confirm:** the maintainer, on the phone: the app, its settings, and TalkBack through Laprdus, also on the lock screen after a reboot

### I-11 The voice list showed no choice for a saved voice that does not speak the language

- **Where:** the Apple app (Settings, Voice) and Android's voice dialog
- **Found:** 2026-12-02, in the check of every platform after I-10
- **Was:** with Josip saved and Slovenian chosen (an earlier version could save that pair), Apple's picker had no voice selected and Android's dialog had no voice checked. Android's voice row already said "Josip (in this language: Boštjan)".
- **Now:** the saved voice is listed as "Josip (in this language: Boštjan)" and is shown as the choice, on both (`VoiceCatalog.pickerVoices(for:saved:)`, `VoiceInfo.listedIn()`)
- **Fixed in:** e40c7ae (Android), d3bb3ed (Apple)
- **To confirm:** the maintainer, on the Mac or the iPhone and on Android: with Josip and Slovenian, the voice list shows Josip chosen

### I-12 A SAPI5 voice chosen in 1.0 was not carried over

- **Where:** the SAPI5 installer and the NVDA add-on's install tasks
- **Found:** 2026-12-02, in the check of every platform after I-10
- **Was:** the upgrade moved Windows' default voice and NVDA's SAPI5 voice only off the four language tokens of October and November 2026. Version 1.0's tokens (`LaprdusJosip`, `LaprdusVlado`, `LaprdusDetence`, `LaprdusBaba`, `LaprdusDjedo`) and the per-voice tokens of the betas until 2026-10-16 were removed without a replacement, so Windows and NVDA fell back to another voice, possibly an English one.
- **Now:** all 23 old keys move to the same voice in the language it spoke (`OLD_TOKENS` in `tokens.rs`): `LaprdusJosip` to `Laprdus_101_hr_josip`, `LaprdusVlado` to `Laprdus_201_sr_josip`. A test of `tokens.rs` checks that every target exists, and that the installer's `MoveDefaultVoice` and the add-on's `_OLD_SAPI5_TOKENS` carry the same pairs.
- **Fixed in:** fbc18a6; on `lang-pl` also the Polish language token of the first Polish test builds (`LaprdusPolish`), 183ab9b
- **To confirm:** the maintainer, on Windows. With version 1.0 installed, choose Laprdus Josip (Croatian) as Windows' default voice and as NVDA's SAPI5 voice, then install this version. Both must be Laprdus Josip - Croatian.

### I-14 The SAPI5 voice's methods had no panic guard

- **Where:** the SAPI5 driver (`SetObjectToken`, `Speak`)
- **Found:** 2026-12-02, in the check of every platform after I-10. No panic is known.
- **Was:** the library's entry points caught a panic, but the methods SAPI calls on a voice did not. A panic there would have aborted NVDA or Narrator, against the rule that nothing the engine does may take a screen reader down.
- **Now:** both run through `caught()`, and a panic is `E_FAIL`
- **Fixed in:** fbc18a6
- **To confirm:** nothing to hear. The SAPI5 driver tests pass on Windows (CI).

### I-4 Android: TalkBack's deleted character was read as running text

- **Where:** Android with TalkBack, every language
- **Reported:** the maintainer, 2026-11-25
- **Was:** "Tekst w je izbrisan" was read "tekst duplo ve je izbrisan", not as the letter is spelled. A deleted vowel is worse: in "Tekst a je izbrisan" the *a* is the unstressed conjunction.
- **Wanted:** the deleted character spoken as when spelling or typing on the keyboard (spelling mode, spelling speed, the user's spelling entries)
- **Notes:** TalkBack's templates (`template_text_removed`) are "Tekst %1$s izbrisan" (hr; the phone says "Tekst %1$s je izbrisan"), "Текст %1$s је избрисан" / "Tekst %1$s je izbrisan" (sr), "%1$s je izbrisan" (bs) and "Besedilo %1$s je izbrisano" (sl). A deleted symbol arrives as its name.
- **Now:** the engine recognizes these messages (one character between the template's words) and spells the character as when spelling or typing; the words around it are read as text. A deleted word stays text.
- **2026-12-09:** the TalkBack on the S22 is Samsung's (16.0.01.0). The strings of its APK, read from the phone: `template_text_removed` as Google's above (hr "Tekst %1$s izbrisan", without je; "Tekst w je izbrisan" is the Serbian Latin wording), and a template of its own, `read_out_deleted`: "Izbrisano: %s" (hr, sr Latin, bs), "Избрисано: %s" (sr), "Besedilo »%s« je izbrisano" (sl), which the engine now recognizes too (6cffbf6; the colon is required, so "Izbrisano m" stays text with a lone letter). A deleted period after the colon, "Izbrisano: .", is the character (9baaee8; it had been trimmed as the end of a sentence). Still open: which of the two TalkBack sends for Backspace and for Delete, logged on the phone, which was locked.
- **Fixed in:** e63237e
- **To confirm:** on the phone, what TalkBack really sends (the debug build's `SpeechRequestLog`), then the maintainer by ear

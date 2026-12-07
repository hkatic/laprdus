# Known issues

Bugs reported by testers or found by the maintainer, and where each stands.
The work on them is planned in [TODO.md](TODO.md).

- An entry stays under **Open** until its fix is committed.
- It then moves to **Fixed, waiting for confirmation**, with the commit.
- It is removed once a tester or the maintainer confirms the fix.

Testers are named by role only.

## Open

None.

## Fixed, waiting for confirmation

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
- **Fixed in:** 51318c6; s, t and k in the second look, this commit
- **To confirm:** rows F01-F10.

### I-24 Slovenian: the l was the dark Croatian one

- **Where:** Slovenian, every formant voice
- **Reported:** a tester, 2026-12-02, relayed by the maintainer: "zaposlenost, zaposlenosti: in live speech the l is soft; surely in more words".
- **Was:** Slovenian used the l of Croatian, a dark l. Its F2 is about 1100 Hz, and 1110 to 1240 Hz in Boštjan's ala, ele and zelena.
  - Slovenski pravopis 2001, § 636-637, says l is "always pronounced the same, not hard (the so-called hard l)".
  - Apple's Slovenian voice keeps F2 at about 1650 Hz between a's and about 2000 Hz before i (a female voice). Recasens 2012 has about 1400 and 1750 Hz for the clear l of male speakers.
- **Now:**
  - Every Slovenian l is a clear l, a phone of its own (`Ph::ClearL`). That covers words, lj before a vowel, and the sound of the letter l. The l that is [w] (bil, delal) stays [w].
  - The name of the letter l, *el*, had been read with [w], like a participle (HTML ended in "ew"). It has its l now, as Slovenski pravopis writes it: [èl].
  - Boštjan's F2 in the l: ala 1110 → 1360 Hz, zelena 1220 → 1600, olo 1050 → 1260, lep 1270 → 1710. That is Apple's Slovenian voice on a man's scale.
  - Croatian, Serbian and Bosnian keep their l: an old/new run of `golden.py` changes 4,197 of 68,207 renderings, all of them Slovenian.
  - lj at the end of a word or before a consonant (kralj, polj) keeps the plain l, which SP allows; whether it should be the softened l is a question for the tester.
  - Tests: `the_slovenian_l_is_clear` of `tests/formant.rs`, `the_slovenian_l_is_the_clear_one_2026_12_02` of `sl/tests.rs`.
- **Fixed in:** 2f5f1c0
- **To confirm:** the Slovenian tester: zaposlenost, zaposlenosti, and other words with l, in Slovenian with Boštjan, Matjaž or Jernej.

### I-17 Slovenian: a spelled or typed ć or đ was its sound alone

- **Where:** Slovenian, spelling and typing, on every platform
- **Reported:** the maintainer, 2026-12-02 ("Since slovenian language does not have the letter Ć in its alphabet, let Laprdus announce it as "mehki ć" while typing or spelling. While reading, it should be spoken as it was before.")
- **Was:** with letters as sounds, the default, a spelled or typed ć was its sound alone ("ćə"), and so was đ.
- **Now:**
  - With letters as sounds they are "mehki ć" and "mehki đ" (the maintainer's answer of the same day), the letter by its sound. With letter names they stay "mehki če" and "mehki dže".
  - The same for a capital, a Cyrillic ћ or ђ, a capital the screen reader announces ("veliko Ć") and a character TalkBack says was deleted.
  - In running text they are read as before, also alone.
  - Tests: `letters_are_spelled_by_their_sounds_when_asked` of `tests/formant.rs`. Old/new runs of `golden.py` changed only Slovenian renderings.
- **Fixed in:** ca6cc60 (ć), 9b981e3 (đ)
- **To confirm:** the maintainer or the Slovenian tester: in Slovenian, with letters as sounds, type or spell ć and đ; they say "mehki ć" and "mehki đ". Reading "Katić" and "Đurić" sounds as before, apart from the stress of Katić (I-18).

### I-18 Slovenian: Hrvoje and Katić were stressed on the wrong syllable

- **Where:** Slovenian, every voice
- **Reported:** the maintainer, 2026-12-02 (Hrvoje "should be stressed at first syllable", Katić "also stressed at first syllable with long A")
- **Was:** Hrvóje on the second syllable, Katíć on the last. Neither word is in Sloleks or the tables of names, so the rules of names read them: Hrvoje as a case of a name in -oj (as Cigója), Katić on its last syllable.
- **Now:**
  - Hŕvoje and Kátić in every form (Hrvoja, Hrvojem, Hrvojeta, Hrvoji, Hrvojetov, Katića, Katićem, Katićeva ...), written in any case, also after another given name. The maintainer: "Hrvoje is always stressed at first syllable".
  - Croatian, Serbian and Bosnian already read them so and are unchanged.
  - Test: `hrvoje_and_katic_on_the_first_syllable_2026_12_02` of `src/common/languages/sl/tests.rs`.
- **Fixed in:** ca6cc60; the rarer forms of Hrvoje 9b981e3
- **To confirm:** the maintainer, in Slovenian: "Hrvoje Katić", "S Hrvojem Katićem".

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
- **To confirm:** the maintainer. In the Configurator with NVDA, the rate slider says "50 %" and the acceleration "50 % (up to 350 WPM)"; whether Narrator reads the same is open (TODO.md). On Android with TalkBack and on the Mac and iPhone with VoiceOver, the rate, pitch and acceleration say percentages.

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

### I-13 NVDA voice dictionaries stopped applying after the voices were renamed

- **Where:** the NVDA add-on
- **Found:** 2026-12-02, in the check of every platform after I-10
- **Was:** NVDA names a voice dictionary after the voice's name, and the names changed. 1.0's "Laprdus Josip (Croatian)" is now "Josip", and since 2026-12-01 Stojan is Krešimir in Croatian. A user's entries written under an old name were no longer applied. And because NVDA sets the voice before the language, a voice saved with another language than NVDA's own started with the dictionary of its name in the wrong language. A change of language that kept the voice left the old dictionary loaded.
- **Now:**
  - At its first start, the driver copies the dictionary of every old name to the files of the voice's names now, where those are missing (`_OLD_VOICE_NAMES`, collected from the voice registry's history). It never overwrites or removes a file, and Vlado's dictionary goes to Josip only where he has none.
  - The driver loads the dictionary of the name now at the end of `loadSettings` and after a change of language.
  - Tests: `tests/nvda/test_voice_dictionaries.py`, and `test_voice_dictionaries_follow_the_names` of `test_driver.py`. The latter also ran on the Mac against the C API library.
- **Fixed in:** fbc18a6, and a5437c6 (the test printed names a Windows console could not)
- **To confirm:** the maintainer, in NVDA. Give `laprdus-Stojan.dic` an entry (Stojan's voice dictionary under 2.0 betas before 2026-12-01), install the add-on and choose Croatian: the entry applies with Krešimir, and with Stojan in Serbian.

### I-14 The SAPI5 voice's methods had no panic guard

- **Where:** the SAPI5 driver (`SetObjectToken`, `Speak`)
- **Found:** 2026-12-02, in the check of every platform after I-10. No panic is known.
- **Was:** the library's entry points caught a panic, but the methods SAPI calls on a voice did not. A panic there would have aborted NVDA or Narrator, against the rule that nothing the engine does may take a screen reader down.
- **Now:** both run through `caught()`, and a panic is `E_FAIL`
- **Fixed in:** fbc18a6
- **To confirm:** nothing to hear. The SAPI5 driver tests pass on Windows (CI).

### I-9 The add-on's install tasks never touched NVDA's configuration

- **Where:** the NVDA add-on, `installTasks.py`, every NVDA version
- **Found:** 2026-12-01, while working on the voices by language
- **Was:** the tasks that remove settings of builds before 1.0 and move old voice ids looked for `config.conf["speechSynths"]`, a section NVDA has never had, so they returned at once on every install. With the right section they would still have failed: NVDA's configuration sections cannot delete a key.
- **Wanted:** the install tasks do their work on every supported NVDA (2019.3 to 2026) and never stop an installation
- **Now:** the settings of builds before 1.0 are deleted from the base configuration and from every profile, active or not, in the profiles' own sections, and the named profiles are marked for saving; every task is guarded. The voice id task is gone: the driver maps an old id when it loads. Tested against a model of NVDA's configuration (`tests/nvda/test_install_tasks.py`).
- **Fixed in:** ab1f1f8
- **To confirm:** the maintainer: with a setting such as `sentencePause` written by hand into `nvda.ini` and into a profile, install the add-on, restart NVDA with "save configuration on exit": both are gone

### I-8 HSignal, ESignal were read as one word

- **Where:** every language
- **Reported:** the maintainer, 2026-11-25
- **Was:**
  - "HSignal" was one word, "hsignal".
  - "ESignal" was one word, "esìgnal", with the stress of *signal* on "si", yet the maintainer heard it elsewhere.
- **Wanted:** "H Signal" or "HaSignal"; for ESignal, the stress on "Si"
- **Now:** one capital before a word written with a capital is a letter of its own: "ha sìgnal" ("hə sìgnal" with letter sounds), "e sìgnal", in every language; JBuilder, VActor likewise. CDom, TVom, TVjem, PCjevske, CDovima, TVGuide, PDFom stay one word. One known miss: a capitalized acronym's letters inside a word (REXX's "REstructured") is read "er estructured".
- **Fixed in:** 3278496
- **To confirm:** the maintainer, by ear: is the stress of ESignal right now?

### I-7 `MP3 128 kbps` was read as one number

- **Where:** every language
- **Found:** 2026-11-26, while checking I-6
- **Was:** "MP tri tisuće sto dvadeset osam kbps". The rule for thousands separated by spaces joins the 3 of MP3 with 128.
- **Wanted:** "MP tri, sto dvadeset osam kbps"
- **Now:** "MP tri", the pause before a number after a designation, "sto dvadeset osam kbps", in every language
- **Fixed in:** 530a91e
- **To confirm:** the maintainer

### I-6 MP3, MP4, MPEG4, ID3 were read as ordinals

- **Where:** every language
- **Reported:** the maintainer, 2026-11-25 ("never as ordinals, in every language")
- **Was:**
  - Plain `MP3`, `MP4`, `MPEG4` and `ID3` are cardinals ("em pe tri").
  - Ordinals appear in `MPEG-4. datoteka` ("MPEG četvrta datoteka"; Slovenian "četrta") and `MP 3. datoteka` ("MP treća datoteka").
  - `1.mp3` is read "jedan mp tri", with the period silent.
- **Open question:** where the maintainer heard it (which app, what exact text).
- **Now:** never an ordinal: `MPEG-4. datoteka` "MPEG četiri" (the period ends the clause), `MP 3. datoteka` "MP tri", `1.mp3` "jedan točka em pe tri", in every language. Where the maintainer heard the ordinal is still open (TODO.md); if it was another spelling, it goes here again.
- **Fixed in:** 530a91e
- **To confirm:** the maintainer

### I-5 "šok" was read "šokej"

- **Where:** every language and platform; the bundled and the user's pronunciation dictionaries
- **Reported:** the maintainer, 2026-11-25
- **Cause:** the bundled entry `OK` → `Okej` matches inside "šok". A whole-word entry's word boundaries know only ASCII letters, so č, ć, đ, š and ž do not count as letters.
- **Now:** a whole-word entry's boundaries know every letter of Unicode (`is_word_boundary()` in `src/common/dictionary/pronunciation.rs`): "šok" stays "šok", "OK" is still "Okej", and an entry ending in č or ć now matches before a space too
- **Fixed in:** 9a0852f
- **To confirm:** the maintainer

### I-4 Android: TalkBack's deleted character was read as running text

- **Where:** Android with TalkBack, every language
- **Reported:** the maintainer, 2026-11-25
- **Was:** "Tekst w je izbrisan" was read "tekst duplo ve je izbrisan", not as the letter is spelled. A deleted vowel is worse: in "Tekst a je izbrisan" the *a* is the unstressed conjunction.
- **Wanted:** the deleted character spoken as when spelling or typing on the keyboard (spelling mode, spelling speed, the user's spelling entries)
- **Notes:** TalkBack's templates (`template_text_removed`) are "Tekst %1$s izbrisan" (hr; the phone says "Tekst %1$s je izbrisan"), "Текст %1$s је избрисан" / "Tekst %1$s je izbrisan" (sr), "%1$s je izbrisan" (bs) and "Besedilo %1$s je izbrisano" (sl). A deleted symbol arrives as its name.
- **Now:** the engine recognizes these messages (one character between the template's words) and spells the character as when spelling or typing; the words around it are read as text. A deleted word stays text.
- **Fixed in:** e63237e
- **To confirm:** on the phone, what TalkBack really sends (the debug build's `SpeechRequestLog`), then the maintainer by ear

### I-3 Croatian: the accents of 38 words

- **Where:** Croatian only
- **Reported:** a Croatian tester, 2026-11-26
- **Tester's notation:** stress on the syllable named, "long" = the stressed vowel must be long

Stress on the wrong syllable:

| Word | Wanted | Was |
|---|---|---|
| namještaj | na | mje, long |
| precizno | pre | ci |
| pomicanje | po | mi |
| control | con | trol |
| neprekinuti (one word) | pre | ki |
| duljina | lji | du |
| oktava | ta | ok |
| napraviti | na | pra |
| metoda | to, long | me |
| instrument | ment | ru |
| korištenjem | ko | šte, long |
| pauzira | zi, long | pa |
| nastalu | na | sta, long |
| ostavljanja | o | sta |
| praznina | ni | pra |
| pokriveni | kri | po |

Right syllable, but it must be long (was short): zarez, znak, naglasak, uvod, zaseban, taj, ta, nastavak, nastava, mali, savjet, kraj, spajanje, prazno, prostor, regija, pozicija (zi), redu, način, šum, disanje, umetanje (me).

- **Fixed in:** 3f91015
- **Now:** every word as the tester asked, with HJP's accent type and case forms. Four follow the tester against HJP (instrumént, pauzíra, pozícija, umétanje: HJP has instrùment, paùzīrām, pòzīcija, ùmetānje); see TODO.md. Serbian and Bosnian are unchanged.
- **To confirm:** the Croatian tester

### I-1 Slovenian: two whole hours after *od* were read as ordinals

- **Where:** Slovenian, every platform
- **Reported:** the Slovenian listener's answers of 2026-11-24 (second round on clock times, question 4)
- **Was:** `od 8:00 do 16:00` and `od 8:00–16:00` were read "od osme do šestnajste"
- **Now:** "od osmih do šestnajstih". With ura it stays "od osme do šestnajste ure"; `od 8:00` alone stays "od osme".
- **Fixed in:** b915469
- **To confirm:** the Slovenian listener

### I-2 Slovenian: minutes under ten after *do*

- **Where:** Slovenian, every platform
- **Reported:** the same answers, question 6
- **Was:** `do 17:05` was read "do sedemnajste in pet minut"
- **Now:** "do sedemnajste nič pet" (`do 17:02` "nič dve"). `ob 8:05` stays "ob osmih in pet minut" (first round); od, pred, po and med keep "in pet minut" until asked (see TODO.md).
- **Fixed in:** b915469
- **To confirm:** the Slovenian listener

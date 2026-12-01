# TODO

The work planned and in progress, and the questions waiting for an answer.
The bugs themselves are described in [ISSUES.md](ISSUES.md).

- A done item gets `[x]` and its commit.
- It is removed, with its entry in ISSUES.md, once it is confirmed.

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

Polish as the fifth language, for a first build that goes to the Polish tester (NVDA add-on, SAPI5 installer, Android APK). The maintainer's decisions of 2026-11-30: the interfaces and the manual are translated into Polish for the first build; numeral agreement in every case, abbreviations, tables from SGJP and Polish sounds for the recorded voices come before anything is sent; commits stay local on the branch; WSJP may be looked up by script (slowly, cached, facts only). The sources and the design are in `C:\Users\hrvoj\laprdus-sources\polish\` (`design\final-design.md`). One commit per step:

0. [x] The old/new comparison: `tools/golden/golden.py render` and `diff`, the hooks corpus `tests/golden/hooks.jsonl`, the base library of `dev` at ba57827 in `build/golden/base` (`bash build/golden/compare.sh`): c1910f8
1. [x] `Language::Polish` and the skeleton of `src/common/languages/pl/`; the tests that count the languages; the letter names of a language that does not share them (`LanguageWords::shares_letter_names`: the hooks corpus showed a user's spelling entry "zet" or "gie" read as a letter's name in the other four languages): e6cb1f7
2. [x] Hooks in the shared front end: the alphabet of a language (`Alphabet`: its own letters, vowels, foreign letters, the syllabic r, the sound of a letter alone), `LanguageWords::spells_out`, `spelling_letter`, `preposition_leans_on`; the words of the screen readers' announcements (`Rules::announcements`: NVDA's "duże", TalkBack's "wielka litera" and "Usunięto"); the text of a request normalized by its language before anything reads it (`Rules::normalize`: Polish letters written with combining marks); `Utterance::slovenian` renamed `accent_weak_words`. Polish capitals: a word or an acronym by the tables `onsets.txt`, `codas.txt` and `short.txt` (`tools/formant/polish_words.py capitals`, from SGJP and wordfreq) and the pronunciations WSJP gives acronyms (GOPR, TOPR, EFTA as words, OSP by its letters). For step 10: WSJP gives AIDS as [ajts] and lacks IRL and ISS; for step 11: NVDA sends a capital Ó as "duże u kreska" (its symbol table names ó "u kreska"), the PWN advice of 24.05.2012 names ż "żet" or "zet z kropką" and ó "o z kreską" or "o kreskowane": 78fcce5
3. [x] Hooks in the engine and the numbers: dictionary entries by language (`DictionaryEntry::languages`, the JSON key `"languages"`; the 26 bundled entries are for hr, sr, bs, sl, a user's entry without the key for every language), the scale words of each language (`Numerals::scales`; Polish milion to kwadrylion on the long scale, WSJP and SGJP) and the genitive plural after a number that ends in jeden (`Numerals::plural_after_compound_one`: dwadzieścia jeden milionów). Left to the steps that use them: the language's own rewriting pass (step 10, the abbreviations), the currency, telephone, date and clock hooks (steps 8 and 9). For step 9: the 26-digit Polish account number (NRB) written together is read as a number of kwadrylions: 183ee53
4. [x] Six phones: `Y` [ɨ] (F1 and F2 from Jassem 1992 and Nowak 2006, by their differences from i; F3 and F4 those of e, which neither study measures), the nasal glides `Wn` and `Jn` (W and J with the nose open), `SoftS`, `SoftZ`, `DzPl` (copies of the ś, ź and dz of the other languages, so that those stay as they are; ź with the friction of ž). The recorded voices play them on i, u, j, š, ž and c until step 12. The phoneme recognizer was not rebuilt for this step: y rests on the published measurements and the tester's ear: e9fd1d6
5. [x] Letter-to-sound rules and the voicing of a clause by Dunaj 2006 (`pl/phonemize.rs`; a table of his examples, section by section, in `pl/tests.rs`): ą and ę by the next sound, a final ę oral; the soft consonants and the i that marks them; a j after a consonant before a vowel (pjasek, bjologja, arji) and after a vowel before i (moji, but poinformować); au and eu diphthongs in loans, two vowels after na-, za-, nie-, prze- and in laurka, -eusz, -eum, neutr-; ń as [j̃] before a fricative and j + nasal before a stop; ŋ before k and g; w and rz devoiced after a voiceless consonant; regressive voicing across the clause, final devoicing before a pause, a vowel or a sonorant (also over a final sonorant: romantysm, jatł), a preposition keeping its voicing before its host. The lexicon's notation (`pl/lexicon.rs`: `'`, `-`, `spelling=reading`, `*`) and the user's entries with `"language": "pl"`. `examples/polish_phones.rs` prints the phones of sentences. Choices among Dunaj's equal variants, for the tester: kjedy (not a soft k), a final ń as ń, j + nasal before a stop after ń (kojncowy, not końcowy), ŋ in panienka, a voiced preposition before a vowel (bez okna, z ojcem). For step 13: the C API header and the editors of the accent entries (Windows, Android, Apple) list the languages hr, sr, bs, sl and need pl: f36385a
6. [x] Stress, clitics, accentual groups (`pl/stress.rs`, the hand entries of `pl/lexicon.rs`, a test table with the source of every row): the loans in -ika/-yka and persons in -ik/-yk on the third syllable from the end in the forms as long as the nominative or genitive (the stems the sources name; the dictionaries' list comes with step 7); the host of a mobile ending stressed as a word of its own (pisaliśmy, czytałbym, napisalibyśmy, żebyśmy, jeśliby), not the nouns and adverbs that end so (`tables/mobile_guard.txt` from SGJP: żałoby, specjaliście); -kroć; the numerals of 400 to 900; the words of Dunaj § 19 as WSJP gives them first (prezydent, uniwersytet, rzeczpospolita, ryzyko, kinderbal on the third syllable from the end; komitet, nauka, okolica, wicemistrz, arcymistrz on the second; menu [meni], jury [żiri], foyer, atelier, aperitif, ahoj, eksmąż on the last). Groups after the PWN advice (Czesak 2004 after Jadacka 1999; Kłosińska 2018; Bańko 2007): a one-syllable word after nie (NIE wiem), a one-syllable pronoun after a preposition (DO nas, koŁO nas), the set phrases (NA wieś, ZA mąż); a noun after a preposition keeps its stress. For the tester: Dunaj and WSJP disagree on komitet, nauka, okolica, wicemistrz (WSJP followed); jury's ü is read as i; secondary stress is not made (ZPE: przyrodoznawstwo): a444cda
7. [ ] Tools and data: SGJP tables, the WSJP cache, the cross-check. Done (518f820): `tools/formant/polish_wsjp.py` (cached lookups; a missing page skipped, network errors retried, output written as it goes), `polish_words.py crosscheck` against WikiPron's broad transcriptions (`examples/polish_phones.rs --ipa`): 22,007 of the 22,842 words of Zipf 3 or more have the same phones; most of the rest are variants the norm gives as equal (ń or [j̃] before s, ŋ in native -nk-, -zm with s, jatł) or words that need their WSJP readings (nadzór, odznaka, ceremonia [ceremońja], zignorować [z-ignorować], budżet [bud-żet], English loans). Two rules it found, with WSJP's readings: the loans in -izm, -ista, -oid without the j (ateista, egoizm, android), a final double consonant as one (boss, grill). Left: the tables from the crawl of WSJP (running: `laprdus-sources/polish/wsjp/lookup-candidates.tsv`, 2,391 lemmas by class). For the tester: w after kr, tr (krwawy, trwały: WikiPron f, WSJP silent)
8. [x] Numerals and their agreement (`pl/numerals.rs`, `pl/nouns.rs`; tables from SGJP by `polish_words.py numbers`: `numerals.txt` the forms of every numeral by case, gender, collective or not, agreeing or governing, `nouns.txt` 59,043 noun forms with class, number and cases, `prepositions.txt` the cases each preposition takes, `units.txt` the nouns of the units): 1 as the adjective jeden in its noun's gender and case; 2 to 4 with the nominative plural, dwaj with a personal nominative and dwóch with its genitive; dwoje, pięcioro with dzieci, drzwi; 5 and up and the compounds in jeden governing the genitive plural; every numeral word declined in the case of the preposition and the noun, jeden inside a compound not (dwudziestu jeden); groups of three digits with spaces (not nine digits in three groups, a telephone number); the units and currencies of the RJP rules 6.1 (zł, gr, PLN, €, $, £, %, °C, km, kg ...) and tys., mln, mld, in the preposition's case; an amount with a decimal part in złote and grosze. `examples/polish_numbers.rs` prints how a sentence's numbers are read. For the tester: 1,5 read as jeden przecinek pięć (półtora?), 12,50 € as dwanaście przecinek pięćdziesiąt euro (the shared currency reader; euro and centy?), z 5 zł in the genitive (from) and not the instrumental (with), a number after a verb in the nominative (zapłaciłem 1 zł: jeden złoty, not jednego złotego)
9. [ ] Ordinals, dates, times, telephone numbers
10. [ ] Abbreviations, acronyms, Roman numerals
11. [ ] Spelling, symbol names, emoji
12. [ ] The recorded voices: derived units for y, ś, ź, dz
13. [ ] C API, CLI, SAPI5 installer, Configurator
14. [ ] NVDA add-on
15. [ ] Android
16. [ ] Apple and Linux sources
17. [ ] Interface translations into Polish
18. [ ] Documents, the full local rebuild, the tester's files

Not on this machine after 2026-11-28: `build/measure/venv` with the phoneme recognizer (torch, transformers, a 1.2 GB model). It is rebuilt before step 4; without it the new sounds rest on the tester's ear alone.

The tests `tests/dsp_against_cpp.rs`, `tests/frontend_against_cpp.rs` and `tests/numbers_against_cpp.rs` pass here without checking anything (the C++ dumps are not on this machine), so the comparison of step 0 is what guards Croatian, Serbian, Bosnian and Slovenian.

## Later

- Rerunning `tools/formant/english_words.py` drops *control* from the English table shared by hr, sr and bs, because the Croatian lexicon now overrides it. Serbian and Bosnian would then read it on the first syllable too. Decide before the next rerun.

## Questions waiting for an answer

- **For the Slovenian listener (next round):**
  - `ob 8:00 do 9:00` is read "ob osmih do devete". Should it be "ob osmih do devetih", like `ob 8:30–9:00`?
  - Should "nič pet" also go after od, pred, po and med? Today `od 8:05` is "od osme in pet minut" and `pred 10:05` "pred deseto in pet minut". The maintainer asked to change only *do* for now.
  - `od 8:05 do 16:00` is read "od osmih in pet minut do šestnajstih".
- **For the maintainer:**
  - Croatian: four words follow the tester against HJP, each stressed one syllable after HJP's rising accent: instrumént (HJP instrùment), pauzíra (paùzīrām), pozícija (pòzīcija), umétanje (ùmetānje). Keep them, or ask the tester again?
  - Croatian: *kraj* is long now (HJP krȃj, the noun), also where it is the preposition, which HJP has short (krȁj kuće).
  - Croatian: *control* is stressed on its first syllable now, but its *c* is still read [ts] ("tsontrol"), as the English words keep the voices' letter sounds. Should it be "kontrol"?
  - Where was MP3 (or MP4, ID3) heard as an ordinal: which app, and what exact text?
  - ESignal: after the fix, is the stress on "si" right by ear?

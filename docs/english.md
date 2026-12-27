# English in Laprdus: en-US, en-GB, en-AU

The formant voices speak English in three reference accents: **General American** (en-US), **contemporary Standard Southern British English** (en-GB) and **General Australian English** (en-AU). Each is a language of its own in the registry, with its own sounds, rules and melody. They are reference accents, as dictionaries and phonetics handbooks describe them, and no claim about how everyone in a country speaks.

Everything English was written from scratch for English (the maintainer's request of 2026-12-08). Nothing comes from another language of the engine: not its phones, letter-to-sound rules, stress, durations or melody. Only the machinery that belongs to no language is shared: the Klatt synthesizer, the builder's arithmetic, the doors through which a language hands the engine its rules, the dictionaries and the platforms. The "English words in Croatian text" of `languages/{hr,sr,bs}/english.rs` is another thing and is not used.

**State (2026-12-09).** Every part is in, on every platform, and is checked by tests that read the engine's phones and measure its audio. **No native listener has heard it.** What the tests and measurements show is what the engine does, not whether it sounds right; the listening set (section 13) and the questions for native listeners (section 14) are ready for that.

This document names the source of every rule and value by a key; section 15 lists the keys. A value without a source is called *provisional*, here and in the code, and is waiting for a measurement. Where the sources disagree or describe variation, the choice made is written down as a choice.

Contents:

1. The three accents and how one is chosen
2. From text to sounds
3. The lexicon
4. Words in no dictionary
5. Words written together
6. Weak forms
7. The accents
8. Connected speech
9. Where the main accent falls
10. Vowels and consonants
11. The melody
12. Numbers, dates, times, money, telephone numbers; letters, signs, emoji
13. Measurements and the listening set
14. What is provisional, what is unresolved, and the questions for native listeners
15. Sources
16. The data and its licences
17. Tools and tests

## 1. The three accents and how one is chosen

| | en-US | en-GB | en-AU |
|---|---|---|---|
| `Language` | `EnglishUs` | `EnglishGb` | `EnglishAu` |
| `code()` | en-US | en-GB | en-AU |
| `short_code()`: the key on the platforms (SAPI5, Android, Apple, settings) | en_us | en_gb | en_au |
| `dictionary_code()`: the user's files (`user_en.json`, `accents_en.json`), the bundled `emoji_en.json` | en | en | en |
| LCID | 0x0409 | 0x0809 | 0x0C09 |
| SAPI5 token number | 7 | 8 | 9 |
| Letter z | zee | zed | zed |

These are persisted by hosts and must not change. The three come after Slovenian in the registry; nothing before them moved.

**The voices.** Michael (`zvonko`), John (`stojan`) and Chris (`mirsad`) speak each accent, and they are the only voices an English lists: the singing presets speak every language but English, and the recorded voices do not speak it. Their profiles (pitch, voice quality) are the same as in every language. A voice that does not speak English gives way to Zvonko (Michael), as for every language. On SAPI5 the English tokens are "Laprdus Michael - English (United States)" and so on, none of them marked as the system's preferred English voice; Android and Apple have `zvonko-en_gb` and `com.hrvojekatic.laprdus.zvonko.en_gb`; Speech Dispatcher lists `Michael\ten-GB\tzvonko`. There are 73 voices on every platform on `lang-en`, and 89 on `lang-wip`, with Polish and Spanish.

**English without a region** ("en", "English", a host that names no country) is, in this order (the maintainer's decision of 2026-12-08; `Language::resolve()`, C API `laprdus_resolve_language()`, Android's `Language.fromTag()` mirrors it):

1. the English the user chose in the settings;
2. else the system's region, if it is the United States, the United Kingdom or Australia;
3. else General American.

English with another region goes to the nearest reference accent by an explicit table (`english_of_region()` in `src/common/language.rs`: Canada, the Philippines and Puerto Rico to American; New Zealand, Fiji and Papua New Guinea to Australian; Ireland, India, South Africa and others to British). That table is a choice, unvalidated, and says so in the code.

**Existing installations follow the system**, as for every language Laprdus speaks: an English system, or text marked as English, is spoken in English from this version on. Nothing is migrated.

**Dictionaries.** The three accents share one set of files. An entry may name its accents (`"languages": ["en-GB", "en-AU"]`), and the tag `en` means all three (`Language::tagged()`, `for_language()` in `src/common/dictionary/mod.rs`). A hand-edited file that is not JSON keeps the entries that can be read, and their tags count as in any other file. The Croatian dictionaries for every language (`internal.json`, `spelling.json`, `emoji.json`) never reach English (`uses_shared_dictionaries()` is false): English reads its own signs and letters.

## 2. From text to sounds

One clause goes through these steps (`src/common/languages/en/`):

1. `text.rs`: abbreviations are written out before the engine's clause splitter sees their period (that splitter ends a clause at every period before a space, which would cut "Mr. Smith" and "e.g. this" in two).
2. `reading/` and `numerals.rs` (`Grammar::read_text`): telephone numbers, dates, times, money, then numbers by themselves, in words of the locale (section 12). The shared converter's South Slavic rules never run for English.
3. The clauses, split at punctuation as for every language.
4. `frontend.rs`, `process()`:
   - `read_items()`: the tokens (`tokens.rs`), each word from the lexicon (`lexicon.rs`), else by its regular ending or as a compound of two lexicon words, else by the rules (`g2p.rs`); heteronyms by their clause; weak forms (`function.rs`). What the lexicon's form is in the accent comes from `mapping.rs`.
   - `connect()`: what the words do to one another: the linking r, the tap, the glottal stop (section 8).
   - `shift_teen()`: the stress of the -teen numbers.
   - `build()`: the stresses, the nucleus and the accents of the melody (section 9).
5. `realization.rs` with `phones.rs` and `acoustics.rs`: the durations, the segments and the melody of each accent, which the shared formant builder renders.

`examples/english_phones.rs` prints what step 4 makes of a text, in IPA, for the three accents:

```bash
cargo run --release --example english_phones -- --texts < words.txt    # a line of text, the three accents
cargo run --release --example english_phones -- --locale en-AU "far away"
```

What it gives for the words the request names (2026-12-09; US, GB, AU):

| Text | en-US | en-GB | en-AU |
|---|---|---|---|
| car | ˈkɑɹ | ˈkɑː | ˈkɐː |
| hard | ˈhɑɹd | ˈhɑːd | ˈhɐːd |
| far away | ˈfɑɹ ə.ˈweɪ | ˈfɑːɹ ə.ˈweɪ | ˈfɐːɹ ə.ˈwæɪ |
| bath | ˈbæθ | ˈbɑːθ | ˈbɐːθ |
| dance | ˈdæns | ˈdɑːns | ˈdæns |
| can't | ˈkænt | ˈkɑːnt | ˈkɐːnt |
| goat | ˈɡoʊt | ˈɡəʊt | ˈɡəʉt |
| face | ˈfeɪs | ˈfeɪs | ˈfæɪs |
| price | ˈpɹaɪs | ˈpɹaɪs | ˈpɹɑes |
| ladder | ˈlæ.ɾɚ | ˈla.də | ˈlæ.ɾə |
| latter | ˈlæ.ɾɚ | ˈla.tə | ˈlæ.ɾə |
| water | ˈwɔ.ɾɚ | ˈwɔː.tə | ˈwoː.ɾə |
| They will record the record. | ðeɪ wɪl ɹɪ.ˈkɔɹd ðə ˈɹɛ.kɚd | ðeɪ wɪl ɹɪ.ˈkɔːd ðə ˈɹɛ.kɔːd | ðæɪ wəl ɹɪ.ˈkoːd ðə ˈɹe.koːd |
| photograph | ˈfoʊ.ɾə.ˌɡɹæf | ˈfəʊ.tə.ˌɡɹɑːf | ˈfəʉ.ɾə.ˌɡɹɐːf |
| photography | fə.ˈtɑ.ɡɹə.fi | fə.ˈtɒ.ɡɹə.fi | fə.ˈtɔ.ɡɹə.fi |
| I want to go. | aɪ ˈwɑnt tə ˈɡoʊ | aɪ ˈwɒnʔ tə ˈɡəʊ | ɑe ˈwɔnt tə ˈɡəʉ |
| I can swim. | aɪ kən ˈswɪm | aɪ kən ˈswɪm | ɑe kən ˈswɪm |
| Yes, I can. | ˈjɛs ‖ aɪ ˈkæn | ˈjɛs ‖ aɪ ˈkan | ˈjes ‖ ɑe ˈkæn |
| bread and butter | ˈbɹɛɾ ən ˈbʌ.ɾɚ | ˈbɹɛd ən ˈbʌ.tə | ˈbɹeɾ ən ˈbɐ.ɾə |
| BVIAccessibility | ˈbi ˈvi ˈaɪ ˌæk.sɛ.sə.ˈbɪ.lɪ.ɾi | ˈbiː ˈviː ˈaɪ ˌak.sɛ.sɪ.ˈbɪ.lɪ.ti | ˈbiː ˈviː ˈɑe ˌæk.se.sə.ˈbɪ.lə.ɾi |

The symbols are those of each accent's own description (ANAE2 and MW for American, R04 and L12 for British, CP07 and HCE97 for Australian): Australian ɐː, ɑe, æɪ, əʉ, oː are its own vowels, not American or British ones written another way. *Will* is [wəl] in Australian English, the form Mannell and Cox's table gives for connected speech (MQ-T), and the full [wɪl] in the other two, for which no description of a weak *will* was read.

## 3. The lexicon

**One lexicon for the three accents.** A form is written once, with its vowels as Wells's lexical sets (J. C. Wells, *Accents of English*, 1982, vol. 1, ch. 2; W-LS) and with r wherever a rhotic accent has one; `mapping.rs` says what each accent makes of it (section 7). Non-rhotic accents drop an r that no vowel follows, which is also what gives them the linking r. A word no set captures has a form for each accent (*tomato*, *schedule*, Australian *dance*). The notation, one ASCII character a sound (`src/common/languages/en/dia.rs`, and `tools/english/dia.py` for the tools; the two change together):

```text
I KIT      E DRESS    a TRAP     Q LOT      V STRUT    U FOOT     @ commA
i FLEECE   u GOOSE    A PALM     O THOUGHT  3 NURSE    y happY
e FACE     o GOAT     Y PRICE    W MOUTH    X CHOICE
B BATH     C CLOTH    7 NEAR     8 SQUARE   9 CURE
p b t d k g   c (tʃ)  J (dʒ)   f v T (θ) D (ð) s z S (ʃ) Z (ʒ) h
m n N (ŋ) l r j w
'  primary stress, before its vowel       %  secondary stress
```

START is `Ar`, NORTH and FORCE `Or`, lettER `@r`, NURSE `3r`; NEAR, SQUARE and CURE are followed by `r` where the spelling has one.

**The sources** (section 16 has their licences):

- **CMUdict** (BSD 2-clause): the American form.
- **Britfone 3.0.1** (MIT): the British form.
- **Wiktionary**, through the Wiktextract dump of kaikki.org of 30 October 2026 (CC BY-SA 4.0): a second source where it labels a form with an accent (US, UK or RP, Australia), and the only open source of General Australian forms; read by `tools/english/wiktionary.py`.
- **VarCon** of SCOWL (its own permissive licence): the spelling variants (colour and color are one entry).

Which lexical set a word's vowel belongs to (BATH or TRAP, PALM or LOT, CLOTH, the yod, -ary and -ory, happY, the weak vowels) comes from laying the American form against the British one, never from the American form alone (`tools/english/correspond.py`, `lexicon.py`). No dictionary of Australian English could be used: the Macquarie Dictionary is not open. The Australian forms are therefore mostly *derived*: the lexical-set form read by the Australian rules of section 7.

**How far each form is known**, kept in the table for each accent and counted in `tools/english/reports/lexicon.json`:

| Standing | American | British | Australian |
|---|---|---|---|
| V: verified (two independent sources of the accent agree) | 13,220 | 6,527 | 4 |
| C: confirmed (the two dictionaries agree through the correspondences of the sets) | 7,465 | 7,383 | 0 |
| S: from one source | 105,622 | 7,397 | 2,759 |
| D: derived from the form of another accent | 404 | 105,404 | 123,948 |

**What the table holds**: 126,711 entries, 2,147,008 bytes, front-coded and read when English is first spoken (`lexicon.rs`). By kind: 97,319 headwords, 28,077 regular inflections of another entry (-s, -'s, -ed, -ing, and -er and -est where the partner of the comparison is in the lexicon; counted by spelling and sound) and 1,315 spelling variants. Within them, 1,499 entries have a form for each accent and 107 are heteronyms. Nothing is pruned: an entry the rules would read the same way stays a known pronunciation, not a prediction.

**Heteronyms** (`tools/english/heteronyms.tsv`: *record*, *lead*, *read*, *wind*, *live*, *tear* and others) are told by their clause: a noun after an article or a possessive, a verb after a pronoun, *to* or an auxiliary, *live* after an article the adjective, *lead* after *of* the metal (the last not measured on a corpus: provisional). A heteronym's form comes from each accent's own dictionary: the noun *record* is /ˈɹɛkɔːd/ in Britfone and Wiktionary and /ˈɹɛkɚd/ in CMUdict.

**Stress.** A source form without a main stress (91 words) got one by rule; a form with several (1,131: CMUdict writes compounds and letter names so) keeps the one Britfone has (42), else Wiktionary's (97), else the last (992; of the words Wiktionary settles, 61 have it on the last, 42 on the first). CMUdict's secondary stress on a final -y (552 words: *company*, *probably*) is no stress (of those Wiktionary has, 68 have none and one has). The -teen numbers are stressed on -teen, and on their first syllable before a word stressed on its first (*ˌfourˈteen*, *ˈfourteen ˈpeople*; Wiktionary's notes "in most cases" and "next word stressed near the first syllable"; `shift_teen()`).

**The review queues**: `tools/english/reports/review.tsv` (the words the two dictionaries disagree on, stresses added or removed), `wiktionary_review.tsv` (where Wiktionary says another thing) and `coverage_review.tsv` (the words of running text read by rule). Wiktionary against the lexicon (2026-12-09, `reports/wiktionary.json`):

| | words it labels for the accent | agree | differ in a weak vowel | differ in stress | differ otherwise |
|---|---|---|---|---|---|
| American | 16,267 | 13,284 | 1,334 | 166 | 1,483 |
| British | 15,954 | 12,636 | 1,321 | 187 | 1,810 |
| Australian | 3,930 | 2,760 | 650 | 25 | 495 |

**Forms of one accent by hand** go into `tools/english/accents.tsv` with their sources and standing (30 rows: Australian *can't* and *aunt*, *duration*, *outside*). The lexicon is never edited by hand: `tools/english/lexicon.py` writes it (section 17).

## 4. Words in no dictionary

A word that is in no source is read, in order, by its regular ending (an entry plus -s, -ed, -ing, -er, -est, -ly, -ness and so on), as a compound of two lexicon words, and only then by the rules of `tables/rules.txt` (`g2p.rs`). The rules are learned from the lexicon by `tools/english/g2p.py`: every word's letters are laid against its sounds, and for each letter in its surroundings (up to three letters before and five after) the sound it spells most often is kept where it differs from what narrower surroundings say: 36,056 rules, 380,837 bytes, from 115,635 words. A word read this way is a prediction, never a known pronunciation.

What the rules are worth, measured on 11,974 words they were not made from (rules learned again without them; `reports/g2p.json`):

| | |
|---|---|
| read exactly as the dictionary has them | 47.65 % |
| the same but for the stress | 53.94 % |
| sounds wrong (added, left out or changed), of all the dictionary's sounds | 10.47 % |
| exact, by number of syllables: 1, 2, 3, 4, 5 or more | 75.2 %, 53.4 %, 32.7 %, 30.7 %, 38.1 % |

In running text the rules read under 1 % of the words (section 13).

## 5. Words written together

`tokens.rs` takes a token written in mixed case apart: BVIAccessibility is "B V I accessibility", XMLHttpRequest "X M L H T T P request", NVDASettings "N V D A settings", and none of these is written into a table. Case is kept until the token is split, because it is the only sign of where the words begin. What decides a reading, in order:

1. the host's spelling mode (the engine spells the text before this code sees it);
2. the user's dictionaries, which have rewritten the text already, and the lexicon's entry for the whole token as it stands (iPhone, macOS, eBay);
3. the boundaries of case, digits and separators, each part read as the word the lexicon knows, or letter by letter;
4. what is left is read as one word where it can be said, else by its letters.

The parts of a token always join back to the token, character for character: nothing is dropped, doubled or moved (`the_parts_of_a_token_join_back_to_it`, 20,000 random tokens). An all-capitals word the lexicon knows as a word is read as one (SAVE, NOW); one it does not know is spelled (NVDA).

## 6. Weak forms

The words with a weak form (`function.rs`: *a, am, an, and, are, as, at, be, been, but, by, can, could, did, do, does, for, from, had, has, have, he, her, him, his, I, if, in, into, is, it, its, me, must, my, of, on, or, our, shall, she, should, so, some, than, that, the, their, them, there, they, this, to, us, was, we, were, will, with, would, you, your*; not all of them have a reduced vowel: some are only unstressed) are said without stress and with a reduced vowel unless something makes them strong.

Sources:

- **Australian**: Mannell and Cox's table of function words (MQ-T): citation form, form in connected speech, form in rapid speech. Where it stars the citation form as common in connected speech too (*been, do, does, he, her, him, his, is, must, some, that, there, were, who, will, would, you*), the full vowel is kept, without stress.
- **British**: Wells's "strong and weak" (WB-sw: *at, them, from, us, are, for*; *on* always strong) and Roach's transcribed passage (R04 p. 244: *the, and, was, were, that, than, as, of, at, to, he, his*).
- **American**: the reduced variants CMUdict lists beside the full ones (*to, the, a, and, can, for, was, of, from, at, as, them, than, that, have, has, had, are, were*). No description of American weak forms was read: that is open.
- **When the strong form is said**: at the end of a sentence, in a contrast, in a coordination, under emphasis, when the word is cited (RCH12, a summary of Roach's chapter 12; the chapter itself was not read). Here a preposition or an auxiliary is strong at the end of its clause and before a pause (*Yes, I can.*), and an article, a conjunction and a pronoun stay weak there (*tell them*), which is a choice of this implementation.
- *The* is [ðə], and [ði] before a vowel (R04 p. 244; CP07 p. 347).

## 7. The accents

The rules of `mapping.rs`, which turn a lexical-set form into each accent's sounds, and their sources. The keys are in section 15; the full findings of each source were read in the saved copy.

### General American

- **Rhotic** (ANAE2 p. 13): r after a vowel is said; NURSE and lettER are r-coloured vowels, "usually a single sound, not a sequence" (MW p. 2).
- **LOT = PALM** (*father*, *bother*; ANAE2 Table 2.4 and fn. 13, p. 13, "the typical American dialect in which /o/ has merged with /ah/").
- **THOUGHT kept apart** from LOT (Wells's GenAm in ANAE2 Table 2.4). The cot-caught merger covers "roughly half" of North America (ANAE9 p. 58); keeping the two apart is the reference's choice.
- **BATH = TRAP** (WB-db; only traditional Eastern New England has the broad vowel, ANAE2 p. 14).
- **CLOTH = THOUGHT** before voiceless fricatives and back nasals (*loss, cloth, off, strong, song*; ANAE2 p. 13).
- **Mary = marry = merry**, "the great majority of North Americans" (ANAE8 p. 56); **hurry with furry** (MW p. 2); **mirror and nearer** merged before r (ANAE2 p. 14).
- **No yod after coronals** (*tune, due, new, suit*: "no trace of it", ANAE8 p. 53; ANAE2 p. 14), before a stressed vowel and before an unstressed one before the main stress with no stress before it (*tutorial*, *numeric*, *stupidity*: CMUdict has no yod there in 340 words and one in 9; `pretonic()`); after the main stress it stays (*menu*, *continue*).
- **happY** is the vowel of FLEECE, short and unstressed (MW p. 3).
- **wine = whine** (ANAE8 p. 49: 511 of 613).
- **The tap** for t and d between a vowel and an unstressed vowel or syllabic l (*water, ladder, bottle*: MW p. 5, "ladder and latter ... are often homophones"; PORT rule 5).
- **Syllabic l and n** after a consonant where no vowel follows (*bottle, button*; MW p. 2).

### Standard Southern British

- **Non-rhotic**, with the **linking r** (*far away*, *better off*). The intrusive r (*law[r] and order*) is said by "speakers of all social classes" but is still disliked by the speech-conscious (W97; W-CK 3.4): no r is put where the spelling has none. That is a choice.
- **BATH = PALM** before fricatives and nasal clusters (*after, past, dance, chance*; WB-lo, WB-db).
- **LOT** a rounded vowel of its own; **CLOTH = LOT** (*cough, soft, cross*: "nowadays they are pronounced with /ɒ/", W97).
- **TRAP** is [a] (L12: "it's more accurate to use a for SSB"; W97); the transcription follows the contemporary description, not the older [æ].
- **CURE**: *sure*, *poor*, *moor*, *your* have the vowel of NORTH word by word, as Britfone has them (W97: *your* "no longer /jʊə/ but /jɔː/", Wells's poll for *poor*); *tour*, *jury*, *cure* keep the diphthong (W97: *jury*, *rural* "resistant"). The CURE contrast is left in the few words that keep it.
- **SQUARE** is long [ɛː] (L12; W01; R04 p. 241).
- **The yod** stays after t, d, n (*tune, duke, new*; WB-lo), without coalescence (W97 calls its avoidance a touchstone of RP but doubts it still holds; the reference keeps it).
- **happY** is [i] (R04 p. 241; W97), also before a vowel (*video, radio*: R04 p. 242), in every accent.
- **Weak vowels**: the drift from weak ɪ to ə (*possible*, *-ity*, *-less*; W97) follows Britfone word by word; inflections keep ɪ (*wanted*, *boxes*; R04 p. 244).
- **The glottal stop** for t (section 8).
- **No tap**: t between vowels is aspirated or plain; intervocalic glottal stops "remain firmly excluded" (W-CK 3.2; W97).
- **Dark l** before a consonant or a pause, clear before a vowel (R04 p. 241).

### General Australian

- **Non-rhotic**, with the **linking r** (CP07 p. 343). The intrusive r is "commonly found" (CP07 p. 343; MQ-T), and is not put in, as in British English: a choice, and a question for listeners.
- **The vowels** are Australian ones, not British ones written another way (HCE97 Table 10, p. 178; CP07 pp. 343-345): FACE æɪ, PRICE ɑe, MOUTH æɔ, GOAT əʉ, GOOSE ʉː, START ɐː, STRUT ɐ, THOUGHT and NORTH oː, SQUARE eː, LOT ɔ.
- **BATH**: the vowel of START before a fricative (*bath, grass, laugh, last*: MQ-FS; MQ-T; CP07 p. 347), that of TRAP before a nasal and a consonant (*dance, chance, plant, example, demand*: MQ-FS "Dance", MQ-RA; "usually ... but there are also many speakers who use the vowel in 'cart' ..., particularly in South Australia"). *can't* and *aunt* have START by hand (MQ-T names *can't*; *aunt* is in no source read: provisional).
- **CLOTH = LOT** (*off*, *tossed*; CP07 p. 347; MQ-T).
- **CURE**: *sure* with THOUGHT (CP07 p. 345: "a homophone with shore"); *pure* and *cure* as two vowels [ʉːə] (CP07 p. 345; MQ-T).
- **Weak vowels**: unstressed KIT is the schwa (*rabbit, carrot, roses, wanted*: CP07 p. 345, "Schwa ... does not functionally contrast with /ɪ/"; MQ-FS), but not before a velar or a palato-alveolar (*music, running, radish*: MQ-T). That rule moves 108 rows of the verification table away from Wiktionary, which writes ɪ there: section 14.
- **happY** is iː (CP07 p. 345); before a vowel too (*guardian*: MQ-T).
- **The yod** stays after coronals (*new*), with coalescence in *tune* [tʃʉːn] and *dune* (CP07 p. 343; MQ-FS).
- **The tap** for t between vowels before a weak vowel, and across words before any vowel (*get out, ride on*: CP07 p. 343, "tolerated"; "not usually obligatory"). The reference makes it.
- **The glottal stop** for t before a syllabic n and before a sonorant of the next word (*button; light rain, not now*: CP07 p. 343).
- **Dark l** before a consonant or a pause (CP07 p. 343).
- **Not made yet**: the long /æ/ of *bad, mad, glad, sad*, before g and before a nasal in the same syllable (CP07 p. 343; MQ-FS "Bad/lad"). Section 14.

## 8. Connected speech

`connect()` in `frontend.rs` applies these across the words of a clause and inside a word; a pause between two words stops all of them.

- **The linking r** (British, Australian): a word that ends in an r the accent says only before a vowel (*far*, *better*) says it before a word that begins with a vowel (*far away*, *better off*; R04; CP07 p. 343). No intrusive r (section 7).
- **The tap** (American, Australian): t and d after a vowel or r and before an unstressed vowel or a syllabic l (*water, ladder, bottle*), and at the end of a word before a word that begins with a vowel (*get a, ride on*): any vowel in Australian English (CP07: "get out"), an unstressed one in American English, where the sources read do not settle the stressed one. The last vowel of *tomato*, *potato*, *photo* is neither reduced nor stressed: the dictionary's secondary stress there does not keep the tap away.
- **The glottal stop for t**: before a syllabic n in all three accents (*button, cotton, certain*: R04 p. 241, CP07 p. 343, MW p. 5), with an alveolar F2 locus so the preceding vowel still transitions naturally into `/t/`. Pre-consonantal and word-final `/t/` keep their crisp alveolar closure and release across all three accents for clear speech synthesis diction.
- **Weak forms** (section 6) and the **-teen** shift (section 3).

The tests of `en/tests.rs` check each of these across words; the coverage matrix counts no phone pairs across words, because its rows are words (section 13).

## 9. Where the main accent falls

- **The nucleus** of a clause is the word marked as the focus (of a marked stretch, its last word that is no function word); else the last word that is no function word; else the last word said in its strong form; else the last word (`nucleus_of()`).
- *One* and *ones* stand for a noun already named and do not take it (*the red one*): a choice of this implementation until the handbooks' rules are read.
- **Accents before the nucleus**: every word with content before it, but not one whose stressed syllable stands directly before the stressed syllable of the next accent (*big red house* is said with accents on *big* and *house*). That last rule is a choice: GKC05 counts 2.1 accents in a phrase and does not say which words lose theirs.
- **Focus** comes from the engine's focus mark (`text::marks::mark_focus_after()`), which the engine writes before every word that SSML's `<emphasis>`, SAPI's `<emph>` or a voice tag emphasizes in an English text. Capital letters are never a mark: *I asked for the RED one* is read as the unmarked sentence with *RED* a word. NVDA and TalkBack pass no emphasis of their own. The focused word's peak is raised 2.8 st (XX05) and its vowel lengthened (K79 rule 8).

## 10. Vowels and consonants

Every number is a published one, read in the paper itself, and listed with its table and page in `tools/english/measurements/vowels.tsv` and `timing.tsv`. All are adult men.

**Vowels** (`acoustics.rs`):

- **General American**: H95 Table V (45 men, mostly Michigan, /hVd/ alone) for the vowels that do not move, and the same study's data file (H95d, at 20 % and 80 % of the vowel) for where *hayed* and *hoed* begin and end; L14 Tables II and IV (men of 25 to 50) for PRICE, MOUTH and CHOICE. The r after a vowel (*car, hard*) is HA95 Table 7.3 (six men).
- **Standard Southern British**: W13 Tables 4.3 and 4.4 (7 men of 18 to 30 from the Home Counties, /fVf/ in a sentence). D97's BBC broadcasters of the 1980s are an older voice and are not used.
- **General Australian**: E16 Table I (7 men of 18 to 30 from Western Sydney).
- **The schwa**: no source read measures it in running speech, for any accent (provisional): American a neutral tube of a man's length, British and Australian the quality of NURSE (W13, E16; L12 groups schwa with NURSE), and at the end of an Australian word that of STRUT, "often similar to the vowel in 'cut'" (MQ-FS).
- **Dark l**: K80's l moved by the ratio of Espy-Wilson's l after a vowel to her l before one (EW92 Table VI).
- **Durations**: General American has K79's inherent and shortest durations (Table 1, p. 292) and his rules (pp. 295-296). The British and Australian studies give the *proportions* of the vowels to one another; the scale is K79's: W13's durations times 1.85 and E16's times 1.29, the mean ratio of K79's KIT, DRESS, STRUT and FOOT to theirs (the four vowels that are short in every accent). A vowel is shorter before p, t, k (K79's rule).
- **Diphthongs** (PRICE, MOUTH, CHOICE, FACE, GOAT) have a steady start, a glide and a steady end, timed by G68 Table I (five American men at three rates). The British and Australian vowels of the same sets have the same division: provisional.

**Consonants** (`phones.rs`, `realization.rs`):

- **Formant values for synthesis** of each consonant: K80 Tables II and III (matched to the author's own General American).
- **Where the second formant of a vowel sets out** (the locus): t, d, the tap and n by SS96 Table 1 (twenty-two men); p, b and m by F94 Table 2 (scaled to men); k, g and ŋ by the vowel after them, two lines fitted to F94's appendix.
- **Fricatives**: JWW00 (twenty speakers), their spectra and their levels against the vowel (Table V: f −20.5, v −13.0, th −21.7, dh −13.6, s −11.0, z −8.8, sh −9.8, zh −9.2 dB; the engine measures −20.8, −13.1, −21.9, −14.0, −11.0, −9.0, −9.9, −8.3 with `tools/english/levels.py`).
- **Nasal murmurs**: the poles of FU62 (as R82 Table 1 reprints them) and the antiresonance of FU61 (pp. 186-188): near 1000 Hz in m, 1700 Hz in n, above the band in ŋ. The synthesizer got one pole and zero pair for it (`Sound.zero`), which runs for no other language.
- **Bursts and velar coarticulation**: stop burst levels and compact velar burst spectra (`phones.rs`, `realization.rs`) keep `/k, g/` clearly distinct from labials and alveolars in every position, including before liquids/glides (*quick, clean, cream*) and syllabic `/l̩/` (*Michael, pickle, nickel*). In `builder.rs` (English realization only), coda consonants coarticulate with a preceding diphthong's offglide (`rposition`) and post-vocalic stop closures take their place from the preceding vowel's final formant target, giving true F2/F3 velar pinch (*Michael*, *like*, *bike*, *make*).
- **The time from a stop's release to the voice**: American LA67 (ten speakers, sentences: p 35, t 48, k 55 ms before a stressed vowel); Australian MI19 Table 2 scaled by what LA67's sentences are of LA64's words, and before an unstressed vowel by AN10's ratio (Table 6). After s it is short (*st* 23 ms), before r, l and w longer (*tr* 93 ms of t's 64), and the r, l or w after p, t, k keeps 27 ms of its voice (K73b Tables VII-1 and VII-3; K73a Table XIX-3). British stops take the American values: provisional.
- **The tap**: a contact of 20 to 40 ms (K79; HJS10).
- **The voice of a closed b, d, g** has the steep source K80 describes (p. 978); before a pause or a voiceless sound it dies in the closure (CP07 p. 343; R04 p. 240).
- **Provisional**: the levels of the breath and of h, the bandwidths of some noises, the share of a burst in the time to the voice of p, a vowel's nasality before m, n, ŋ (no source read), the British and Australian stops.

## 11. The melody

`realization.rs`, "Melody", has every number with its source; this is the summary. Heights are semitones above the low a statement ends on (PAT Table A.1: eight readers from the south of England ended at 81.2 Hz on average, 5.5 st under Michael's 112 Hz).

**Southern British** (PAT Tables A.1 and A.3, eight men reading prose): the first peak of a sentence 13.7 st above the low, later peaks 9.7, the valleys between them 3.0. Statements fall (93.8 %), with falls before the nucleus too; a yes/no question most often has a falling accent (72.2 %) and a rise at its end (55.6 %): the **fall-rise**; a question with a statement's word order rises from a low accent (88.9 %) (G04, GKC05: IViE, Cambridge). Peak alignment: LAD09. A clause inside a sentence begins 3.5 to 3.9 st under the sentence's first peak and ends 2.4 to 3.9 st above the last low, with a fall-rise (L88). Southern British "compresses" a movement into a short last syllable instead of cutting it off (G04, GP02).

**General American** (XX05 Table 1, eight speakers): peaks of the first, third and fifth word 10.9, 9.9 and 8.1 st above the low, the lows before them 7.7, 6.8 and 5.6, the low 6.7 % into the stressed syllable and the peak at 97 % of it in the first word. A longer sentence begins 0.51 st higher for every second (YL14). Statements end H* L-L%, the fall taking about 200 ms (P81); **yes/no questions rise from a low accent**, L* H-H%, in 79.8 % (H17); wh-questions fall in 81 % (H10); a question with a statement's order is H* H-H%; list items L* H-; a clause that goes on mostly stays high (H-L%) (CS11); a name called after a sentence and a tag are L* L-H% (TOBI, PH90). A question rises from about 80 to about 145 Hz where the statement ends at 72 (APL84 Fig. 1, read by eye).

**General Australian**: the same tunes as American English (FGW). A question is the **high rise**, H* H-H%, ending about 40 % above the accent (5.8 st; Halliday, in FGW); a statement that holds the floor rises from a low accent almost as high (FGW, F05). Those sources count the rising statement in dialogues. In reading aloud it is a choice (`AUSTRALIAN_RISING_STATEMENTS`): **the high rise is a continuation tune, on a clause that goes on, never on the end of a statement or a short item**. Nothing read measures the Australian range or the place of its peaks: those heights are the mean of the two other accents, provisional.

**The tunes by accent** (`ending()`):

| Clause | American | British | Australian |
|---|---|---|---|
| Statement | fall | fall | fall |
| Yes/no question | low rise (L* H-H%) | fall-rise | high rise |
| Question with a statement's order | high rise | low rise | high rise |
| Wh-question, embedded question | fall | fall | fall |
| Clause that goes on (comma) | plateau | fall-rise (3.2 st) | fall-rise (4.0 st); high rise for a statement that goes on |
| Tag, name called | low rise | low rise | low rise |
| Exclamation | fall, peaks 3.1 st higher | the same | the same |

**Exclamations**: every peak 3.3 st higher, the lows where they are, the vowel of the main accent longer: LP84 pp. 169 and 178 (more emphatic renditions), CB18 4.1.3 (seventeen speakers of Southern British English: "What a ...!" peaks at 262 Hz against 216 Hz), RS20 (two consultants: L+H* accents, "extra-high targets"). Those measured "What a ...!" exclamations and growing emphasis; nothing read measures a statement written with an exclamation mark, nor American or Australian exclamations: provisional for those.

**Provisional in every accent**: the height of the rise at a comma, how low a British low accent is.

## 12. Numbers, dates, times, money, telephone numbers; letters, signs, emoji

`numerals.rs` and `reading/` read every number in the locale's words; nothing goes through the shared converter. The usage comes from Wikipedia's articles on date and time notation in the three countries, on English numerals and on the names of 0 (read 2026-12-08): a description of usage, not of pronunciation, and the best open one found. Where nothing was read for a locale, it is said below.

- **Cardinals**: the same words in the three accents; British and Australian English say *and* after the hundreds (*one hundred and five*), American English usually not. Decimals digit by digit after *point* (*three point one four*). Years in pairs (*nineteen eighty-four*; *two thousand five* US, *two thousand and five* GB/AU), decades (*the nineteen nineties*), ranges, identifiers (*version one point two point three*), units (*two point five centimeters*). A hexadecimal number of two digits or more is dictated, *0x80070005* *zero x eight zero zero seven zero zero zero five* (2026-12-26, I-179).
- **Ordinals**: 1st to any size, with the right ending only (*21st*, not *21th*); the tests read every one from 1st to 1,000th with its right and its wrong endings.
- **Dates**: figures in the locale's order, the month first in American English, the day first in British and Australian (03/04/2027 is March the fourth to an American and the third of April to the others); the ISO form; the month written out. Figures that are no date in the locale's order stay figures and are never read in another order (13/04/2027 in American English; 31/04 anywhere; the 29th of February only in a leap year). Said: American *January twenty-first, twenty twenty-four*; British *the thirty-first of December*, and *December the third* where the month is written first. No description of how Australians say a date was read: as in British English.
- **Times**: *twelve thirty*, *twelve oh nine*, *nine o'clock*, the 24-hour clock with *hundred*, *oh eight thirty*, 00:30 *zero thirty* (the American article; nothing read for the others), 00:00 *midnight*; am and pm by their letters. 25:00 and 12:75 are no times.
- **Money**: $5.99 *five dollars and ninety-nine cents*, £3.50 *three pounds and fifty pence*, €20, 50p, $5 million, USD 20. The full way of saying an amount, which every accent has; the shorter ways (*three pounds fifty*) are not used. No description of how amounts are said was read: the words are plain arithmetic.
- **Telephone numbers**: every figure said, in the groups written, the plus said, an extension said as one; never one large number. British: 0 is *oh*, two equal figures *double* (*double oh seven*), 999 *nine nine nine*; American: each figure by itself, 0 *zero*; Australian: as British, for no description of Australian usage was read. The tests use only the numbers kept free for fiction in each country (555-0100 to 555-0199; Ofcom's 020 7946 0xxx, 01632 960xxx, 07700 900xxx; ACMA's (02) 5550 xxxx, 0491 570 156, 1800 160 401; from the Wikipedia article that cites the three regulators, whose own pages could not be read).
- **Through NVDA**: NVDA's English symbol table names the slash and the plus from the level "some" up and writes a space for them at "none". The add-on's speech filter therefore gives English text no spaced dates, and at "none" writes a date's slashes as hyphens and a telephone number's plus as the word (`globalPlugins/laprdus/_english.py`; `tests/nvda/english_text.tsv` has what reaches the engine at each level, checked by the add-on's and the engine's tests).

**Letters** (`words.rs`): the names are CMUdict's entries for the letters, with the one difference between the accents: z is *zee* in American English and *zed* in British and Australian English (Britfone has *zed*). h is *aitch* in all three: Wells's poll found 84 % preferring *aitch* to *haitch* (WB-ha). English spells by letter names alone (`letter_sounds()` is false): the switch for letters as sounds is hidden on every settings screen while an English is chosen. Letters written one by one (A B C) are named.

**Signs** (`SIGN_NAMES` in `words.rs`), by accent: *period* and *full stop*, *exclamation point* and *exclamation mark*, *number sign* and *hash*, *parentheses* and *brackets*.

**Emoji**: `data/en/emoji.json`, written by `tools/english/emoji.py` from the Unicode CLDR 48 `tts` annotations of en, en_001, en_GB and en_AU, with CLDR's licence in the file; staged as `emoji_en.json`. The 104 emoji the accents name differently (*eggplant* and *aubergine*, *pickup truck* and *ute*) have an entry for each, tagged with its accents.

## 13. Measurements and the listening set

### Verification tables

`tools/english/verify.py` writes `tools/english/verification/en_us.tsv`, `en_gb.tsv` and `en_au.tsv`: for every row the word or sentence, its context, the expected and the engine's form, the sources of three passes (the accent's dictionary; Wiktionary's row for the accent or for no variety; a description: the stressed vowel of its word list, or for a function word in a sentence its forms in connected speech), accepted variants and the status. The rows: the words and sentences the request names and the minimal pairs (`words.tsv`), the key words of the published descriptions (`described.tsv`: ANAE Table 2.1, R04 p. 242, CP07 pp. 343-344), and the 2,000 most frequent words of the wordfreq list (`frequent.txt`). The test `the_verification_tables_are_what_the_engine_says` fails when the engine says another thing than a row has.

| Status (2026-12-09) | American | British | Australian |
|---|---|---|---|
| verified (three passes agree) | 1,898 | 1,897 | 22 |
| single (one source, none against) | 168 | 124 | 1,132 |
| unresolved (a source says another thing) | 41 | 78 | 198 |
| predicted (no source) | 5 | 13 | 760 |

An unresolved row says where the engine's trace parts from its sources: American 38 in text to phones, 2 in a weak form, 1 in a weak vowel; British 76 in text to phones, 1 in the stress, 1 in a weak vowel; Australian 90 in text to phones and 108 in a weak vowel (mostly the Australian weak KIT of section 7). "Unresolved" is never counted as verified; whether the audio is right is the listeners' question.

### Coverage of running text

`tools/english/coverage.py` counts nine pages the lexicon was not made from, three for each accent: a city's travel guide (Wikivoyage), its central bank and an observatory (Wikipedia), downloaded and not checked in (`reports/coverage.json` names each revision). The share of the running words whose pronunciation comes from a source (a function word, the lexicon, a regular ending, two words of the lexicon):

| | running words | from a source |
|---|---|---|
| American (Chicago, Federal Reserve, Hubble Space Telescope) | 47,073 | 97.99 % |
| British (London, Bank of England, Jodrell Bank Observatory) | 38,979 | 98.20 % |
| Australian (Sydney, Reserve Bank of Australia, Parkes Observatory) | 26,667 | 97.92 % |
| everyday / professional / academic | 71,889 / 21,553 / 19,277 | 98.42 % / 98.28 % / 96.38 % |

Of the Australian words, 45 % have a form derived by correspondence (American 0 %, British 5 %). The rest are read by rule or letter by letter: 665 words, 2,202 of 112,719 running words, in `reports/coverage_review.tsv` (Jodrell, IATA, Euston, Pancras, Barangaroo, Macquarie; most letters are abbreviations and units).

### The coverage matrix

`tools/english/matrix.py` (`reports/matrix.json`, the gaps in `reports/matrix_gaps.tsv`) tags what the engine makes of the held-out text (attested) and of the verified and single-source rows (covered) by stress, boundary and neighbours: the letters A to Z; 57 graphemes; every phone in stressed and unstressed syllables (covered: American 83 of 88, British 89 of 94, Australian 82 of 96); the contrasts between the stressed vowels and 25 consonant contrasts, each with a minimal pair where the rows or the text have one (American 113 of 116, British 176 of 196, Australian 157 of 196); onsets and codas; pairs of phones inside a syllable (94 % of the running text covered) and between syllables (89 %), and triples (40 %, 38 %, 29 %). Pairs across words are not counted, because the rows are words; the tests check the linking r, the tap and the glottal stop across words. Left without a minimal pair: s and zh (English has hardly any), the vowel of *cure* in British and Australian English (few words keep it), and several Australian vowel pairs.

### Cost

`cargo run --release --example bench` on the development Mac (2026-12-09): the first English phrase of a process, which reads the lexicon, 4.1 ms; a phrase afterwards 0.7 ms; the first clause of a paragraph 2.7 ms; a paragraph about 1,050 times faster than real time; a change from Croatian to British English 0.7 ms. The library grows from 4.19 MB at the baseline to 6.99 MB.

### The listening set

`tools/english/listening.py`, with its items in `tools/english/listening.tsv` (34 items), renders 264 files with the same settings and without the user's: each item in the three accents by Michael and, for the melody, by John and Chris, at the rates 1.0 and 2.5. The items: the melody of the twelve kinds of sentence (*You finished the report.*, *?*, *!*, the wh- and yes/no questions, a list, a vocative, an embedded question, a tag, a continuation) and the focus pair (*I asked for the red one.* with *red*, then *asked*, marked by the focus mark); the accent checks of section 2; weak forms; *though, through, rough, cough*; heteronyms; minimal pairs; BVIAccessibility, NVDASettings, screenReaderSettings; isolated labels; numbers, dates, ordinals, money; letters and telephone numbers to write down.

```bash
python3 tools/english/listening.py            # build/english-listening by default; numpy for the pitch
```

- `listener/` is what a listener gets: the files named by codes in a shuffled order, and `sheet.md`, a first-hearing sheet that asks the questions and names no text, accent or build. Part 1 is Michael at 1.0, part 2 the rest.
- `key/` stays with the maintainer: `manifest.tsv` (code, item, locale, voice, rate, text, commit, version, the file's sha256), `measurements.tsv` (the pitch at the start, the peak and its time, the end, the movement over the last 300 ms, the rise from the low, and each vowel's length and peak), `focus.tsv` and `lengthening.tsv`.

What the measurements of the set showed (2026-12-09; they say what the audio does, not whether it sounds natural):

- Statements end at 89 Hz (Michael) in every accent, the American fall within the last 300 ms (−5.8 st), the British and Australian one earlier; no Australian statement ends high.
- Yes/no questions: American +9.6 st at the end (+7.5 at 2.5), Australian +9.1 (+6.8), British the fall-rise, 3.1 st up from its low (3.0 at 2.5).
- Exclamations fall 8 to 11 st; the tag ends 1 to 2 st up.
- The focus pair: with *asked* marked, *red* and *one* stay at 85 to 88 Hz and *asked* is 22 % longer; with *red* marked it is 20 % longer than unmarked, but in British and Australian English its peak lies under the one before it (156 Hz after 174), the downstep of the measured readers.
- Final lengthening, the same vowel at the end of a statement and inside one: *report* 1.7 times (American), 1.3 (British), 1.4 (Australian); the last vowel of *ready* 1.9 to 2.1 times, at both rates.

## 14. What is provisional, what is unresolved, and the questions for native listeners

**Provisional** (written without a source, marked so in the code): the schwa's quality; the Australian heights of the melody; the height of a comma's rise; the British low accent; exclamations outside Southern British English; the British and Australian diphthong timing; the levels of the breath and of h; British stops; a vowel's nasality; *aunt* in Australian English; *lead* after *of*; the region table of section 1; the choice not to put an intrusive r.

**Not made yet**: the Australian long /æ/ (*bad, bag, ham*; 24 rows of the verification table unresolved by it); the noun *can* told from the verb; an American weak-form list from a description; the intrusive r; the time course of r and w after stops (Espy-Wilson 1987), final stops (Byrd 1993), /tr/ and /dr/ as affricates.

**Unresolved, by where they come from**:

- *Text to phones* (American 38, British 76, Australian 90 verification rows): the lexicon or the rules say another sound than a source; the rows are in the verification tables and the review queues.
- *Stress* (British 1; Wiktionary disagrees on 166 American, 187 British and 25 Australian words of the lexicon).
- *Weak vowels* (Australian 108): the weak KIT as schwa against Wiktionary's ɪ.
- *Acoustics*, found by a phoneme recognizer, which is a diagnostic and no judge (en-US 86, en-GB 80, en-AU 86 of 146 words; a system voice 127, eSpeak NG 95): a final n heard as m, the second half of a final PRICE, MOUTH or CHOICE not heard, h, a syllabic l, /kw/, a final v.

**Questions for native listeners**, kept apart from the blind sheet (which asks only what was heard). For each, the listener's own accent matters: a speaker of General American, of Southern British English and of General Australian English should each answer for their own.

1. Which accent is each file, and does it sound like a reference accent or like a foreign speaker of it?
2. Can each word and sentence be understood at the first hearing (the sheet's transcriptions), at 1.0 and at 2.5?
3. Is each sentence heard as a statement, a question or an exclamation, and is the right word the most prominent in the focus pair?
4. British: the glottal stop for t before a consonant (*want to*, *get back*, *football*): too much, right, too little? The fall-rise of a yes/no question? The tune of a list? A focused word lower than the accent before it?
5. Australian: a rise on a clause that goes on, in reading aloud? The weak vowel of *it*, *rabbit*, *wanted* as a schwa? *dance* and *plant* with the vowel of *cat*? Dates and telephone numbers said as in British English? *Mary*?
6. American: *zero* or *oh* in telephone numbers? *zero thirty* for 00:30? *and* reduced to [ən]? The tap in *get a* when the next vowel is stressed?
7. All: are final n and m told apart? Is the second half of *my*, *now*, *boy* at the end of a sentence heard? Are the bursts of p, t, k too loud or too soft? Is h heard? Do exclamations sound excited or only higher?

No answer to any of them exists yet; none is to be written down without a listener.

## 15. Sources

Each source was read in a saved copy; the table and page are in the code's comment and in `tools/english/measurements/`. Where only part was read, the comment says so.

**Lexical sets and accents**

| Key | Source | Used for |
|---|---|---|
| W-LS | J. C. Wells, *Accents of English* (1982), vol. 1, ch. 2; "Standard lexical sets", Wells's UCL page (Wayback 20250820074924) | the notation of the lexicon |
| ANAE2, ANAE8, ANAE9 | Labov, Ash and Boberg, *The Atlas of North American English* (2006), ch. 2 pp. 11-15, ch. 8 pp. 49-57, ch. 9 from p. 57 | General American sets, mergers, yod |
| MW | Merriam-Webster, "Guide to Pronunciation" (Wayback 20180713193655), PDF pp. 2-6 | General American: NURSE, happY, tap, glottal stop, syllabic consonants |
| PORT | Port, "Some Rules for English Allophones" (Indiana University, 2008; citing Ladefoged, *A Course in Phonetics*, 5th ed.), Wayback 20240726135642 | the tap, dark l |
| GOLD | Goldstein, "Allophonic variation in English consonants" (USC course page) | aspiration |
| FJ07 | Flemming and Johnson, "Rosa's roses", JIPA 37(1):83-96, 2007, doi:10.1017/S0025100306002817 | American weak vowels |
| R04 | Roach, "British English: Received Pronunciation", JIPA 34(2):239-245, 2004, doi:10.1017/S0025100304001768 | British inventory, happY, consonants, weak forms |
| L12 | Lindsey, "The British English vowel system", 2012, englishspeechservices.com/blog/british-vowels/ | contemporary British vowel qualities |
| W97 | J. C. Wells, "Whatever happened to Received Pronunciation?", II Jornadas de Estudios Ingleses, Jaén, 1997, pp. 19-28 (Wayback 20250604231918) | CURE, CLOTH, glottal stop, weak vowels, yod |
| W-CK | J. C. Wells, "The Cockneyfication of RP?", Stockholm Symposium 1991 (Wayback 20151023115204), sections 3.1-3.5 | glottal stop limits, intrusive r |
| W01 | J. C. Wells, "IPA transcription systems for English", 2001 (Wayback 20250813071057) | SQUARE, transcription |
| WB-sw, WB-ha, WB-lo, WB-db | J. C. Wells's phonetic blog: "strong and weak" (March 2011), "ha ha" (June 2012), "listen once more" (April 2013), "Donna and Benny" (September 2011) | weak forms, aitch, yod and BATH |
| CP07 | Cox and Palethorpe, "Australian English", JIPA 37(3):341-350, 2007, doi:10.1017/S0025100307003192 | Australian vowels, consonants, tap, glottal stop, linking r, weak vowels |
| HCE97 | Harrington, Cox and Evans, "An acoustic phonetic study of broad, general, and cultivated Australian English vowels", Australian Journal of Linguistics 17:155-184, 1997 (pp. 155, 177-181, 184 read) | Australian vowel symbols |
| MQ-T, MQ-FS, MQ-RA, MQ-AI, MQ-AA | Mannell and Cox, Macquarie University: "Phonemic (broad) transcription of Australian English" (Wayback 20260626221951); Australian Voices, "Further study", "Regional accents", "Audio illustrations", "Australian accent" (Wayback 2019) | Australian BATH, weak vowels, weak forms, the long /æ/ |
| RCH12 | "Chapter 12: Weak Forms", University of Basrah lecture slides summarising Roach, *English Phonetics and Phonology*, ch. 12 | when a weak form is strong (a summary, not Roach's text) |

**Vowels**

| Key | Source | Used for |
|---|---|---|
| H95, H95d | Hillenbrand, Getty, Clark and Wheeler, "Acoustic characteristics of American English vowels", JASA 97(5), 1995, doi:10.1121/1.411872, Table V (p. 3103), and the study's data file | American vowels |
| L14 | Lee, Potamianos and Narayanan, JASA 136(4), 2014, doi:10.1121/1.4894799, Tables II and IV | American PRICE, MOUTH, CHOICE |
| W13 | Williams, PhD thesis, University of Sheffield, 2013 (etheses.whiterose.ac.uk/id/eprint/3716), Tables 4.3 and 4.4 (pp. 88, 90) | British vowels |
| E16 | Elvin, Williams and Escudero, JASA 140(1), 2016, doi:10.1121/1.4952387, Table I (p. 578) | Australian vowels |
| D97 | Deterding, JIPA 27, 1997, doi:10.1017/S0025100300005417, Table 2 | read and not used (an older voice) |
| G68 | Gay, "Effect of speaking rate on diphthong formant movements", Haskins SR-15/16 pp. 97-109, 1968 (preprint of JASA 44:1570), Table I (p. 100) | diphthong timing |

**Consonants and timing**

| Key | Source | Used for |
|---|---|---|
| K79 | D. H. Klatt, "Synthesis by rule of segmental durations in English sentences", Proc. 9th ICPhS II, pp. 290-297, 1979, Table 1 (p. 292) and the rules | durations |
| K80 | D. H. Klatt, "Software for a cascade/parallel formant synthesizer", JASA 67(3):971-995, 1980, doi:10.1121/1.383940, Tables II and III (pp. 986-987) | consonant and vowel values for synthesis |
| K73a | Klatt, "Durational characteristics of prestressed word-initial consonant clusters in English", MIT RLE QPR 108, pp. 253-260, 1973, Table XIX-3 | clusters |
| K73b | Klatt, "Voice-onset time, frication and aspiration in word-initial consonant clusters", MIT RLE QPR 109, from p. 124, 1973, Tables VII-1 and VII-3 | time to the voice in clusters |
| LA64 | Lisker and Abramson, Word 20(3):384-422, 1964, Tables 6 and 17 | voice onset time |
| LA67 | Lisker and Abramson, Language and Speech 10(1):1-28, 1967, doi:10.1177/002383096701000101, Figs. 3.1-3.3 | voice onset time in sentences |
| MI19 | Millasseau, Bruggeman, Yuen, Demuth, Proc. ICPhS 2019, paper 54, Tables 2 and 3 | Australian voice onset time |
| AN10 | Antoniou, Best, Tyler, Kroos, J. Phonetics 38(4):640-653, 2010, doi:10.1016/j.wocn.2010.09.005, Table 6 | Australian stops before an unstressed vowel |
| HJS10 | Herd, Jongman, Sereno, J. Phonetics 38:504-516, 2010, doi:10.1016/j.wocn.2010.06.003 | the tap |
| JWW00 | Jongman, Wayland and Wong, "Acoustic characteristics of English fricatives", JASA 108(3):1252-1263, 2000, doi:10.1121/1.1288413, Tables III-V | fricatives |
| EW92 | Espy-Wilson, JASA 92(2):736-757, 1992, Table VI (p. 747) | semivowels, dark l |
| HA95 | Hagiwara, UCLA Working Papers in Phonetics 90, 1995, Tables 7.1-7.3 | American r |
| SS96 | Sussman and Shore, "Locus equations as phonetic descriptors of consonantal place of articulation", Perception & Psychophysics 58(6):936-946, 1996, Table 1 (p. 940) | loci of t, d, n |
| F94 | Fowler, "Invariants, specifiers, cues", Perception & Psychophysics 55(6):597-610, 1994, Table 2 (p. 604) and appendix | loci of p, b, m, k, g |
| FU61 | Fujimura, "Analysis of nasal consonants", MIT RLE QPR 60, pp. 184-188, 1961 | the nasal antiresonance |
| FU62 | Fujimura, JASA 34, 1962, as R82 Table 1 reprints it | nasal poles |
| R82 | Recasens, Haskins Laboratories Status Report SR-69, 1982 (ERIC ED214226), Table 1 (p. 193) | the reprint of FU62 |
| Z76 | Zue, "Acoustic characteristics of stop consonants: a controlled study", Lincoln Laboratory Technical Report 523, 1976, Table 5.I (p. 113), p. 119 | bursts |

**Melody**

| Key | Source | Used for |
|---|---|---|
| PAT | Patterson, PhD thesis, University of Edinburgh, 2000, hdl 1842/6746, Tables A.1 and A.3 | British heights, the low |
| G04 | Grabe, in Gilles and Peters (eds.), *Regional Variation in Intonation*, Niemeyer, 2004, pp. 9-31, Tables 5 and 7 | British tunes by sentence type |
| GKC05 | Grabe, Kochanski and Coleman, in *English Pronunciation Models*, Peter Lang, 2005, pp. 311-337 | British tunes, accents per phrase |
| GP02 | Grabe and Post, Speech Prosody 2002, Figure 4 | compression |
| LAD09 | Ladd, Schepman, White, Quarmby and Stackhouse, J. Phonetics 37:145-161, 2009, doi:10.1016/j.wocn.2008.11.001 | peak alignment |
| L88 | Ladd, JASA 84(2):530-544, 1988 | clauses inside a sentence |
| XX05 | Xu and Xu, "Phonetic realization of focus in English declarative intonation", J. Phonetics 33:159-197, 2005, Table 1, p. 174 | American heights, alignment, focus |
| YL14 | Yuan and Liberman, Speech Communication 65:67-74, 2014 | declination |
| P81 | Pierrehumbert, "Synthesizing intonation", JASA 70(4):985-995, 1981 | the final fall |
| H17 | Hedberg, Sosa and Görgülü, Corpus Linguistics and Linguistic Theory 13:321-368, 2017, doi:10.1515/cllt-2014-0020 | American yes/no questions |
| H10 | Hedberg, Sosa, Görgülü and Mameni, Speech Prosody 2010, doi:10.21437/SpeechProsody.2010-182 | American wh-questions |
| CS11 | Clopper and Smiljanic, J. Phonetics 39:237-245, 2011, doi:10.1016/j.wocn.2011.02.006 | American continuation |
| TOBI | Beckman and Ayers Elam, *Guidelines for ToBI Labelling*, v3, Ohio State University, 1997 | tag, vocative |
| PH90 | Pierrehumbert and Hirschberg, in *Intentions in Communication*, MIT Press, 1990, ch. 14 (pp. 270-283, 288-291, 302-305 read) | tag, vocative |
| APL84 | Anderson, Pierrehumbert and Liberman, ICASSP 84, pp. 77-80, doi:10.1109/ICASSP.1984.1172427, Fig. 1 | question rise |
| FGW | Fletcher, Grabe and Warren, in Jun (ed.), *Prosodic Typology*, OUP, 2005 (manuscript) | Australian tunes, Halliday's high rise |
| F05 | Fletcher, Interspeech 2005 | Australian rising statements in dialogue |
| LP84 | Liberman and Pierrehumbert, "Intonational invariance ...", 1984 (the authors' copy, phon.ox.ac.uk), pp. 169 and 178 | exclamations |
| CB18 | Chen and Boves, "What's in a word: Sounding sarcastic in British English", JIPA, 2018, section 4.1.3 | exclamation peaks |
| RS20 | Rett and Sturman, "Prosodically marked mirativity", WCCFL proceedings (Cascadilla Proceedings Project; the volume's year was not checked on the page) | exclamation accents |

**Usage** (numbers, dates, times, telephone numbers): Wikipedia, "Date and time notation in the United States", "... in the United Kingdom", "... in Australia", "English numerals", "Names for the number 0 in English", "Fictitious telephone number", read 2026-12-08. These describe usage; they are no source of pronunciation.

**Not sources**: no AI's answer, no other synthesizer, no automatic transcript, the system voice or a phoneme recognizer decided anything here. eSpeak NG, the system voice and the recognizer were used as diagnostics only.

## 16. The data and its licences

What English carries from other people's data, and under what terms:

- `src/common/languages/en/tables/lexicon.txt` and `rules.txt` are made from **CMUdict**, **Britfone 3.0.1**, **VarCon** and **Wiktionary** (through Wiktextract); `tools/english/lexicon.py` pins the sha256 of each file it reads.
- `data/en/emoji.json` is made from **Unicode CLDR 48** and carries CLDR's licence (Unicode License V3) in the file.

The notices those licences ask to be reproduced with the data:

**CMUdict**

```text
Copyright (C) 1993-2015 Carnegie Mellon University. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
   The contents of this file are deemed to be source code.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in
   the documentation and/or other materials provided with the
   distribution.

This work was supported in part by funding from the Defense Advanced
Research Projects Agency, the Office of Naval Research and the National
Science Foundation of the United States of America, and by member
companies of the Carnegie Mellon Sphinx Speech Consortium. We acknowledge
the contributions of many volunteers to the expansion and improvement of
this dictionary.

THIS SOFTWARE IS PROVIDED BY CARNEGIE MELLON UNIVERSITY ``AS IS'' AND
ANY EXPRESSED OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL CARNEGIE MELLON UNIVERSITY
NOR ITS EMPLOYEES BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

**Britfone**

```text
The MIT License (MIT)

Copyright (c) by 2017 Jose Llarena

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

**VarCon** (version 2020.12.07, wordlist.aspell.net)

```text
Copyright 2000-2019 by Kevin Atkinson

Permission to use, copy, modify, distribute and sell this array, the
associated software, and its documentation for any purpose is hereby
granted without fee, provided that the above copyright notice appears
in all copies and that both that copyright notice and this permission
notice appear in supporting documentation. Kevin Atkinson makes no
representations about the suitability of this array for any
purpose. It is provided "as is" without express or implied warranty.

Copyright 2016 by Benjamin Titze

Permission to use, copy, modify, distribute and sell this array, the
associated software, and its documentation for any purpose is hereby
granted without fee, provided that the above copyright notice appears
in all copies and that both that copyright notice and this permission
notice appear in supporting documentation. Benjamin Titze makes no
representations about the suitability of this array for any
purpose. It is provided "as is" without express or implied warranty.

Since the original words lists come from the Ispell distribution:

Copyright 1993, Geoff Kuenning, Granada Hills, CA
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. All modifications to the source code must be clearly marked as
   such.  Binary redistributions based on modified source code
   must be clearly marked as modified versions in the documentation
   and/or other materials provided with the distribution.
(clause 4 removed with permission from Geoff Kuenning)
5. The name of Geoff Kuenning may not be used to endorse or promote
   products derived from this software without specific prior
   written permission.

THIS SOFTWARE IS PROVIDED BY GEOFF KUENNING AND CONTRIBUTORS ``AS IS'' AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL GEOFF KUENNING OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
SUCH DAMAGE.
```

**Wiktionary**: the pronunciations and labels read from Wiktionary are © Wiktionary's contributors, under the Creative Commons Attribution-ShareAlike 4.0 licence (creativecommons.org/licenses/by-sa/4.0/); they were read through the Wiktextract dump of kaikki.org, English, 30 October 2026. The lexicon was changed from them: their forms set the standing of entries and 204 lexical sets.

**Modifications**: the lexicon is not a copy of any source. The forms are converted to the notation of section 3, merged across the sources, and changed where the sources disagree (section 3); the rules of `rules.txt` are learned from the merged lexicon.

**Open (for the maintainer)**: the notices above are in this document, in the source repository. The packages (installer, NVDA add-on, Android and Apple apps, Linux packages) do not yet carry them, and the BSD terms of CMUdict and of Ispell's word lists ask for them "in the documentation and/or other materials provided with the distribution". Where they go in each package is the maintainer's decision; `TODO.md` has it.

**Not used**: AusTalk, the Buckeye corpus, the Macquarie Dictionary and other restricted dictionaries; nothing of them is in the repository.

## 17. Tools and tests

**The lexicon pipeline** (`tools/english/`), from a folder SOURCES with `cmudict/`, `britfone/`, `varcon/` and `wiktextract/wiktionary.tsv` (`wiktionary.py extract` writes it from the Wiktextract dump). The repo's scripts import `dia.py` and run with plain `python3`:

```bash
python3 tools/english/lexicon.py SOURCES
cargo build --release --example english_phones
python3 tools/english/wiktionary.py check SOURCES/wiktextract/wiktionary.tsv \
    --engine target/release/examples/english_phones --write --report tools/english/reports
python3 tools/english/lexicon.py SOURCES && cargo build --release --example english_phones
python3 tools/english/lexicon.py SOURCES --check
python3 tools/english/g2p.py SOURCES && cargo build --release --example english_phones
python3 tools/english/g2p.py SOURCES --check --engine target/release/examples/english_phones
python3 tools/english/verify.py SOURCES --engine target/release/examples/english_phones
```

Run until nothing changes. A change that moves a row of the verification tables fails `the_verification_tables_are_what_the_engine_says`: read every row that moved, and commit the tables with the change.

| Tool | What it does |
|---|---|
| `lexicon.py` | builds `tables/lexicon.txt` (`--check` rebuilds and compares); `reports/lexicon.json`, `review.tsv` |
| `correspond.py`, `guess.py`, `dia.py` | the correspondences of the sets, the guessed sets, the notation |
| `wiktionary.py` | `extract` from Wiktextract; `check` against the engine (`reports/wiktionary.json`, `wiktionary_review.tsv`, `wiktionary_agree.tsv`, `wiktionary_sets.tsv`) |
| `g2p.py` | learns `tables/rules.txt`; `--check` measures it on held-out words (`reports/g2p.json`) |
| `verify.py` | the verification tables of section 13 |
| `coverage.py` | `fetch` the held-out pages; count their coverage (`reports/coverage.json`, `coverage_review.tsv`) |
| `matrix.py` | the coverage matrix (`reports/matrix.json`, `matrix_gaps.tsv`) |
| `levels.py` | the levels of fricatives and bursts in the engine's audio |
| `letters.py`, `emoji.py` | the letter names; `data/en/emoji.json` from CLDR |
| `listening.py` | the listening set (section 13) |

**Tests**:

```bash
cargo test --release -p laprdus --lib languages::en     # the front end, the tables, the sounds as the builder gets them
cargo test --release --test formant english             # the audio
```

- `src/common/languages/en/tests.rs` and `reading/tests.rs`: each locale reaches its own rules and no other language's phone; the accent checks of section 2; weak forms; heteronyms; mixed case; the linking r, the tap and the glottal stop; the nucleus and the focus; the tunes of every kind of clause; the time to the voice, the murmurs, the bursts, the diphthongs, every sound's time at two to four times the rate; the verification tables; numbers, dates, times, money and telephone numbers in each locale.
- `tests/formant.rs`: `english_spells_by_the_names_of_each_accent`, `english_names_its_emoji_from_emoji_en_json_each_accent_by_its_own_names`, `english_words_are_stressed_where_english_stresses_them`, `english_m_and_n_are_told_apart_by_their_murmur`, `english_punctuation_alone_changes_the_melody_in_every_accent`, `english_accents_have_melodies_of_their_own`, `english_lists_go_on_and_the_australian_rise_is_never_a_sentences_end`, `english_focus_moves_the_main_accent_and_capitals_do_not`, measured on the audio at one, two and three times the rate.
- The platforms: the C API, CLI, Speech Dispatcher and SAPI5 token tests count the voices (73 on `lang-en`, 89 on `lang-wip`) and resolve English; `tests/nvda/test_driver.py` (`test_english`), `test_global_plugin.py` with `english_text.tsv`; Android's `LanguageTest` (which reads the engine's region table) and the instrumented `EnglishSpeechInstrumentedTest`; the Apple unit tests.
- **Shared code** touched for English (`Sound.zero`, `Sound.spectrum`, `noise_for`, `for_language()`, `Language::tagged()`, the user lexicon's language bit as u16) runs for no other language; every such change was checked with `tools/golden/golden.py render` and `diff` against the baseline renderings of hr, sr, bs and sl, which listed nothing.

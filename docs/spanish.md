# Latin American Spanish (es-419)

The first version of Spanish, made in December 2026 for the formant voices alone. Everything in `src/common/languages/es/` was written from Spanish sources. None of it comes from the Croatian, Serbian, Bosnian or Slovenian folders, and the acoustics are phones of its own.

**What has been checked by ear:** nothing yet. Native speakers have not reviewed this language. Every value marked *provisional* is a working value.

1. [The profile](#1-the-profile)
2. [The voices](#2-the-voices)
3. [From text to sounds](#3-from-text-to-sounds)
4. [The sounds and their sources](#4-the-sounds-and-their-sources)
5. [Stress and melody](#5-stress-and-melody)
6. [Reading numbers, dates, signs and letters](#6-reading-numbers-dates-signs-and-letters)
7. [Measurements](#7-measurements)
8. [Regional differences](#8-regional-differences)
9. [Known gaps](#9-known-gaps)
10. [Listening set](#10-listening-set)
11. [Sources and licences](#11-sources-and-licences)
12. [Tools and tests](#12-tools-and-tests)

## 1. The profile

One cross-regional profile, not the accent of a country.

- **Seseo**: *c* before *e, i*, *z* and *s* are one [s] (DPD "seseo").
- **Yeísmo**: *ll* and *y* are one palatal (DPD "yeísmo").
- ***b* and *v*** are one /b/ (DPD "v").
- ***j* and *g* before *e, i*** are the velar [x] of Mexico City (Avelino), not the [h] of other areas (section 8).
- **s** is kept everywhere: no aspiration, no loss.
- **n** before a pause is alveolar [n].

The language code is `es-419`, the short code `es`. `es`, `es-419`, `es-MX`, `es-PA`, `es-ES`, `spa` and any other `es-…` tag select the same profile: accepting a tag does not mean that country's pronunciation. The Windows LCID is 0x580A (MS-LCID, Appendix A).

## 2. The voices

The three formant profiles are unchanged. Only their Spanish names are new.

| Id | Spanish name | |
|----|--------------|--|
| `zvonko` | Mateo | default |
| `stojan` | Gabriel | |
| `mirsad` | Rafael | |

- **The singing presets do not speak Spanish.** They would have inherited it: a preset spoke every language. They now have a closed list (hr, sr, bs, sl; `PRESET_LANGUAGES` in `src/common/voice.rs`).
- **The recorded voices do not speak Spanish.** Their list was closed already.
- For either, the stand-in of the engine, Zvonko (Mateo), speaks. Recordings loaded without a voice id get the stand-in in Spanish too, because they have no unit for a Spanish phone (`unit_for()`).

## 3. From text to sounds

The order is: compose the text (NFC), abbreviations, numbers, clauses, then for every clause spelling → syllables → stress → allophones. `examples/spanish_phones.rs` prints the result without synthesizing.

| Spelling | Sound | Source |
|----------|-------|--------|
| b, v (also w of *Wagner, Kuwait*) | /b/ | DPD "v" 3, "w" 2a |
| c + a o u, k, qu | [k] | DPD "c", "k", "q" |
| c + e i, z, s | [s] | DPD "seseo" |
| ch | [tʃ] | DPD "ch" |
| g + a o u, gu + e i, gü | /ɡ/, with *ü* as [w] | DPD "g" |
| j, g + e i | [x] | DPD "j", "g"; Avelino |
| h | silent; [x] in *hámster, Hawái, Hollywood* and others | DPD "h" 2, "w" 2b |
| hi + vowel, hu + vowel at the head of a syllable | [ʝ], [w] (*hielo, huevo, deshuesar*) | DPD "h" 3-4, "i" 3, "u" 2 |
| ll, y + vowel | /ʝ/ | DPD "ll", "y", "yeísmo" |
| y alone, at the end, before a consonant | [i], [j] (*y, muy, rey*) | DPD "y" 2 |
| ñ | [ɲ] | DPD "ñ" |
| r at the head of a word and after n, l, s; rr | trill [r] | DPD "r" 2 |
| r elsewhere | tap [ɾ] | DPD "r" 2 |
| r after a prefix (*subrayar, abrogar*) | trill, with a syllable boundary | DPD "r" 2a |
| x between vowels and at the end | [ks] | DPD "x" 2a |
| x at the head of a word; *exacto, auxiliar* and their families | [s] | DPD "x" 2a-b |
| x of *México, Oaxaca, Texas* | [x] | DPD "x" 3-4 |
| cn-, gn-, mn-, pn-, ps-, pt- at the head of a word | without the first consonant | DPD, each letter |
| final -ng (*parking, camping*) | [n], stressed on the last syllable but one | DPD "parquin", "campin" |
| sh | [tʃ], as *champú* | provisional |
| s + consonant at the head of a word | with an [e] before it | as *eslogan, estándar* |

**Allophones** are decided over the whole breath group (`allophones.rs`), so a word boundary needs no rule of its own (Avelino; RAE/ASALE, *Ortografía*, "Sonidos y fonemas"):

| | after a pause or a nasal | after l | elsewhere |
|--|--|--|--|
| /b/ | [b] *un vaso* | [β̞] | [β̞] *la vaca* |
| /d/ | [d̪] *un dado* | [d̪] *el dedo* | [ð̞] *cada día* |
| /ɡ/ | [ɡ] *un gato* | [ɣ̞] | [ɣ̞] *mi gato* |
| /ʝ/ | [ɟʝ] *un yate* | [ɟʝ] | [ʝ] *mi yate* |

A nasal takes the place of the next consonant: [m] before p, b, m; [ɱ] before f; [n̪] before t, d; [nʲ] before ch, y, ñ; [ŋ] before k, g, j, w.

**Syllables and stress** (`syllables.rs`, `stress.rs`; *Ortografía* II 2.2.2, DPD "tilde²", "guion²" 2.6, "acento"):

- An unstressed *i, u* beside another vowel is in its syllable; an accented one is a hiatus (*pa·ís, rí·o*, but *rió*); two equal vowels are a hiatus; *tl* is one onset (*a·tle·ta*).
- A written accent decides. Without one, a word ending in a vowel, or in *n* or *s* after a vowel, is stressed on the last syllable but one; any other on the last (*robots, reloj, virrey*).
- The adverbs in *-mente* keep two stresses. The nouns and verb forms that only look like them (*aumente, demente*) are listed.
- Attached pronouns need no rule: the written accent is there (*dímelo, dándoselo*).
- Articles, prepositions, conjunctions, unstressed pronouns and possessives have no stress (DPD "acento" 1.1b).

**The user's accent entries** for Spanish are those of `accents_es.json`, or of `accents.json` with `"language": "es"`: one apostrophe before the stressed vowel (`"v'ideo"`), or the accent itself (`"vídeo"`). An entry without a language is in the notation of the South Slavic lexicons and does not apply to Spanish.

**Dictionaries.** The bundled pronunciation, spelling and emoji dictionaries for every language are Croatian and do not reach Spanish (`Rules::uses_shared_dictionaries()`). Spanish has `emoji_es.json` alone. A user's `user.json` for every language does apply (the maintainer's decision of 2026-12-03: it is what "all languages" says, and Slovenian works the same way), after the entries of `user_es.json`. So a respelling meant for Croatian (*Fejzbuk*) is read in Spanish too while it stands in `user.json`; choosing Croatian in the dictionary editor puts it into `user_hr.json`. What a host adds with `laprdus_append_dictionary()` goes to the bundled entries for every language and does not reach Spanish.

## 4. The sounds and their sources

The rows are in `es/phones.rs`, the segments, durations and levels in `es/realization.rs`. The builder calls them through `Realization` (`src/common/formant/realization.rs`) where an utterance is `realized_by` Spanish; for every other language the old path runs as it was.

**Vowels.** F1 and F2: Chládková et al. 2011, Table I, ten men from Lima. F3 of i, e, a: Godínez 1978, six men from Tijuana, isolated vowels. F3 of o and u: our measurement of Colombian men, because Godínez found them scattered over 1500-2500 Hz. F4 and the bandwidths are provisional. The three dialects stand side by side on different formants; no average was made.

| IPA | F1 | F2 | F3 | Unstressed, stressed (ms) |
|-----|----|----|----|---------------------------|
| a | 612 | 1356 | 2438 | 76, 89 |
| e | 455 | 1929 | 2731 | 62, 74 |
| i | 323 | 2186 | 2940 | 59, 81 |
| o | 483 | 942 | 2420 | 68, 72 |
| u | 371 | 824 | 2340 | 56, 75 |

**Consonants.** Every duration is Pineda et al., Table 12 (mean durations of read Mexican Spanish).

| IPA | Realization | Published or measured | Provisional |
|-----|-------------|-----------------------|-------------|
| p t̪ k | closure, burst, voice onset after 15.2, 16.2, 29.7 ms | onset times: Williams 1977, Peru, as Philologia Hispalensis 36/1 (2022), Table 3 gives them | loci, burst spectra |
| b d̪ ɡ | voiced closure and release; at the head of a phrase 65, 84, 73 ms of voicing before the release | voicing lead: Avelino | loci, levels |
| β̞ ð̞ ɣ̞ | continuants without closure or burst, deeper before a stressed vowel | no closure, no burst: Avelino | levels, formants; the velar takes its place from the vowel |
| ʝ | continuant with a trace of friction | level: Colombia | spectrum |
| ɟʝ | voiced affricate | closure and friction: Pineda | spectrum |
| tʃ | closure 50, friction 65 ms | durations: Pineda; level and centre: Colombia | peaks |
| f | | | spectrum, level |
| s | laminal, centre 5.7 kHz | level and centre: Colombia | peaks |
| x | friction through the vowel's own formants | [x]: Avelino | level, spectrum |
| m ɱ n̪ n nʲ ŋ ɲ | murmur | places: Avelino; tilt: Colombia | murmurs, loci |
| l | clear | level: Colombia | formants |
| ɾ | one contact of 22 ms | 20-30 ms, one occlusion: Avelino; level of the contact: Colombia | opening formants |
| r | two or three contacts of 16 ms | 77 ms in all: Pineda; level of the contacts: Colombia | number and length of the openings |
| Cɾ | a vowel of 31 ms after a voiced consonant, 22 after a voiceless one | Schmeiser 2020 | |

**pero and perro at speed.** The tap has one contact at every rate, the trill two or three. No contact or opening is shorter than 10 ms, and what the trill takes beyond its share comes from the vowels beside it, so the tempo holds.

**Vowels of two words in contact** (*de España, la abuela*) keep their quality and lose a quarter of their time, two equal ones almost half (provisional). They are not merged into one syllable.

## 5. Stress and melody

There are three separate layers.

1. **Stress** is duration (Pineda), level and a flatter spectrum (both provisional; that duration and intensity are cues is RAE/ASALE, *Ortografía* I.2.1.1). It stays where the melody is off (inflection 0).
2. **The accent of a word** is a movement of the pitch.
3. **The boundary** belongs to the kind of the clause.

The melody (`es/prosody.rs`) is drawn in semitones around the voice's own pitch; the voice's range and the user's inflection level act on it afterwards.

| Clause | Shape | Source |
|--------|-------|--------|
| Statement | rising accents, the peak after the stressed syllable, each lower than the one before; low fall at the end | Hualde & Prieto 2015 (L+>H*, L* L%); rise of 170-203 ms, downstep 0.78-0.89, last 76-80 Hz: Prieto & Shih 1995, Mexico City |
| Yes/no question | low last accent, then a rise of about 5 semitones | Mendoza, *Borealis* 12(1), Table 3 |
| Question with a question word | high on the word, then down | the same |
| Exclamation | wider, the last accent rises before it falls | heights provisional |
| Comma | the voice stays up | heights provisional |

*¿* and *¡* are not spoken in running text. They tell where the question or exclamation begins, also inside a clause and across a comma.

Measured on Zvonko (Praat): a statement ends at 82 Hz; a yes/no question is low and then rises to 142 Hz; a question with a question word begins high and ends near 110 Hz.

## 6. Reading numbers, dates, signs and letters

Sources: DPD "números", "cardinales", "ordinales", "uno", "ciento", "mil", "fecha", "hora", "porcentaje", "símbolo", "abreviatura" and its list, "acento²"; *Ortografía*, "Uso actual de los números romanos"; CLDR es-419.

| Topic | Reading | |
|-------|---------|--|
| Cardinals | long scale: *mil millones, un billón, un trillón*; *un, una, uno*, *veintiún libros, veintiuna personas*, *cien, ciento uno*; *un millón de pesos* | DPD |
| Decimal sign | CLDR es-419: the **point**; the comma groups thousands. `3.14` *tres punto catorce*, `3,14` *tres coma catorce*, `1,234` thousands, `1.234` a decimal. Repeated groups of three are thousands with either sign; with both signs the last is the decimal. The DPD admits neither sign for thousands ("números" 1.1c), so `1,234` as thousands is CLDR's alone | a decision, see 8 |
| One point in money | thousands before exactly three digits: `$1.500`, `1.500 €`, `1.500 pesos` *mil quinientos pesos*, `US$12.500`; everywhere else a decimal (`1.500 kg`, `1.500 personas`), and so `$0.985` and `$1.325 millones` | a decision (2026-12-03) that departs from the DPD, by which `$1.500` is a decimal: prices have two decimals. A price with three decimals is read wrong |
| Halves | `1/2 taza` *media taza*, `1/2 litro` *medio litro*, `2 1/2 tazas` *dos y media tazas*, `1/2` alone *un medio* | DPD "fraccionarios" |
| Ordinals | `1.º` *primero*, `1.er piso` and `1.º piso` *primer piso*, `3.ª` *tercera*; 18.º *decimoctavo*, 21.º *vigesimoprimero* | DPD |
| Roman numerals | I to XXXIX where the word before asks for them (*siglo XXI, Felipe II*) | *Ortografía* |
| Times | `12:05` *doce y cinco*, `14:00 h` *catorce horas*, `12:05:30` *doce horas cinco minutos y treinta segundos*, `00:15` *cero horas quince* | DPD "hora"; wording ours |
| Dates | day, month, year; month first where the second number is no month; ISO; *primero de mayo* | DPD "fecha" |
| Money | `$` *pesos*, `US$` *dólares*, `B/.` *balboas*, `€` *euros*; *con cincuenta centavos*, and the cents alone where the whole is zero (`$0.50` *cincuenta centavos*, DPD "números"); `-$5` and `$-5` *menos cinco pesos*; `$5 millones` *cinco millones de pesos*, `$5 mil` *cinco mil pesos*; *balboa, lempira, córdoba* are masculine (CLDR es, es.wiktionary.org). Brackets are not read as a minus | `$` as pesos is a decision |
| Telephones | digits in the groups they are written in | a decision |
| Ranges | with *a* (*10-15* *diez a quince*); `24/7` *veinticuatro siete* | |
| Signs in text | & *y*, % *por ciento*, @ *arroba*, # *numeral* | # varies by country |
| Letters | by name only: *be, uve, doble u, equis, ye, zeta*; *á* "a con acento", *ü* "u con diéresis" | DPD, each letter |
| Signs spelled | *abre interrogación, cierra interrogación, abre exclamación, cierra exclamación*; & *signo et* | wording ours |
| AM, PM | *a eme, pe eme* | DPD "hora" |

**Letters are never spelled by sounds**, because c, g, h, q, r, x and y have no one sound. The settings switch for letter sounds stays visible for now and does nothing in Spanish.

## 7. Measurements

**What.** The men of OpenSLR 72, read Colombian Spanish (`es_co_male`, Guevara-Rukoz et al. 2020, CC BY-SA 4.0), 25 sentences of each of 17 speakers. The corpus has no phone boundaries, so each sentence was aligned with Laprdus's own rendering of it at the speaker's rate (MFCC and dynamic time warping), then measured with Praat's Burg LPC (five formants, 25 ms) and level envelopes. `tools/formant/spanish_corpus.py` repeats it. No recording, transcript or table of the corpus is in the repository.

**Limits.**

- The boundaries lean towards our own durations. Nothing about duration was taken from these figures, and dips in a short consonant come out too shallow.
- Four speakers (03034, 03349, 04310, 08784) were left out because their i and u lay within 700 Hz in F2, a sign that the alignment had failed. **This rule was made after looking at each speaker's figures.**
- The values for s, ch, l, ʝ, the tap and the trill were then tuned towards these figures, so the closeness below shows the tuning and is no independent check.
- One dialect, one way of speaking (reading).

**Vowels**, medians of the 13 speakers kept, ceiling 5000 Hz:

| | F1 | F2 | F3 | F3 at 4500 and 5500 Hz |
|--|----|----|----|------------------------|
| i | 339 | 2011 | 2590 | 2475, 2721 |
| e | 442 | 1733 | 2452 | 2376, 2515 |
| a | 584 | 1388 | 2459 | 2261, 2498 |
| o | 441 | 1147 | 2418 | 2334, 2545 |
| u | 350 | 1081 | 2345 | 2266, 2471 |

Only F3 of o and u is used. F1 and F2 stay those of Lima. F3 depends on the ceiling by 200 Hz or more: treat it as a range.

**Consonants between vowels**, recordings and our rendering of the same sentences:

| | Dip, dB re the vowel | Above 2.5 kHz, dB re the vowel | Centre, Hz |
|--|--|--|--|
| s | −19.1, ours −12.1 | −8.2, ours −8.5 | 5749, ours 5736 |
| tʃ | | −6.7, ours −6.3 | 4519, ours 4695 |
| tap | −8.9, ours −11.7 | −21.7, ours −24.3 | |
| trill | −17.8, ours −16.4 | −21.6, ours −23.4 | |
| ʝ | −13.0, ours −9.9 | −16.8, ours −20.2 | 3985, ours 3169 |
| l | −4.7, ours −3.8 | −20.0, ours −22.1 | |
| β̞ | −2.1, ours −6.0 | −25.2, ours −33.8 | |
| ð̞ | −2.6, ours −5.3 | −20.1, ours −25.0 | |
| ɣ̞ | −10.1, ours −6.3 | −26.4, ours −27.0 | |
| m | −3.3, ours −2.0 | −24.2, ours −35.3 | |
| x | −5.6, ours −22.4 | −22.3, ours −20.6 | |

Left as they are: the dips of the approximants (the alignment makes them shallow), m (duller than the recordings), and x (the Colombian *j* is a weak [h], a regional difference).

**Speech recognition.** Whisper "small" transcribed 25 sentences of ours; the figure is the character error without accents, punctuation and case.

| Voice | 1.0x | 1.7x | 2.5x |
|-------|------|------|------|
| Mateo | 3.4 % | 6.4 % | 30.2 % |
| Gabriel | 2.5 % | 6.3 % | |
| Rafael | 3.0 % | 6.2 % | |
| eSpeak NG es-419 | 4.0 % | 9.6 % | 30.7 % |

- The sentences also served to find and mend faults, so they are no held-out test.
- A digit written for a word (*5* for *cinco*) counts as an error, and the figures move by about half a percent from run to run at 2.5x (29.7 and 30.2 % for the same sound).
- The eSpeak figures at 1.7x and 2.5x are from an earlier run of the same sentences.
- A recognizer is not a listener.

**Phonemes against eSpeak NG es-419** (an independent check, not ground truth): of the 3,544 distinct words of the Colombian sentence list, 29 have other phonemes and 12 another count of syllables after the stress, after folding the allophones. They are loanwords and names (*Facebook, Google, sushi, Hawái*), *exacto* and *Texas*, where ours follows DPD, and words such as *barrio*, where only the count of the diphthong differs.

## 8. Regional differences

Logged, not averaged in. Each is a question for listeners. "Not sourced" is what is commonly said of the area and was not looked up in a study: it must not become a rule before it is.

| Feature | The profile | Elsewhere | Basis |
|---------|-------------|-----------|-------|
| j, g + e i | [x] (Mexico City, Avelino) | an aspirated [h] in large parts of Latin America | DPD "j" 2; the Colombian men of section 7 |
| s before a consonant or a pause | kept | aspirated in a large part of Latin America, word-final s lost in many of those areas; educated speakers tend to restore it | DPD "s" 4 |
| ll and y | one sound | kept apart in a few places still | DPD "yeísmo" |
| *guion* | one syllable (Mexico, Central America) | two in Argentina, Ecuador, Colombia, Venezuela | DPD "guion¹" |
| Decimal sign | point (Mexico, Panama, Cuba, Dominican Republic, Peru) | comma (Argentina, Bolivia, Chile, Colombia, Costa Rica, Ecuador, Paraguay, Uruguay, Venezuela) | CLDR |
| n before a pause | [n] | [ŋ] in the Caribbean and Panama | not sourced |
| y | [ʝ] | [ʒ], [ʃ] on the Río de la Plata | not sourced |
| ch | [tʃ] | [ʃ] in parts of Panama and northern Mexico | not sourced |
| Yes/no question | rises (Mexico) | may fall in the Caribbean | not sourced |
| `$` | *pesos* | *dólares* where the dollar is the currency | not sourced |
| # | *numeral* | *gato, almohadilla* | not sourced |

**Panama.** No acoustic or intonation study was found that gives values for Panamanian Spanish, so nothing in the profile is Panamanian. The rows on the Caribbean and Panama are the first thing to ask listeners there.

## 9. Known gaps

- **Brand names and English words** are read by Spanish spelling: *Facebook* [fa.se.β̞o.ˈok], *Google*, *Apple*, *WhatsApp*. Spanish has no bundled pronunciation dictionary; `data/es/dictionary.json` would be its place. *marketing* is stressed on *ke* (DPD *márquetin*).
- English and German names keep the default Spanish stress; English *j, g, sh* have no reading of their own.
- `1.500 kg` and `1.500 personas` are decimals. That is the DPD's rule ("números" 1.1c and d: neither the point nor the comma groups thousands, both are decimal signs); a writer who groups with the point is read wrong.
- The first number of `1.500 a 2.000 pesos` has no currency next to it and stays a decimal. `₡`, `Gs.` and `Bs.` and codes such as COP and CLP are not known as currencies.
- *3/4 taza* is *tres cuartos taza* and `1/2 kg` *un medio kg*: the fractions do not add *de* or expand a unit. *m.* and *c/* are not expanded (`c/` is *calle*, *cargo* or *cuenta* in the DPD's list of abbreviations).
- Regional hiatuses (*guion*) are not offered.
- No merging of vowels across words, only shortening.
- s before a voiced consonant stays [s] (*mismo*).
- *señor* before a name keeps its stress: the DPD ("acento" 1.1b) gives *don, doña, fray, sor, san(to)* as the titles without one, as examples.
- The words of Spanish screen readers for a capital letter were not found in a source, so only the general announcements are handled.
- The sample sentences in the apps need a native speaker's review.
- No Spanish interface and no Spanish manual.
- The emoji dictionaries of Croatian (`data/hr/emoji.json`) and Slovenian are also from CLDR and carry no licence notice. That is older than Spanish and was left alone.

## 10. Listening set

`tools/formant/spanish_listening.py` renders every row in the three voices to `build/spanish-listening/` (ignored by git), the rows marked 2x at twice the rate too. They are meant for native listeners from Panama and at least one other region of Latin America. Ask each for the country, whether every word was understood at the first hearing, and what sounded foreign or wrong (pronunciation, intelligibility, rhythm). Log the answers by region.

| No. | Text | Feature | Expected | Source |
|-----|------|---------|----------|--------|
| L01 | Pero el perro es caro y el carro no. | tap and trill (2x) | [ˈpe.ro] [ˈka.ɾo] [ˈka.ro] | DPD "r" 2; Avelino |
| L02 | Término, termino, terminó. | stress (2x) | [ˈt̪eɾ.mi.no] [t̪eɾ.ˈmi.no] [t̪eɾ.mi.ˈno] | DPD "tilde²" |
| L03 | Se calló cuando se cayó. | yeísmo | [ka.ˈʝo] twice | DPD "yeísmo" |
| L04 | Un vaso, la vaca. | stop and approximant, b = v | [ˈum ˈba.so] [la ˈβ̞a.ka] | Avelino; DPD "v" |
| L05 | Un dado, cada día. | stop and approximant of d | [ˈun̪ ˈd̪a.ð̞o] [ˈka.ð̞a ˈð̞i.a] | Avelino |
| L06 | Un gato, mi gato. | stop and approximant of g | [ˈuŋ ˈɡa.t̪o] [mi ˈɣ̞a.t̪o] | Avelino |
| L07 | Ella ya llegó con un yate. | y between vowels and after n | [ˈe.ʝa ˈʝa ʝe.ˈɣ̞o] [ˈɟʝa.t̪e] | Avelino; DPD "y" |
| L08 | La gente mira al jefe y al cirujano. | j, g before e: [x] or [h]? | [ˈxen̪.t̪e] [ˈxe.fe] [si.ɾu.ˈxa.no] | Avelino; section 8 |
| L09 | El niño tiene vergüenza de la guitarra. | ñ, gü, gu | [ˈni.ɲo] [β̞eɾ.ˈɣ̞wen.sa] [ɣ̞i.ˈt̪a.ra] | DPD "ñ", "g" |
| L10 | Quiero un queso y un huevo. | qu, hu | [ˈke.so] [ˈwe.β̞o] | DPD "q", "h" 3 |
| L11 | El cazador de la casa hace un vaso de vino. | seseo | [ka.sa.ˈð̞oɾ] [ˈka.sa] | DPD "seseo" |
| L12 | El país tiene un río, aire y ciudades. | hiatus and diphthong | [pa.ˈis] [ˈri.o] [ˈaj.ɾe] | *Ortografía* II 2.2.2 |
| L13 | Rápidamente, dímelo; está dándoselo. | -mente, attached pronouns | [ˌra.pi.ð̞a.ˈmen̪.t̪e] [ˈd̪i.me.lo] | DPD "acento" 1.1a |
| L14 | Viene mañana. ¿Viene mañana? ¡Viene mañana! | statement, question, exclamation | low fall; rise; wide fall | Hualde & Prieto 2015; Mendoza |
| L15 | ¿Cómo está Rafael? ¿Cuándo viene mañana? | question words | high start, fall | Mendoza, Table 3 |
| L16 | Si llueve, no salimos. | the comma | the voice stays up at *llueve* | provisional |
| L17 | Los mismos niños desde las dos. | s before consonants: kept? | [ˈmis.mos] [ð̞es.ð̞e] | section 8 |
| L18 | Son las 12:05 del 12 de mayo de 2026. | time and date | *doce y cinco*, *doce de mayo de dos mil veintiséis* | DPD "hora", "fecha" |
| L19 | Hay 21 personas, 21 libros y 1 000 000 de pesos. | agreement of numbers | *veintiuna*, *veintiún*, *un millón* | DPD "cardinales" |
| L20 | Cuesta $3.50, no 3,14 dólares. | money and decimals | *tres pesos con cincuenta centavos*, *tres coma catorce* | CLDR es-419; section 8 |

## 11. Sources and licences

**Read for values and rules**

- RAE/ASALE, *Diccionario panhispánico de dudas*, 2nd edition, and *Ortografía de la lengua española* (2010), online at `temporalweb.asale.org` (`www.rae.es` refuses automated access).
- H. Avelino, "Mexico City Spanish", *Journal of the IPA*, doi:10.1017/S0025100316000232.
- K. Chládková, P. Escudero, P. Boersma, "Context-specific acoustic differences between Peruvian and Iberian Spanish vowels", *JASA* 130(1), 2011, Table I.
- M. Godínez, "A comparative study of some Romance vowels", *UCLA Working Papers in Phonetics* 41, 1978, Table 2.
- L. Pineda et al., "The Corpus DIMEx100: transcription and evaluation", Table 12. The published figures alone; the corpus itself is for academic use and was not used.
- L. Williams 1977, through *Philologia Hispalensis* 36/1 (2022), Table 3.
- B. Schmeiser 2020 (the vowel between a consonant and the tap).
- J. I. Hualde, P. Prieto, "Intonational variation in Spanish", 2015; P. Prieto, C. Shih 1995; Mendoza, *Borealis* 12(1), Table 3.
- Microsoft, MS-LCID, Appendix A.

**Data in the repository**

| File | From | Licence |
|------|------|---------|
| `data/es/emoji.json` | Unicode CLDR annotations, es_419 and es | Unicode License V3; the notice is in the file |

**Used outside the repository:** OpenSLR 72 (CC BY-SA 4.0; figures only), eSpeak NG (GPLv3; run as a program to compare, no code or tables taken), Whisper "small" (run as a recognizer).

## 12. Tools and tests

```bash
cargo run --release --example spanish_phones -- "¿Cómo está Rafael?"   # IPA, syllables, stress, melody
cargo test --release --lib es::                                        # the front end and the numbers
cargo test --release --test formant spanish                            # audio
python tools/formant/spanish_listening.py                              # the listening set
python tools/formant/spanish_corpus.py align CORPUS OUT                # section 7
python tools/formant/spanish_emoji.py                                  # data/es/emoji.json
```

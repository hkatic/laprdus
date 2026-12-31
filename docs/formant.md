# Formant voices: design and tuning notes

Zvonko (Croatian), Stojan (Serbian) and Mirsad (Bosnian) are synthesized by
rule. Nothing is recorded: the text is turned into sounds, the sounds into
control tracks (formants, amplitudes, pitch), and the tracks into audio by a
formant synthesizer. This is the approach of the classic formant synthesizers. Every
voice also speaks Slovenian and Polish, which have text front ends of their
own (sections 4a and 4b).

The synthesizers the voices were compared with are not named in this
document or in the code; they were used for comparison only. They appear as
**synthesizer A** (a classic commercial formant synthesizer of the 1990s,
11 kHz output, whose control model the voice quality settings follow),
**synthesizer B** (an open-source formant synthesizer with a Croatian voice),
**synthesizer C** (a formant synthesizer of the 1980s after Klatt's design,
known from its published tables), **a recorded Croatian speaker** (a diphone
database) and the **commercial concatenative voices D, E and F**.

This document explains how the pieces fit together, where the numbers come
from, and how to check a change. The engine is written in Rust (it was C++
until November 2026); the code lives in `src/common/`: the synthesizer and
the rules that turn phones into control frames in `src/common/formant/`, the
shared part of the text front end in `src/common/text/frontend/`, the
intonation model in `src/common/prosody/`, and each language whole in
`src/common/languages/<hr|sr|bs|sl>/` (front end, stress rules, lexicon,
numerals, generated tables in `tables/`, its voices in `formant/`). Croatian,
Serbian and Bosnian are three independent copies: a fix to rules they share
is made three times. Their accents are one set: the files that hold them are
the same text in the three folders ("One set of accents" in section 4). A path written `{hr,sr,bs}/...` below means the same
file in each of the three folders.

## 1. Pipeline

```
text ──▶ Engine::preprocess()                emoji, pronunciation dictionary, numbers
     ──▶ Engine::segment(), split_clauses()  split into clauses at punctuation
     ──▶ Frontend::process()                 clause ──▶ phones with stress
     ──▶ ClauseBuilder                       phones ──▶ control frames (one per ~2 ms)
     ──▶ KlattSynth::render()                frames ──▶ 16-bit PCM, 22050 Hz
```

The first two steps are shared with the concatenative voices. A mark ends a
clause only when whitespace, a bracket or quote, or the end of the text follows
it (synthesizer B's rule); glued to the next character ("12:30", "Hej!ti") it stays
in the clause and the front end's symbol table reads it by name
(*dvotočka*/*dvotačka*, *uskličnik*/*uzvičnik*). A glued period is read by
name (*točka*/*tačka*) only inside a web or e-mail address, whatever the length
of its parts (`text/addresses.rs`: "www.zagreb.hr", "ivan.horvat@gmail.com"),
before a file extension or domain label, one to
five letters or digits in one case ("datoteka.txt", "pjesma.mp3",
"README.TXT"), and where it begins a name (".gitignore"); the decimal point is the number
converter's own mark (U+2024, "3.14" *tri točka četrnaest*); any other
glued period ends the clause like one before a space, because a screen
reader glues the items of a label that way ("Preslušano.Nestajuća poruka",
"1.Prvi"). A period after a single letter is the dot of an abbreviation
("s.a.r.s.", "U.S.A."): the tokenizer drops it and reads the letters by
name, as other synthesizers do. A number glued to letters is set off from them by the number converter
("u20:03" *u dvadeset nula tri*; before, "udvadeset" was one word stressed
on the *u*), and the period that joins a word to such letters, as a screen
reader glues the parts of a label ("7.listopada.u20:03"), becomes a word
break instead of *točka*. The number converter reads every group of digits after a period as a
whole number ("3.14" *tri točka četrnaest*), but a period between groups of three
digits as the thousands separator ("1.317" *tisuću tristo sedamnaest*, since 2026-11-03),
writes the decimal comma as *zarez*, except between the single digits of a
phone number spelled out by a screen reader ("+ 1 2 3,5 6,7 8 9,8 7 6": at
least six single digits separated by spaces or glued commas, at least two of
them touching no comma), where it writes a comma and a space, so the groups
are clauses with the comma pause. It reads clock times ("12:30") and dates
("7.10.2026", "7. 10. 2026.") without the separators, with a short pause
between their parts and before a spreadsheet cell's address since November
2026 (see "Short pauses inside a clause"), and a number of up to
four digits followed by a period before a lowercase word as the ordinal in
the case the noun and the preposition show ("7. listopada" *sedmog
listopada*, "1990. godine"; since 2026-11-03, the cardinal before) with the
period silent; before an uppercase word the period ends the sentence as
usual. A date written with slashes, hyphens, the year first or a Roman month
is read as the dotted one (since 2026-11-18, "Every written form of a
date"). A line break ends the clause too (since
October 2026), with the newline pause and the contour of a clause without a
mark, so the lines of a post, a list or a label are phrases of their own; a
run of breaks and spaces (a blank line, CR LF) is one boundary, and after a
mark that already ended the clause it adds nothing. Until then a line break
was a space and the newline pause setting did nothing.

| File | Role |
|------|------|
| `src/common/text/frontend/` (`tokenizer.rs`, `utterance.rs`, `letters.rs`, `user_lexicon.rs`) and `src/common/languages/<code>/` (`frontend.rs`, `clause.rs`, `phonemize.rs`, `stress.rs`, `words.rs`) | Letter-to-sound, stress, clitics, assimilation |
| `src/common/languages/{hr,sr,bs}/lexicon/` (`entries.rs`, `verbs.rs`), `src/common/languages/sl/lexicon.rs` | Accent lexicon (words the rules get wrong) |
| `src/common/formant/phones.rs` | Acoustic definition of every phone |
| `src/common/formant/builder.rs` (`ClauseBuilder`), `synthesizer.rs`, `singing.rs`, `voice.rs`; `src/common/prosody/intonation.rs`; `src/common/languages/{hr,sr,bs}/formant/mod.rs` | Durations, transitions, amplitudes; intonation; the three speakers and their singing presets |
| `src/common/formant/klatt.rs` | The synthesizer itself |

## 2. The synthesizer (`src/common/formant/klatt.rs`)

A cascade/parallel formant synthesizer after Klatt (1980).

- **Voice source.** A KLGLOTT88-style glottal pulse, generated as flow
  derivative (so lip radiation is included). The closing edge is band-limited
  to avoid aliasing. A one-pole filter adds spectral tilt where wanted (voice
  bars, /v/), a first-order emphasis makes the source as bright as a real
  modal voice above 2 kHz. Jitter, shimmer and slow flutter keep sustained
  voicing from sounding mechanical; they are seeded, so output is
  reproducible.
- **Cascade branch** (voicing and aspiration): nasal zero and pole, then eight
  formants. F1-F4 move, F5-F8 are fixed per speaker.
- **Parallel branch** (frication, bursts): three band-pass resonators that
  follow F2-F4 and three at fixed frequencies, plus a flat share. The moving
  ones make a /k/ burst sit on F2 and a /t/ burst on F4 *of that moment*, so
  the burst and the following vowel transition tell the ear the same thing.
  The fixed ones shape sibilants; from 1 kHz up they are true band-passes,
  with zeros at 0 Hz and at the Nyquist frequency (see "Spelled d and n, c,
  and clicks" below). All frication noise first passes a fourth-order
  low-pass at 6.6 kHz (see "Sibilants" below) in the singing presets; the
  speaking voices run the whole output through a 6th-order ceiling at 5.3 kHz
  instead (see "The reference balance" below). The parallel filters are
  heard to the end of their ringing, also after the noise has stopped.

Control frames are 44 samples long; parameters are interpolated in between
and filter coefficients are recomputed twice per frame.

## 3. Sounds (`src/common/formant/phones.rs`)

Each phone has formant targets or loci, bandwidths, source levels, a noise
spectrum, an inherent duration and a transition time.

Transitions use locus equations: at a consonant-vowel boundary the formant
starts at `locus + k * (vowel - locus)`, where `k` says how much the consonant
gives way to the vowel (labials a lot, palatals hardly). The velar locus
follows the vowel, with F2 and F3 pinched together.

Points specific to Croatian/Serbian/Bosnian:

- Voiceless stops are **unaspirated** (short voice onset time, longest for
  /k/); voiced stops have a voice bar through the closure.
- /t d/ are **dental**; their burst is strongest at 3.5-4.5 kHz. After a
  fricative a stop keeps a silent gap of its own, and before a pause it is
  released audibly (see "Stops" below).
- **/r/** is a vocalic stretch only 4-8 dB below the vowels with **one**
  brief (18 ms) tongue-tip contact in every place, followed by a faint
  release transient; F3 drops about 300 Hz below the vowel's around it.
  Syllabic r is vocoid + contact + weaker vocoid.
  **A tap, not a trill (December 2026).** A native Slovenian speaker heard
  the r as Spanish or Italian, in all the Slavic languages, and asked that
  it stay audible (`ISSUES.md` I-55; I-39 had been an r lost before an s).
  It had been modelled on Italian and Spanish *ara*, *arra*, *cara*
  (synthesizer A) and the recorded speaker: contacts about 15 ms long and 20
  dB deep, two of them (a trill with a period of about 35 ms) at the start
  of an utterance and before a consonant or a pause. Measured now on
  native speech: the r's of 150 sentences of the FLEURS dev set (Google,
  CC BY 4.0) of each of hr_hr, sr_rs and sl_si, found by the phoneme
  recognizer of `tools/formant/phones.py` (its frames give each r's place)
  and measured by `tools/formant/rhotics.py` (the level of the 100-4000 Hz
  band period by period, every 2 ms; a dip 4-35 ms wide at half its depth,
  at least 3 dB under both sides) between the phones on either side,
  Zvonko on the same sentences through the same steps:

  | where the r is | native hr: no dip / 1 / 2+ | sl | sr | Zvonko before |
  |----------------|----------------------------|----|----|---------------|
  | between vowels | 21 / 74 / 4 % | 20 / 75 / 5 | 50 / 47 / 2 | 1 / 67 / 32 |
  | after a pause | 20 / 73 / 7 | 17 / 83 / 0 | 50 / 50 / 0 | 0 / 36 / 64 |
  | after a consonant | 47 / 44 / 9 | 35 / 52 / 13 | 63 / 34 / 4 | 5 / 90 / 5 |
  | before a consonant | 51 / 36 / 13 | 32 / 45 / 23 | 70 / 25 / 5 | 10 / 37 / 53 |
  | before a pause | 29 / 71 / 0 | 50 / 50 / 0 | 71 / 21 / 7 | 0 / 0 / 100 |

  The deepest dip next to vowels had a median of 4.7 dB in Croatian, 4.2
  in Serbian and 5.3 in Slovenian, 12-16 ms wide; Zvonko's 7.4, 10 ms
  wide. Apple's Croatian Lana and Slovenian Tina agree (one dip of 3-8 dB),
  and their r is heard by the recognizer 24 and 28 times of 28. Lana's
  initial r is a vocoid of 45-50 ms at nearly the vowel's level before its
  contact (*riba*, *ruka*), her r after a consonant about 35 ms of it
  (*trava*); Tina's final r one deep contact and a weak release (*dar*),
  Lana's none. The builder now gives every r that is not syllabic one
  contact (`R_CONTACT_MS` 18 ms). Between vowels, across a word boundary
  too (*većina riječi*), and after a consonant the contact keeps the old
  level, `Ph::R.def().av` 0.10; at the start of a word after a consonant or
  a pause it is deeper, `R_CONTACT_INITIAL_AV` 0.06, after a vocalic onset
  of 40 ms (it was 8 ms and two contacts), and before a consonant or a
  pause `R_CONTACT_CODA_AV` 0.07 (two contacts at 0.10 before). A j after
  the r counts as its vowel (*rijeka*, *riječ*, *rješenje*, Slovenian
  *perje*), not a coda with its weak contact and release; and a lone letter
  spoken by its sound, *rə* ("Obrisano R", Slovenian "veliki R"), has the
  form of a word's start after a pause wherever it stands, the form it has
  when spelled (between vowels it had the shortest r, 38 ms). The syllabic
  r keeps its contact and the release of I-39; an r inside a word between
  vowels or after a consonant is rendered as before. In the same 50 Croatian sentences rhotics.py now finds one dip at
  almost every r: 7.3 dB deep between vowels, 5.9 after a consonant, 5.7
  before one, 5.2 before a pause; the Slovenian speakers' medians lie
  between 3.4 and 6.9, the Croatian between 4.3 and 5.2.
  Kept to what the recognizers still hear. The phoneme recognizer, on 28
  words with the r in every place in Croatian and 28 in Slovenian, three
  voices at rates 1.0 and 1.7 (`phones.py --classes r --words ...`), heard
  an r in 58 and 48 of 168 trials (54 and 42 before). Whisper (small, on
  the 149 Croatian and 147 Slovenian sentences of the FLEURS dev set in
  Zvonko's voice) got 406 of the 721 Slovenian words with an r right (395
  before) and 459 of the 704 Croatian (472 before; word error rates 0.449
  against 0.451 and 0.306 against 0.302); the words without an r moved by
  5 to 10, which is the noise of the measure. The Croatian loss is mostly
  an r at the start of a word after a vowel, heard as v: *krokodilska
  rijeka* as *vijeka*, *većina riječi* as *vječi*, *ili rezervni* as
  *vezerni* (47 of 76 such words right, 53 before). The variants tried
  there did not remove it: a deeper contact after a 20 or 40 ms onset, a
  longer vocalic release before the j, and the old short trill (two
  contacts) at the start of a word after a vowel or before j, which won
  back 2 to 6 of these words with Whisper while losing as many others;
  speakers have one contact there (170 of 228 r's between vowels in the
  FLEURS sentences, two or more in 11). Whether *rijeka* and *nudi
  rešitev* want one tap or a short trill is a question for the testers.
  Other variants left out: a shallower contact, 0.15 (closer to the
  speakers), was heard as v between vowels (*nubero* as *numevo*,
  *dvorišče* as *dvovišče*); one contact at the old depth at the start of
  a word lost the initial r of *rano*; a short onset there (12-16 ms) lost
  recognizer trials; a louder vocoid was heard as the English ɹ (*trava*
  as *dɹava*); 0.20 before a pause lost the final one (*dar* as *dal*).
  With a single contact and the 8 ms onset the lone vocalic onset of an
  initial /r/ had been heard as /v/; the earlier version, a 60 ms stretch
  20 dB down with two contacts and no F3 movement, as a muffled /l/ or
  /d/. Tests: `every_r_has_one_contact_at_the_level_of_its_place` in
  `formant/builder.rs` (the segments of each r: one contact, at the level
  of its place) and `the_r_is_one_tap_in_every_place` in `tests/formant.rs`
  (no two dips 25-50 ms apart in *rano, karta, dar, mir, parti, more,
  rijeka, perje*, three voices, hr, sr, sl).
- **/j/** is a real constriction, not a weak /i/: F1 about 270 Hz (synthesizer A
  250-300, the recorded speaker 250-400), F2 near 2000 Hz between two a's,
  and F3 at 3050 Hz, well above the vowels' 2500-2700. The high F3 is what
  the recordings show in *ja*, *ji*, *moj* (2900-3400 Hz) and synthesizer A in
  *ieri* (3000 Hz), and it is the only thing that separates /j/ from /i/ in
  *ji*, *ija*, *moj*: with F3 at 2750 the two were the same sound and *ji*
  was a long *i*. Transitions take about 50 ms. The earlier version had F1
  near 400 Hz and was 6-11 dB down, closer to a diphthong.
- **/v/** is labiodental: a weak, dull murmur with some friction and a low
  F3. A speaker's v is an approximant, but synthesized without friction it
  was heard as l (see "v, l, nj and d" below).
- **č/ć and dž/đ** differ in noise spectrum and in formant loci (ć and đ have
  palatal transitions). How far apart they are is a property of the speaker
  (`hard_palatal_shift`, `soft_palatal_shift`). The affricates' friction sits
  about 200 Hz below that of š and [ɕ] (centroids for Zvonko: č 3.55 kHz,
  ć 3.95 kHz; before 3.75 and 4.15 kHz; č was later lowered to 3.3 kHz, see
  "l, n and č"), after a listening test asked for
  lower č, ć and đ. The voiced affricates' friction was also raised a little
  (đ was 17 dB down, the recorded speaker's is 8 dB down). **c** no longer
  shares the /s/ spectrum: its friction is centred at 4.5 kHz and 12 dB
  below the vowels (before 5.0 kHz and 9 dB; synthesizer A's [ts] 4.4 kHz and
  17 dB), after a listening test found it too sharp.
- **/h/** is aspiration shaped by the neighbouring vowel.
- Unstressed vowels are only slightly centralized; there is no vowel
  reduction to speak of in these languages.

### Where the values come from

- **Vowel formants**: adult male speakers of standard Croatian, Bakran &
  Stamenković (1990) and Bakran (1996). Averages of F1/F2/F3 in running
  speech: i 282/2192/2713, e 471/1848/2456, a 664/1183/2433, o 482/850/2472,
  u 324/717/2544 Hz. The targets in the table are a little more peripheral,
  because short vowels in context undershoot their targets.
- **Durations**: Bakran (1984): consonants (p 85, t 76, k 81, b 65, d 54,
  m 56, c 113, č 90, ć 98 ms), relative vowel durations (i and u shortest, a
  longest), voiced fricatives about 25% shorter than voiceless, about five
  syllables per second.
- **Consonant spectra, levels and transitions**: measured with
  `tools/formant/analyze.py` on recordings of a male Croatian speaker (the
  diphone database of a recorded Croatian speaker, 16 kHz) and, for the range above 8 kHz, on a
  wide-band Croatian voice. Some of the values the table was matched to
  (levels relative to the loudest vowel frame):

  | Sound | Level | Spectrum, formants |
  |-------|-------|--------------------|
  | s | -3 to -9 dB | energy 5-6.5 kHz, little below 4 kHz (not followed, see "Sibilants") |
  | š | -2 to -8 dB | 2.5-6.5 kHz, centre near 4 kHz (not followed, see "Sibilants") |
  | c, č, ć (friction) | -1 to -5 dB | closure about as long as the friction |
  | z | -13 to -19 dB | voicing plus s-like noise |
  | ž | -4 to -8 dB | |
  | đ (friction) | -10 to -13 dB | 3-6.5 kHz |
  | f | -21 to -28 dB | flat, 2-6.5 kHz |
  | h | -14 to -21 dB | peaks at the vowel's formants |
  | v | -16 to -21 dB | F1 300, F2 1130, F3 2400; almost nothing above 500 Hz |
  | l | -5 to -8 dB | F1 455, F2 1150 next to a (1150-1300 next to e, i; 1000-1100 next to o, u), F3 2500, F4 2900 |
  | lj | -4 to -10 dB | F1 335, F2 1800, F3 2820 |
  | j | -1 to -5 dB | F2 1850 between a's (strongly coarticulated) |
  | m, n, nj (murmur) | -4 to -13 dB | F1 300; F2 1150 / 1350 / 1350-1500 |
  | r (between vowels) | -15 dB, dips to -24 dB | F1 400, F2 1400, F3 2550; 50 ms |
  | k burst | -20 dB | on F2 (and 3.5 kHz); voice onset 40 ms |
  | t burst | -20 dB | strongest at 3.5-4 kHz; voice onset 15 ms |
  | p burst | -2 to -20 dB | strongest below 500 Hz, flat floor up to 5 kHz; voice onset under 10 ms |
  | voice bar (b, d, g) | -13 to -25 dB | below 500 Hz; 10-15 dB weaker by the release |
  | vowel /a/ | 0 dB | 2.5-4 kHz about 15-25 dB below the total |

  To repeat a measurement:

  ```bash
  B=target/release
  LAPRDUS_CLI=$B/laprdus LAPRDUS_DATA=data/voices \
      python3 tools/formant/analyze.py --voice zvonko "asa" "aša" "ara"
  python3 tools/formant/analyze.py recording.wav
  ```

  Vowel-consonant-vowel items with /a/ are the easiest to read.

### Sibilants

The sibilants deliberately do **not** follow natural speech in level. Matched
to the recordings (the /s/ centred at 6.4 kHz, 5 dB below the vowels, with
energy up to 11 kHz) they were tiring to listen to. Their levels follow the
classic formant synthesizers, which ran at 10-11 kHz and had nothing above
5 kHz; their place followed those synthesizers too until 10 November 2026,
when the s squeezed under 5 kHz was heard as a slight š (the last row of the
table; see "The hiss where the ear is sharpest" below). Measured
with `tools/formant/sibilants.py` (level relative to the loudest vowel frame,
spectral centroid of the friction):

| | s | š | č | ć |
|---|---|---|---|---|
| Recorded Croatian (diphone database, 16 kHz) | -6 dB, 5.6 kHz | -1 dB, 4.1 kHz | -1 dB, 4.4 kHz | -2 dB, 4.1 kHz |
| synthesizer A (English, Italian) | -13 to -17 dB, 4.1-4.4 kHz | -13 to -17 dB, 3.1-3.2 kHz | -12 to -13 dB, 3.1-3.2 kHz | - |
| Zvonko before | -5 dB, 6.4 kHz | -6 dB, 3.9 kHz | -2 dB, 4.0 kHz | -2 dB, 4.6 kHz |
| Zvonko now | -11 dB, 4.8 kHz | -12 dB, 3.6 kHz | -8 dB, 3.7 kHz | -8 dB, 4.1 kHz |
| Zvonko, November 2026 | -12 dB, 5.0 kHz | -13 dB, 3.6 kHz | -12 dB, 3.3 kHz | -10 dB, 3.9 kHz |
| Zvonko, 7 November 2026 (synthesizer A's levels) | -15 dB, 4.4 kHz | -15 dB, 3.2 kHz | -13 dB, 3.1 kHz | -14 dB, 3.7 kHz |
| Zvonko, the reference balance (the same day, under the 5.3 kHz ceiling) | -15 dB, 4.3 kHz | -17.5 dB, 3.2 kHz | -15.6 dB, 3.1 kHz | -14.4 dB, 3.7 kHz |
| Zvonko, 10 November 2026 (the recorded place, the same levels) | -14.5 dB, 5.6 kHz | -17 dB, 3.5 kHz | -16.7 dB, 3.4 kHz | -15.1 dB, 4.2 kHz |

Synthesizer A has no energy at all above 5.5 kHz; Zvonko's /s/ now has about
25 dB less in 6.5-8 kHz than in its peak band. (The fourth row is the state
after the 2 dB of November 2026, see "Hiss, crackle and the boost" below;
the affricates measured on the same items read -10.6 and -9.0 dB before it.
The last row is the exact match to synthesizer A of 7 November 2026, at the
maintainer's word after listening on a phone at full volume, see "Consonants
on a phone" below; until then the peaks sat a little above synthesizer A's because
an exact match had been judged slightly too dull by ear.) The distance between s and š is the same
as in synthesizer A (about 1.2 kHz), and the order s > ć > č > š is kept. Stojan
and Mirsad differ from this only through their vocal tract length and their
č/ć separation.

Other things taken from the same comparison and from the published
descriptions of synthesizer A and of Klatt's synthesizers:

- **Sharp friction edges.** In synthesizer A's phone-and-transition model noise
  switches at the edge of the sound; Klatt interpolates noise amplitude over
  5 ms. Friction amplitude used to be smoothed over about 40 ms here, which
  smeared s, š, f into the neighbouring vowels; it is now about 14 ms.
- **Brighter vowels.** synthesizer A's vowels carry 5-8 dB more energy in
  2.5-5 kHz than Zvonko's did; the source emphasis was raised by about 3 dB
  at 3 kHz (and the output gain lowered to keep the same peak level).
- **Stronger voice bar.** The murmur during b, d, g was 24-26 dB below the
  vowels, at the weak end of the recorded range (-13 to -25 dB) and far below
  synthesizer A (-6 to -10 dB). It is now about -20 dB (falling to -28 dB before
  the release, see "Sharp releases"), so voiced and voiceless stops are
  further apart.
- Bursts of p, t, k before a vowel already matched synthesizer A in level and
  length and were left alone (what surrounds them was not right yet, see
  "Stops", and the p burst was later raised towards the recorded one, see
  "Sharp releases"). Klatt's own advice applies: exaggerated cues ("super speech")
  have always tested worse than a closer match to natural data.

### Stops

A listening test found t and k hard to make out at the end of a word and
after s and š (*st*, *sk*, *št*, *šk*). Measured with `tools/formant/stops.py`
on the same items, the bursts before a vowel were fine, but what surrounds
them was not:

| | Recorded Croatian (diphone database) | synthesizer A | Zvonko before | Zvonko now |
|---|---|---|---|---|
| Silent gap in *asta*, *aska* | 65-90 ms (timing is synthesizer B's) | 40 ms | 20-32 ms | 36-40 ms |
| The same, 1.5 times faster | - | 28 ms (1.6 times) | 12 ms | 24-28 ms |
| The same, twice as fast | - | 12-16 ms (2.9 times) | under 5 ms | 20-22 ms |
| Release of final t (*pat*, *most*) | 40-45 ms, falling from -12/-22 to -36 dB | 90 ms at -22 to -29 dB | 16 ms | 56 ms, falling from -16/-20 to -36 dB |
| Release of final k (*pak*) | 55 ms at -27 to -39 dB | 90 ms at -26 to -30 dB | 30 ms | 64 ms, falling from -16 to -36 dB |
| Strongest part of the t burst | 3.5-4 kHz | 4-5 kHz | 2.5-3 kHz | 3.5-4.5 kHz |
| Burst of final k after s (*disk*) | - | 1-2 kHz (*risk*, *desk*) | 2.5-3 kHz | 1.5-2 kHz |
| First stop of *atka*, *akta* | 24-40 ms at -16 to -28 dB | hardly released | 8-12 ms at -28 to -32 dB | 16-20 ms at -20 to -32 dB |

- **The gap after friction.** A stop that follows s, š, f, h or an affricate
  (*mačka*) is separated from that noise only by its closure. The cluster
  rule shortened it like any other consonant, the smoothing of the friction
  amplitude took another 6 ms off it, and at the rates screen reader users
  work at nothing was left: *st* became *s*. The closure now has a floor of
  its own (44 ms, which gives way to speed only slowly), and neither
  friction nor aspiration reaches into the closure of a voiceless stop.
- **The release before a pause.** With no vowel after it, the release is all
  that is heard of a final stop. It was the 16 ms burst of a stop before a
  vowel; in the recordings the friction at the place of articulation dies
  away over 40-55 ms. It now does the same (a second, slower decay under the
  burst; weaker and flatter for k), together with a little breath through
  the open glottis. The breath is what a released stop has and an affricate
  has not: in both references the release carries energy below 500 Hz only
  5-7 dB under its total, here there was none, and a recognizer heard final
  t as ć (*pet* as *peć*, *brat* as *brać*). It is kept well below the
  references' level (15 dB under the total). The final t and p of *pat*,
  *most*, *plašt*, *top* now measure like the recorded ones in level and
  decay; the final k is still some 8 dB above the recording, as it was
  before. A first version held the friction level and then cut it off; that
  was heard as an affricate too (*Split* as *Splić*).
- **The t burst.** Its strongest component was F3, which put its peak at
  2.7 kHz, exactly where the k burst sits next to e and i (*tek*, *lik*:
  2.5-2.7 kHz). It is now carried by F4 and a fixed peak at 4.3 kHz, as in
  the recordings and in synthesizer A. /d/ shares the spectrum; its burst is now
  24-30 dB below the vowels in 3-6 kHz (recorded 26-30, before 27-34).
- **The place of a final k.** A velar takes its place from the vowel after
  it, or, at the end of a clause, from the vowel before it. That vowel was
  used even when another consonant stood in between, so the k of *disk* was
  the fronted one of *ki*, with a burst at 2.7 kHz. Now only a neighbouring
  vowel counts; otherwise the velar is neutral (burst at 1.5-2 kHz).
- **Stop before stop.** The first stop of *tk*, *kt*, *pt* is released
  audibly in the recordings; here it was 8 ms long and 8 dB weaker.
  synthesizer A hardly releases it (Finnish *matka*, Spanish *acto*), but the
  recorded speaker is the reference for the language.

Tried and dropped, all three on the k burst before a vowel: lowering it
before e and i to the recorded level (it is 5-10 dB above), damping F1 during
its aspiration, and reducing its F3 share. Each changed the spectrum by a few
dB at most, and a recognizer's errors on k went both ways (*kino* found,
*sok i* lost), so the burst itself stayed as it was.

A speech recognizer (see section 7) served as a check. Whole-sentence error
rates do not show a change to one class of sounds (40 sentences full of them:
15.0% of the characters wrong before, 14.8% after; at 1.5 times the rate
20.2% and 19.9%), so only the words concerned were counted. Of 40 words
ending in t or k at the end of a clause it found 17 before and 24 after, at
1.5 times the rate 11 and 17 (the recorded speaker: 31). Of 68 words with
these sounds anywhere in a sentence it found 37 before and 39 after, at 1.5
times the rate 34 and 36 (the recorded speaker: 46). On the 20 general
sentences of section 7 the three voices stayed within 0.6 points of their
earlier scores, with words flipping both ways.

```bash
B=target/release
for w in asta aska pat pak; do $B/laprdus -D data/voices -v zvonko -o $w.wav $w; done
python3 tools/formant/stops.py asta.wav aska.wav pat.wav pak.wav
```

### Sharp releases: p, b, d

A second listening test found p, b and d a little soft, p most of all before
r. `tools/formant/onsets.py` prints the level every 2 ms around a release;
what it showed (levels relative to the loudest part of the item):

| | Recorded Croatian (diphone database) | synthesizer A | Zvonko before | Zvonko now |
|---|---|---|---|---|
| p burst in *pa*, first 6 ms | -2 to -5 dB | -32 dB | -21 to -26 dB | -16 dB |
| p burst in *pra* | -8 to -13 dB | -14 to -18 dB | -23 to -28 dB | -14 to -19 dB |
| Its spectrum in *pri*: 0-0.5 / 0.5-1 / 1-1.5 / 1.5-2 kHz | -3 / -6 / -17 / -13 dB | 0 / -17 / -13 / -33 dB | -9 / -4 / -5 / -15 dB | -2 / -8 / -7 / -30 dB |
| After the p of *pra* | noise at -14 to -20 dB until the r | - | nothing | aspiration at -19 to -24 dB |
| *ibi*, *obo*: release to full vowel level | 8-12 ms | - | 40 / 24 ms | 12 ms |
| F1 8 ms after the release of *aba* (vowel: 700 Hz) | at the vowel's value | 485 of 600 Hz (*apa*) | 345 Hz | 470 Hz, 635 Hz 8 ms later |
| Voice bar of *ada* before the release | falls from -22 to -35 dB | -7 to -15 dB, dips to -20 | -20 dB, level | falls from -22 to -28 dB |
| F2 of the vowel of syllabic r in *prvi* | 1330-1380 Hz | - | 1470-1610 Hz | 1310-1450 Hz |

- **The opening.** After a release F1 was held at its low locus through the
  burst and then took another 20-30 ms to reach the vowel, so the vowel
  swelled instead of setting in. In the recordings F1 is more than half way
  there at the voice onset and the level is up within about 10 ms. The
  boundary between a stop's release and the next sound now lies 55% of the
  way to that sound's F1 (25% before), and the rest takes 12 ms. This holds
  for all six stops.
- **The release of b, d, g.** Voicing ran through the 8 ms of the release at
  a third of its strength and as muffled as the voice bar, because the bar's
  spectral tilt was smoothed 8 ms past the release. Now voicing is at 70%
  and the tilt switches at the release; the bar itself weakens over the
  second half of the closure, as it does in the recordings, so the release
  stands out against it.
- **The burst of p and b.** (Revised once more later, see "l, m, n and p
  after the classic synthesizers".) It was 6 dB weaker than now, peaked at 0.7-1.3 kHz
  (a fixed peak plus a large F2 share) and had a second peak at F3: a
  compact mid-frequency burst is what a velar has. It is now strongest below
  500 Hz and falls from there, with a flat floor (the click).
- **p, t, k before r.** (For p this was replaced later, see "l, m, n and p
  after the classic synthesizers".) A stop was aspirated only before vowels,
  glides and l. An r opens with a vocalic stretch, so the stop is released into it in
  the same way; without the aspiration the p of *pra* was a bare 8 ms burst.
- **Which sound colours a stop.** A stop took its formants from the next
  full vowel, however far away. In *pri* that put the F2 share of the p
  burst at 1.7 kHz, where t and k have theirs. A stop is now coloured by the
  sound it is released into: the r, l, j, v or nasal that follows, or the
  vowel of a syllabic r.
- **Syllabic r.** Its vowel was pulled a third of the way towards the
  neighbouring full vowels; before an i that gave F2 1600 Hz, an e-like
  vowel, and with the rising F2 the p of *prvi* was heard as t (*tervi*).
  The pull is now a tenth.

The same recognizer check as above, on 40 sentences full of b, d and p (120
words containing them, 41 with pr, br or dr): it found 65 of the 120
words before and 78 after, at 1.5 times the rate 45 and 56 (the recorded
speaker: 90), and of the 41 words 20 and 25, at 1.5 times the rate 12 and 17
(the recorded speaker: 29). The character error rate of these sentences went
from 13.9% to 10.8% (the recorded speaker: 11.2%), at 1.5 times the rate from
22.1% to 18.4%. The sets of the t and k round held: words with those sounds
inside a sentence 39 before and 43 after, clause-final words 24 and 21 (17
and 17 at 1.5 times the rate), which is inside the noise of that count. Words
with g, which shares the changes to the release, went from 25 to 32 of 53
(*Zagreb* is now found in all three voices). On the 20 general sentences of
section 7 Zvonko, Stojan and Mirsad moved by +0.8, +0.1 and -1.4 points.

```bash
B=target/release
for w in pa pra aba ada; do $B/laprdus -D data/voices -v zvonko -o $w.wav $w; done
python3 tools/formant/onsets.py pa.wav pra.wav aba.wav ada.wav
```

### l, n and č

A third listening test asked for three things: an l that sounds Croatian and
Serbian rather than Slovenian, an n that is less like m, and a č that is
further from ć.

**l.** macOS has a Croatian, a Serbian and a Slovenian voice of the same kind
(three commercial Croatian voices), which shows what the difference is: in *ala* the
Slovenian l keeps F2 at 1650-1790 Hz, as high as the vowel's, while the
Croatian and the Serbian one drop it by 250-450 Hz (to 1040-1070 and
1170-1200 Hz). The recorded male speaker has a dark l in every context. F2 of
the l:

| | *ala* | *ili* | *ele* | *li* | *il* |
|---|---|---|---|---|---|
| Recorded Croatian (diphone database) | 1140 | 1280 | 1220 | 1170 | 1200 |
| Zvonko before | 1180 | 1460 | 1400 | 1460 | 1460 |
| Zvonko now | 1130 | 1270 | 1240 | 1270 | 1260 |

Next to a the old l was right; next to e and i it took a third of its colour
from the vowel and came out 200-300 Hz too bright, half way to the Slovenian
one. Its own F2 is now 1100 Hz and the vowels move it half as much. The
recordings also show F2 falling into an l within 25 ms and leaving it over
60-80 ms; the transition into l is now twice as fast as the one out of it.
Slovenian, which shared this l until 2026-12-02, has a clear l of its own
since then (`Ph::ClearL`: "The [l] itself is a clear l" in 4a).

**n.** (The values chosen here were replaced in the next round, see below;
the finding that a bright murmur is heard as l stands.) A recognizer heard n
as m in 4 of 76 words at the normal rate and in 7
at 1.5 times the rate (*stan* as *stam*, *vani* as *vami*, *nije* as *mije*).
The two murmurs were the same dull hum, 12 dB below the vowels (recorded: 8
to 10, synthesizer A 6 to 7), with their upper resonances 23-38 dB down, so only
the short transitions told them apart. What was tried, with the number of
n-words found and how the others were heard:

| n murmur | found (of 76) | as m | as l |
|---|---|---|---|
| before: F2 1350, F3 2400 Hz, bandwidths 280/300 Hz, level 0.62 | 55 | 4 | 1 |
| F2 1450, F3 2550, bandwidths 150/180, 4 dB less tilt, level 0.85 | 52 | 0 | 10 |
| F2 1600, F3 2600, bandwidths 220/250, 2 dB less tilt, level 0.75 | 54 | 0 | 7 |
| old murmur, level 0.80, stiffer F2 locus | 59 | 4 | 1 |
| **F2 1450, F3 2550, bandwidths 220/250, level 0.75** | **60** | **0** | **3** |

A murmur as bright as the recorded one (its 1-1.5 and 2-3 kHz bands are only
13-16 dB down) is no longer taken for m but for l: in a formant synthesizer a
sonorant with clear upper formants *is* an l. The setting kept raises the
resonances of n a little, narrows them a little and makes all nasal murmurs
2 dB louder; m keeps its dull spectrum, as in synthesizer A, where the murmur of
n has 15 dB more energy at 1.5-3 kHz than that of m. At 1.5 times the rate it
finds 46 words instead of 36 (as m: 4 instead of 7). The recorded speaker: 68.

**č.** For Zvonko the friction of č and ć had the same peak and centroids 400
Hz apart (3.55 and 3.95 kHz); Stojan's are 920 Hz apart, Mirsad's 810 Hz, the
commercial voice D's 550 Hz (the recorded male speaker merges them, as many
Croatian speakers do). `hard_palatal_shift` could not be used, because it
moves š and ž as well. A new speaker property, `hard_affricate_shift`, lowers
the friction of č and dž alone: 0.93 for Zvonko, which puts č at 3.3 kHz, 670
Hz below ć, with its strongest band now 2-3 kHz instead of 3-4 kHz. ć, š and
the other two speakers are unchanged.

The recognizer check on 40 sentences full of n, m and l: for Zvonko it found
60 of the 76 words with n instead of 55 (46 instead of 36 at 1.5 times the
rate), 35 of the 51 words with l instead of 30 (28 instead of 25) and 27 of
the 35 words with m instead of 24; the character error rate went from 12.2%
to 8.7% (the recorded speaker: 10.4%), at 1.5 times the rate from 21.2% to
19.8%. For Stojan: 52 words with n instead of 45, heard as m 2 instead of 8.
The earlier sets held (words with b, d, p 78 before and 80 after; with t, k
43 and 43; clause-final 21 and 21), and on the 20 general sentences of
section 7 Zvonko, Stojan and Mirsad moved by -0.9, 0.0 and -0.6 points.

### l, m, n and p after the classic synthesizers

After the three rounds above l, m, n and p were still judged soft, and hard
to make out at high rates; the request was to follow the classic formant synthesizers. Two of them
(synthesizers A and B) are installed on macOS as system voices, in Italian
and Croatian, with `-r 300` or `-r 450` for high rates; for synthesizer C
there are Klatt's published tables. Segment durations at high rates turned out to be the same
as synthesizer A's. What differs is the manner: the classic synthesizers switch
these sounds on and off within a few milliseconds and make them very unlike
the vowels around them, where the recorded speaker, and Zvonko after him,
glide.

| | synthesizer A | synthesizer B (Croatian) | synthesizer C (Klatt 1980) | Zvonko before | Zvonko now |
|---|---|---|---|---|---|
| F1 of l in *ala* | 310-330 Hz | 390-430 Hz | 310 Hz | 490 Hz | 370 Hz |
| Energy above 1 kHz in that l | -24 to -40 dB | - | - | -12 to -24 dB | -20 to -32 dB |
| Second resonance of the n murmur | 1700 Hz | 1620 Hz | 1340 Hz | 1450 Hz | 1650 Hz |
| Second resonance of the m murmur | 1000 Hz | 1080 Hz | 1270 Hz | 1150 Hz | 1050 Hz |
| F1 from vowel to murmur in *ana* | within 10-20 ms | within 10 ms | - | over 30-40 ms | within 10 ms |
| Murmur level | -6 to -7 dB | -15 to -17 dB | - | -10 to -11 dB | -8 to -9 dB |
| p burst in *pa* | 10-16 ms at -30 dB, flat up to 5 kHz | 18 ms at -17 to -26 dB, falling from 500 Hz | flat (bypass path) | 4 ms at -12 dB, then aspiration into the vowel | 8 ms at -17 to -24 dB |
| The same burst before every vowel | yes | yes | yes | no (followed F2-F4) | yes |
| Between burst and voice | 6 ms of silence | 10 ms of silence | - | aspiration | about 6 ms near silence |

- **l.** F1 is now 330 Hz (the recorded speaker has 450 Hz, and that value
  stays in the table of recorded values above). The deep and quick dip of F1
  is what sets an l off from the vowels; with the shallow one a recognizer
  heard *mali Luka voli* as *valio uka volio*, the l as part of the vowels.
  The lower F1 also takes 8 dB off the upper formants, as in synthesizer A. F2
  stays where the previous round put it (a dark l), which is also where
  synthesizer B's Croatian l is (1360-1410 Hz in *ili*; synthesizer A's Italian l is a
  clear one, 1750 Hz).
- **m and n.** The two murmurs differ by their second resonance, and the
  classic synthesizers put those further apart than a speaker does; so do
  the tables now. F1 of the vowel no longer slides down towards the nasal
  (its boundary value follows the vowel by 70% instead of 35%), nasality is
  smoothed over 6 ms each way instead of 16, and bandwidths over 6 ms instead
  of 10, so the murmur starts and stops at its edge. The murmur of n went
  back to wide bandwidths with 3 dB more tilt: with the edges sharp, the
  duller murmur was the better one (n found in 64 of 76 words against 61, and
  heard as l in none instead of 3). All murmurs are 1.5 dB louder.
- **p.** Three versions were compared at 1.7 times the rate, where the
  complaint was: the previous burst (strongest below 500 Hz, following the
  formants, with aspiration), a flat one as in synthesizer A, and one that is
  strongest below 500 Hz with a flat floor 10 dB under it, the same before
  every vowel, followed by silence instead of aspiration. A flat burst of 8
  ms is a different sample of noise each time and now and then peaked at 3-4
  kHz, where a t burst is (*prema* heard as *trema*). The third version was
  the best (words with p found: 25 of 58 against 22 and 21; with pr, br, dr
  13 of 41 against 10 and 6) and is the one kept. /b/ shares the burst.

The recognizer check, Zvonko, on the 40 sentences full of n, m and l and the
40 full of b, d and p, at the normal rate and at 1.7 times the rate (words
found, before and after):

| | normal rate | 1.7 times |
|---|---|---|
| words with n (76) | 59 → 63 | 33 → 43 |
| n heard as m / as l | 0 / 3 → 0 / 0 | 4 / 1 → 0 / 2 |
| words with m (35) | 27 → 29 | 16 → 20 |
| words with l (51) | 35 → 43 | 27 → 29 |
| words with b, d, p (120) | 78 → 84 | 43 → 48 |
| characters wrong, n/m/l sentences | 9.0% → 8.0% | 25.4% → 23.3% |
| characters wrong, b/d/p sentences | 10.5% → 9.9% | 25.7% → 23.2% |

The recorded speaker finds 68 words with n and 41 with l at the normal rate,
so l is now level with him. For Stojan at 1.7 times the rate: words with n 25
→ 36, with m 15 → 19, with l 25 → 20 (the one count that fell), characters
wrong 29.8% → 27.6%. The earlier sets held (words with t, k 43 → 46;
clause-final 21 → 22), and on the 20 general sentences of section 7 Zvonko,
Stojan and Mirsad moved by -1.4, -0.9 and +2.0 points (Mirsad's losses are
word boundaries, *padala kiša* as *pada lakiša*, and one lost p in *ptice*).

### p and b once more

After the rounds above p and b were still judged not noticeable enough, with
the classic formant synthesizers named as the reference. On the Mac there
are synthesizer A (Italian), synthesizer B (Croatian) and a third-party
Klatt-type Croatian voice (the nearest thing to synthesizer C); the envelopes of *apa*, *aba*, *ipi*, *ibi*, *upu*, *ubu* every 2 ms
(whole signal and above 1 kHz, relative to the loudest 3 ms) were compared at
the normal rate and at 1.7 times it (`say -r 300`, `laprdus -r 1.7`). It was
not the burst's level, as the two earlier rounds had assumed: the classic
synthesizers make a stop out of sharp events, and Zvonko glided through
them. The three synthesizers do not agree with each other, though, and the
first attempt followed the wrong two.

| | synthesizer A | synthesizer B (Croatian) | Klatt voice | Zvonko before | Zvonko now |
|---|---|---|---|---|---|
| Vowel cut off before p (-8 to -60 dB) | 16 ms | 8-16 ms | within 2 ms | 22-26 ms | 16 ms |
| p release in *apa* | 22-28 ms of flat noise at -31 to -45 dB, into the vowel | 18 ms burst at -17 to -25 dB, then 12 ms of silence | 20 ms burst at -3 to -21 dB, then 10 ms of silence | 8 ms click from -20 dB, then the vowel | 24 ms: the click, then breath at -20 to -27 dB, into the vowel |
| The same at 1.7 times the rate | 16 ms | 18 ms, 2 ms of silence | 18 ms, 2-4 ms | 8 ms | 16 ms |
| Voice bar of b in *aba* | -6 to -20 dB, steady, nothing above 1 kHz | -16 to -43 dB, pulsing | -26 to -46 dB, weak | -21 to -27 dB, fading 7 dB | -13 to -21 dB, fading 4 dB |
| After the b release | a 24 ms rise | voice off under the burst, then on within 6 ms | burst, 8 ms of silence, vowel | burst under the voicing, 20 ms rise | burst, vowel within 10 ms |

- **The closing edge.** The voice stopped within 8 ms, but F1 kept the
  vowel's 70 Hz bandwidth through the closure and rang on for 20-25 ms (4 dB
  per 2 ms, the decay of that bandwidth), so the vowel faded into the stop.
  The closure of p and b now damps F1 (bandwidth 250 Hz; the lips are shut),
  and the vowel is cut off within 16 ms, as in synthesizer A; F1 also moves into
  the closure of p and b within 14 ms instead of gliding over 36. (Applied to
  every stop, the fast F1 close did nothing for p and b and cost the
  recognizer a few t and k words, so t, d, k and g are untouched.)
- **The p release follows synthesizer A**, not synthesizer B: the click (14 ms, 2 dB
  stronger than before) and then breath through the opening glottis for the
  rest of 24 ms (16 ms when fast), running straight into the vowel or the r
  of *pra*. Before, p had no aspiration at all and its click was over in 8
  ms. The first attempt copied synthesizer B and the Klatt voice instead, an 18 ms
  flat burst and then 8-10 ms of silence before the voice; the recognizer
  lost one word in ten with the flat burst (not with its level: a 14 ms
  burst at the new level cost nothing), and the user heard the silence as a
  gap in the word. Both are gone.
- **b** has the loud, steady voice bar of synthesizer A and synthesizer C (voicing at
  95% instead of 60%, 4 dB less tilt, fading by 4 dB over the second half
  of the closure instead of 7), and after both labials the vowel snaps in
  (F1 72% of the way at the boundary and the rest within 8 ms, against 55%
  and 12 ms for the other stops). A version that held the voicing back under
  the b release to 20%, so that the burst stood out as in synthesizer B, was no
  better for the recognizer and no better to the ear; the burst now runs
  under voicing at 70% as before, 2 dB stronger. d and g keep the recorded
  speaker's weaker bar.

The recognizer check (section 7; Whisper "small", 40 sentences full of p
and b, 187 words containing them; synthesis is deterministic, so a repeated
run gives the same count and differences are between engines, not runs):
at the normal rate it found 156 of those words with the previous engine and
148 now (6.6% and 7.3% of the characters wrong), at 1.7 times the rate 93
and 83 (17.3% and 19.1%). On 20 sentences full of t and k (77 words) it
finds 55 against 56 before. The intermediate version with the synthesizer B-style
burst and gap scored 152 and 87, and its 18 ms flat burst 141 and 78. The
recognizer is a guard against gross regressions, not the judge: the sound
the user asked for is that of the classic synthesizers, which it hears worse
than the recorded speaker too (section 7).

```bash
B=target/release
for w in apa aba ipi ibi; do $B/laprdus -D data/voices -v zvonko -o $w.wav $w; done
python3 tools/formant/onsets.py apa.wav aba.wav ipi.wav ibi.wav
```

### Spelled d and n, c, and clicks

Three reports from beta testers (October 2026): when spelling, D and N were
barely told apart, on a phone speaker and on headphones alike; the letter C
"sounds different from the others"; and small clicks could be heard in
running speech. Measured with 4 ms envelopes (whole signal, above 1 kHz,
below 400 Hz) of the spelled letters at the default spelling speed, against
a recorded Croatian speaker (diphone database), synthesizer A (Italian), synthesizer B
and the Klatt voice.

**D and N.** The spelled d is clause-initial, and there the voice bar is
heard on its own. Under the old spelling algorithm (50%, durations ×1.7) it
lasted 98 ms, 6 dB under the vowel, with F1 ringing at the vowel's 70 Hz
bandwidth: a low resonant hum like the murmur of n, which in the spelled
*nə* lasts 139 ms. On a phone speaker, which keeps little below 400 Hz, the
two letters were a weak hum and a vowel each.

| Initial voice bar | length | level (re the vowel's peak) | above 1 kHz |
|---|---|---|---|
| synthesizer A *da, ba, ga* | 56-70 ms | -6 dB | -38 to -43 dB |
| Recorded Croatian *da, ba, ga* | 34-94 ms | -11 to -13 dB | -25 to -35 dB |
| Zvonko before, *da* / spelled *de* | 54 / 98 ms | -10 / -6 dB | -33 / -31 dB |
| Zvonko now, *da* / spelled *de* | 54 / 64 ms | -14 / -10 dB | -36 / -33 dB |

A clause-initial voiced stop now has a voice bar of at most 60 ms, not
stretched by a slow rate (for d 40 ms since a later round made it harder
still, see "v, l, nj and d"), with F1 damped as in the closure of p and b
(bandwidth 200 Hz: a closed tract has no ringing first formant) and 8 dB
more tilt; the source is raised (voicing 1.2) to keep the level near the
recorded speaker's. Heard as on a phone speaker (above 500 Hz) the bar of
the spelled d is now 30 dB under the vowel, the murmur of n 13 dB: before,
25 and 13. A first version that also weakened the bar to 19 dB under the
vowel was dropped: that is far below both references and risks hearing b, d,
g as p, t, k. The burst of d was left alone: above 2 kHz its first 15 ms are
1-5 dB under the vowel's, between synthesizer A's (-14 dB) and the recorded
speaker's (+3 dB). Between vowels nothing changed (the bar of *dvadeset*,
see "Sharp releases").

**C.** The fixed frication peaks were two-pole resonators with no zeros, so
each passed low frequencies some 17 dB under its peak. Where neighbouring
peaks of opposite sign have similar amplitudes this cancels (č, ć, š), but c
has one dominant peak at 4.5 kHz, and its hiss carried a rumble: 15 dB under
the peak band in 50-200 Hz, where synthesizer A's [ts] is 30 dB under and the
recorded speaker's 36 dB. From 1 kHz up the peaks are now true band-passes
with zeros at 0 Hz and Nyquist (the labial peak at 350 Hz keeps its skirt);
c's rumble is 46 dB under, the floor at 0.8-2.5 kHz 5-10 dB lower, and the
peaks of every fricative are unchanged. The spelled *ce*, *ka*, *pe*, *te*,
*če*, *će* also started with 105-120 ms of silence, the closure of a
clause-initial voiceless stop, where the other synthesizers and the
recording start the release at once. A clause-initial voiceless closure is
now 14 ms.

**Clicks.** Found by listing where the output meets at least 1 ms of digital
silence with a large sample within 0.5 ms of it, and by high-band (above
3.5-7.5 kHz) spikes against their surroundings:

- The frication filters were no longer heard once the noise had stopped,
  though they were still ringing: before the closure of a stop ("ste",
  "sutra") the hiss was cut from about a tenth of its level to nothing in
  one sample (1870 of 32767 at twice the rate). They are now heard to the
  end of their ringing; on 20 test sentences such cuts went from 2 to 0 at
  the normal rate and from 2 to 0 at twice the rate. The edges that remain
  are the onsets of bursts, which are meant to be sharp.
- The pulse of each glottal period stands out above 3.5 kHz by 7 dB (median
  per period), as in synthesizer A (8 dB) and the recorded speaker (8 dB); it is
  not a source of clicks.
- The recorded voices had the real clicks (see "Rendering" in
  `docs/concatenative.md`).

The recognizer check (section 7; Whisper "small", words counted by word
alignment, previous engine first): on 40 sentences full of d, n and c it
found 118 and 128 of 205 words at the normal rate (12.7% and 10.8% of the
characters wrong; words with d 57 and 62 of 96, with n 49 and 53 of 94, the
first word of the sentence 19 and 24 of 40), at 1.7 times the rate 60 and
61 (first word 8 and 11). On the p/b sentences 166 and 168 of 261 (1.7x: 100
and 105), on the t/k ones 62 and 64 of 114 (1.7x: 34 and 42).

### v, l, nj and d

A second round of beta reports (October 2026, formant voices): spelled or
typed, V and L were barely told apart, and nj was harder to understand than
the other sounds; listening to it, the user also asked for a d "just a
little bit harder", further from n.

**A phoneme recognizer.** A word recognizer guesses whole words from its
language model, so it hides what happened to one consonant, and it cannot
score a spelled letter at all. A multilingual phoneme recognizer (wav2vec2
XLSR-53 fine-tuned on Common Voice with phoneme labels) writes out
the phones it hears. `tools/formant/phones.py` runs 14-20 items per
consonant (VCV, CV and words) in the three voices at the normal rate and
1.7 times it, or the spelled letters in both spelling modes at two spelling
speeds, each also high-passed at 500 Hz as a phone speaker plays it, and
counts the items in which the expected consonant is heard. It made the
complaint visible at once: the old v was heard as v in 6 of 120 items, as
l in most of the others (*va* "la", *voli* "loli", *vuk* "luk", *dva*
"la"), the spelled V as "me", the spelled L as "em", the spelled D as "le",
*ada* as "ala". The same items from other voices show what can be expected
of it (the reference voices once each, so out of 14-20):

| Heard right | v | l | nj | d |
|---|---|---|---|---|
| Zvonko, Stojan, Mirsad before | 6 of 120 | 93 of 114 | 48 of 90 | 30 of 84 |
| Zvonko, Stojan, Mirsad now | 96 of 120 | 109 of 114 | 56 of 90 | 65 of 84 |
| Recorded Croatian (diphone database) | 12 of 20 | 16 of 19 | 11 of 15 | 14 of 14 |
| voice D | 18 of 20 | 17 of 19 | 10 of 15 | 14 of 14 |
| synthesizer B (Croatian) | 10 of 20 | 15 of 19 | 3 of 15 | 3 of 14 |
| synthesizer A (Italian) | 17 of 20 | 13 of 19 | - | 8 of 14 |

| Spelled letter (of 12 per mode) | V | L | D | NJ | N | M |
|---|---|---|---|---|---|---|
| names, before | 2 | 0 | 4 | 3 | 11 | 12 |
| names, now | 12 | 12 | 12 | 6 | 11 | 12 |
| sounds, before | 1 | 7 | 5 | - | 8 | 11 |
| sounds, now | 12 | 12 | 12 | - | 8 | 11 |

The two recognizers did not always agree, and every change below was kept
only where both did (Whisper "small" on sentences, section 7).

**v.** The old v had nearly the formants of l (F1-F3 300 / 1130 / 2400
against 330 / 1100 / 2470 Hz), no friction and a third less level: a
quieter l. Speakers' v is an approximant, but the classic synthesizers
make it a voiced fricative (synthesizer A's carries flat noise up to 5 kHz;
Synthesizer C's has F3 at 2080 Hz, its l at 2880), and that is what told it from
l: without friction 13 of 120, with weak friction 60, with the friction of
the version kept 95. The lips also lower F3; with F3 at 2400 instead of
2100 Hz the same v scored 76. The voicing is weak, because Whisper heard a
louder murmur with this low F1 as m (*vuku* "muku", the spelled V as "me").
The v is now F1-F3 250 / 1050 / 2100 Hz, voicing 0.30 with 12 dB of tilt,
friction 0.12 with the flat spectrum of f; at the start of a clause it
lasts at most 60 ms (the spelled "ve" had 96 ms of hum); after a voiceless
fricative and before a pause it loses half its voicing and gains half its
friction again (with full voicing *svaki* was heard as "slaki", a final v
as b or m); right after a stop or affricate it keeps a third of its
friction, because at 1.7 times the rate the burst ran into it as into an
affricate (*tvoj* as "zvoj"). Against the vowel's peak, in *ava*:

| | level | 2-4 kHz | above 4 kHz |
|---|---|---|---|
| v before | -14 dB | -48 dB | -58 dB |
| v now | -17 dB | -32 dB | -29 dB |
| synthesizer A | -14 dB | -37 dB | -42 dB |
| Recorded Croatian | -19 dB | -36 dB | -40 dB |
| Klatt voice | -25 dB | -32 dB | -32 dB |

It is now as fricative as the Klatt voice's v and more than synthesizer A's or
the recorded speaker's; less friction (0.09) scored as well at the normal
rate but lost words on the v/l sentences at 1.7 times it.

**l.** F2 stays where the "Slovenian l" round put it (more colour from the
vowels scored best, 105 of 114, but that is the bright l taken out at the
user's request). F3 and F4 are a little higher and F3 sharper (2600 / 3000
Hz, bandwidth 60 instead of 2470 / 2880, 90; the recorded speaker has 2500
/ 2900, synthesizer B and synthesizer C 2700-2900): next to e and i the l was heard as n
or m (*le* "ne", *ele* "eme"). A clause-final l keeps a higher F1 (420 Hz
instead of 330; the recorded speaker's l has 450, synthesizer B's in *el* 390-450):
with the low F1 that sets an l off between vowels, a final one was heard as
a nasal (*sol* "son", the spelled "el" as "em" in all 12 trials, now in
none).

**nj.** The murmur of nj lay *below* that of n (F2 1500 against 1650 Hz),
and nj was heard as n (*knjiga* "knida", *njegova* "ne", *svinja* "svina").
Its F2 is now 1750 Hz and its oral locus a firm palatal one (2400 Hz,
giving way 10% to the vowel instead of 2250 and 20%), and the vowel after
it leaves that locus slowly: F1 stays low and F2 high (2100-2150 Hz in
*anja*) for the first 20 ms, as in voice D's *nja* (F2 near 2.3 kHz, F1 rising
over 35 ms), instead of snapping away as after n. Rejected: the bright
murmur of synthesizer A and synthesizer B (2100 Hz) was heard as j (*njenom* "jenom",
*manje* "maje"; 0 of 23 nj words in Whisper), and so was a short j between
murmur and vowel, which has the high F3 of a real j (Whisper liked it, the
phoneme recognizer heard "ja"); a louder or longer murmur, a sharper one
and a lower F1 at the boundary changed nothing. Word-final nj (*konj*,
*panj*) is lost by every voice, the recorded speaker and voice D included.

**d.** The intervocalic voice bar was as loud as the b's of the "p and b
once more" round (synthesizer A's, 7-9 dB under the vowel) and ran into a short
burst: d was heard as l or n (*ada* "ala", *idi* "ili", *do* "no"). The
recorded speaker's bar is 10-20 dB under the vowel and dies away before the
release, his clause-initial release 16-20 ms of noise; voice D's closure is
nearly silent. d (only d; b and g are unchanged) now has a voice bar at
0.45 of b's (median -21 dB in *ada*, before -14; recorded -16, synthesizer A
-8) that fades to 40% over the 15 ms before the release, a burst 1.5 times
stronger (above 2 kHz -15.5 dB, before -19; recorded -18) with voicing at
0.55 instead of 0.70 under it, and the vowel opens as fast as after p and b
(F1 72% of the way at the release). At the start of a clause the bar lasts
at most 40 ms instead of 60 and the release 16 ms with a slower decay
instead of 8: with that the spelled D is heard as "de" in every trial
(before 4 of 12 in each mode). Between vowels the long release made d
sound like t, so it stays short there. A stronger burst (1.8-2.2 times),
less voicing under it, or the bar fading to a tenth turned more d's into t
(*voda* "vota", *da* "ta"); *dvadeset*, whose middle d was heard as l, now
has a d and is not split.

The recognizer check (Whisper "small", words found by word alignment,
before and now; 40 sentences full of v and l, 40 full of nj, and the d/n,
p/b, t/k and general sets of the earlier rounds):

| Words found | normal rate | 1.7 times |
|---|---|---|
| v and l sentences (216 words) | 121 → 127 | 65 → 63 |
| nj sentences (210 words) | 120 → 139 | 66 → 76 |
| d/n sentences (205) | 127 → 128 | 65 → 63 |
| p/b sentences (261) | 167 → 168 | 105 → 106 |
| t/k sentences (114) | 64 → 58 | 42 → 34 |
| general sentences (134) | 72 → 76 | 36 → 41 |
| all | 671 → 696 | 379 → 383 |

The character error rate fell on six of the eight sets at each rate (v/l
sentences 10.5 / 15.4% → 8.2 / 12.9%, nj sentences 13.8 / 10.9% → 10.1 /
8.4%) and rose on the t/k set (13.1% → 14.9%, at 1.7 times 23.2% → 25.3%),
slightly on the p/b set at the normal rate (7.9% → 8.3%) and on the first
v/l set at 1.7 times (22.7% → 23.3%). The loss on the t/k sentences at 1.7 times
the rate builds up from all the changes (v about 7 words, d 4, l 3) and is
spread over words that contain none of the changed sounds, but it repeats
at both rates; it is the thing to listen for at high rates. The recorded
voices (Josip, Vlado) are unchanged: their v is a fricative recording,
heard as f or p rather than l, and their nj recording is a murmur much
like n; playing a piece of their j recording after it was heard as l or r.

```bash
python3 tools/formant/phones.py target/release/laprdus
python3 tools/formant/phones.py --letters target/release/laprdus
python3 tools/formant/phones.py --say "<a macOS voice>" --classes nj
```

### Voice colour

Vowels of the same sentence (*papa*, *pipi*, *pupu*... in Italian for synthesizer A,
in Croatian for Zvonko) were compared with `tools/formant/analyze.py` and a
long-term spectrum. Three differences were systematic and were taken over:

- **Formant bandwidths.** synthesizer A's F1-F3 bandwidths measure 100-140 Hz;
  Zvonko's measured 20-100 Hz, and the narrow ones rang (the harmonic at F1
  of *i* stood 13 dB above its neighbours, in synthesizer A 3 dB). The vowel
  bandwidths in `src/common/formant/phones.rs` were widened by 20-30 Hz.
- **A fixed resonance near 3.9 kHz.** In every synthesizer A vowel there is a
  peak at 3.8-3.9 kHz, the first of its fixed upper formants (the synthesizer
  runs at 11025 Hz). Ours sat at 4.4 kHz; F5 is now 3950 Hz and the others
  were moved down with it (`VoiceQuality::upper_f`). This also moved energy
  from 4-5 kHz, where Zvonko had 4-8 dB more than synthesizer A, to 3-4 kHz, where it
  had less.
- **Nothing above 6 kHz.** synthesizer A's vowels have no energy above 5.5 kHz;
  ours carried source brightness and breath noise up to 11 kHz, about 40 dB
  below the vowel peak, a hiss the classic voices never had. The voiced path
  now has a second-order low-pass at 6 kHz (`VOICE_CUTOFF`); the frication
  path keeps its own 6.6 kHz filter. (Since "The reference balance" below both
  serve the singing presets only; the speaking voices have a 6th-order
  ceiling at 5.3 kHz on the whole output.)

The same comparison showed the output limiter at work on plain vowels: the
formant voices were 11 dB louder than synthesizer A and the loudest /a/ frames hit the
soft limiter, which put distortion products at 6-11 kHz. The output gain was
lowered from 0.39 to 0.28 and the limiter knee raised to 0.8, so limiting now
touches about 0.02% of the samples of a sentence (Zvonko is still a little
louder than synthesizer A and about 7 dB quieter than the recorded Josip, whose
recordings clip).

Not taken over: synthesizer A's default male pitch (90 Hz in its Italian voice;
the user can set it), its complete lack of breathiness, and its sibilants
(see above).

The reference voices are part of macOS:

```bash
# synthesizer A's Italian and English system voices on macOS, 16-bit 22050 Hz: "assa", "asha"
python3 tools/formant/sibilants.py assa.wav asha.wav
```

### Hiss, crackle and the boost (November 2026)

Users of Android and iOS phones reported a hiss that hurt at high volume
("around 3 kHz", in the maintainer's words, with the mids a little weak), a
crackle in places, and distortion with the volume boost on. The round was
measured on Windows with a new script, `tools/formant/spectrum.py`, which
prints for a WAV file the level statistics of its speech frames (median and
90th-percentile RMS, sample and true peak, crest), the long-term third-octave
spectrum of those frames (flat, through a fourth-order 500 Hz high-pass that
stands in for a phone's speaker, and split into voiced and friction frames by
the spectral centroid), click metrics (`--clicks`: sample steps against the
level before them, bursts above 7 kHz, runs of digital silence), friction
tails (`--tail`), the floor between the harmonics of a sustained vowel
(`--floor`), the boost's gain and residual (`--boost`) and the aliasing of the
glottal pulse as the synthesizer computes it (`--alias`). A paragraph of 37 s
with every consonant and the clusters sp, šp, ks, sv, zb and ps was rendered
by Zvonko, Stojan, Mirsad, Josip and Vlado and by the four references at hand:
Synthesizer B (Croatian, 22050 Hz), two commercial voices, D and E (both
hr-HR, through SAPI at 22050 Hz) and the recorded Josip, a Croatian speaker.
Synthesizer A was not at hand; its figures above still hold.

**What was not the hiss.** Three suspects were cleared by measurement before
anything moved. The band-limited closing edge of the glottal pulse aliases at
-74 to -80 dB under the harmonics, with or without the brightness emphasis
after it (`--alias`: an 8× oversampled replica against the direct
computation). The floor between the harmonics of Zvonko's sustained *a*, *o*
and *i* at a flat pitch (`-I 0`) is 24-26 dB under them in 2-6 kHz, the same
as in Josip's recordings (23-28 dB), so the breath noise is at a natural
level. And above 5 kHz Zvonko's voiced frames were already darker than every
reference (the 6.3 kHz band 32 dB under the total; Josip 25, synthesizer B 30, voice D
25, voice E 19), so neither a steeper voiced low-pass nor Klatt's low-passed
aspiration noise was taken.

**What was.** One band. In the voiced frames of the paragraph the 4 kHz
third-octave band stood 6 dB under the 500 Hz band in Zvonko, where Josip,
Synthesizer B and voice D have 13 dB and voice E 16; the 2.5 and 3.15 kHz bands were
inside the references' range. That is F5, fixed at 3950 Hz with a bandwidth
of 260 Hz (a resonator with unity gain at DC peaks 25 dB over it at that
bandwidth), under a source emphasis of +10.7 dB at 4 kHz. The friction frames
stood 3 dB over every reference at 3-4 kHz, and their median was 3.2 dB under
the voiced median, where synthesizer B is 6.6 and voice D 4.9 dB under (Josip 1.9
under, voice E 1.4 over). Changed, each step measured on its own:

- F5's bandwidth 260 → 500 Hz (`VoiceQuality::upper_b`: 4 dB less at its
  peak, nothing at 3 kHz) and the source brightness 0.72 → 0.65
  (`VoiceQuality::brightness`: -2.5 dB at 4 kHz and -2 dB at 2.5 kHz relative
  to 500 Hz). The voiced 4 kHz band is now 10 dB under the 500 Hz band, and
  the voiced 2.5-6 kHz region 11.0 dB under 300-1000 Hz (8.8 before; Josip
  12.7, synthesizer B 10.3, voice D 15.0, voice E 12.8).
- The friction of the whole sibilant class 2 dB down (`af` 0.62 → 0.50,
  0.60 → 0.48, 0.70 → 0.56 in `src/common/formant/phones.rs`): the friction frames
  are now 4.6 dB under the voiced median (voice D's 4.9), and the sibilant table
  above gets its last row (s -12 dB at 5.0 kHz, š -13 dB at 3.6 kHz, č -12 dB
  at 3.3 kHz, ć -10 dB at 3.9 kHz; the same items measured -11.4, -11.6,
  -10.6 and -9.0 dB before), at the edge of synthesizer A's -13 to -17 dB.
- The 7 kHz peak of v and f halved (0.7 → 0.35 in the noise peaks of `src/common/formant/phones.rs`): the recorded
  f is flat over 2-6.5 kHz and the recorded v has almost nothing above
  500 Hz, while ours rose towards 5-6.5 kHz; f's bands over 2-6.5 kHz now lie
  within 3 dB of each other.

Over the whole paragraph the 2.5-6 kHz region relative to 300-1000 Hz went
from -6.3 to -8.2 dB (Josip -7.9, synthesizer B -9.4, voice D -11.6, voice E -6.7), and
through the 500 Hz high-pass from -4.4 to -6.1 dB (Josip -4.1, synthesizer B -7.3,
voice D -7.2, voice E -1.0). Stojan and Mirsad take the same constants (voiced
2.5-6 kHz 13.1 and 11.0 dB under). The level was left alone: Zvonko's peaks
are set by the vowels (99.6 % of the samples above half scale are voiced), his
median sits at -20.6 dBFS with a crest of 20 dB (Josip -11.3 dBFS and 11 dB,
voice D -12.0 and 12 dB: clipped recordings and a compressed commercial voice;
Synthesizer B -25.4 and 25 dB; voice E -24.0 and 22 dB), and a phase rotator (four
first-order allpasses, the broadcast trick against peaky speech) freed no
headroom at all (±0.2 dB on every voice), so the loudness for a phone is the
boost's job.

**Crackle.** Of everything the click metrics flagged on the paragraph and on
sapa, sata, saka, spavati, škola, ksilofon, sve, zvono, psi, zbog, prst and
bistro, every event but one was a stop release, by design (the segment table
behind any click is printed on stderr by a CLI run with
`LAPRDUS_TRACE_SEGMENTS=1`). The one was a tick at the start of every clause
that opens with s, š, f or h: the friction track is box-smoothed with a radius
of 3 frames and the lead was 3 frames, so the first output sample of "sapa"
jumped to 4 % of full scale (-28 dBFS). The lead is now `LEAD_FRAMES` = 4:
the first 2 ms are digital silence and the friction ramps up from there
(tested in `tests/formant.rs`). A second fault was found by reading the track
assembly: the frames after a noisy segment took the spectrum of the *next*
noisy segment at once, while the friction of the first was still being
smoothed out over 6 ms, so the tail of every s, š or f before a labial went
through the labial burst's bank (a peak at 350 Hz and a flat share), and the
voiced tail of z before b likewise. It measured quiet (about -52 dB under the
loudest frame in "sapa") but is wrong: a noisy segment's bank now stays in
place for `NOISE_HOLD_FRAMES` = 4 frames after it ends, also over the start
of a closure, never over the two frames before another noisy segment, so a
burst still finds its own bank in place. Three more suspects were measured and
left alone: the per-period shimmer multiplies a pulse that is zero in the
closed phase, the last millisecond of a clause is under -50 dBFS, and Josip's
and Vlado's zero-run edges (66 and 12 above 150 on the paragraph, none above
488) are where "Clicks" in docs/concatenative.md left them.

**The boost.** Until this round it was a gain of +14 dB, a limiter with a
1 ms attack and a 30 ms release and a ceiling of 1.4, and a soft clipper from
0.6 up: every vowel peak was driven up to 7 dB into the tanh and the gain
recovered inside a glottal cycle. The sweep below (a Python replica of the
algorithm on Zvonko's plain paragraph; the chosen setting then confirmed in
the build) measures each setting by its median gain over the speech frames,
its gain on the loud frames (the 90th percentile of the plain), and the
*residual*: how far the loudest fifth of the 10 ms frames depart from a scaled
copy of the plain output.

| Setting | Median gain | Loud gain | Residual | Zvonko's median |
|---|---|---|---|---|
| 2.0: ceiling 1.4, knee 0.6, 1 ms attack, 30 ms release | +13.4 dB | +5.9 dB | -18 dB | -8.3 dBFS |
| Limiter, ceiling 0.97, knee 0.9, hold 20 ms, release 50 ms (chosen) | +10.5 dB | +2.8 dB | -51 dB | -11.0 dBFS |
| the same with a 12 ms hold | +10.8 dB | +2.9 dB | -49 dB | -10.8 dBFS |
| the same with a 120 ms release | +9.8 dB | +2.8 dB | -55 dB | -11.6 dBFS |
| ceiling 1.1, knee 0.8, hold 20 ms, release 50 ms | +11.4 dB | +3.9 dB | -33 dB | -10.1 dBFS |
| ceiling 1.25, knee 0.7, hold 20 ms, release 50 ms | +12.2 dB | +4.7 dB | -24 dB | -9.5 dBFS |

The chosen limiter (`src/common/audio/boost.rs`) takes the minimum of the
wanted gains over a window that reaches 5 ms ahead and 20 ms back, ramps down
to it linearly over the 5 ms and recovers with a 50 ms one-pole: the hold is
longer than a glottal period down to 50 Hz, so the gain never moves inside a
cycle, and the knee at 0.9 is an idle safety net. Both renderers now apply
only the volume and a hard clamp after it (they used to bend the limited
signal a second time with their own knee). The price is 3 dB of loudness
against 2.0; letting the clipper work again buys 1 dB per 10 dB of residual,
as the last two rows show. The recorded voices, compressed recordings at full
scale already, gain +1.3 dB (Josip) to +2.1 dB (Baba) at the median instead
of 2.0's +5 dB; on the test sentence the formant voices' RMS comes up 2.1-2.8
times, Josip's 1.16 and Baba's 1.28.

Constants for the listening pass: `VoiceQuality::upper_b[0]` (500) and
`brightness` (0.65) in `src/common/formant/klatt.rs`, the sibilant `af` values in
`src/common/formant/phones.rs`, `LEAD_FRAMES` and `NOISE_HOLD_FRAMES` in
`src/common/formant/builder.rs`, `VOLUME_BOOST_CEILING` / `VOLUME_BOOST_KNEE`
(0.97 / 0.9; 1.1 / 0.8 is the next notch up) in `src/common/params.rs`, and
`HOLD_SECONDS` / `RELEASE_SECONDS` in `src/common/audio/boost.rs`. To repeat the
measurements (the CLI must have the `-B` and `-I` options, which the Windows
CLI gained in this round):

```bash
export LAPRDUS_CLI=target/release/laprdus.exe LAPRDUS_DATA=data/voices
python tools/formant/spectrum.py --voice zvonko --voice josip -i paragraph.txt   # levels, spectra
python tools/formant/spectrum.py reference_b.wav voice_d.wav voice_e.wav      # the references
python tools/formant/spectrum.py --clicks --voice zvonko sapa zbog bistro         # clicks
python tools/formant/spectrum.py --floor --voice zvonko --rate 0.5 --inflection 0 aaa
python tools/formant/spectrum.py --boost plain.wav boosted.wav                    # the boost
python tools/formant/spectrum.py --alias
```

### Voice quality settings (November 2026)

The library the maintainer provided for study turned out to be the API
layer of a classic commercial formant synthesizer (synthesizer A below), with
no synthesis code of its own, so only its control model could be learnt,
read from the binary with objdump: eight voice parameters checked against a
range table (gender 0-1; head size, pitch baseline, pitch fluctuation,
roughness, breathiness and volume 0-100; speed 0-250), eight built-in
voices, output at 8000 or 11025 Hz only (no 22050 in the code, which is why
it has nothing above 5.5 kHz), and the real-world units of its converter: pitch baseline Hz = 4.89 · 2^(0.063·v) +
35.1 (40-422 Hz, 0.76 semitones per unit, 65 → 119 Hz), speed words/min =
1.406·v + 70.25 + 0.014·v² (50 → 176, Zvonko's 175 at rate 1.0), volume
amplitude = 1.117^v (about 1 dB per unit, 92 → -7.7 dBFS).

Laprdus had pitch baseline, fluctuation, speed and volume already (pitch,
inflection level, rate, volume) and the rest as fixed constants per voice,
so the four missing ones became user settings of 0-100 with 50 the voice as
it is (`VoiceParams::head_size`, `breathiness`, `roughness`, `brightness`;
the C API, `settings.json`, every settings screen and both CLIs carry them):

| Setting | 0 | 50 | 100 | Where |
|---|---|---|---|---|
| head size | every formant × 0.71 (a tract 40 % longer, a deeper voice; × 0.8 until the wider ranges below) | the voice | × 1.4 (30 % shorter, a higher voice; × 1.25 before; synthesizer A's head size runs the other way, the maintainer asked for this one) | `formant_scale` of a per-utterance copy of the voice and the fixed F5-F8 (`FormantVoice::with_quality()`, `FormantVoice::quality()`); recorded voices: the bank warp, pitch unchanged |
| breathiness | a pressed, hard voice: no breath noise, open quotient towards 0.30, the source 8 dB flatter, emphasis towards 0.88, 80 % of the low shelf gone (0.40 and 4 dB alone before the wider ranges below) | the voice's own (`FormantVoice::breathiness`, open quotient, tilt) | a whisper: no voicing, breath through the cascade, open quotient 0.85, the source 10 dB steeper, B1 150 Hz wider | `VoiceQuality::whisper`, `tension` (`breathiness_whisper()`, `breathiness_tension()`); the noise scale on the same copy (formant voices) |
| roughness | no jitter, shimmer or slow pitch drift: a perfectly steady voice | the voice's own (0.4 %, 3 %, flutter 0.2) | eight times, and from 50 up diplophonia: every second period up to 10 % shorter and 80 % weaker (5 % and 60 % until November 2026) | `VoiceQuality::jitter`, `shimmer`, `flutter`, `roughness` (formant voices) |
| brightness | the bare pulse (emphasis 0) and the top of the whole sound folded away from an 800 Hz pivot | the voice's own emphasis (0.55 since "The reference balance" below; 0.65 before), no tilt | emphasis 0.85 and the top above 1.5 kHz tripled | `VoiceQuality::brightness` and `tilt_brightness()` (`src/common/audio/brightness.rs`, a one-pole tilt of the whole output around 1.5 kHz, for every voice; the recorded voices have the tilt alone) |

The mappings are `head_size_factor()`, `breathiness_whisper()`,
`breathiness_tension()`, `breathiness_noise_scale()`, `voice_quality_scale()`,
`roughness_diplophonia()` and `brightness_emphasis()` in `src/common/params.rs`; at 50
each returns the voice's own value exactly, and the tests require the samples
to be identical. Brightness 0 is the setting at which a phone's speaker at
full volume stops biting; the listening pass came back the same day, see the
next section.

### Consonants on a phone (November 2026)

The listening pass of the round above came back the same day (7 November
2026), from the maintainer on a Galaxy S22 at full speaker volume: brightness
at 0 helps the vowels, but t, d, s, š, č and ć stay "spiky, ear-piercing";
with the boost on the same highs bite on Josip too; head size runs the wrong
way for them; the roughness slider does nothing. Decisions taken with the
maintainer: the sibilants and affricates match synthesizer A exactly, the boost
caps its lift and shelves the treble, head size is inverted.

**Sibilants and affricates.** The levels and centroids of the table in
"Sibilants" are now synthesizer A's (`sibilants.py` on asa, aša, aca, ača, aća,
level re the loudest vowel frame): s -15.5 dB at 4.39 kHz (was -12.3 at
4.95), š -15.4 at 3.24 (-12.9 at 3.61), c -16.1 at 4.42 (-12.7 at 4.64), č
-13.3 at 3.14 (-11.9 at 3.30), ć -14.1 at 3.72 (-10.3 at 3.95). In
`src/common/formant/phones.rs`: af S/Z 0.36, SH/ZH 0.38, SJ/ZJ 0.52, C/DZ 0.32,
CH/DZH 0.60, TJ/DJ 0.52; the peaks 150-400 Hz lower, 100-200 Hz wider and
weaker at the top (s 4450/900, 5400/1200 × 0.4, 6800/1500 × 0.08; š 2550/550
× 0.75, 3300/850, 4400/1100 × 0.3; č 2500/550 × 0.7, 3250/850, 4350/1100 ×
0.32; c 4350/900, 5400/1200 × 0.35, 6500/1500 × 0.08; ć 2850/550 × 0.5,
3600/850, 4800/1300 × 0.35; [ɕ] 3050/550 × 0.5, 3800/850, 5000/1300 × 0.35);
and the transient that opens an affricate's friction (`AFFRICATE_ATTACK` in
`src/common/formant/builder.rs`) is 1.15 instead of 1.5 (1.25 for c): it was the
strongest friction in the voice after the k burst. The distances are kept:
s−š 1.15 kHz, c−č 1.28, ć−č 0.58.

**Bursts.** `stops.py` labels each 500 Hz band by its upper edge ("4.5" is
4.0-4.5 kHz); read that way, the t burst sits at 3.5-4.5 kHz, where the
recorded speaker (3.5-4 kHz) and synthesizer A (4-5 kHz) have it, and a
sample-exact replica of the parallel branch written for the round shows no
spike. The fixed peak of t and d is nevertheless broader and lower (4000/1600
× 0.85 with a bypass of 0.05, was 4300/900 × 1.0 and 0.02): the burst
-20.2 dB re the vowel (was -19.3; the recording -19), its energy per 500 Hz
band from 3.0 kHz up -14 -7 -4 -11 dB re the burst (was -13 -8 -3 -10). d's
burst factor `D_BURST` is 1.15 (was 1.5): above 1 kHz the release of "ada" is
3 dB softer (`onsets.py`: -19 dB re the loudest 3 ms, was -16) and still
11 dB above the bar. k's friction af is 0.65 (was 1.0) and its F3 share before
front vowels 0.7 (was 0.9): the k burst -16.6 dB (was -15.2); the rest of its
release is breath (ah 0.45), which is why it did not move further and was left
alone.

**Aspiration low-pass, tried and rejected.** Klatt's one-pole low-pass on the
aspiration noise (klatt.c `gen_noise`, pole 0.75 at 10 kHz, 0.877 at
22050 Hz, the broadband power kept) was meant to cure the t spike before the
band labels were read right. It darkened the breath as intended but moved its
energy down: the h of "aha" rose from -14 to -8 dB with its centroid from
1.2-1.6 kHz to 0.8 kHz, the k release from -16.6 to -10.9 dB with the band
below 500 Hz 1 dB under the whole release (a thump), p from -21 to -16.
Reverted; the aspiration stays white.

**The boost.** On the 37 s paragraph the limiter alone lifted Zvonko's
friction frames from 7.1 dB under the voiced median (plain) to 3.7 dB under,
and the long-term spectrum of the boosted speech 5.1 dB up at 4-5 kHz against
0.3-1 kHz (it holds the vowels down and lifts the rest): the "high annoying
frequencies" of the report. Two changes in `src/common/audio/boost.rs`, both in boost
mode only: the gain may rise at most `VOLUME_BOOST_MAX_LIFT_DB` (6 dB) above
the running minimum of the envelope over the last 0.6 s (applied to the
envelope before the 5 ms attack average, so the gain still moves only in the
attack's ramps and the release's curve), and a second-order high shelf (the
Audio EQ Cookbook's, slope 1) takes the treble down by `VOLUME_BOOST_TREBLE_DB`
(3 dB) from `VOLUME_BOOST_TREBLE_HZ` (4 kHz) up before the limiter. Measured
with a Python replica of the limiter (it matched the engine to -68 dB) and
then on the engine: the cap at 6 dB leaves the friction median 1.0 dB closer to
the vowels than plain (4 dB: 0.3, 3 dB: 0.1) at a median gain of 8.3 dB (was
10.5; 4 dB: 7.0, 3 dB: 6.2); the first-order shelf tried first reached only
-1.3 dB at 4-5 kHz; with the second-order one the long-term spectrum is 2.6 dB
up at 4-5 kHz (was 5.1), 2.0 at 5-6, 1.6 at 6-8; the residual of the loudest
frames against a scaled copy of the shelved plain output stays under -40 dB
(against the unshelved one -24 dB, the shelf's own work; the test compares
against the shelved copy). Josip: median gain 1.4 dB, friction median 2.3 dB
under the voiced (plain 1.9), his treble 0.2-1.0 dB down instead of up.

**Head size** runs the other way since this round: 0 a longer tract (every
formant × 0.71), 100 a shorter one (× 1.4; × 0.8 and × 1.25 until the wider
ranges below), the higher value the higher voice, at the maintainer's word;
synthesizer A's head size is the reverse. Measured on a sustained a (LPC,
`analyze.py`): F1-F4 681, 1252, 2505, 3600 Hz at 50; 453, 875, 1827, 2604 at
0; F1-F3 990, 1750, 3520 at 100 (F4 near the 5.3 kHz ceiling).

**Roughness** was not heard: five times the voice's random jitter and shimmer
(σ 2.3 % and 17 % per period at 100) is noise, not roughness. From 50 up the
setting now adds diplophonia (`VoiceQuality::roughness`,
`roughness_diplophonia()` in `src/common/params.rs`, `source_sample()` in
`src/common/formant/klatt.rs`): every second glottal period comes up to 5 % sooner and up
to 60 % weaker, a subharmonic an octave under the voice, the rasp of a creaky
or hoarse voice; the random jitter and shimmer rise to eight times at 100. The
share grows with the square root of the distance above 50 (0.45 at 60, 0.71
at 75), since the listener heard nothing with a straight line. Measured in
running speech (`build/measure/r2/subharm.py` of the round: the series of
odd multiples of F0/2 against the harmonics), the subharmonics rise from
-18.5 dB at 50 to -10.8 at 75 and -5.1 at 100 on the straight line. On
a sustained a (`spectrum.py --floor`) the floor between the harmonics at
0.5-1 kHz comes up from 8 dB under them at 50 to 4-6 dB at 75 and 100, and
the pitch tracker locks onto F0/2 at 75. 50 is still bit-identical to the
voice without the setting.

### Breathiness, from a tense voice to a whisper (November 2026)

**What was.** Breathiness multiplied the voice's own breath noise
(`FormantVoice::breathiness`: Zvonko 0.020, Stojan 0.015, Mirsad 0.030, mixed
into the source at the gain of the aspiration and cut to 35 % in the closed
phase) from none at 0 to five times at 100. At 100 that was still far under
the aspiration of an h (0.16), nothing took the voicing away, and the
maintainer heard no difference anywhere on the slider; the test asked only
that the samples change. The maintainer's decision: 100 a whisper, 0 a tense,
clear voice, 50 the voice as it is.

**What it is now** (`src/common/formant/klatt.rs`, after Klatt & Klatt 1990: a breathy
voice has a larger open quotient, more spectral tilt and more aspiration, a
pressed one the reverse). Above 50, `breathiness_whisper()` (0 at 50, 1 at
100, linear) moves the open quotient towards `WHISPER_OQ` 0.85, steepens the
source by up to `WHISPER_TILT_DB` 10 dB at 3 kHz, widens B1 by up to
`WHISPER_B1_HZ` 150 Hz (the open glottis couples the trachea to the tract;
without it the whispered a rang in a narrow F1 and came out 3 dB louder than
the voiced one), multiplies the voicing by 1 - w² (so 75 is a breathy voice,
not yet a whisper) and adds breath of `WHISPER_BREATH` 0.6 times the voicing
amplitude through the cascade, which the glottal cycle no longer modulates
(the closed-phase cut goes from 0.35 to 1). Below 50, `breathiness_tension()`
(1 at 0) moves the open quotient towards `TENSE_OQ` 0.30, flattens the source
by up to `TENSE_TILT_DB` 8 dB, raises the source emphasis towards 0.88 and
gives up 80 % of the low shelf (see "Wider ranges" below), and `breathiness_noise_scale()` takes the
voice's own breath noise to none. The frication branch is untouched, so s, š
and f stay as they are; the breath scales with the voicing amplitude, so a
whispered word keeps its timing and its voiced consonants their place. 50
leaves every term out and is bit for bit the voice as it was (20 renderings:
Zvonko, Stojan, Mirsad, Bećarac and Josip in hr, sr, bs and sl).

**Measured** (a sustained a at half rate with a flat pitch, `-r 0.5 -I 0`:
periodicity is the best normalised autocorrelation of the loudest 93 ms at a
lag of 2.5-20 ms, H1-H2 the first harmonic over the second; the floor is
`spectrum.py --floor` at 0.5-1 kHz; the median and peak of a 15 s Croatian
paragraph at the default rate):

| Zvonko | periodicity | H1-H2 dB | floor under the harmonics dB | a dBFS | paragraph median dBFS | peak dBFS |
|---|---|---|---|---|---|---|
| 0 | 0.987 | -1.0 | 37 | -13.4 | -17.8 | -3.4 |
| 50 | 0.974 | 4.3 | 35 | -12.7 | -16.6 | -3.9 |
| 60 | 0.943 | 6.3 | 25 | -13.2 | -17.2 | -3.9 |
| 75 | 0.685 | 9.3 | 15 | -14.5 | -19.1 | -3.9 |
| 100 | 0.340 | (no F0) | 4 | -13.8 | -24.8 | -2.2 |

At 100 the pitch tracker finds no F0 and no harmonics stand out of the noise:
a whisper, as loud as the voiced a when held and 8 dB under the voice in
running speech, where the whispered nasals, l and j lose most of their level,
as they do in a real whisper. Stojan and Mirsad measure alike (periodicity
0.981/0.977 at 50, 0.671/0.715 at 75, 0.368/0.286 at 100; paragraph 8 dB
under 50 at 100; peaks at -1.5 dBFS or lower). H1-H2 falls 3.9 and 6.7 dB from 50
to 0 for them. The singing presets follow the same curve (periodicity 0.35-0.40
at 100). Test: `tests/formant.rs` "Breathiness runs from a tense voice to a
whisper".

### The hissing consonants in boost mode; brightness and roughness heard (November 2026)

**What was.** On a phone at full volume the hissing consonants (s, š, z, ž,
c, č, ć) pierced the maintainer's ears with every voice, worst with the
volume boost. Measured (`tools/formant/sibilants.py`-like: the loudest
12 ms frame's band above 3 kHz among the frames where that band outweighs
the rest, re the loudest frame, through a phone speaker's 500 Hz high-pass),
plain and boosted:

| | s | š | c | č | ć |
|---|---|---|---|---|---|
| Zvonko plain / boost before / boost now | -13.0 / -14.0 / -18.7 | -16.9 / -16.4 / -19.6 | -13.3 / -13.7 / -20.3 | -16.6 / -16.3 / -20.6 | -13.1 / -12.9 / -19.4 |
| Stojan | -12.8 / -13.8 / -18.1 | -18.7 / -18.3 / -19.8 | -12.4 / -12.8 / -19.3 | -17.4 / -17.0 / -20.5 | -12.6 / -12.2 / -19.7 |
| Mirsad | -13.8 / -14.4 / -19.4 | -18.4 / -18.0 / -19.6 | -15.4 / -15.5 / -19.2 | -16.7 / -16.1 / -19.3 | -13.2 / -12.7 / -18.7 |
| Josip | -0.8 / -0.7 / -18.6 | -7.9 / -6.4 / -17.6 | -1.9 / -2.1 / -18.4 | -0.3 / -0.6 / -18.0 | -0.6 / -0.7 / -16.2 |
| Vlado | -12.9 / -10.6 / -18.3 | -4.8 / -5.4 / -17.6 | -12.7 / -10.0 / -20.0 | -2.3 / -2.5 / -17.7 | -2.7 / -2.0 / -18.1 |

The boost did not move the formant voices' hiss against their vowels (the
treble shelf offset the limiter's lift), but it made everything 6.5 dB
louder, and the recorded voices' hiss stood level with their vowels. The
boosted recorded voices also went over full scale between the samples:
Josip's paragraph +1.39 dBTP, Vlado's -0.03 (and their plain output +0.65
and +0.75 dBTP), which a phone's resampler clips.

**The hiss limiter** (`limit_hiss()` in `src/common/audio/boost.rs`, boost mode only,
after the treble shelf and before the limiter, so the limiter never lifts
what it lowered). Detection: second-order Butterworth high- and low-pass at
`VOLUME_BOOST_HISS_HZ` 3 kHz, their power followed over 2 and 5 ms; the cut
acts while the high band stands above -12 dB re the low band (fully from
-3 dB: no vowel's top reaches that, their band above 3 kHz lies 15-25 dB
under the rest). The vowel reference is the low band's power averaged over
20 ms (two glottal periods: a 5 ms follower rode on the pulses and overstated
the vowel by a few dB), the loudest within 250 ms either side. The hiss band
is the signal minus a fourth-order low-pass at `VOLUME_BOOST_HISS_SPLIT_HZ`
2 kHz (with a second-order split at 3 kHz the low part still carried 3-5 kHz
at -6 dB, so Josip's č and ć, whose energy lies there, came down by 6-9 dB at
most; 2.5 kHz left Vlado's š at -19.5, 2 kHz at -23.4 before the limiter),
held `VOLUME_BOOST_HISS_DB` -22 dB under the vowel reference, cut by at most
24 dB, with 2 ms lookahead, 5 ms hold and 15 ms release. The values were
tuned on a Python copy of the function (the scratchpad of the round) and
checked on the engine: the residual of the voiced frames of Zvonko's
paragraph against the unprocessed ones is -31 dB at the 95th percentile
(Josip -13, frames next to his loud sibilants), and the boost-off output is
bit for bit the same. The table above is the result: every voice's hiss
16-21 dB under its vowels in boost mode.

**The true peak.** The limiter's `want` now looks between the samples
(`inter_sample_peak()`, an 8-tap Lanczos interpolator at a quarter, a half
and three quarters; a cubic through four samples missed 0.3 dB) with
`VOLUME_BOOST_CEILING` 0.944: Josip -0.35 dBTP, Vlado -0.50, the formant
voices -0.7 (measured 4 times oversampled). A ceiling of 0.87 (-1 dBTP) took
all the boost's loudness from the recorded voices, whose recordings already
touch full scale (Vlado's vowels came out 0.5 dB quieter than without the
boost); with 0.944 the vowels rise by 1.1 dB for Josip, 0.2 for Vlado and
6.2 for Zvonko (1.5, 0.4 and 6.4 before), the paragraph's median 0.3 dB under
the old boost.

**The vowels** were checked the same way, at the maintainer's request: the
mean spectrum of the steady part of a sustained a, e, i, o, u (rate 0.5, flat
pitch) and of the voiced frames of a paragraph, through the 500 Hz high-pass,
as the 2-5 kHz presence re the 0.5-2 kHz body, against synthesizer A's
Italian vowels (the reference set of "The reference balance"), synthesizer B
(Croatian) and voice E (a natural Croatian voice):

| presence, dB | a | e | i | o | u | paragraph |
|---|---|---|---|---|---|---|
| Zvonko | -15.1 | -2.8 | 11.7 | -20.2 | -21.0 | -10.6 |
| Zvonko, boost | -15.9 | -3.4 | 11.1 | -20.8 | -21.4 | -10.7 |
| Stojan | -16.7 | -3.5 | 6.8 | -20.9 | -22.0 | -11.8 |
| Mirsad | -15.3 | -3.3 | 11.6 | -20.5 | -21.1 | -10.7 |
| Josip | -18.0 | -1.2 | 11.6 | -23.1 | -28.8 | -8.1 |
| Vlado | -21.8 | 4.2 | 10.6 | -29.3 | -29.1 | -9.9 |
| synthesizer A (it) | -11.1 | 6.0 | 15.2 | -22.9 | -23.4 | -4.7 |
| synthesizer B (hr) | -12.5 | -4.4 | 15.0 | -9.6 | -8.1 | -7.3 |
| voice E (hr) | -16.5 | -4.1 | 7.6 | -21.3 | -18.9 | -13.0 |

The formant voices' vowels lie between the references (darker than
synthesizers A and B, brighter than voice E), and the boost takes 0.1-0.8 dB
more off; the hiss limiter leaves every voice's vowels alone (Josip's bands
bit for bit those of the old boost). Josip's recordings carry air above
6.3 kHz (-18.5 dB re the body in the paragraph, -4 dB in i), which the
maintainer chose to keep. What the check did find was the plain output of the
recorded voices clipping at full volume: Vlado's i had -29 dB in 5-6.3 kHz at
full volume and -66 dB at half volume, the soft knee's distortion; see
`docs/concatenative.md` for the limiter that replaced the knee.

**Brightness** did nothing for the hiss of the formant voices: it moved their
source emphasis, which the frication never passes through (Zvonko's s -14.3
dB re the vowel at 0, -14.9 at 50). The one-pole tilt of the recorded voices
(`tilt_brightness()`, now in `src/common/audio/brightness.rs`) is applied to
the whole output of the formant voices too, after the emphasis: the s of asa
-23.0 at 0, -17.8 at 25, -14.9 at 50, -13.8 at 75, -11.8 at 100, the a's 3.5-4.5
kHz band -37.2 / -31.2 / -24.5 / -19.5 / -15.7 dB re its total (before: -29.7
at 0, -17.7 at 100). At 100 the vowels sharpen as much as the hiss.

**Roughness** was measured as the series at odd multiples of F0/2 against the
harmonics over the voiced frames of a paragraph (as `subharm.py` of the
first round), also within 0.5-3 kHz, which a phone's speaker plays:

| roughness | 0 | 50 | 60 | 75 | 100 |
|---|---|---|---|---|---|
| before, all / 0.5-3 kHz | -16.7 / -9.5 | -16.6 / -9.0 | -11.7 / -5.8 | -8.5 / -3.2 | -5.4 / -1.6 |
| now | -16.9 / -9.3 | -16.6 / -9.0 | -9.3 / -3.0 | -6.0 / -0.7 | -2.4 / +0.4 |

`ROUGHNESS_PERIOD_ALTERNATION` went from 0.05 to 0.10 and
`ROUGHNESS_AMPLITUDE_DIP` from 0.6 to 0.8; at 100 the subharmonics stand as
high as the harmonics and the pitch tracker cannot follow the voice. Below 50
`VoiceQuality::flutter`, the slow drift of the pitch, goes to none at 0
(`FormantVoice::quality()` in `src/common/formant/voice.rs`): the spread of a held a at a flat pitch went from 6.5 cents
at 50 to 0.0 at 0 (5.0 before). Tests: `tests/formant.rs` "The volume boost
makes the speech louder without clipping" (s, c and ć further under the
vowel in boost mode, the true peak), "Voice quality settings shape the voice
and 50 leaves it alone" (the hiss of asa at brightness 0), "Roughness is a
rasp above 50 and a steady voice at 0"; `tests/recorded.rs` "The volume boost
makes the recorded voices louder without clipping" (the vowels rise, Josip's
s comes down by more than 10 dB, the true peak).

### Wider ranges for the voice quality settings (November 2026)

The maintainer heard breathiness and roughness change only from 50 up, and
asked for brightness and head size to be clearer. Measured on Zvonko as the
spectral distance from 50 of a paragraph's voiced frames (RMS over the
third-octave bands 0.5-5 kHz, the spectral shape with the level removed, dB)
and the periodicity of a sustained a:

| setting | 0 | 25 | 75 | 100 |
|---|---|---|---|---|
| head size before / now | 4.1 / 4.7 | 2.0 / 3.1 | 2.0 / 3.3 | 3.9 / 4.7 |
| breathiness | 0.4 / 3.7 | 0.1 / 1.3 | 2.6 | 5.2 |
| roughness (periodicity; 50: 0.979) | 0.999 / 1.000 | 0.995 | 0.730 | 0.475 |
| brightness | 3.6 / 5.1 | 1.8 / 1.9 | 1.5 / 2.5 | 3.3 / 4.6 |

Josip: head size 3.1 / 3.3 at 0, 3.2 / 3.4 at 100; brightness 3.2 / 4.6 at 0,
1.1 / 1.6 at 100 (his sibilants, as loud as his vowels, are the peaks the
plain limiter holds down when the top is tripled).

- Head size: `HEAD_SIZE_SPAN` 1.25 → 1.4 (every formant × 0.71 at 0, × 1.4
  at 100).
- Breathiness below 50 is a pressed voice: `TENSE_OQ` 0.40 → 0.30 (the
  source's floor), `TENSE_TILT_DB` 4 → 8 (Zvonko's own tilt is 0, so it acts
  only where segments add tilt), the source emphasis towards
  `BREATHINESS_TENSE_EMPHASIS` 0.88 and `BREATHINESS_TENSE_BASS_CUT` 80 % of
  the low shelf given up (a pressed voice has a weak fundamental; below
  500 Hz, which the distance above does not count). The top share of "Pozivam
  Marka na mobitel." (energy above about 1.5 kHz) is three times 50's.
- Roughness below 50 also takes the voice's breath noise away, the last
  aperiodic part of the voicing; the periodicity goes to 1.000. The lower
  half stays the subtlest of all: the voice's own jitter (0.46 %), shimmer
  and drift (6.5 cents) are at the edge of what is heard, so removing them
  cannot be loud.
- Brightness: the dull side folds the top away from a pivot that moves from
  1.5 kHz at 50 to `BRIGHTNESS_DULL_HZ` 800 Hz at 0; the sharp side
  multiplies the top above 1.5 kHz by up to `BRIGHTNESS_SHARP_GAIN` 3 (+9.5 dB;
  2 before).

The sharp ends raised the peaks into the formant renderer's soft knee (0.8):
a waveshaping residual (after the best gain per 2 ms, full volume against
half) of -21 dB at breathiness 0, -17.5 at brightness 100 and -16 with both,
where clean output measures -75. The plain output of `FormantSynthesizer`
now goes through the limiter of `src/common/audio/boost.rs` at unity gain after the
volume with its ceiling at the knee, as the recorded voices' does: -43 to
-48 dB (the limiter's 5 ms ramp is what a 2 ms fit still sees), peaks at
-2.1 dBFS. The speaking voices at their defaults peak near -4 dBFS and are
bit for bit unchanged; seven of the ten singing presets were bending their
loudest notes at their defaults (Orguljaš -35 dB, Harmonikaš -44, Sevdalija
-47, Sazlija -48) and are now at -53 to -61 dB, their peaks 1.5 dB lower.
Test: `tests/formant.rs` "Voice quality settings shape the voice and 50
leaves it alone" (breathiness 0's top, no waveshaping at the sharpest
setting).

### The reference balance (November 2026)

The same evening the maintainer still heard, with the boost on at full phone
volume and brightness and breathiness at 0, "too much frequencies" in some
consonants, and asked for the global spectrum and the individual sounds to be
compared with the sample TTS, "which also has some lows and mids". The
reference, at the maintainer's word: synthesizer A's **English male voice at
its default settings** (speed 95, pitch 65, 11025 Hz), installed on the
development machine and driven to WAV files by a small tool kept outside the
repository (section 7), resampled to 22050 Hz; its Italian voice was measured
too and agrees within 2-3 dB. Decisions: the whole
balance becomes the voices' default; the recorded voices stay as they are.

**What was measured** (`spectrum.py`, 1/3-octave bands of the voiced frames
re the frame total, centre kHz; Zvonko on the 37 s paragraph, synthesizer A on a
12 s English one):

| kHz | 0.1 | 0.12 | 0.16 | 0.2 | 0.25 | 0.32 | 0.4 | 0.5 | 0.63 | 0.8 | 1.0 | 1.2 | 1.6 | 2.0 | 2.5 | 3.1 | 4.0 | 5.0 | 6.3 | 8.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| synthesizer A en | -10 | -9 | -17 | -9 | -6 | -12 | -11 | -11 | -14 | -16 | -17 | -17 | -17 | -18 | -19 | -25 | -22 | -29 | -47 | -81 |
| synthesizer A it | -10 | -11 | -15 | -8 | -8 | -12 | -11 | -11 | -14 | -15 | -17 | -18 | -16 | -16 | -16 | -21 | -20 | -28 | -47 | -78 |
| Zvonko before | -15 | -11 | -23 | -16 | -8 | -13 | -12 | -9 | -9 | -10 | -14 | -11 | -19 | -20 | -17 | -19 | -19 | -27 | -37 | -53 |
| Zvonko after | -10 | -6 | -19 | -14 | -7 | -14 | -14 | -11 | -11 | -13 | -17 | -14 | -23 | -23 | -21 | -23 | -23 | -29 | -48 | -78 |

Zvonko had 5-7 dB less than synthesizer A in 0.1-0.25 kHz, 3-6 dB more in 0.5-1.2
kHz, 2-6 dB more at 3-4 kHz, 10 dB more at 6.3 kHz and 28 dB more at 8 kHz
(synthesizer A's 11 kHz sampling has nothing above 5.5 kHz). The sustained /a/
(`analyze.py` bands, upper edges 0.5 1 1.5 2 2.5 3 4 5 6.5 kHz): synthesizer A -5
-4 -6 -22 -24 -24 -25 -34 -59, Zvonko before -10 -2 -6 -22 -21 -19 -18 -31 -50,
after -5 -3 -7 -24 -23 -22 -22 -35 -53. The consonants (`sibilants.py` level re
the loudest vowel frame / centroid, `stops.py` burst, `analyze.py` for h):

| | s | š | č | c | f | h | t burst | p | k before a / i / u |
|---|---|---|---|---|---|---|---|---|---|
| synthesizer A | -14.4 / 4.19 kHz | -17.1 / 3.15 | -15.2 / 3.16 | -14.7 / 4.25 | -29.5 | -20 to -22 | -25.1 | -23.1 | -15.6 / -20.5 / -20.6 |
| Zvonko before | -15.5 / 4.39 | -15.4 / 3.24 | -13.3 / 3.14 | -16.1 / 4.42 | -21.5 | -14 to -15 | -20.2 | -21.2 | -16.6 / -16.3 / -20.3 |
| Zvonko after | -14.8 / 4.35 | -17.5 / 3.24 | -15.6 / 3.14 | -14.9 / 4.33 | -26.4 | -20 | -24.2 | -22.3 | -17.1 / -19.4 / -20.2 |

Synthesizer A's k is one peak at 1.5-2 kHz before a and 5 dB quieter before i and
u; Zvonko's was spread over 0.5-2.5 kHz (its release breath through the
cascade) and loudest before i. The friction frames of running speech sit
12.5 dB under the voiced median in synthesizer A (English; 14.6 Italian), 7.1 in
Zvonko before and 9.1 after (Stojan 8.5, Mirsad 9.6): the individual sounds
match, the rest is Croatian's share of fricatives and the voices' quieter
voiced frames.

**What changed** (all gated so that the singing presets' vowels stay byte for
byte what they were; their consonants follow the tables):

- *The lows*: a second-order low shelf (the Audio EQ Cookbook's, slope 1) of
  `VoiceQuality::bass_db` 7 dB from `bass_hz` 230 Hz down on the voicing alone,
  after the brightness emphasis in `KlattSynth::render()` (+6.7 dB at 100 Hz,
  +4.4 at 200, +1.6 at 315, nothing from 800 up). The breath and the
  frication stay flat: a bassy breath made the stop releases thumps when
  Klatt's low-pass on the aspiration was tried (above). The bare KLGLOTT88
  derivative already peaks at H1; the deficit was F1's 16-18 dB over DC in a
  cascade with unity gain at DC against a source falling 6 dB per octave. The
  vowels' peaks rose about 1 dB (the median level of the paragraph from -20.6
  to -17.6 dBFS, its crest from 20 to 14 dB, nothing nearer the ceiling), the
  voice bars 5-6 dB: `VOICE_BAR_AV` went from 0.95 to 0.70 and
  `INITIAL_VOICE_BAR_AV` from 1.20 to 1.0, so b's closure sits 13-16 dB under
  the vowel and 8-9 under its own release (synthesizer A: the closure 35 dB
  down, the release 5), d's release 11 dB over its bar.
- *The top*: a 6th-order Butterworth ceiling at `VoiceQuality::ceiling_hz`
  5300 Hz on the whole output (on the voiced path alone since 10 November
  2026, when the friction got its own 8 kHz low-pass: "The hiss where the ear
  is sharpest" below) (three sections, `SPEECH_CEILING_Q`), in place of
  the voice low-pass (6 kHz, second order) and the frication low-pass (6.6
  kHz, fourth order), which the presets keep: -0.2 dB at 4.45 kHz, -3 at 5.3,
  -15 at 6.3, -44 at 8 kHz. F7 and F8 stay in the cascade: their skirts are +6
  and +4 dB of its gain at 4 kHz.
- *The presence region*: the source emphasis `VoiceQuality::brightness` 0.65 →
  0.55 (the brightness setting still maps 0..50..100 onto 0..0.55..0.85), F5's
  bandwidth 500 → 650 Hz and F4's 180 → 220 Hz for the speaking voices
  (`SPEAKING_F5_BANDWIDTH` in `src/common/formant/voice.rs`, `SPEAKING_F4_BANDWIDTH` in `builder.rs`;
  the presets keep 500 and 180). The /a/'s 3-4 kHz went from -19/-18 to
  -22/-22 dB re the vowel (synthesizer A -24/-25).
- *The consonants* (`src/common/formant/phones.rs`): af F 0.13 → 0.08; H/GH af 0.06 →
  0.032 and ah 0.30 → 0.16; T/D af 0.50 → 0.27 with `D_BURST` 1.15 → 1.5 and
  t's release breath `rel.ah` 0.20 → 0.15 (synthesizer A's release after the burst
  is -24 to -27 dB, ours was -22 to -24) and a prepausal tail 0.65 so that pat
  and most keep their 30 ms; P/B af 0.63 → 0.45; S/Z 0.36 → 0.44 and C/DZ 0.32
  → 0.40 (the ceiling took their 5-6.5 kHz skirt and a decibel); SH/ZH 0.38 →
  0.31; CH/DZH 0.60 → 0.48; K/G af 0.65 → 0.85, formant shares 1.0/0.35/0.30 →
  1.0/0.25/0.15, the F3 share before front vowels 0.7 → 0.3, k's release
  breath 0.45 → 0.15, and the velar burst scaled by the vowel after it
  (`VELAR_CENTRAL_BURST` 1.6 before a central vowel, `VELAR_FRONT_BURST` 0.8
  before a front one).
- *The boost*: `VOLUME_BOOST_MAX_LIFT_DB` 6 → 2: the bursts of k, t, p and the
  friction of c in VCV items had come 3.5-4.5 dB closer to the vowel in boost
  mode than in plain speech; with 2 dB they stay within 1 dB, and the friction
  median of the boosted paragraph is 10.3 dB under the voiced one against 9.1
  plain. The median gain is 6.4 dB on the new voice (the shelf made the plain
  speech 3 dB louder and denser), the loud frames +4.9, the quiet +8.0. Since
  2026-12-31 the boost is a slider of 0-100, 50 the plain speech: this is 75,
  and above it the speech gets louder and distorts ("Volume boost" in
  `docs/dev.md`).

Tests: "The speaking voices have the reference balance", "Friction sits
about ten decibels under the voice", "f, h, t, p, k and the sibilants sit at
Synthesizer A's levels" and "The singing presets keep their top" in
`tests/formant.rs`, with the same measures as `build/measure`'s
`testmetrics.py` of the round (an FFT over the frames within 35 dB of the
loudest; a zero-crossing-rate class for friction; the burst as the loudest
6 ms within 10 ms after the gap, since a longer window reaches the vowel).

### The hiss where the ear is sharpest (10 November 2026)

**The reports.** After the rounds above users still heard annoying, harsh
frequencies whatever they set, and a new fault: c, z and s sounded like a
slight č, ž and š. The maintainer asked for the frequencies of every voice to
be set for most devices, from phones to computers. Every round so far had
lowered levels and matched one 11 kHz synthesizer; this one compares every
voice with what is at hand on the development machine: the recorded Croatian
speaker (Josip), synthesizer B (Croatian), and four commercial recorded
Croatian voices through SAPI at 22050 Hz, D and E of the rounds above and two
more, G and H.

**Two measures were added.** `sibilants.py` prints where the friction lies
(the frequencies under which 10, 50 and 90 % of its energy lie) and an "ear"
level: every frame weighted by the inverse of the threshold in quiet
(Terhardt 1979: 3.64 f^-0.8 - 6.5 exp(-0.6 (f - 3.3)^2) + 0.001 f^4 dB, f in
kHz; the ear is 6.5 dB more sensitive around 3.3 kHz, and friction of one
level is about 6 dB louder to it at 4 kHz than at 6.3 kHz) and by the 500 Hz
high-pass that stands in for a phone's speaker, the loudest friction frame re
the loudest vowel frame. `spectrum.py` prints the same weighting over running
speech: per 12 ms frame the weighted energy in 2-6 kHz re the loud level of
the file (the 90th percentile of the frame levels), as the median, the 90th
and 99th percentile and the share of the frames above -10 dB.

**What was found** (asa, aša, aca, ača, aća; level / ear level in dB re the
loudest vowel frame; where 10, 50 and 90 % of the friction lie, kHz):

| | s | š | c | č | ć |
|---|---|---|---|---|---|
| Zvonko before | -14.8 / -8.1; 3.8 4.5 5.0 | -17.5 / -8.4; 2.6 3.2 4.1 | -14.9 / -7.9; 3.8 4.3 5.0 | -15.6 / -6.7; 2.5 3.0 3.9 | -14.4 / -5.6; 2.9 3.7 4.3 |
| Zvonko now | -14.5 / -11.0; 4.6 5.8 6.9 | -17.0 / -8.5; 2.6 3.3 4.8 | -14.7 / -11.1; 4.7 5.6 6.8 | -16.7 / -8.1; 2.6 3.3 4.5 | -15.1 / -7.5; 3.2 4.1 5.4 |
| Stojan now | -13.8 / -10.5; 4.3 5.5 6.8 | -16.0 / -7.5; 2.3 2.9 4.2 | -15.7 / -11.2; 4.5 5.4 6.6 | -16.1 / -7.3; 2.3 2.9 4.3 | -15.0 / -6.7; 3.2 4.1 5.3 |
| Mirsad now | -15.1 / -11.9; 4.7 5.8 7.1 | -17.2 / -9.1; 2.5 3.1 4.5 | -15.8 / -12.4; 4.8 5.7 6.8 | -16.7 / -8.1; 2.6 3.2 4.6 | -16.1 / -8.3; 3.4 4.3 5.6 |
| Josip, the recording | -2.3 / +1.2; 4.4 5.2 8.2 | -7.3 / +2.1; 2.7 3.0 5.3 | -3.5 / +1.3; 4.5 6.2 8.4 | -1.7 / +5.3 | -0.1 / +9.0; 2.7 3.3 5.3 |
| Josip now | -7.9 / -5.3 | -8.1 / +1.5 | -10.1 / -6.2 | -8.0 / -2.6 | -8.2 / +1.2 |
| Vlado, the recording | -8.5 / -2.3; 1.1 2.9 4.3 | 0.0 / +8.6; 2.4 2.7 3.5 | -4.4 / +0.7 | 0.0 / +8.9 | 0.0 / +8.3 |
| Vlado now | -8.5 / -2.3 | -5.4 / +1.4 | -5.3 / -0.2 | -6.5 / +0.3 | -8.1 / -1.0 |
| synthesizer B | -11.0 / -8.6; 3.9 5.3 7.8 | -9.2 / -3.6; 1.7 3.5 5.3 | -11.6 / -9.3; 3.3 5.3 8.0 | -10.9 / -5.9 | -14.9 / -8.1; 2.9 3.5 5.0 |
| voice D | -5.3 / -5.1; 5.8 7.4 9.7 | -4.2 / +3.7; 3.0 3.6 5.3 | -8.0 / -10.0; 7.2 8.9 10.3 | -7.9 / -2.9; 3.3 4.3 6.3 | -8.1 / -2.3; 3.7 4.3 6.3 |
| voice G | -4.5 / -9.5; 8.1 9.4 10.4 | -2.9 / +3.7; 2.9 3.4 4.6 | -7.6 / -13.1 | -4.8 / +1.7; 3.0 3.7 4.9 | -3.2 / +2.1; 3.7 4.1 6.8 |
| voice H | -0.5 / -2.8; 5.8 7.9 9.5 | -1.8 / +1.7; 3.1 4.8 5.4 | -2.7 / -5.8 | -1.4 / +1.4 | -5.6 / -0.9 |

Three things stand out.

- *The s of the formant voices was not an s.* Four fifths of its friction lay
  between 3.8 and 5.0 kHz, 15 % of it under 4 kHz and nothing above 6, its
  middle at 4.5 kHz (the recorded s: 2 % under 4 kHz, 40 % above 6): every
  other s has its
  middle at 5.2 kHz or above and reaches 7-10 kHz, and voice H's š has its
  middle at 4.8. That is the slight š, ž and č of the report, the price of
  matching synthesizer A's centroids (an 11 kHz voice) under a ceiling at
  5.3 kHz. It is also why lowering the level never cured the hiss: the band
  it was squeezed into is the ear's most sensitive one, so its ear level
  (-8.1 dB) stood 6.7 dB above its level, where voice D's s has 0.2 dB and
  voice G's is 5 dB under. In the friction frames of the paragraph the 4 kHz
  third-octave band carried -4 dB of the friction (the commercial voices -12
  to -18), which put that band 3.5-8.5 dB above three of the four commercial
  voices in absolute terms although the friction as a whole was 4 dB and
  more quieter than theirs.
- *The recorded voices' hiss stands level with their vowels.* Josip's s, c,
  č, ć and the release of his t are 0-3.5 dB under the loudest vowel frame
  and 1-9 dB over it to the ear; Vlado's š, č, ć and t are as loud as his
  vowels and 5-9 dB over them to the ear. The softest commercial voice (D)
  has them 4-8 dB under and, but for š, 2-10 dB under to the ear.
- *Vlado's s is a š in the recording.* His recordings hold nothing above
  5 kHz (99 % of PHONEME_S.wav lies under 5.1 kHz; they were made at 11 kHz):
  his s has its middle at 2.9 kHz and his š at 2.8, told apart by the s's
  low end and its level. Nothing in the renderer can add what the recording
  lacks; Đedo inherited it while he was made of Vlado's recordings (Vlado
  was removed on 2026-12-01; Đedo has Josip's recordings and s since).

The voiced sound was checked the same way (the voiced frames of the
paragraph in third-octave bands re 0.3-3 kHz, against the range of voices D,
E, G and H). The formant voices lie within 3 dB of the range from 250 Hz to
6.3 kHz but for the 1.25 kHz band, 4 dB over its top (the second formant of a; a
wider B2, 110 → 140 Hz, took 1 dB off and was not kept), and the bands at
100-125 Hz, 4-14 dB over (the low shelf of "The reference balance", matched
to synthesizer A at the maintainer's word; three of the four references are
women's voices, with nothing there). Josip, Baba and Detence lie within 2 dB
of the range (Josip 4 dB under it at 200 Hz); Vlado and Đedo (then made of
Vlado's recordings) had 3-4 dB more at 0.8-2 kHz and nothing above 4.5 kHz. Per sound (every clause of the paragraph rendered alone with
`LAPRDUS_TRACE_SEGMENTS=1`, the ear's band re the loud level, the mean of the
louder half of each sound's frames): Zvonko's ć -6, č -6, š -9, s -9, c -9,
j -12, e -12, a -13, i -13 dB, everything else under -13. The vowels were
left alone.

**What changed.**

- *The friction has its own top* (`src/common/formant/klatt.rs`): the 6th-order ceiling
  at 5.3 kHz is on the voiced path alone (the cascade's output: voicing,
  breath, aspiration), and the friction of every voice, the singing presets
  included, goes through the fourth-order low-pass `FRICATION_CUTOFF` at
  8 kHz (6.6 kHz before, and under the ceiling for the speaking voices). The
  vowels are sample for sample what they were.
- *s, z, c and dz* (`src/common/formant/phones.rs`): peaks 4500/1100 × 0.55,
  5500/1500 × 1.0, 7000/2000 × 0.55 (c 4400, 5400, 6900 × 0.50), in rising
  order so that the alternating signs of the bank leave no notch between
  them (designed on an analytic copy of the bank, then measured on the
  engine); af 0.44 → 0.38 and 0.40 → 0.34, which keeps the level where it
  was (-14.5 dB) and takes 3 dB off its ear level. The s lies between 4.6
  and 6.9 kHz with its middle at 5.8, 1 % of it under 4 kHz and 42 % above 6
  (15 % and nothing before; the recorded s 2 % and 40 %).
- *š, ž, č, dž, ć, đ and [ɕ ʑ]*: the same main peaks, 50-100 Hz wider, and a
  third peak that reaches up instead of stopping at the ceiling (š 4700/1600
  × 0.40, č 4650/1600 × 0.40, ć 5200/1900 × 0.50, [ɕ] 5400/1900 × 0.50, the
  two palatal pairs 50-100 Hz higher): the recorded š and ć carry 15 and
  27 % of their friction above 4.5 kHz, Zvonko's had 3 and 7 % and have 15
  and 33 %. č and ć, the two loudest sounds of the voice in the ear's band,
  are 1.5 and 2 dB down (af 0.48 → 0.40, 0.52 → 0.40).
- *t, d, f, v, k* keep their tables; the new low-pass gives the t burst
  (-23.0 dB, was -24.0) and f (-25.6, was -26.4) the little top their own
  third peaks ask for.
- *The recorded voices* (`src/common/concatenative/synthesizer.rs`): the plain output goes
  through the hiss limiter of boost mode with a mild hold, `RECORDED_HISS_DB`
  -10 dB under the loudest nearby vowel (boost mode keeps its -22). The sweep
  (0, -6, -8, -10, -12) was read on the table above: -10 puts Josip's s, c, č
  and ć and the release of his t at -7 to -10 dB, voice D's levels, and
  leaves his š alone; the voiced frames of the paragraph differ from the
  unlimited ones by -19 dB at the 95th percentile (frames next to a loud
  sibilant; the median -76 dB). The limiter now leaves a sample it does not
  cut bit for bit as it was (`low + (wave - low)` is not the sample in
  floating point).

**Measured after it** (the paragraph; the ear's band re the loud level: the
90th and 99th percentile in dB, the share of the frames above -10 dB):

| | before | now |
|---|---|---|
| Zvonko | -10.5, -6.9, 7.6 % | -11.7, -8.1, 4.0 % |
| Stojan | -11.2, -6.8, 7.5 % | -13.3, -8.4, 2.1 % |
| Mirsad | -10.9, -7.1, 5.2 % | -11.9, -8.2, 3.0 % |
| Josip | -6.9, -2.4, 20.2 % | -10.0, -5.3, 10.0 % |
| Baba | -7.1, -1.8, 25.6 % | -9.0, -5.4, 14.0 % |
| Detence | -7.3, -1.8, 27.0 % | -8.3, -5.3, 17.4 % |
| Vlado | -7.0, +4.1, 23.7 % | -7.4, -4.0, 22.6 % |
| Đedo | -7.7, +2.8, 15.6 % | -8.3, -3.9, 14.9 % |
| synthesizer B | -7.2, -1.5, 20.4 % | |
| voice D | -16.0, -4.4, 3.8 % | |
| voice E | -10.2, +0.5, 9.8 % | |
| voice G | -8.5, -3.5, 12.8 % | |
| voice H | -13.0, -6.1, 3.6 % | |

Per sound, Zvonko's s went from -9 to -14 dB and his c from -9 to -15, ć
from -6 to -8, č from -6 to -7; the vowels are where they were. The shape of
the friction frames (third-octave bands re their own 0.3-3 kHz, against the
range of voices D, E, G and H) was 4, 4, 7 and 2 dB over the range at 2.5,
3.15, 4 and 5 kHz and 12 and 41 dB under it at 6.3 and 8 kHz; it is 3, 2, 2
and 2 dB over, 1 dB over at 6.3 kHz and inside the range at 8. In boost mode the s of asa is
-18.1 dB (ear -16.8) for Zvonko and -16.3 (-14.4) for Josip. Vlado's and
Đedo's share above -10 dB hardly moved: it is their vowels' 0.8-2.5 kHz, the
voice itself.

Tests: `tests/formant.rs` "s and c are not heard as š and č" (the middle of
the friction between 5.0 and 6.5 kHz, under 5 % of it under 4 kHz, a top
above 6 kHz; š and č between 2.6 and 3.9 kHz with a tail), "The speaking
voices have the reference balance" (the ceiling measured on a sentence of
sonorants), "The singing presets keep their top" (the vowels' top);
`tests/recorded.rs` "The hiss of the recorded voices is held under the vowels".
`LAPRDUS_TEST_INFO=1` makes the test programs print every measured value
behind a threshold. Constants for the listening pass: the sibilant tables and
`af` values in `src/common/formant/phones.rs`, `FRICATION_CUTOFF` in
`src/common/formant/klatt.rs`, and `RECORDED_HISS_DB` in `src/common/params.rs` (0 turns the hold of
the recorded voices off). To repeat:

```bash
export LAPRDUS_CLI=target/release/laprdus.exe LAPRDUS_DATA=data/voices
python tools/formant/sibilants.py zvonko_asa.wav zvonko_asha.wav josip_asa.wav reference_asa.wav
python tools/formant/spectrum.py --voice zvonko --voice josip -i paragraph.txt   # the last line: the ear's band
```

### z and ž are not heard as v (17 November 2026)

A listener's report: z and ž of the formant voices sound more like v; s and
c are good. The friction and the voicing of the voiced fricatives are not in
the phone table but in `ClauseBuilder` (`src/common/formant/builder.rs`, the
`PhClass::Fricative` branch): the friction a share of the voiceless partner's
(`af` of s and š), the voicing a fixed `av` and source tilt. The shares, 0.40
for z and 0.50 for ž, and the voicing, 0.42 with 8 dB of tilt, dated from the
first version and had never been measured; every later round lowered the
friction of s and š they are a share of, the low shelf of the reference
balance raised the murmur, and the move of the s and z noise to 5.5 kHz took
it out of the band the ear is sharpest in.

Measured in *aza, aža, ava, asa, aša* (the mean power above 2 kHz of the
consonant re the loudest frame of the item; `vcv_hiss_db()` of the tests):

| | before | now |
|---|---|---|
| z | -25.5 dB, 9.1 under s | -19.7 dB, 3.3 under s |
| ž | -25.8 dB, 6.8 under š | -21.0 dB, 2.0 under š |
| v | -26.2 dB | -26.2 dB (the same samples) |
| s, š | -16.4, -19.0 dB | the same samples |

(Zvonko; Stojan and Mirsad are within 0.5 dB of him, Mirsad's s 1 dB lower.)
So z and ž had hissed 0.4 to 0.7 dB over v, under the same murmur: nothing
but the place of a faint noise told the three apart. In the recordings of
Josip z and ž have the friction of his s and š (above 2 kHz -11.6 and -9.0 dB
re the vowel in *aza* and *aža*, s -11.3 in *asa*, with the hold of the time),
with the murmur under it.

Now (`Z_FRICTION` 0.85, `ZH_FRICTION` 1.0, `VOICED_SIBILANT_AV` 0.30,
`VOICED_SIBILANT_TILT` 10): the friction is that of the voiceless partner
less the pulsing of the glottal cycle and, for z, 1.4 dB, and the voicing is
that of the release of the voiced affricates. The palatal ʑ and the velar ɣ
keep 0.50, 0.42 and 8; s, š, c, č, ć, v and every clause without a z or ž are
sample for sample what they were (`tests/dsp_against_cpp.rs`, which no longer
compares the clauses with a z or ž: 7,699 to 7,735 of 9,066 clauses per
language are compared and match).

The phoneme recognizer (`tools/formant/phones.py --classes z,ž,v`, three
voices, rates 1.0 and 1.7) heard ž in 60 of 102 trials before and 85 now (the
rest are *žu* and *žo*, which it takes for Mandarin syllables), z in 105 and
106 of 108, v in 91 of 120 both times. It had no complaint about the old z,
which listeners had: its verdict is a check, not the reason for the change.

Test: `tests/formant.rs` `z_and_zh_are_not_heard_as_v` (z 3.5 dB and ž 2.5 dB
or more over v above 2 kHz; each under its voiceless partner by 1 to 7 dB).

### Bass, midrange and treble (1 and 2 December 2026)

At the maintainer's request every voice has three more settings next to the
voice quality ones, `VoiceParams::bass`, `mid` and `treble`, 0-100 with 50
the sound exactly as it is (no filter runs, so the defaults are the output
before them sample for sample: the 68,207 renderings of
`tools/golden/golden.py` are those of the engine before the midrange). Bass
and treble came on 1 December; a user then asked to adjust the middle
frequencies too, and the midrange followed on 2 December. They are tone
controls, not a model of the voice: a low shelf at `BASS_SHELF_HZ` 200 Hz
and a high shelf at `TREBLE_SHELF_HZ` 4 kHz, the second-order shelves of the
Audio EQ Cookbook with slope 1 (half the gain at the corner frequency), and
between them a peak at `MID_PEAK_HZ` 1 kHz, the Cookbook's peakingEQ
(`Section::peaking()` in `src/common/audio/boost.rs`), `MID_BANDWIDTH_OCTAVES`
2 octaves wide, so half its gain falls at 500 Hz and 2 kHz; 1 kHz lies
geometrically between the corners of the two shelves (√(200 × 4000) ≈ 894
Hz), so the three bands meet without a gap. Each runs from -12 dB at 0 to
+12 dB at 100, linear in dB (`TONE_SHELF_DB`, `tone_db()` in
`src/common/params.rs`), on the whole output (`shape_tone(wave, fs, bass,
mid, treble)` in `src/common/audio/tone.rs`). The voice's own low shelf of
the reference balance (`VoiceQuality::bass_db`, 7 dB from 230 Hz down on the
voicing) stays as it is; the bass setting acts on top of it, on everything.
The names: Bass, Midrange, Treble; "Niski tonovi", "Srednji tonovi",
"Visoki tonovi" in Croatian and Serbian; "Nizki toni", "Srednji toni",
"Visoki toni" in Slovenian.

Order: after the brightness tilt, before the volume boost or the plain
output's limiter, which holds what the filters raise, so a raised band is
limited, never clipped. The recorded voices apply them after the hiss hold
of their plain output (which holds the sibilants against the vowels and
would take back most of a raised treble) and before the boost in boost mode.
Josip's sibilants reach full scale in the recordings, so a raised treble on
them can only be held by the limiter: +4 dB above 5 kHz at 100 in a sentence
full of them, +8 dB in one without; the formant voices' sibilants lie about
15 dB under their vowels and have the room. A raised midrange lifts the
vowels, the loudest part of speech, and at full volume the limiter, whose
gain moves from syllable to syllable, takes the whole syllable down with
them: Zvonko at midrange 100 measured only +4.4 dB in the middle band. 12 dB
under full volume the limiter leaves every band alone. As with the hiss limiter, a filter fed
exact zeros is settled (`Section::settle()`).

Tests: `tests/formant.rs`
`bass_midrange_and_treble_shape_every_voice_and_50_leaves_it_alone` (Zvonko
and a singing preset) and `tests/recorded.rs`
`bass_midrange_and_treble_shape_the_recorded_voices` (Josip), both through
`check_tone()`: 50, 50 and 50 give the same samples; at full volume, with
all three at 100 and with the midrange or the two shelves at 100, the peak
stays under the renderer's knee; then, at a volume of 0.25, the band 40-150
Hz, the band 800-1250 Hz and the band 5-10 kHz each move by their setting's
gain within 4 dB, for each setting at 0 and at 100 alone and for 0, 100, 0.
Measured: each band 9.0-11.6 dB at 0 and 100, the other two bands moving
less than 1 dB; Josip's lowest band reaches -9.0 dB at 0, 100, 0, because it
reaches up to the bass shelf's corner, where the raised midrange already
adds. The unit tests of `audio/tone.rs` check ±12 dB, half the gain at the
corners of the shelves, ±12 dB at 1 kHz and about ±6 dB at 500 Hz and 2 kHz
for the midrange, and the bands left alone (60 Hz and 9 kHz for the
midrange).

### The slider scale (2 December 2026)

Every settings screen shows a slider as a percentage, and a screen reader is
told the same (the maintainer's request): the rate, the pitch and the
acceleration are positions of 0-100 %, 50 % their normal 1.0, 0 % and 100 %
the ends of the range. `params::slider_value(position, min, max)` is
`min^((50 - p)/50)` below 50 and `max^((p - 50)/50)` from 50, and
`slider_position()` is its inverse: geometric on each half, so that equal
steps are equal ratios, as the ear hears rate and pitch. On a formant voice
(0.25x-4.0x) 25 % is 0.5x, 75 % is 2.0x, a step of 5 % is ×1.149, and a rate
of 1.5x lies at 64.6 %; the recorded voices' 0.5x-2.0x and the acceleration's
0.5x-3.0x have their own ends with the same middle. The settings stay
multipliers in `settings.json`, the Android DataStore and the Apple
UserDefaults, and the command-line program takes multipliers. The Windows
Configurator calls the two functions; Android (`SettingFormat.value()` /
`position()`) and Apple (`VoiceCatalog.sliderValue()` / `sliderPosition()`)
mirror them with the same test values.

## 4. Text to sounds (`src/common/text/frontend/`, `src/common/languages/{hr,sr,bs}/`)

The tokenizer, the word model, the letters and the user's lexicon are shared
(`src/common/text/frontend/`); the rules of this section are in each
language's folder (`frontend.rs`, `clause.rs`, `phonemize.rs`, `stress.rs`,
`verbs.rs`, `english.rs`, `words.rs`, `lexicon/`), three times over for
Croatian, Serbian and Bosnian. `languages/mod.rs` chooses the folder by the
language (`rules()`, the `Frontend` there).

- **A letter is one character, and nothing invisible stands in a word**
  (2026-12-25, `ISSUES.md` I-128, I-129): `normalize()` of
  `src/common/text/characters.rs`, before the dictionaries and the numbers,
  composes a base letter and its combining mark (*c* + caron, as the file names
  of a Mac and many PDF files have it) and drops soft hyphens, zero-width
  characters and direction marks. The zero-width joiner stays between emoji, a
  zero-width space behind a punctuation mark. A mark without a composed letter
  in the table stays for the tokenizer, which reads the accent marks and passes
  over the others.
- Serbian Cyrillic is transliterated first, and with it the letters that only
  Russian, Ukrainian, Belarusian and Bulgarian have (*Чайковский* as
  *Čajkovskij*).
- **Letters of other languages** have a near reading (`FOREIGN` in
  `text/frontend/letters.rs`: *Erdoğan* as *Erdogan*, *Wałęsa* as *Valensa*,
  *Brașov* as *Brašov*); one without is left out and the word stays one
  (2026-12-25, I-130). Until then it ended the word: *erdo an*.
- **Digraphs** lj, nj, dž are single sounds, except across a few prefix
  boundaries (*nadživjeti*, *injekcija*).
- **ije** as the long reflex of jat is one syllable, [i̯eː] (*lijep*,
  *mlijeko*). It stays two syllables at the end of a word (*nije*, *prije*),
  in verb and comparative endings (*pijem*, *starijeg*) and in loans
  (*klijent*), among them every word with *ije* before r: the French *-ier*
  (*ka-ri-jé-ra, pre-mì-jēr, ba-ri-jé-ra, ho-te-lì-jēr, in-te-rì-jēr*) and
  the Greek *hiero-* (*hi-je-ràr-hi-ja*). Of some 180,000 word forms only
  *zvijer*, the Bosnian *pomijerati* and the prefixes *prije-, poslije-*
  (*prijeratni*) have jat there. Until October 2026 *karijera* was read
  *karjera*, and *premijer* *premjer*. Before *v* the jat is the exception
  (2026-12-25, I-123): `is_jat_before_v()` lists its roots with their prefixes
  (*lijev, cijev, crijevo, kolijevka, prijevod, zahtijevati, zijevati* ...),
  and every other *-ijev-* is two syllables, *Dimitrijević, Kijev, litijeva*,
  read until then as *Dimitrjević, Kjev*. So are the participles of *biti*,
  *piti* and *viti* (*suzbijen, popijena, razvijen*) and forty groups of loans
  (`LOANS_WITH_IJE`: *Vijetnam, dijeceza, varijetet, karijes*), among them
  since I-141 every word from *dijeta* (*di-je-ta-lan, di-je-te-ti-čar*;
  accents after HJP *dȉjetālan, dijetètičār, dijètetskī* and Školski rječnik
  *dȉjētnī*), *radijestezija, dijelektrik, alijenacija*: of the 71,211 words of
  hrLex 1.3 (CLARIN.SI, hdl 11356/1232) with *ije* before a consonant, 500
  moved, all in these groups. Since 2026-12-29 (I-317) the participles of
  *viti* are told by their *-vijen-* and no longer by their prefixes
  (*obavijen, najrazvijeniji*; jat are only *vijenac* and *prvijenac*),
  *prijem-*, *-icijel-*, *julijet-*, *vilijem-* are in the list, and *osmijeh,
  nijem, Srijem, trijem* keep their jat before an ending of *pijem, starijeg*:
  compared with the lemmas of hrLex and srLex 1.3, a jat word having an
  ekavian one beside it. Checked before that on the
  12,574 words with *ije* before a consonant in the Croatian, Serbian and
  Bosnian Hunspell dictionaries, old rules against new: every word that moved
  was read.
- **Syllabic r**: r with no vowel next to it (*prst*, *Hrvatska*, *žanr*),
  but never before j: *rj* is the short jat after r (*rječnik*, *rješenje*,
  *pogrješka*). Until October 2026 these words got a syllable on the r,
  which then also took the accent.
- **Assimilation** inside words and clitic groups: voicing between obstruents
  (*predsjednik* → [pretsjednik], *s bratom* → [zbratom]), s/z before
  postalveolars (*s čim* → [ščim]), n before k/g; two identical consonants
  over the border of a clitic are one long one (*bez zuba, pod tim*; one short
  one until 2026-12-29, so that *iz sela* was *i sela*), and the prepositions
  *s* and *k* before their own sound are *sa* and *ka* (*s 17, s ženom, k kući*). /v/ and the sonorants neither cause nor undergo
  voicing assimilation, and there is no final devoicing (Slovenian has it:
  section 4a).
- **Abbreviations** with no vowel and short all-caps tokens are spelled out
  (HR, USB, NVDA). The front end expands none (since October 2026): they are read as written,
  but for the titles and the abbreviations of one reading that the number reader writes out
  before it (*dr. Horvat, npr.*: section 5, I-336),
  and a word whose only syllable would be a final *r* (*dr, mr, str, npr*)
  is spelled, as no native word ends in a syllabic r after consonants alone
  (*prst, vrt, rt* keep theirs). A token of four or five capitals whose
  first three letters are consonants is spelled (*NVDA, HDMI*) unless they
  open a native cluster ending in a sonorant (*STRAH, SKLOP*) or the second
  is a syllabic r with a vowel later or before a final *st* (*VRSTA, ČRKA,
  KRKA, SRBI, PRST*; `ISSUES.md` I-42, December 2026: such words in
  capitals had been spelled in every language, found while checking that
  the letters do not change the stress, I-41; in the Slovenian corpus SUK
  1.1 the shape is a word 44 times, 40 of them spelled until then, and an
  acronym 4 times, of which *SRDF* stays spelled and *PRSPO*, *CRPOV* are
  read as words now). One that begins with a vowel or two and has none behind
  them is spelled too (*EBRD, OECD, ADSL, ISBN*; I-316, 2026-12-29), unless it
  is one of the few words of that shape (*OBRT, USKRS, OSVRT*, Slovenian
  *ODPRT, UMRL*), an abbreviation said as one (*AIDS, OEBS*) or an English word
  (*APPS, EARTH*). Three capitals,
  two consonants and a vowel, are a word
  only where words begin so (*SVE, TKO, DVA, PRO*), else spelled: *FBI, NBA,
  GPU, CPU, KPI, NLO* (`ISSUES.md` I-202, December 2026; all of them had been
  read as one syllable). The beginnings are those of the words of this shape in
  hrLex and srLex 1.3, and in Sloleks 3.1 for Slovenian (*KDO, VSE, GRE*),
  where *ZDA* and *PSA* are spelled although *zdi* and *psa* are words: SUK 1.1
  has them 314 and 11 times, always the abbreviation. *STA*, the
  news agency, is spelled, but a word in a text of capitals: the Slovenian verb,
  and *šta* without its diacritic (`abbreviations.rs` of the four languages;
  in SUK 1.1 the agency in all 30 sentences in small letters, the verb in all 4 in
  capitals). In Croatian, Serbian and Bosnian it is also the word in a question and
  before what only *šta* has behind it (*Ma STA RADIS, STA radis?, STA?*), and the
  agency in capitals behind its own words (*IZVOR: STA*; I-219, 28 December 2026).
  *DNA* is the acid or the genitive of *dno* by its sentence (the maintainer's answer of
  28 December 2026; in Slovenian since the tester's of 29 December, who asked to mind *iz dna
  duše*: I-331, spelled there also alone and behind a preposition). Inside a Slovenian acronym a
  silence of 26 ms stands before a vowel that begins a letter's name (*de-en-a*;
  `LETTER_APART_MS`), since the tester still heard *djenaa* on 30 December, and the letters before
  the last have the length and the strength of full words (`LETTER_NAME_VOWEL`,
  `LETTER_NAME_CONSONANT` in `prosody/mod.rs`): *de* and *en* were "pre kratki". In a
  sentence of small letters it is spelled, but behind *do, dno, ispod* and the like; in a text of capitals it
  is the word, but next to a word of the acid (*DNA TEST, ANALIZA DNA*); alone it is
  the word. Read on the encyclopedias of the three languages: 201 of 201 sentences
  with *DNA* are spelled, and none of 90 with *dna*. With the whole sentence in
  capitals 129 of the 201 are, and one of the 90, in a web address. The colon of
  a web address (*https://*) is silent, like the slashes.
  The prepositions *s* and *k* are the exception: before another word they
  are words (*s njom*, *k meni*), alone they are letters. A capital *S* or
  *K* is the preposition where a capital says nothing, at the head of a
  sentence or after an opening quote or bracket (*S tobom sam htio sve*,
  „*S tobom*“) and in all-caps text (*ALI SAM S NJOM*), and the letter
  anywhere else (*Mercedes S klasa*, *pritisnite S za spremanje*). A line
  starts a sentence too, since a line break ends the clause (section 1,
  `split_clauses()` in `src/common/text/clauses.rs`): in a post VoiceOver reads as "prije 18 h, Javno⏎S ponosom
  predstavljam" the *S* used to sit mid-clause and was read *es*. Before an
  instrumental (*-om, -em, -im, -ima, -ama, -lju, -šću*) a capital *S* is
  the preposition anywhere, for hosts that join lines with a space (*Javno
  S ponosom*, *razgovarao sam S Ivanom*); no letter S stands before one,
  while *Mercedes S klasu* keeps the letter. Before a hyphen (*S-klasa*), a
  single letter (*S i M*) or a clitic (*S je slovo*, *slovo s je*) it is
  always the letter, since no preposition stands there, but for the small
  words that one does stand before (*s te strane, s po dva, s do 100, s i bez*,
  Slovenian *z že obstoječim, v le enem, z ali brez*; `preposition_takes()`,
  I-318, 2026-12-29). Written on to a mark (*5 m/s, -s, %s*) it is a letter,
  but not behind a mark of emphasis (*\*\*V soboto\*\**) or the hyphen of a list
  (*-s mlijekom*). A
  capital *A, O, I* or *U* in the middle of a clause is a letter too (*Plan A
  nije uspio, tipka „A“*; I-320), unless the text is in capitals or a title, or a
  preposition fits there (*Odaberite U redu*). A silence of 45 ms at the normal rate, 18
  at least, stands before such a letter behind a word (`LETTER_GAP_MS`; I-327): with the
  dip of two vowels alone the maintainer still heard *plaana*. *Hm* is a hum (I-322). Spelling and typed
  characters do not go through this: they are named by the spelling code.

### Stress

Stress is lexical in these languages and cannot be derived from spelling.
The front end tries, in this order:

1. accent marks in the text itself (`telèfon`, `gláva`, `kȕća`, `grȃd`, `ā`),
2. the built-in lexicon (exact form, then stems; between the two, the table
   of English words, see "English words" below), and after it the generated
   table of common words, `tables/stress.txt` ("The table of common words"),
3. for a word spelled the English way, the English rules (same section);
   for the others, suffix rules for loans and derived words (*-irati*, *-acija*, *-izam*,
   *-ura*, *-tika*, *-ator*, *-itet*, penultimate stress for *-ent*, *-ist*,
   *-fon* ...),
   for surnames in *-ović/-ević* of four or more syllables (stress on the
   syllable before the suffix: *Jovánović*, *Kováčević*, *Milénković*; the
   three-syllable *Pètrović*, *Màrković* keep the first), for feminine agent
   nouns in *-ačica* (*pjevàčica*) and for nouns in *-ina* of four or more
   syllables (*veličìna*, *Katarína*, *balerína*; *-ovina/-evina* on the
   syllable before: *králjevina*),
   then the word-class rules described under "Word classes" below (nouns
   with a long last stem syllable, prefixed verbs, verbs in *-ovati*, nouns
   in *-ica* and *-anin*, adjectives in *-izan/-ozan*, the measured endings),
4. the first syllable, the most common position in Neo-Štokavian.

The name and *-ina* rules and the lexicon entries for names, surnames and
towns were checked against the accented headwords of the Serbo-Croatian
entries of Wiktionary (which follow the standard dictionaries) for some 500
words in October 2026; the exceptions found there (*Ìvanović*, *Jòsipović*,
*gȍdina*, *ȉstina*, *svȉnjetina*, *Vȍjvodina*, *Kràgujevac*, *Varàždīn*...)
went into the lexicon. Personal names are the least
predictable part: the Croatian name dictionary gives *Ìvana* and *Ivȁna*,
*Màrija* and *Marȉja* side by side, so a name outside the lexicon gets the
first syllable.

The standard's restrictions are applied afterwards: monosyllables are
falling, non-initial stress is rising (except in English words, whose
stress is plain wherever it is).

**Clitics** (prepositions, conjunctions, short pronoun and verb forms) are
unstressed and lean on a neighbour. An enclitic cannot open a clause, so
*ti*, *je*, *mi* are full words there. *Ti* and *mi* are also the stressed
pronouns *tȋ, mȋ* after a lone *a, i, ni*, which no clitic can follow (*A
ti?, I ti i ja*), and next to a verb of their own person, which does not
take the dative (*Kako si ti?, Jesi li ti to rekao?, Što ti radiš?, Što mi
radimo?*); elsewhere they are the dative clitics (*Kažem ti, Daj mi, Što ti
je?, Samo mi reci*). *Ne* takes over the accent of a
following monosyllable (*nè znam, nè dam*) and of every present form of
*znati* (*nè znamo, nè znate, nè znaju*), in Serbian and Bosnian also of
common two-syllable verb forms (*nè mogu*). The two words are then one word
in timing as well: *ne znamo* is synthesized exactly like *nèznamo*. The
lengths the dictionaries have after the accent (*nè znām*) are not spoken, but
in the words marked so (*jùnāk, nìvō*).

To correct a word, add an entry to `lexicon/entries.rs` (the notation is
described in `src/common/text/frontend/notation.rs`); a later entry overrides an
earlier one of the same spelling.

**One set of accents for Croatian, Serbian and Bosnian, 26 December 2026.**

The maintainer's decision (`ISSUES.md` I-199): the three languages have the same
accents, in ekavian, ikavian and ijekavian spelling, so that a word is tested once,
until the maintainer asks for a difference. Until then 3,600 of the 54,573 commonest
words had another accent in Serbian than in Croatian. **What the sections below say
of differences between the three languages, or of the flag `!`, is how it was before
that day.**

- **One text.** `stress.rs`, `verbs.rs`, `clause.rs`, `lexicon/` and the tables of
  names are the same in `languages/hr`, `sr` and `bs`: change the Croatian file and
  copy it into the other two. The test `the_three_languages_have_one_set_of_accents`
  fails while they differ. What stays each language's own: numerals and their
  grammar, letter and symbol names, and *HRT*, spelled in Croatian alone.
- **Where they disagreed**, the newest word of the maintainer came first, then what
  a tester had confirmed, then Školski rječnik, then HJP. So *profesor, direktor,
  nijedan* and *Beograd* are the Croatian ones everywhere; a word that only Serbian
  or Bosnian writes (*januar, evropski, verovatno*) has their accent in Croatian too.
- **Verbs.** The accent moves in the present and the participle as in the
  dictionaries, in every verb and in the three languages: *odgovárati odgòvara,
  otvárati òtvara, završávati zavr̀šava, instalírati instàlira, uključen*
  (*ùključen*). The command keeps the infinitive's syllable (*Uključi zvuk*), and
  the third person spelled like it is told from it by the clause (*Program ùključi
  zvuk*; `VerbCue` in `stress.rs`).
- **The 1,600 commonest verbs** (hr500k, SETimes.SR and hrLex by frequency) were
  compared with the paradigms of Školski rječnik, infinitive, present, command and
  both participles, and with HJP for those it lacks. Of the 1,373 it has, 476
  differed: the rule for prefixed verbs (`prefixed_verb()`) stresses the syllable
  before the ending, which is one too late for *òstajati, ùzimati, òvisiti,
  prìpadati, ùpravljati*, and had no shift for *ubíjati ùbijam, izdvájati ìzdvajam*.
  About 450 entries in `verbs.rs` and 290 for the irregular ones in `entries.rs`
  (*izvúčem, ukrádem, zatèčem; pòmogao, ìzašao, pòstignut; prȅuzet, ȕpoznat*)
  follow them now. What still differs is marked by the maintainer or a tester
  (*pògledati, natjerati, raspravljati, napustiti, pokriven* and with it *dobiven,
  otkriven*) or spelled like a commoner noun (*ùgovore, òbuku, ìzazove*).
- **Verbs with *-ovan* and *-isati*, by rule:** the participle one syllable before the
  suffix (*kȕpovan, organìzirati*; *orgànizovan* since I-201), and the Serbian verbs as *defìnisati, kontròlisati*
  (*regùlišem, infòrmisan*).
- *Dogovori su potpisani*: before *su, nisu, moraju* and the like a word that is a
  command and a noun is the noun.
- **No length after the accent**, in Serbian and Bosnian either, and the accent does
  not move to *ne* or a preposition (*ne mògu, u grȃd*) but before *znati* and a
  verb of one syllable (above).
- **Ekavian and ikavian.** A word in no table is looked up under its ijekavian
  spelling: *mleko* and *mliko* as *mlijeko*, *uvek* and *uvik* as *uvijek*
  (`lexicon/mod.rs`). Which spellings stand for one is
  the table `tables/jat.txt`, 24,400 spellings that `tools/formant/jat_words.py`
  makes from hrLex 1.3 and srLex 1.3 (Ljubešić; CLARIN.SI
  [11356/1232](http://hdl.handle.net/11356/1232),
  [11356/1233](http://hdl.handle.net/11356/1233), CC BY-SA 4.0), by lemma, grammar
  and frequency; not in it is what is more often another word (*veće, nema, selo,
  bili, mira, pisma*).
- **Checked**: of the 54,573 words six are read differently in one of the three, all
  by the list above.

**The table of common words, 27 December 2026.**

The maintainer asked for a default stress that need not be corrected word by word
(`ISSUES.md` I-201). Until then a word in no list got the accent of its ending or,
failing that, the first syllable. Measured against recorded speech, that was right
for most short words and wrong for many long ones, too early (*rȅpublika,
zȁkonodavstvo*) more often than too late (*kultùran, analitíčar*).

- **The sources.** ParlaSpeech 3.0 (CLARIN.SI
  [11356/1833](http://hdl.handle.net/11356/1833), CC BY-SA 4.0) has the stressed
  syllable of some 13 million words spoken in the Croatian and the Serbian parliament.
  It has no length and no tone, and nothing from Bosnia. Those two come from Školski
  rječnik hrvatskoga jezika, the Serbo-Croatian entries of Wiktionary
  ([kaikki.org](https://kaikki.org/dictionary/Serbo-Croatian/), CC BY-SA 4.0) and, for
  verbs, HJP. The forms of a word and their frequency are those of hrLex and srLex 1.3.
- **The order.** The maintainer's mark and what a tester confirmed, then the
  hand-written lexicon. For the rest: what nearly every speaker of both countries says
  (*parlamènt, korèktno*; the maintainer, 27 December 2026), Školski rječnik,
  Wiktionary, the clear speech of one country. Where the two dictionaries have another
  syllable, the speakers decide between them, if both countries lean the same way
  (*mȅđusobno*). A verb has its paradigm from Školski rječnik or HJP.
- **Persons in *-ent, -ist, -olog*** keep the dictionaries' accent unless both countries
  have another one, because many Croatian speakers say them a syllable later than any
  dictionary.
- **The table**, `tables/stress.txt`, holds only what the rules have otherwise. Two
  accents of one spelling stay out of it, and with the rules that read the clause.
  Ekavian and ikavian spellings come to it through `tables/jat.txt`.
- **The lock.** `tests/accents/confirmed.txt` has the 7,220 words the maintainer or a
  tester has marked or confirmed; `the_confirmed_words_keep_their_accents` fails when
  one changes.
- **The rules** for endings were compared with the same evidence: see
  `measured_ending()`, `izan_adjective()` and *-an* under "Word classes".

| Words with a clear syllable in the recordings | Before | Now | Built without that country |
|-----------------------------------------------|--------|-----|----------------------------|
| Croatian, in running speech | 96.4 % | 99.3 % | 98.4 % |
| Croatian, each word once | 87.7 % | 95.9 % | 92.2 % |
| Serbian, in running speech | 95.2 % | 98.7 % | 97.2 % |
| Serbian, each word once | 88.9 % | 96.7 % | 93.7 % |

The last column is the honest one for a word the table has not heard: it is made from
the recordings of the other country and the dictionaries alone. (The endings were
chosen with both countries in view.) Always stressing the first syllable would be right
in 83.7 % of the Serbian speech.

Not covered: Bosnian speech, of which there are no such recordings, so that it has the
common set unmeasured; the lengths of the pronouns (*tȏ, svȏj*), which are as they were;
rare words. `tools/formant/stress_words.py check` lists the commonest words that still
differ from the speakers or the dictionaries. Most of them are the maintainer's or a
tester's marks. Tests: `common_words_have_the_accents_of_the_speakers_and_the_dictionaries`
in `src/common/languages/tests.rs`.

**A Croatian tester's list of 38 words, 26 November 2026.**

The tester marked where the stress goes and where the stressed vowel must
be long (`TODO.md`, `ISSUES.md` I-3). Each word was looked up in *Hrvatski
jezični portal* (HJP, its search page, through the lookup of
`tools/formant/verb_accents.py`) for the accent type where the tester gave
only the place, and for the case and person forms the tester did not name.
HJP agreed with the tester on 34 words. Where it does not, the tester's
word is followed, by the maintainer's decision. All four are stressed one
syllable after HJP's rising accent, where urban Croatian speech has the
stress:

| Word | HJP | The tester | Read now |
|------|-----|-----------|----------|
| instrument | *instrùment* | instruMENT | *instrumént*, every case |
| pauzira | *pauzírati*, but *paùzīrām* | pauZIra, long | *pauzíra*; the other forms keep the -irati rule's *pauzírati, pauzíram* |
| pozicija | *pòzīcija* | poZIcija, long | *pozícija*, every case |
| umetanje | *ùmetati, ùmetānje* | uMEtanje, long | *umétanje*, every case; the verb is unchanged |

The other 34, as HJP gives them (Croatian drops the lengths after the
accent, as everywhere in the table):

| Word | Accent | How it is entered |
|------|--------|-------------------|
| namještaj | *nȁmještāj* | exact noun forms; it had been read as the imperative of *namještati* (*namjéštaj*). *namještaju*, also that verb's present, is left to the verb |
| precizno, precizan | *prȅcīzno, prȅcīzan* | exact forms and the stem *prȅcizn-*; the *-izan* rule had *precìzan* |
| pomicanje | *pòmicati, pòmičēm, pòmicānje* | `VERBS` (`p/omic=t`, `p/omič=e`), which also gives the verbal noun |
| control | first syllable (the tester; the key's name; until 2026-12-30, I-341) | an exact Croatian entry, which wins over the English table shared with Serbian and Bosnian (*contról*). Rerunning `english_words.py` would drop the word from the shared table, and Serbian and Bosnian would then also read it on the first syllable |
| neprekinuti | *neprèkinūt* | a rule: a negated infinitive is written apart, so *ne-* and *-nuti* are the participle (`form_of()` in `hr/stress.rs`), *neprèkinuti* like *neprèkinut*. *ne prekinuti* was already right |
| zarez | *zárez* | exact forms; until now the short *zȁrez*. The decimal comma, read "zarez", is long too |
| znak | *znȃk*, N pl *znȃci* / *znȁkovi* | exact forms |
| naglasak | *náglasak, -ska, -sci* | exact forms |
| duljina | *duljìna* | the stem *dulj'in-* |
| oktava, metoda | *oktáva, metóda* | exact forms |
| uvod | *úvod* | exact forms, without *uvodi, uvode* (the present of *uvoditi*) |
| napraviti | *nàpraviti, nàpravīm, nàpravljen* | `VERBS` (`n/aprav=i`); the prefixed-verb rule had *napràviti* |
| korištenjem | *kòrištēnje* | exact forms |
| zaseban | *záseban, -bnī* | exact forms |
| taj, ta | *tȃj, tȃ* | exact entries; they stay function words |
| nastavak | *nástavak, -āvka, -āvci* | exact forms |
| nastava | *nȃstava* | exact forms, without *nastave, nastavi* (forms of *nastaviti*) |
| nastalu | *nàstati, nàstao* | exact forms of the participle; the *-al* rule had *nastálu* |
| ostavljanja | *òstavljati, òstavljānje* | `VERBS` (`/ostavlj=a`) |
| mali | *mȃl*, definite *mȃlī* | exact forms, without the adverb *mȁlo* |
| savjet, prostor | *sávjet, próstor* | exact forms |
| kraj | *krȃj* (the noun; the preposition *krȁj* is short, but the tester asked for *kraj* long) | an exact entry for the nominative |
| spajanje | *spájati, spȃjām, spájānje* | `VERBS` (`sp/a:j=a`) and the falling present as exact forms, as for *spavati* |
| prazno | *prázan, prázna*, the adverb *prȃzno*, the definite *prȃznī* | exact forms |
| regija | *rȇgija* | exact forms |
| redu | *rȇd* | exact entries for *red, reda, redu* |
| način | *náčin* | exact forms, long; the stem *nàčin-* had also taken *načinio* (now *načínio*, from `VERBS`) |
| šum | *šȗm* | only the nominative: *šuma, šumu* are also forms of *šuma* "forest" |
| disanje | *dísati, dȋšēm, dísānje* | `VERBS` (`d/i:s=t`, `d/i:š=e`) and the falling present as exact forms |
| praznina, pokriveni | *praznìna, pokrìven* | exact forms |

Only the Croatian table changed (the maintainer's rule for this folder of
reports); Serbian and Bosnian have the words since 23 December (`ISSUES.md`
I-88).
The golden corpus, old against new library (the `formant`, `names` and
`voices` sets): 153 of 46,426 renderings differ, all Croatian, each with
one of these words (*zarez* 30 times as a word and in 66 decimals, *red*
10, *kraj* 4, *prazna* 4, *ta* 3). Test:
`a_croatian_testers_accents_of_2026_11_26` in
`src/common/languages/tests.rs`.

**A Croatian tester's second list, 8 December 2026.**

Eight words, with the same marks (`ISSUES.md` I-35): *započeto*,
*otključan*, *zaključan* and *heroj* on the first syllable, *heroji*,
*herojima*, *heroju*, *herojem*, *heroja* long on *ro*, *zec* long, *zečev*,
*zečevi*, *zečevima*, *zečeve* on the first syllable, *katić* long on *ka*.
HJP (looked up on 9 December 2026) agrees with the tester on every word:

| Word | HJP | Was | Now |
|------|-----|-----|-----|
| započeti | *zapòčēti*, prid. rad. *zȁpočeo*, prid. trp. *zȁpočēt* | *započéto*, *zapòčet*; *započeo* with no tone | both participles *zȁpočet…*, *zȁpočeo…* in every form; *započeti* stays the infinitive, the present keeps *zapòčnem* |
| otključati, zaključati | *otkljùčati*, *ȍtključān*; *zakljùčati*, *zȁključān* | the participle on *klju* | *ȍtključan*, *zȁključan* in every form; the verbs as before |
| heroj | *hèrōj*, G *herója*; *hèrōjskī*, *herójstvo* | the rules' first syllable, no tone, no length | *hèroj*, *herója*, *heróju*, *herójem*, *heróji*, *herójima*; *hèrojskī*, *herójstvo* |
| zec | *zȇc*, N mn *zȅčevi* | already so | *zečev* and the possessive adjective *zȅčev* (not in HJP) like *zȅčevi* |

*zec* has been long and falling since October 2026. Measured on Zvonko,
its *e* is 195 ms alone against 115 ms for a short *zȅc*, and about
155 ms in *Vidim zeca*; Apple's Croatian voice Lana has 140 and 110 ms. It
is not changed, and the tester is asked where they heard it short.
*katić* written small is `ISSUES.md` I-36. The round was Croatian alone;
Serbian and Bosnian have it since 23 December (`ISSUES.md` I-87). An old/new run of the front
end over every word of the golden corpus, `docs/laprdus.md`, the Croatian
changelog and the tests' strings changes exactly the forms above. Test:
`a_croatian_testers_accents_of_2026_12_08` in
`src/common/languages/tests.rs`.

**A Croatian tester's third list, 10 December 2026.**

Texts copied from social media with about 110 wrongly stressed words
marked, and a list of 32 more (`ISSUES.md` I-43), in the marks of 8
December: a mark before the syllable that must be stressed, a double one
where it must also be long, every case and tense of the word. HJP (looked
up on 10 December 2026) gives the tone and, where the tester's mark is
single, the length. It agrees with the tester on most words; where they
part, the tester's description is the specification:

| Word | HJP | The tester, and now |
|------|-----|---------------------|
| kriterij | *krìtērij* | *kritérij* in every case |
| stranka, gležanj, potrošnja, natjerati, raspravljati | short | long: *strȃnka*, *glȇžanj*, *potróšnja*, *nátjerati*, *ráspravljati* |
| nijedan | *nijèdan* | *nìjedan* in Croatian; Serbian and Bosnian keep *nijèdan* (HJP, Wiktionary's нијѐдан) |
| element | *elèment* | *èlement* (exact forms; *elementaran* is not touched) |
| varijanta, mjenjačnica | *varìjanta*, *mjènjāčnica* | *varijànta*, *mjenjàčnica* |
| muškarac, G pl | *mùškārācā* | *muškáraca* |
| udobnost, vjerodostojnost, ustaštvo | *ȕdobnōst*, *vjerodostójnōst*, *ȕstāštvo* | *udóbnōst*, *vjerodòstojnost*, *ustàštvo* |
| pročitati, the imperative | *pročìtajte* | *pròčitajte*; the present stays *pročìtām*, as HJP has it (the tester marked only the imperative; a question for them) |
| rekvizit | *rekvìzīt* | *rekvizít* |

How: exact paradigms and stems in Croatian's own part of
`hr/lexicon/entries.rs`; the verbs in `hr/lexicon/verbs.rs`, where `!`
makes the dictionaries' backward shift of the present hold in Croatian
too (govoriti *gòvorīm*, razgovarati, izgubiti, izgovoriti, odrediti,
pomaknuti, završiti, iznenaditi, razočarati, frustrirati), first-syllable
verbs (obaviti, poginuti, podsjetiti, nakupiti, suprotstaviti, natjerati,
raspravljati) and *namijeniti* with *na-* only (*nàmijenjen*); the locative
after a preposition for *gradu* and *miru* (*u grádu*, *u míru*; *grȃdu*,
*mȋru* elsewhere); *Severína* and *Séve* in the Croatian table of names.
The third person in *-i* of a verb whose Croatian present shifts is the
present, except at the head of a clause, where it is the imperative; *da*
and a *ne* that does not open the clause are a cue for the present: *Rat
zàvrši*, *da zàvrši*, *ali ne zàvrši*, but *Zavŕši!* and *Ne izgúbi nadu*.
A second command stays a command: after a conjunction in a clause that
opened with a word shaped like a command (*Otvori postavke i isključi
obavijesti*, *Pritisni tipku i uključi zvuk*), after *samo* or *slobodno*
opening the clause and after *molim vas* (*Samo isključi zvuk*, *Molim vas
proslijedi poruku*); *On samo ùključi*, *Ivan dođe i ùključi*, *Novi
korisnik dođe i ùključi* stay the present (pronouns, determiners and the
adjectives that most often open a sentence are no command; a name in *-i*
is taken for one, *Toni dođe i uključi*, and the verb after it is read as
before the round, like the command). The review of the round found that without these cues every
such verb in mid-clause had become the present, among them the `!` verbs
of earlier rounds (*uključiti*, *isključiti*, *podijeliti*, *proslijediti*,
*rasporediti*), which interface text uses as commands; the golden corpus
has no such sentence. `VerbCue` in `hr/stress.rs`, set by `process()` in
`hr/clause.rs`. Kept as they
were: the words of another kind spelled like a form of the list (the verb
*napraviti*, *stranci*, the adverb *jako*, *pustiti*, *razlikovati*, *usud*,
*zamjenik*, *karakterističan*, *elementaran*) and *pojedinaca*, which the
tester left unmarked. Twins the new entries take too, named in the
lexicon: *prava, pravo, pravu, pravom* of the adjective *prȃv* take the
noun's *právo*, as the noun wins for every such twin (both long, the tone
differs); *napada* is the noun's *nápada*, and the present *nàpadā* of
*napádati* (HJP *nàpadām*) after an object clitic, right before it or
before an adverb (*On me napada*, *On me stalno napada*; *Bojim se napada*
is the noun). *tragedija* and *svjetonazor* are exact paradigms: as stems
they had taken *tragedijski* and *svjetonazorski* but not *tragedijskog*
and *svjetonazorskih* (a stem reaches three letters further). All 153
marked words read as marked.

*nijedan* (`ISSUES.md` I-44, found on the way) had been read with the long
*ije* of a jat, "njédan", in every form and in the three languages: *ni-*
before *jedan* is no jat (`is_ije_diphthong()` of `hr/`, `sr/` and
`bs/phonemize.rs`; the jat words in *nij-*, *nijem*, *nijekati*, do not go
on with *-ed*), *nijednu* included. *HRT* in capitals is the broadcaster, spelled *ha-er-te*
(the tester's answer of 9 December; `ISSUES.md` I-45): a language may name
words that in capitals are spelled though they could be read
(`LanguageWords::is_acronym()`, asked first by `needs_spelling()` in
`text/frontend/tokenizer.rs`; Croatian names *hrt*), an exception to the
maintainer's rule that letter case does not change the reading, at the
tester's word; *hrt* and *Hrt* stay the greyhound. The tester's fourteen
technical words (`ISSUES.md` I-46: *iOS* AjOEs, *iPhone* Ajfon, *Windows*
Vindous, *PC* PiiSii ...) are entries of the bundled dictionary for every
language, whole words only. Measured on Zvonko, the doubled vowel of
*buust* sounds as one: the first *u* about 100 ms, the second 5 dB softer
for about 60 ms, with no dip between them.

Checked old against new: the front end over every word of the golden
corpus and of the word lists of the last rounds changes only these words
and their forms in Croatian (84 words, 45 lines), *nijedan* and *nijednom*
in Serbian and Bosnian; 45 of the corpus's 9,040 lines read differently in
Croatian, each by one of the words, and none in Serbian or Bosnian. Tests:
`a_croatian_testers_accents_of_2026_12_10` and
`nijedan_is_three_syllables_in_every_form` in
`src/common/languages/tests.rs`, `hrt_in_capitals_is_spelled_in_croatian`
in `src/common/text/frontend/tests.rs`,
`technical_words_of_the_bundled_dictionary_in_every_language` in
`tests/formant.rs`.

**Two more words of the same tester, 10 December 2026, afternoon.**

*lju``bimci* and *``narudžba* (`ISSUES.md` I-48), in the same marks:
*ljubímci* and *nárudžba*, long, in every form. Both had the default
accent, short and on the first syllable. HJP and Školski rječnik (looked
up the same day) agree on the place, the length and the rising tone
(*ljubímac*, G *ljubímca*, N pl *ljubímci*; *nárudžba*, G *nárudžbē*, G pl
*nárudžābā*, *nárūdžbā*, *nárudžbī*), but move the vocative and the
genitive plural of *ljubimac* to the first syllable (*ljȕbīmče*,
*ljùbīmācā*); the tester asks for every form, so those are *ljubímče* and
*ljubímaca*. The feminine *ljubìmica* and *narudžbènica*, also read on the
first syllable by the default, are as the two dictionaries have them.
Exact paradigms in Croatian's own part of `hr/lexicon/entries.rs`: a stem
*ljubim-* would have taken the verb's *ljȗbīm*, *ljȗbīmo*. Serbian and
Bosnian have them since 23 December (I-87). Test: `ljubimci_and_narudzba_are_long_in_every_form`
in `src/common/languages/tests.rs`. The maintainer confirmed *ljubìmica*,
short, the same evening.

**Pozornost, the maintainer, 10 December 2026, evening.**

*pozornost* on the second syllable, a long *o* (`ISSUES.md` I-49), in
Croatian, like the tester's two words before it. It had the default
accent, short and on the first syllable. HJP and Školski rječnik agree:
*pozórnōst*, G *pozórnosti*, I *pozórnošću* / *pozórnosti*, the rising
tone; HJP *nepozórnōst* the same. *pozornica*, the stage, also read on
the first syllable, is *pozórnica*, G pl *pozórnīcā* in both (Školski's
*pòzōrnica*, a woman of the rank *pozornik*, is rare and gives way). The
adjective stays on the first syllable, as both have it (HJP *pózōran*,
Školski *pòzōran*, definite *pòzōrnī*). Exact paradigms in Croatian's own
part of `hr/lexicon/entries.rs`; Serbian and Bosnian have it since 23 December
(I-87). Test: `pozornost_is_long_on_the_second_syllable` in `src/common/languages/tests.rs`.

**The tester's fourth list, and the words heard in the questions file,
11 December 2026.**

The Croatian tester's list of 11 December and the words they heard wrong
while Laprdus read them the questions of 10 December (answer 17)
(`ISSUES.md` I-51), in the same marks, every form. The tone is HJP's
(looked up on 11 December); where the tester asks for a long vowel HJP
has short, a short falling becomes long falling and a short rising long
rising, as with *strȃnka* before.

| Asked for | Was | Now (HJP) |
|-----------|-----|-----------|
| *zgroženi*, *grozno* long, first syllable | short | *zgrȏžen-* (HJP *zgrȍžen*), *grȏzno*, *grȏzan* in every form |
| *naslov*, *nasilje*, *tema* long, first | short | *náslov*, *násīlje*, *téma* |
| *povijest* long, first | *pȍvijēst* | *pȏvijēst* (*povijesni* stays *pȍvijesnī*) |
| *stvarno* long, first | short | *stvȃrno*, *stvȃran* in every form |
| *tuga* long, first | *túga*, the peak heard on *-ga* | *tȗga*, every form: a question back to the tester |
| *promatram*, *postavljati*, *postaviti* first syllable | *promàtrām*, *postàvljati* | *pròmātrām* (the infinitive, the participles and the 3rd plural keep *promátrati*, *promátrajū*), *pòstaviti*, *pòstavljati* and their forms (verbs in `hr/lexicon/verbs.rs`) |
| *elipsa*, *zaboravljaju* second | first | *elìpsa*; *zabòravljati* |
| *Kristijana*, *Kristijanovim* first | the female name *Kristijána* at a clause's head, the possessive on *-ja-* | *Krìstijan* and *Krìstijanov* in every form; the female name reads the same way now (a question back to the tester) |
| *pozoran*, *pozorno* long, first | short | *pózoran*, every form (HJP *pózōran*) |
| *pridjev*, *padež*, *popis*, *opis*, *primjer*, *naziv* long, first | short | *prídjev*, *pádež*, *pópis*, *ópis*, *prímjer*, *náziv* (HJP *pòpis*, *òpis* short) |
| *naglašeni*, *ugrađenom* first, short | on the second | *nàglašen-*, *ùgrađen-* (HJP's passive participles) |
| *dopuna*, *elementaran* first | on the second, on the *a* | *dȍpuna*, *ȅlementāran* |
| *oblici* second, long | first | *oblíci*, *oblícima*, *oblíke*, the plural only (the maintainer's decision; the singular stays *ȍblīk*) |
| *nijedanput* on *dan* | first | *nijedànpūt* |
| *množina* second | first | *množìna* |
| *stranci* first, long | short | *stránci* (*stránac*, G pl *strȃnācā*) |
| the case names first, *instrumental* third, *dativ* long | on the *i* or *a* | *gȅnitīv*, *ȁkuzatīv*, *lȍkatīv*, *vȍkatīv*, *nȍminatīv*, *dátīv*; *instrumental* already on the third (HJP *ȉnstrumentāl*: the tester decides) |
| *Severina* long | already *Severína* | unchanged, tested |

Exact paradigms in Croatian's own part of `hr/lexicon/entries.rs`; a
stem would also have taken derived words with accents of their own. Old
against new over 32,301 words of the corpus, the documents, the tests,
the testers' files and the tables of names: 121 Croatian readings move,
each a form of one of the words, and none in Serbian or Bosnian. Two
earlier tests asked for the old readings and now follow the tester:
*elementaran* (2026-11-26, the collected nouns) and, in the sixth listener
list of October, Zvonko's *pȍvijest* and *túga*. Test:
`a_croatian_testers_accents_of_2026_12_11` in
`src/common/languages/tests.rs`.

**Vremena and imena, by number, 11 December 2026.**

The same tester, answer 17 of 10 December (`ISSUES.md` I-52): *vremena*
as the plural (*kakva su vremena*) on the second syllable, as the
genitive singular (*imam li vremena*, *malo vremena*) on the first;
*imena* the same (*nečijeg imena*). Both had been on the first syllable
everywhere, short. HJP: *vrijéme*, G *vrȅmena*, N pl *vremèna*, G pl
*vreména*; *ȉme*, G *ȉmena*, N pl *imèna*, G pl *iména*. The lexicon has
the singular (*vrȅmena*, *vrȅmenu*, *vrȅmenom*, *ȉmena* ...) and
*vremènima*, *imènima*; `homographs()` in `hr/clause.rs` reads *vremena*
and *imena* as the plural where the clause shows it:

- a neuter plural modifier right before, or before *su* (*ova*, *stara*,
  *kakva su*, *recesijska*, *najznačajnija*); *ona*, also "she", only
  after a preposition (*u ona vremena*; *Ona vremena nema*);
- a preposition that takes the accusative right before (*na*, *u*, *uz*,
  *kroz*);
- *su* right after (*Vremena su teška*), but not after a word of quantity
  (*Puno vremena su proveli*);
- the genitive plural, long, after a modifier in *-ih* (*svih vremena*,
  *poznatih imena*), and for *imena* alone after a word of quantity (*pet
  imena*, *nekoliko imena*; *malo vremena* stays the singular).

A bare *su* before the word is no cue (*Imali su vremena* is the genitive
singular). Measured on hr500k (CLARIN.SI, hdl 11356/1183, CC BY-SA 4.0),
the clause of each of the 229 tokens read by the front end against the
corpus's tags: *vremena* is the genitive singular in 168 of 182 tokens,
*imena* in 25 of 47. All 193 genitives singular keep that reading, and 27
of the 36 plurals are found, 15 of 22 N/A and 12 of 14 G pl; the nine
missed are objects of verbs (*sadržavati imena kandidata*, *daje imena*),
which no local cue shows. Serbian and Bosnian have the rule since
23 December (I-87). Test: `vremena_and_imena_by_number` in `src/common/languages/tests.rs`.

**The adjective prȃvī before a noun, 11 December 2026.**

*prava*, *pravo*, *pravu*, *pravom* are forms of the noun *právo* and of
the adjective *prȃvī* (HJP: *istinski, izvoran*, with *prava stvar* among
its examples), the same length, another tone; Laprdus read the noun
everywhere. The Croatian tester's answer of 10 December (question 13,
`ISSUES.md` I-53): the adjective before a noun, *To je prava stvar*, *u
pravom trenutku*. `homographs()` in `hr/clause.rs` reads the adjective
where the next word, or the word after *je* (*Prava je šteta*), is a noun
it agrees with: *pravom* before *-u, -om, -em, -im, -oj* (not *s pravom*);
*pravu* before *-u* or a feminine i-stem (*pravu ljubav*); *pravo* before
a neuter noun in *-o* (not an adverb in *-no, -ko, -vo*) or in *-nje, -će,
-lje, -je* or one of ten neuters in *-e* (*vrijeme*, *ime*), not after an
adjective of law (*međunarodno pravo*, *autorsko pravo*); *prava* before
a feminine noun its ending (*-ija, -ica, -ina, -oba, -ota, -ća, -ada,
-ava, -iza, -ika*, not *-nika*) or a list shows, never before *manjina*,
*žena* and the genitives that follow the noun (*prava radnika*, *pravo
glasa*). A function word, a verb or the end of the clause after the form
leaves the noun, and so do a form of *imati* or *nemati* before it (*Imaš
pravo ovdje biti*: every such token of hr500k is the noun) and a noun that
governs its genitive (*zaštita prava osoba*, *ostvarivanje prava*: a
verbal noun in *-anje*, *-enje*, not a present such as *počinje*). Past
*je* only the nouns of the set phrases (*Prava je istina*, *šteta*,
*sramota*; *Pravo je čudo*, *pitanje*): a predicate there agrees with the
noun (*Pravo je ukinuto*, *Pravo je sveto*). The adjective's forms no noun or verb shares (*pravog*,
*pravoj*, *pravih* ...) are *prȃv-* in the lexicon; *pravi*, *prave*,
*pravim*, also forms of *praviti*, stay as they were (a question for the
tester). Measured on hr500k (320 tokens of the four forms, each clause
read by the front end): the corpus's tags are unreliable here
(*međunarodno pravo*, *pravo na rad* tagged as the adjective, *Prava je
istina* as the noun), so every token whose reading differs from its tag
was read: the rule finds about 72 of the 80 adjectives before a noun and
reads one noun of about 235 as the adjective (*posebnih prava riječ je
o*). Serbian and Bosnian have the rule since 23 December (I-87). Test:
`the_adjective_prav_before_a_noun` in `src/common/languages/tests.rs`.

**The technical words in their case forms, 11 December 2026.**

The Croatian tester's answer of 10 December (question 12, `ISSUES.md`
I-54): the case forms of the technical words too, *iPhonea* *Ajfona*, *na
iPhoneu*, *Windowsa*, *u Windowsima*, *na iPadu*. The entries of I-46 had
matched the whole word only, and a case form was read by the letters
(*iphonea*, *vindovsa*). Nine of them take the endings of Croatian and
Slovenian now, as *Messenger* does, the longer endings first, since the
whole-word check is made after the regex matches: *iPhone* (also written
without its *e*, *iPhona*), *iPad*, *iPod*, *Windows*, *TestFlight*,
*github* `(oma|ima|ih|ov|om|a|u|e|i)?`, *VoiceOver* the same and the *-ja*
endings of an English *-er* (*VoiceOverja*), *boost* `(om|a|u|e)?`, *play*
`(em|a|u)?`. A longer English word fails the boundary and is left alone
(*iPhones*, *playlist*, *player*, *boosted*), and so is *iPadOS*, which
its own entry reads. *mac* is left out (its endings would take *maca*,
*macu*), and *PC* and the systems in *-OS*, whose forms are written with
a hyphen (*PC-a*, *iOS-a*): there, as after every acronym (*USB-a* *u es be
a*), the ending is read as a word of its own, a question for the testers.
Croatian reads every new form on the first syllable already; Slovenian
moved the stress to the ending (*ajfóna*, *vindoúsih*), so `HAND_ENTRIES`
has the forms on the first syllable, as I-47 put the nominatives (*ájfon*,
*ájped*, *ájpod*, *gíthab*, *fláit*, *búust*, *víndous* with every
Slovenian ending; *óver* by *-ja* and without *-i* and *-e*, which are
forms of *overíti*, its genitive *Overja* only as the part of a word with
inner capitals (*VoisOverja*), because *overja* alone is the present of
*overjati* (*Notar overja podpis*); *VoiceOver* alone now has the full *e* of I-47's
English *-er* where it had a schwa). Test:
`technical_words_of_the_bundled_dictionary_in_every_language` in
`tests/formant.rs`.

**The words of October and of 26 November in Serbian and Bosnian, 23 December 2026.**

The accent audits of October and the Croatian tester's list of 26 November
(`ISSUES.md` I-3) were Croatian alone as well. The maintainer wants them in
Serbian and Bosnian too (I-88), some 490 entries. Where a section below says
that an accent is Croatian-only, it holds for the three languages since then.

- **The words** have the syllable, the length and the tone of the Croatian
  entry (*nísam*, *pȋvo*, *glȃs*, *zárez*, *náčin*, *instrumènt*, *pozícija*)
  and the length after the accent of HJP and Školski rječnik, looked up the
  same day (*budúćnōst*, *dȍgađāj*, *nȍgomēt*, *stanòvnīk*, G pl *vatrògāsācā*), so
  twenty is *dvádesēt* there too, where it was *dvȃdeset*.
- **The ekavian and Serbian spellings** have them too: *sávet*, *nȁmeštāj*,
  *ȍsećāj*, *veština*, *nȅžan nèžna*, *pòbednīk*, *svétloplāv*, *kòrišćēnje*,
  *èvropski* like *èuropski*.
- **The names of the months** are exact forms (*trȃvanj, svȋbanj, lȋpanj,
  rȗjan*), because a stem would also take *tráva* and *lipa*.
- **The verbs** *nàpraviti, pòmicati, spájati, dísati, òstavljati*, and
  *neprèkinuti* as the participle.
- **The names** *Dragojević*, *Dženana* and *Bare*.
- **The readings by the clause**, with the long ending of the genitive plural
  (*pet sátī*, *godinu dánā*, *mnogo stvárī*, *pet veštínā*) and with *posle,
  pre, tokom, usled, mesec, nedelju* among the cue words: *na rádu* and *prema
  rȃdu*, *na vlásti*, *u stánu*, *vlada se nȃda* and *náda*, *to me vesèlī*,
  *posle pȃda*.

Two readings came out of the comparison on SETimes.SR:

- **biće, biću** is in these two languages first of all the future of *biti*
  in one word, *bȉće* (all 49 tokens of the Serbian sentences; the 26 of the
  Croatian ones are the noun). The being, *bíće*, is read where the clause shows
  it: *ljudsko biće*, *kao biće*, *biće koje misli*, *u svom biću*. After *ovo*,
  *to* or *neko* it stays the future (*Ovo biće teško*). Since the three
  languages have one set of accents (26 December 2026) the rule holds in
  Croatian too, where the word is the noun, so it knows more of what no future
  stands next to: *je, nije* (*Čovjek je biće*, *Biće je nestalo*), *mora, može,
  ima, poput, čiji* after it, an adjective before it at the end of a clause or
  before a preposition (*predrago biće*, *slatko biće u svemiru*), and the word
  alone. 23 of the 26 Croatian tokens and all 49 Serbian ones are right.
- **ispuni, ispune** is the verb, *ìspuni*, unless the clause shows the filling,
  *ȉspuna* (*u zubnoj ispuni*, *dvije ispune*, *bez ispune*). The Croatian
  reading had been the noun after every word but the first (*da vlada ispuni
  uvjete*, *ako ne ispune obveze*); all 27 tokens of the two corpora are the
  verb. This holds in the three languages.

Found on the way (`ISSUES.md` I-89): Serbian's stem of *réka* "river" had also
taken *rekao, rekla, rekli*. They have the accents of Školski rječnik and HJP
now (*rȅkao, rèkla, rȅklo, rȅkli, rèkoh, rȅče, rȅknēm*), and so have *ìzrekao,
òdrekao, pòrekao, zàrekao, pròrekao, ùrekao, dòrekao* in the three languages,
which the rule for *-ao* had put on the second syllable. In Serbian *u réci*,
*prema réci* is the river and *rèci* the command.

Three more Serbian stems, those of *lep*, *beo* and *mleko*, took words that
only begin alike (I-90). They are forms now, and *lèptīr*, *bèležiti*, *bèleg*,
*lepòta*, *lȅpšī* and *mlèkār* have the short vowel of the dictionaries.
*lepéza* is the maintainer's mark and the dictionaries' accent. It, *leptìrica*,
*bìlježiti*, *bìlježēnje*, *ljepòta*, *mljekárstvo*, *mljèkārnica*, *bjelútak*,
*lepr̀šav* and *lepr̀šām* were on another syllable in the three languages.

Not taken over, because each language has its own or the maintainer wished it
for Croatian alone: *Beògrad*, *profèsor*, *procènt*, *dirèktor*, *Vojvòdina*,
*Ukrajína*, *Bela*; *višemjèsečnī*, a rule of the Serbian dictionary;
*tȗžan*, *pròčitan*; the short *nas*, *vas*, *mnom*; the compounds with
*tiflo-*; and the present and the participle that shift there as in every verb
(*òbavijēstīm*, *òbavijēšten*; *započnem* on its first syllable).

Old against new over 104,010 spellings and the 29,147 sentences of hr500k and
SETimes.SR: in Croatian 2 spellings (*vúče*, *zvúče*, now the verbs *vúčē* and
*zvúčē*, not the rare vocatives of *vuk* and *zvuk*) and 37 sentences, these two
and *ispuni*; in Serbian 1,571 and 12,809, in Bosnian 1,571 and 12,808. Known and as
in Croatian: *nada* far from its *se* (*kako se ta zemlja nada*) is read as the
noun. Tests: the tests of October and November, now in the three languages, and
`the_croatian_words_of_october_and_november_in_serbian_and_bosnian`.

**The tester's December lists in Serbian and Bosnian, 23 December 2026.**

The Croatian tester's lists of 8 to 17 December (`ISSUES.md` I-35, I-43, I-48,
I-49, I-51, I-52, I-53, I-57, I-58, I-76) were Croatian alone. The maintainer
wants them in Serbian and Bosnian too (I-87), so each of the two has:

- **the words**, some 500 entries, with the tester's syllable and length and
  the tone of the Croatian entry. The length after the accent, which Croatian
  leaves out, is that of HJP and Školski rječnik, looked up the same day
  (*prímjerak*, G *prímjērka*, G pl *prímjerākā*; *zvȗčnīk*). Where one cited
  form has a length and another has none (*razlùčiv*, *razlùčīvōst*), each form
  has its own;
- **the ekavian spellings** (*vȇrnīk*, *zȃmena*, *sávest*, *rȇčnīk*, *prímer*,
  *verodòstōjan*, *pevàčica*, *prídev*, *próveriti*, *vetròvit*, *podrazùmēvā*)
  and Serbian's form of the same word (*jevànđēlje*, *direktórijum*, *kròmpīr*
  beside *krùmpīr*, *kafàna*);
- **the verbs**, with the shift of the present that the dictionaries give and
  that both languages have in every verb: *nàstūpam*, *ràzmīšljam*, *pròtīvim*,
  *zadr̀žāvam*, *zàtvoren*, where the tester's Croatian keeps the syllable of
  the infinitive (*nastúpam*, *razmíšljam*, *protívim*, *zadržávam*,
  *zatvòren*);
- **the third person in -i** (`VerbCue` in `stress.rs`): *Rat zàvrši*, *da se
  òdrži*, *Neko ùključi svetlo* beside the commands *Zavŕši!*, *Odr̀ži govor*.
  Croatian does this for the verbs marked `!`, these two for every verb whose
  present shifts. It matters more here, where "da" and the present stand for
  the infinitive: until then every *-i* was the command;
- **the readings by the clause**, with the cue words of these languages (*ko,
  neko, gde, posle, pre, tokom, hiljadu, spisak, reč*): *bója* and *bòjī se*,
  *póziva* and *pòzīvā*, *vrȅmena* and *vremèna*, *prȃva stvar* and *ljudska
  práva*, *nȋz* and the preposition, *u grádu*, the long falling *Cȓna* of
  *Crna Gora*. One rule is theirs alone: *napada*, *pregleda*, *prekida* and
  *pristupa* after "da" or "ne" are the verb (*mora da prègledā*), unless the
  clause goes on to say that there was none (*da nápada nije bilo*);
- **the names** (*Mȃrko*, *Mȋrko*, *Tȏma*, *Káta*, *Márković*, *Severína* ...).
  *Divić* and *Kitić* need their capital there: *diviću*, *kitiću* are futures
  in their spelling.

*nijedan* stays *nijèdan* in both (the maintainer's answer of 10 December,
I-44); *nijedànput* is the tester's.

In Croatian four forms were wrong after those lists: the third person plural
keeps the accent of the infinitive (*smétajū*, *krížajū*, *pokušávajū*,
*zamíšljajū* in Školski rječnik), which an ending in the entry of the present
had taken over.

Old against new over 103,957 spellings and the 29,147 sentences of hr500k and
SETimes.SR (CLARIN.SI 11356/1792 and 11356/1843): in Croatian 3 spellings and
39 sentences move, the plurals above; in Serbian 2,014 and 11,215, in Bosnian
2,013 and 11,211, since the words are common ones. Every Serbian spelling that
moves is a form of the lists, of their verbs and names, or a compound of one.
In the Serbian sentences 142 verbs in *-i* moved from the command to the third
person; each was read, and each is one. Known and as in Croatian: *imena* as
the object of a verb (*Mi objavljujemo imena kandidata*) is read as the
genitive singular, and *prekida* after a subject that is a noun as the noun.
Tests: the tests of the lists, now in the three languages, and
`the_testers_lists_of_december_in_serbian_and_bosnian`.

**The accent queue and the test results, 26 December 2026.**

The seventh list of the queues (`ISSUES.md` I-200), 51 lines, and the words
corrected in the results of the listening test, in the three languages. The
syllable and its length are the maintainer's; the tone, the other forms and the
words formed from them are those of Školski rječnik and HJP.

| Kind | Readings |
|------|----------|
| Nouns | *brȏd broda, dóza, krùmpir, kúna, kúpac, mȏre mȏra, prólaz, prólaznik, rázred, sájam, zájam, ȗra, zvȗčnik, bolèsnik, cigarèta, desétak, mogúćnost, poduzéće, situácija, stotínjak, šétnja, prédsjednik prédsednik, instrùment, ùmetanje, rekvìzit, laboratórij* |
| Adjectives, adverbs | *bȍlestan, dnȇvno, lȗd, pròpisano, popìjena, vȃn, pòkriven* |
| Verbs | *dobívati dòbivam, naglašávati naglàšavam, izáđi, šétati šȇtam šȇćem, zagovárati zagòvaram, protíviti pròtivim, pauzírati paùziram, pròvjeriti pròveriti* |
| Names | *Čajkòvski* and *Valènsa* (Wałęsa) on the second syllable, *Dostojèvski* on the third, *Èrdoğan* and *Bràșov* on the first (the final stress of Romanian cannot stand in Croatian) |

Where a mark and the dictionaries differ, the mark is followed: *koríštenje* and
*ostávljanje* (HJP *kòrištēnje, òstavljānje*), *stùpac* and *člànak*, short in that
form alone (*stúpcem, článku*); *jùnāk* and *nìvō* keep the length after the accent.

By the clause: *kupi* is short for collecting (*Kupi prnje!, Kupi svoje krpe*) and
long for buying (*Kupi cigarete, Tata, kupi mi auto*), which is the default; *upita*
and *pojave* are the verbs behind a subject (*Učitelj ùpita đaka, Pojave se greške*).
Tests: `the_accent_queue_and_the_test_results_of_2026_12_26` and
`readings_by_context_of_the_accent_queue_of_2026_12_26` in
`src/common/languages/tests.rs`.

**The test results, 27 December 2026.**

The words the maintainer corrected in the results of the next listening test
(`ISSUES.md` I-200), in the three languages. Four of them were in no list, so
they had the short first syllable of every word the voices do not know.

| Word | Reading | Dictionaries |
|------|---------|--------------|
| proizvod | *pròizvod, pròizvoda, pròizvodi, pròizvodima*; the verb stays *proìzvodi, proìzvode* | HJP, Školski rječnik *proìzvod*: the mark is followed |
| zagovornik | *zàgovornik, zàgovornika, zàgovornici, zàgovornica, zàgovornički* | Školski *zàgovornīk* (HJP *zagovòrnīk*, the reading of the day before) |
| uvjet | *úvjet, úvjeta, úvjeti*; *úvjetan, úvjetno, úvjetovati, predúvjet*, but *bȅzuvjetan* | HJP *úvjet* (Školski *ùvjet*) |
| ključ | *kljȗč, kljúča, kljúčevi*; *kljȕčan, kljȕčni, kljùčić, kljùčar* | both; *ključan* as Školski has it (HJP *kljȗčan*) |
| stol | *stȏl, stòla, stòlovi*, G pl *stȍlova*; *stȏlni, stȏlnjak, stòlac, stólca* | both |
| tableta | *tablèta, tablète*, G pl *tabléta* behind a number (*pet tableta*), and *pet cigaréta* with it; the device *tàblet* has the same syllable in the forms it shares with the pill | both for the pill; the device is in neither |

*kartica* was marked short, which it is (*kàrtica*): its *a* lasts 100 ms at
the normal rate, a long one 141. The *r* before a consonant adds some 50 ms of
sound like a vowel's, which is the likely reason why it was heard as long; left
as it is, which the maintainer confirmed later that day, with *partija, verzija,
marka, morski*.

*košarica* was the one word marked in the results after these (the rest is
confirmed): *kòšarica* in every case, not *košàrica*, as in Školski rječnik and
HJP. From the same sources *kòšara* (G pl *kȍšara* behind a number or *mnogo*),
*kòšarka, košàrkaški, košarkàšica*, and HJP's *košàrački, košaráštvo*;
*košàrkaš, košarkáša* was right already.

*proizvodi* and *proizvode* are the noun's or the verb's by the clause
(`they_produce()` in `clause.rs`): *Naši proizvodi, Proizvodi su skupi, Kupujem
proizvode*, but *Tvrtka proizvodi hranu, Proizvodi se u Kini, krave koje
proizvode mlijeko*. Of the 74 in hr500k and SETimes.SR 72 are read as what they
are (one of the corpus's own tags is wrong). Of the 120,000 commonest spellings
of hrLex and srLex 105 moved, all of these words, the same in the three
languages. Test: `the_test_results_of_2026_12_27` in
`src/common/languages/tests.rs`.

The 400 commonest nouns and adjectives of hr500k were then compared with
Školski rječnik: of the 371 with one entry 20 have another syllable in some form
and 34 another length. Some of these are marks of the maintainer or a tester; 28
are in no list (*broj, član, dom, gost, klub, banka, kriza, vrsta, promet,
republika, demokratski*). Nothing was changed for them.

**The accent queue, 25 December 2026.**

The sixth list of the queues (`ISSUES.md` I-171): 162 Croatian lines, which
hold in Serbian and Bosnian too, with their unstressed lengths and the ekavian
spellings. The syllable is the maintainer's mark; the tone, the other forms
and, where the mark has a single vowel, the length are those of HJP and Školski
rječnik, looked up the same day, and Školski decides where they disagree.

| Kind | Readings |
|------|----------|
| Nouns in -a | *tórba, olimpijáda, báka, súdnica, kafàna, škȏla, milijárda, diplóma, infrastruktúra, struktúra, konzumácija, investícija, institúcija, distribúcija, klȏmpa, hipotéza, zíma, zóna, građevína, epizóda, Jugoslávija, kóka, kćérka, òdrasli* |
| Masculine nouns | *trȃg trágu, sȗd súda, prevàrant, názivnik, bosánac bosánaca, srȃm, finále finála, nìvo nivòa, žìri žirìja, tàlent, bùdžet budžèta, kònzum, rȃst, vlȃs, vrábac, svrȃb, svrábac, slánac, incidènt incidènata, tȍplomjer, rȏd, statút, tȋm, eksperimènt, neandertálac, sèlektor, jugoslàven jugoslavéni, šȗm, zvȗčnik, pȗž, mȗž* |
| Other nouns | *obítelj, stáblo, rasúlo, mȋsao, ljȗdi, kćȇr kćȋ kćȅri, šíšanje, inteligéncija* |
| Adjectives | *obíteljski, ùčinjen, zàtvoren, infrastrùkturan, strùkturan, talentíran, bȋvši, prȅpun, pódzeman, nàpušten* |
| Verbs | *učìniti ùčinim, načìniti nàčinim, vrȋsnem, ošíšati òšišam, spásiti, štédjeti, investírati, konzumírati konzùmiram, rȃsti rástem, òdrasti odrástem, napústiti nàpustim, napúštati nàpuštam, propústiti, zaòbići zaobíđi, príđi, òbići obíđi, žívjeti, ožívjeti, zažívjeti, prežívjeti, kontròlisati, kontrolírati, provláčiti pròvlačim* |
| Pronouns, names | *sȃm sáma, tíme, njíme, Mújo* (*Múja, Múji*), *Fáta, Dávid, Lúka* |

Where the mark and the dictionaries differ, the mark is followed: the long
vowel of *napústiti, propústiti, milijárda, statút, inteligéncija, Jugoslávija*
and *Dávid*, the syllable of *incidènt* and *eksperimènt*, the genitive
*bosánaca*, and *Lúka* (HJP *Lȗka*). *građevína* is HJP's word for building
trade; the building is *gràđevina* there. *Fata* is in none of them. Four
earlier decisions change with it: *stáblo* (Školski and the engine *stàblo*,
HJP *stáblo*), *nivòa* (a tester's *nìvoa*, I-76), *zàtvoreno* (*zatvòreno*,
I-76) and the long *vȃs* after a preposition, as *nȃs* had already.

The words formed from them follow the dictionaries as always: *školàrina,
milijàrder, spàsilac, spasònosan, srȁmotan, posrámiti, diplòmat,
štedìonica, invèstitor, institúcijski, òdraslost, pòrasti, nàrasti, stȁtutaran,
mìsaon, ȅpizodan, šȕmar, prèpuniti* and others. *zvúčna*, the bare feminine,
stays beside *zvȗčni*.

The readings by the clause are `readings_of_the_queue_of_2026_12_25()` in
`clause.rs` of each language, one text in the three copies but for `LENGTHS`.
The first of each pair is what the word is where nothing speaks for the second:

- *sam*: the auxiliary, and *sȃm*, alone or himself: at the head of a sentence
  (*Sam ću otići*), after *i*, *on*, a preposition, another auxiliary or a
  clitic the auxiliary goes before (*Bio je sam, Popravio ga je sam*), after
  what one does alone (*Živim sam, Želim da budem sam, Volim biti sam*) and as
  the second *sam* (*Danas sam sam, Sve sam napravio sam*; but *I sam sam to
  vidio* has the first). *Zadovoljan sam sobom, Danas sam sebi kupila cipele,
  Kraj mora sam proveo djetinjstvo* keep the auxiliary.
- *te*: the conjunction and the pronoun, and *tȇ*, those: after a preposition
  (*iz te zemlje*), at the head (*Te večeri*), after *i*, *sve*, and after a
  verb whose object cannot be "you" (*Ne poznajem te ljude, Zatvori te prozore,
  Vidiš li te ljude?*). *Gdje te boli?, Bole li te noge?, Volim te ljubavi* have
  the pronoun, *kruh te jabuke* the conjunction.
- *kod*: the preposition, and *kȏd* at the end of a clause, before a word that
  is no genitive (*Kod je nestabilan, Kod prihvaćen*) and after the kinds of
  codes (*programski kod stranice*, *QR kod ulaza*); but *kod mora, kod te žene,
  kod pada temperature, u bar kod plaže*.
- *misli*: *mȉslī*, and the noun *mȋsli*, G plural *míslī*, after what a thought
  is said to be (*crne misli, mojih misli*) and beside *su* and *lutaju*. A
  quantity alone is an adverb: *Ona previše misli*.
- *vode*: *vòdē*, and *vȍdē* of *voditi* after who leads (*koji vode, neka me
  vode*), before what is led (*vode ljubav, vode računa, vode psa*) and of roads
  (*Svi putovi vode u Rim*); *Daj mi vode, Bojim se vode, Kod nas vode nema* are
  water.
- *voda, nogu*: the genitives plural *vódā, nógū* after a word in *-ih*, a number
  or what governs them (*podzemnih voda, miris nogu*); *Slomio je ruku i nogu* is
  one leg. *šuma*: see "luka, šuma and kod" below.
- *živa*: alive, and *žȉva*, mercury, with a thermometer, beside another metal
  and in its own phrases (*milimetara žive, trovanje živom*).
- *rasulo, rasula*: the noun *rasúlo*, and *rȁsulo* with its *se* (*Rasulo se
  lišće*; but *Dogodilo se rasulo*).
- *odrasti*: *òdrasti*, and the command *odrásti* (*Daj odrasti već jednom*).
  *uštedi* is the command at the head of a sentence and in *Kupi i uštedi*.
- *samo po sebi, samo od sebe* have *sámo*; *Tim, Vlasi, Baku* inside a
  sentence are names; *koka-kola* and *fata morgana* keep the short vowel.

They were tried on hr500k and SETimes.SR (29,147 sentences; every changed
reading was read, and *te*, *sam* and *kod* compared with the tags: no wrong *te*
or *kod*, six wrong *sam* of 1,249, most of them mistakes of the text or its
tags), against some 1,800 readings an independent review wrote for them, whose
regressions were most of what the lists above exclude, and then on Tatoeba's
Croatian, Serbian and Bosnian sentences (8,826 with one of the words), which no
rule was written after: none that was right before is wrong now.

Not told apart: *Sve su te slike* and most of *noun te noun* (*autor i vlasnik
te kuće*), which stay the conjunction.

Tests: `the_accent_queue_of_2026_12_25` and
`readings_by_context_of_the_accent_queue_of_2026_12_25`
(`src/common/languages/tests.rs`).

**luka, šuma and kod, 25 December 2026** (`ISSUES.md` I-172). The maintainer's
rules after hearing the queue above; they turn the default of *luka* round.

- **luka is long in every case**, the harbour and the name (*lúka, lȗku, lúkom,
  Lúki*), and so are the bow and the arch *lȗk* (*luk i strijela, u širokom luku*).
  Only the onion *lȕk* is short, so `onion()` in `clause.rs` looks for what shows
  it: a masculine adjective, since the harbour is feminine (*crvenog luka, bijelom
  luku, s bijelim lukom*), a preposition after which the harbour has another case
  (*po luku*), a measure (*glavicu luka*), *bez, od, s*, and food in the clause. A
  word of ships and travel speaks for the harbour (*otok s lukom*), but not where
  the food stands right beside it (*U avionu su nam dali sendvič bez luka*).
- **šuma is short** but for its genitive plural *šȗmā* (*lijepih šuma, zaštita
  šuma*: the queue, HJP and Školski), which the maintainer confirmed. **The noise
  *šȗm* is long in every case**, *šúmovi* included (HJP; Školski *šȕmovi*). After
  a quantity or a noun that governs a genitive *šuma* can only be one of the two
  long ones (*malo šuma, nema više šuma, poništavanjem šuma*). *o šumu* is the
  noise, since the forest is *o šumi*; *jakim šumom* too, but not after a verb in
  *-im* (*trčim šumom*).
- **The verb *šúmiti* is long** (HJP, Školski; *zašúmjeti, šúmēćī*): *Voda šumi*.
  *šumi* is the forest after a preposition, an adjective in *-oj*, *se* (*u
  mračnoj mi se šumi*) and a verb of the dative, and in a list (*livadama, šumi*).
  *šume* is the forests, and the verb beside what makes the sound (*valovi šume*).
- **kod is long after *bar, QR, PIN, PUK, OTP*** (*bar kod proizvoda, PUK kod
  kartice*) and where no preposition can stand (*Kod mi ne radi, Pošalji kod čim
  stigneš, Taj kod više ne vrijedi*). *bar kod mene, bar kod roditelja, u bar kod
  plaže* have the preposition. *bȁrkōd* in one word is in neither dictionary.
- Beside them, after the dictionaries: *šȗman, šumárak, šȕmor, šumòriti šùmorī*.

Half of the test's sentences were written before the rules. An independent
review then wrote 643 more without seeing them: 94 % of its first 359 words were
right, and its faults (*Luki* at the head of a sentence, *poništavanjem šuma,
jakim šumom*) are mended. Of 131 sentences written against the mended rules 128
were right. In hr500k, SETimes.SR and Tatoeba (89,643 sentences) twelve readings
changed, all rightly; in 124,792 words only those of these families.

Not told apart: *Luku dodajte žlicu šećera* (as the name), *planina, rijeka i
šuma* as genitives, *Pošalji kod Ani*, and *Šumi, šumi* repeated.

At the end of a clause *kod* and *sam* lean on nothing and are no clitics any more,
so the reading gives them a noun's strength itself (*PIN kod* was 25 ms short).

Tests: `luka_suma_and_kod_are_told_apart` (`src/common/languages/tests.rs`),
`a_code_at_the_end_of_a_sentence_is_as_strong_as_any_noun` (`tests/formant.rs`).

**The accent queue, 30 December 2026** (I-335). *mèlodija, prèskoči, pȍseban, njȇžan,
mijáukati* and their families, *Hòrvat* in every case but the vocative, *slȏvā* and *nȗlā* behind a
word of quantity (*broj slova*, *deset nula*) and short elsewhere (*do zadnjeg slova*), *preskoči*
the command by default as *uključi* is, and *Wikipédija, enciklopédija* from the listening test. The
forms are in `tests/accents/confirmed.txt`, `letters_and_zeros()` and `zeros()` in `clause.rs`.

**The second accent queue of that day** (I-339). *ȁli* (HJP, Školski rječnik; the generated table had
a long *a* from the name *Ali*, which keeps it), *krȁtko* and *krȁći* beside *krátak, krátka*, *pȏl*
(*Južni i sjeverni pȏl, dvȃ i pȏl metra*). *pola* is *pȍla*, half, and *póla* of the pole behind *oba*
and an adjective of a pole in the genitive (`half_or_pole()`). *te* is *tȇ*, those, in more places
(`those_of_them()`): of the 209 in hr500k 2.0 that the tags call the demonstrative 129 are read so,
88 before; 1 of the 1,031 conjunctions and none of the 113 pronouns is. *Ctrl* is *kontról* (I-337),
the written word *control* kept *kȍntrol*.

**The answers to its listening test** (I-341), against the dictionaries where the maintainer says so:
*jȗžnī* in every form, *jȗžnjāk, jȗžina* and *júžnijī* (HJP and Školski rječnik *jȕžnī, jȕžnjāk,
jȕžina*; only *jȕg* and *Jugoslávija* are short, and *južnoslàvenski, južnoàfrički, južnokòrejski* have
their accent on the second part, as in HJP), *kràtak, kràtka, kràtki, prekràtka* with a short *a*
(HJP *kràtak, kràtkī*; Školski rječnik *krátak, kràtkī*) beside *krȁtko, krȁći*, and *control* is *kontról* in every
form, the native word: the English table's *contról* is passed over (`is_control` in `clause.rs`).

**The third accent queue, 23 December 2026.**

The fourth list of the queues (`ISSUES.md` I-86): 55 Croatian lines, which hold
in Serbian and Bosnian too: a Croatian accent goes into both unless it is
written for one language alone (the maintainer's rule of the same day, in
`AGENTS.md`). They have the unstressed length, which Croatian leaves out, and
the ekavian spellings (*svèdok, vȇsnīk, svedočànstvo, svèdočēnje*). Every form of a named word changes with it. The syllable is the
maintainer's mark; the tone, the other forms and, where the mark has a single
vowel, the length are those of HJP, Školski rječnik and Wiktionary, looked up
the same day.

| Kind | Readings |
|------|----------|
| Nouns in -a | *budàla* (*bȕdalo*), *distànca, intíma, lùdara, žèna žènu žȅno, náučnica, vukojèbina, fantázija, osuđènica, máfija, mafijàšica, pirotèhnika, Bȅograđanka* |
| Masculine nouns | *blȗdnik, nȍvinar, mȇdij, laboratórij, brȃk, náučnik, Jugoslòven Jugoslovéna, zátvor, osuđènik osuđeníka, mafijáš, tígar tígrovi, sȋn sȋna, lȋst, ùpit, kȃt, svjèdok svjedòka, Bȅograđanin* |
| Neuter nouns | *blȗdničenje, proročànstvo proròčanstava, krílo, sredstáva* |
| Adjectives, an adverb | *pròpao, stálan stȃlni, stȃlno, brȃčni, mráčan mrȃčni, dòpušten* |
| Verbs | *svíđati svȋđam, víđati vȋđam, priupítati priùpitam, proùzročiti, blȗdničiti; nȃjte* |

*tvornica*, *žena*, *vijest* and *vijesti* were read as marked already. The
plurals *brakovi*, *katovi*, *listovi*, *sinovi* stay short, as in the
dictionaries. *Jugoslaven* follows *Jugosloven* (HJP *Jugoslàvēn*,
*Jugoslavéna*), and *sretstava*, as the queue also spells it, *sredstava*.

Where the mark and the dictionaries differ, the mark is followed (the
maintainer's decision): *kȃt* (they have *kȁt*), *tígar* (HJP *tìgar*, Školski
*tȉgar*), *máfija* (*màfija*; Wiktionary has the long one), *náučnik*,
*náučnica* (*nàučnīk*), *fantázija* (*fàntāzija*), *mafijáš* (*mafìjāš*) and
*distànca* (HJP *dìstanca*; the short *a* is the maintainer's answer).
*laboratórij* is on the syllable of HJP's second form, *laboratȏrij*.
*proročànstvo* and *proùzročiti* are Školski's; HJP has both long. *najte* is
in no dictionary.

The maintainer then named eight related words, whose marks agree with the
dictionaries: *ȉntiman, mȇdijski, jugoslòvenski* (and the Croatian
*jugoslàvenski*), *pirotèhničar* (the accent stays in every case: HJP G *-a*,
as *tèhničār*), *zátvorski, zatvorènik zatvoreníka, blȗdnica* (Školski; HJP
*blúdnica*) and *dòpustim* beside *dopùstiti*. The present and the command of
*dopustiti* are told apart in `clause.rs`: *Dopùstite da pomognem*, *Dopùstimo
im*, but *ako mi dòpustite* (`allows()`), *ako dòpustimo*.

The words formed from all of these follow HJP and Školski rječnik (the
maintainer's rule of the same day, in `AGENTS.md`); some 215 were looked up and
these differed:

| Kind | Readings |
|------|----------|
| Women, people | *jugoslòvenka* and *intímnost* as marked (the second is HJP's too), *jugoslàvenka, zatvorènica, pirotèhničarka, labòrantica, tvórničar, tvórničarka, mrȃčnjak, vjȇsnik* |
| Things | *blȗd, brakolómstvo, budaláština, jednòkatnica, višèkatnica, krílce, lȋšće, lístak, mafijáštvo, mráčnost, novinárstvo, stálež, stálnost, svjedočànstvo, svjèdočenje, jugoslavénstvo* |
| Adjectives | *blȗdan, brakorázvodni, budàlast, bȅograđanski, krȋlni, mafìjaški, nedopùstiv, proročànski, sȋnovski, ùpitan* |
| Verbs | *dopúštati dòpuštam dopúštaju, mráčiti mrȃčim, pomráčiti pòmračim, zamráčiti, osúditi òsudim, ustáliti ùstalim, pròpadati, pròricati, ùzrokovati ùzrokujem, proùzrokovati* |

*laboratórijski* and *náučnički* follow the marks of their nouns (the
dictionaries have *laboràtōrījskī*, *nàučničkī*), and *tígrov* that of *tígar*.
Školski decides where the two disagree: *svjedočànstvo* (HJP *svjedočánstvo*),
*pròricati* (*prorícati*), *ùzrokovati* (*úzrokovati*), *multìmedija*
(*mùltimedija*). *naučni* was read as in the dictionaries already. Three words
neither has are as the maintainer marked them: *uzròčiti* (*ùzročim*),
*zatvorenìštvo*, *fantázijski*. *krilaš* stays.

Serbian and Bosnian also took over what Croatian had from earlier lists of
these families: *mrȃk, tvórnica, tvórnički, žȇnka, lȉstopād*, and the metres and
grams of I-81 below. A present in *-i* of these verbs (*Virus ùzroči bolest*,
*Ona zàmrači sobu*) is told from the command by `commanded()` there; Croatian
does it for every such verb (`VerbCue`).

The readings by the clause are `readings_of_the_third_queue_of_2026_12_23()` in
`clause.rs` of each language, one text in the three copies but for `LENGTHS`:

- *upita*: the verb *upíta* unless the clause shows the noun, since any name
  or noun can be who asks (*Ana upita*, *Vozač upita kamo idemo*). The noun
  *ùpita* follows a number, a quantity, a preposition of the genitive, a
  modifier (*brojnih upita*) or what an inquiry has (*broj upita*, *slanje
  upita*), or stands beside how many there are (*Danas upita nema*, *Upita smo
  primili mnogo*; but *Upita ima li kruha*).
- *krila*, *krilo*: the wings *kríla*, *krílo*, and *krȉla*, *krȉlo* of *kriti*
  with an auxiliary or *se* that no other verb has (*Zašto je majka krila
  istinu*, *Dugo se krila*, *Sunce se krilo iza oblaka*; but *Dobio je krila*,
  *Šire se krila*, *Vrh krila je oštećen*), and before what is hid (*krila
  suze*). `NO_PARTICIPLE` has the words that only end like a participle.
- *zatvori*, *zatvore*: the verb as before, and the prisons *zátvori*,
  *zátvore* beside what is said of several, after a word that agrees, after *u*
  or what is built, and beside another place of the kind (*Zatvori su puni*,
  *hrvatski zatvori*, *u zatvore*, *logori i zatvori*).
- *lista*, *listu*, *listom*: the list *lȉsta*, and the sheet or the newspaper
  *lȋsta*, *lístu*, *lȋstom* where the grammar shows it (*Večernjeg lista*,
  *iz lista*, *na dnu lista*, *dva lista*, *u Jutarnjem listu*, *na listu
  papira*, *s Jutarnjim listom*).
- *Kata* at the head of a clause is the name, *Káta*; *osuđenici* and
  *zatvorenici* after a word in *-oj*, after *o*, *prema* and beside *je* are
  the woman's dative, *osuđènici*, *zatvorènici*. *sinu* and *sine* of *sinuti* are short (*Tada mu sinu ideja*).
- *bráku*, *kátu* after *u*, *na*, *o*, *po*, *pri*; the genitives plural
  *žénā*, *budálā*, *svjedókā* after a number, a quantity, a group (*većina
  žena*, *udruga žena*) or a word in *-ih*, the first two also after *bez*,
  *od*, *kod* and the like, the last after *zaštita*.

Not told apart: *Na meniju je krila* and *Ovo je krila* (read as hid), *Zatvori
za žene* and *Zatvori kao škole kriminala* (as the verb), *Urednik lista
papire* (as the newspaper), *bez svjedoka* (as one witness), *U pet žena
ide na posao* (as five women).

Tests: `the_third_accent_queue_of_2026_12_23` and
`readings_by_context_of_the_third_accent_queue_of_2026_12_23`
(`src/common/languages/tests.rs`).

**The second accent queue, 23 December 2026.**

The third list of the queues (`ISSUES.md` I-85): 113 Croatian lines, which are
to hold in Serbian and Bosnian too ("Same as Croatian."). Every form of a named
word changes with it (the maintainer's decision), with its ekavian and other
spellings (*sused*, *zavesa*, *poslednji*, *neverovatan*). The syllable is the
maintainer's mark. The tone, the other forms and, where the mark has a single
vowel, the length are those of Hrvatski jezični portal (HJP),
[Školski rječnik](https://rjecnik.hr), Hrvatski mrežni rječnik and Wiktionary,
looked up the same day. Croatian leaves out the unstressed length; Serbian and
Bosnian have it.

| Kind | Readings |
|------|----------|
| Nouns in -a | *aréna, vóžnja, siròtinja, nóta, hrána, knédla, zȃvjesa, kulìsa, kolègica, koléga, dijàspora, kasèta, kazèta, náslovnica, sȇrija, avénija, emócija, námjernica, námirnica, orànica, zȃbava, kolùmna, turnéja, magnézija, dijagnóza, zȃliha, Hrvàtica, gostióna, kupòvina, zȁhvala* |
| Masculine nouns | *nápor, názor* (and *Názorova*), *dátum, súsjed; siròmah siromáha siromási; pr̀vak prváka prváci; bùtik butíka butíci; arsènal arsenála; genèral generála; kòstim kostíma; pìjun pijúna; bȏd bódovi; počétak počétaka; šampánjac; mlàdenac mlàdenci; ugòstitelj; debìtant debitànata* |
| Other nouns | *čȃst čȃsti částima, strȃst; požrtvóvnost, kreatívnost; obrazovánje, pȃmćenje; dȏba; léđa; pȏst* |
| Adjectives, pronouns, adverbs | *nevjeròjatan, bȋvši, iskljùčiv, pósljednji, bezòbrazan, nárednī, dóslovan, prestrášan, nȅzaobilazan, ukràden, òtvoren; njȇn, mȏj mòja mòjem; nȉkoliko, nȅkoliko*; *skȗpo* and those forms of *skup* that are not the noun's or the verb's |
| Verbs | *zàpjevati; sánjati sȃnjam; vòziti vȍzim*, the command *vòzi; trȇsti trésem; isúšiti; objašnjávati objàšnjavam; predlágati prèdlažem; pròvesti pròveo pròvela; napísala; renovírana; prilagođávamo; bíla bȋlo bȋli bȋle* |
| Names | *Mercédes, Šenkòvski, Lùkač, Lȋdl, Dȁmir, Danijéla, Matèja, Matèa, Pètko, Néda, Sára, Jȃn, Jána* |

Where the mark and the dictionaries differ, the mark is followed: *pósljednji*
(they have *pòsljednjī*), *počétaka* (*pòčētākā*), *Danijéla* (HJP *Dànijela*,
and *Daniéla*), *vóžnja* (*vòžnja*), *butíci* (HJP *bùtik* or *butȉk*, with a short *i*),
*prilagođávamo* (HJP *prilagòđāvāmo*), and in Croatian *nȅzaobilazan*
(*nezaobìlazan*; Rečnik Matice srpske has the first syllable). *arseNaal* follows the dictionaries,
*arsènal arsenála*, and *Pètko* has a short *e* (the maintainer's answers).
*Matèja*, *Matèa*, *Šenkòvski*, *Lȋdl* and *prestrášan* are in none of them.
*obrazovánje* is HJP's; Školski has *òbrazovānje*. The readings *òbrazovanje*,
*Dànijela*, *nezaobìlazan*, *provèla* and *otvòren* of earlier lists are gone.
*òtvoreno* is on the first syllable in Croatian too (the maintainer, over the
tester's *otvòreno* of I-76). Words the list does not name stay: *zatvòreno*,
*strašan*, *naporan*, *njezin*, *tvoj*, *ugostiteljski*, *vjerojatan*,
*susjedni*.

The readings by the clause are `readings_of_the_queue_of_2026_12_23()` in
`clause.rs` of each language:

- *Sȁnja* the name, *sȃnja* the verb. The name has a capital; at the head of
  the clause it is the verb where what one dreams follows (*Sanja o sreći*,
  *Sanja da leti*, *Sanja lijepe snove*), in capitals also after a subject
  (*HRVATSKA SANJA FINALE*).
- *pȏst* the fast, *pȍst* on the web (the maintainer's decision: long, but
  short for a web post). It is short where the sentence has a word of social
  networks (*Objavi post*) or, just before it, what is done with one (*Izbriši
  post*, *Odgovori na post*); before *o* (*Post o zdravlju*); and, with no sign
  of the fast (*korizmeni*, *strogi*, *traje*, *zdrav*, *drži*), after *moj*,
  *novi*, *super*, *Trumpov*, before a name, and with *uklonjen*, *dostupan* and
  the like. It is short before a hyphen (*post-uvozni*), in *post festum* and
  in a newspaper's name too. *Post* alone is the fast.
- *čȃsti* the noun, *čȁsti* the verb after who treats or whom, or before whom
  or what (*Tko danas časti?*, *Šef nas časti*, *Časti kavu*).
- *zȃbavi*, *zȃbave* the noun, *zȁbavi*, *zȁbave* the verb beside its object
  (*Zabavi se*, *Zabavi djecu*, *Neka se djeca zabave*). The *se* of another
  verb is no sign of it (*Pridruži se zabavi*).
- *kostíma* of the costume, *kòstima* of the bones after *u*, *na*, *po* and
  the like, after an adjective of their case, beside another part of the body,
  or with what is good or bad for them (*Kostima treba kalcij*).
- *Pètka*, *Pètku* of the name inside the clause with a capital; *pétka* the
  day, also beside another day with a capital, and the saint (*Sveta Petka*).
- *Danijéla*, *Matèja* the women, *Dànijela*, *Màteja* the genitive and the
  accusative of *Dànijel* and *Màtej* (the maintainer's rule of 23 December).
  The woman's own are *Danijele* and *Danijelu*, so the man is read where the
  clause has that case: after a preposition (*Zaljubila sam se u Danijela*), an
  adjective or a noun in it (*moga brata Danijela*), after a verb whose subject
  is another by its form or stands before it (*Volim Danijela*, *Upoznao sam
  Danijela*, *Ana voli Danijela*, but *Zove Danijela* and *Volim te Danijela*),
  with *nema* and *nije bilo*, and before a surname in the same case (*fotografa
  Mateja Grgića*). *Danijelu*, *Mateju* are the man's after *o*, *po*, *hvala*,
  *odgovori* and the like.

Read wrongly still, as nothing near the word tells: the man's dative after its
object (*Dao sam loptu Mateju*) and with *s* (*s Danijelom*), a full name whose
surname does not end in *-ića* with no sign before it (*Danijela Barenboima*),
a name before *časti* at the head of a clause (*Marko časti*), *Petka* of the
name at the head of a clause, and *Vozi se vlakom*, *Vozi taksi*, which have
the tone of the command. *Nazvala je Danijela*, she called or he was called, is
read as the woman.

Tests: `the_second_accent_queue_of_2026_12_23` and
`readings_by_context_of_the_second_accent_queue_of_2026_12_23`
(`src/common/languages/tests.rs`).

**The accent queue, 23 December 2026.**

Eight Croatian units of length and mass (`ISSUES.md` I-81), each marked on
its first syllable in one form, *metara* to *miligrama*. Every case of them
has it now (the maintainer's decision), with the tones of
[Školski rječnik](https://rjecnik.hr), of Hrvatski mrežni rječnik (which prints
the whole paradigm of *kȉlometar*, *kȉlogram*, *dèkagram*) and, for
*dèkametar* and *mìligram*, which Školski rječnik lacks, of Wiktionary, looked up
the same day: *mȅtar, kȉlometar, kȉlogram* falling, *mìlimetar, dècimetar,
dèkametar, dèkagram, mìligram* rising. The unstressed length of the genitive
plural (*mȅtārā*, *kȉlogrāmā*) is left out, as in Croatian elsewhere.
Wiktionary has *dȅkagram*; the two Croatian dictionaries decide. The rules had
*metára* like *karáta*, *kilògram* by the *-gram* rule and *decimètar*.
*Cèntimetar* had its entry already. Units the queue does not name
(*decigram*, *mikrometar*, *hektometar*, *litara*) are as before. Serbian and
Bosnian have the same since I-86, with the length of the genitive plural. Test:
`the_accent_queue_of_2026_12_23`.

**The accent queue, 22 December 2026.**

The second list of the queues (`ACCENT_QUEUE.md` of `hr`, `sr` and `bs`;
`ISSUES.md` I-79): 35 Croatian lines, which the maintainer wants to
hold in Serbian and Bosnian too ("Same as Croatian accents."), five of them with
sentences that tell two readings of one spelling apart. The syllable is the
maintainer's mark, the tone and the other forms those of
[Školski rječnik](https://rjecnik.hr) and of Wiktionary's Serbo-Croatian
entries, looked up the same day; Croatian leaves out the unstressed length
and Serbian and Bosnian have it, as before. A word the queue names in one
form alone changes in that form only (the maintainer's decision of 22
December), except *nedostajalo*, which takes its whole verb.

| Line | Reading | Notes |
|------|---------|-------|
| opravDaanje | *opravdánje* and its cases | was on the second syllable |
| ravnoPraavnost | *ravnoprávnost*, *-i*, *-ošću* | |
| usKraate | *uskrátiti*, *uskrátim* … *uskráte*, *uskráti*, *uskrátio*; *ùskraćen* | the verb, by the maintainer's answer; the present on the long *a* as marked, where Školski has *ùskrātīm*; the noun *ȕskrata* stays |
| Uništiti | *ùništiti*, *ùništim*, *ùništio*, *ùništen* | the whole verb |
| Posjetiti | *pòsjetiti*, *pòsjetim*, *pòsjetio*, *pòsjećen*; *pòsetiti* | *posjeti*, *posjete*, *poseti*, *posete* stay on their first syllable, short: they are also the noun's (*pȍsjet*, Serbian *pȍsēta*), the commoner words in hr500k and SETimes.SR |
| Taama, Daama | *táma*, *dáma* in every case | *tamo* is another word |
| domJeenak | *domjénak*, *domjénka* … *domjénaka* | against Školski and HJP (*dòmjenak*), as marked |
| ambiJent | *ambijènt*, *ambijènta* … *ambijènata* | against the dictionaries (*ambìjent*), as marked; the tone of a non-initial syllable is rising by the rule; *ambijenata* without the jat, as *pacijenata* (`is_ije_diphthong()`) |
| hidroUlika | *hidraùlika* and its cases, and the spelling *hidroulika* | *hidraulički* stays |
| veliKodušnost | *velikòdušnost*, *-i*, *-ošću* | the adjective *velikodùšan* was not in the queue |
| gostoPriimstvo | *gostoprímstvo* and its cases | |
| gostoLjubiv | *gostoljùbiv* in its positive forms | *gostoljubiviji*, *gostoljubivost* keep their readings |
| Paažnja | *pážnja* in every case | against Školski (*pàžnja*), as marked |
| neDostajalo | *nedòstajati*, *nedòstajem*, *nedòstaje*, *nedòstajao*, *nedòstajući* | the whole verb, by the maintainer's answer; *nedostatak* stays |
| Proveli | *pròveli* | alone; *provèla*, *provèlo*, *provèle* stay |
| Provodi, proVodi | below | |
| Sproovod | *spróvod* and its cases | against Školski (*spròvod*), as marked; *sprovodi*, *sprovode* are also the verb and stay |
| Snjeežilo | *snjéžilo*, ekavian *snéžilo* | alone; *sniježilo* was long already, *snježi*, *snježan* stay |
| Snježana | on its first syllable, short | was read so |
| Nazdravljanje, Nazdraviti, Nazdravljam | *nàzdravljanje* and its cases; *nàzdraviti* in every form; *nàzdravljam* alone | *nazdravljaš* and the other persons stay |
| festiVaalu, fesTival | *festìval*, *festivála*, *festiválu* | Croatian was right; Serbian and Bosnian had *festivala*, *festivali* on the *ti* |
| svjeŽina | *svježìna*, *svežìna* and their cases | as marked; no dictionary of those looked up has the word |
| blješTavilo | *blještàvilo*, *bleštàvilo* and their cases | |
| Kraaj, Kraj, Kraju | the noun *krȃj*, the preposition *krȁj*; *krȁja*, *krȁju*, *krȁjem* as they were | below; Serbian and Bosnian had the noun short |
| Naas, Nas | *nȃs* after a preposition, the clitic *nas* | below |
| Naama, Nama | the store *Nȃma*, the pronoun *nȁma* | below |
| Mačku, Maačku | *mȁčku* of *mačka*, the dative *máčku* of *mačak* | below |
| Saad, Sad | *Nȏvī Sȃd*, *Sádu*, *Sáda*; *sȁd*, *sȁda* | were read so |

The five readings by the clause are `readings_of_the_queue_of_2026_12_22()`
in `clause.rs` of each language, called after `homographs()`. None of them
moves a word with an accent written in the text, a user's entry or a letter
name.

- *kraj* stays the noun, the commoner word (68 of the 78 tokens of
  hr500k), and is the preposition *krȁj*, short (Wiktionary):
  - before a pronoun in the genitive (*Mogu li sjesti kraj tebe*); before
    *nas* and *vas*, which are also the clitics of the accusative, only with
    another sign (*No kraj nas je pogodio*, the end hit us);
  - after a verb of sitting, standing, lying, sleeping or living, with the
    clitics between (*Stao je kraj vrata*), or with one after it (*Kraj puta
    je stajao čovjek*);
  - after a verb of staying, passing or being found, which the noun can be
    the subject of (*Prošao je kraj godine*, *Gdje se nalazi kraj
    kabela?*), only before a pronoun or a name (*Neka ostane kraj nas*,
    *Nalazi se kraj Splita*) or in the first and second person (*Prolazili
    smo kraj crkve*);
  - after *bio sam* and the like (*Bio sam kraj njegove bolesničke
    postelje*), but not where *je* or *su* is the auxiliary and *sam* the
    adjective (*Bio je sam kraj sezone*);
  - written small between two names (*u Voloderu kraj Kutine*).

  It stays the noun after a preposition or a determiner (*Sjedni na kraj
  klupe*, *Svaki kraj*), and as a predicate after *to*, *ovo*, *ono* with
  the copula (*To je kraj njega kao političara*). On the tags of hr500k it
  reads all 67 nouns as the noun (one more token tagged a noun is the
  preposition of *dok ležiš kraj mene*, and is read so), and 5 of the 10
  prepositions as the preposition; one of the other five is a noun the
  tagger missed (*kraj ropstva*).
- *nas* is short as the clitic (*On će nas uništiti*), and the stressed *nȃs*
  after a preposition (*bez nas*, *kod nas*, *za sve nas*, and *kraj nas*
  where *kraj* is the preposition). Croatian had the short *nas* everywhere
  (a listener's request) and keeps it everywhere else. Serbian and Bosnian
  had the long *nȃs* everywhere. They keep it at the head of a clause, where
  no clitic stands (*Nas zanima vaše mišljenje*), and in *i nas* at its end
  (*Pozvali su i nas*). *vas* stayed as it was until the queue of 25 December,
  which gives it the same reading.
- The store *Nama*: no dictionary has the name, and the falling tone is the
  pronoun's, only longer. These are read as the store:
  - *Nami*, *Namu*, *Namom* with a capital, anywhere: none of them is a form
    of the pronoun;
  - *Nama* with a capital from the third word of the clause on, unless a
    preposition or a word with a capital stands before it (*O Nama*,
    *Kontakt O Nama* are the pronoun, in title case);
  - *Nama* at the head of the clause before *ima* (*Nama ima sve što ti
    treba*). Any other *Nama* at the head is the pronoun (*Nama je drago*),
    the maintainer's decision.

  Not in capitals, nor after an opening quote.
- *mačku* is the accusative *mȁčku* of *mačka*. It is the dative or locative
  *máčku* of *mačak* (Školski *máčak*, *máčka*):
  - after a determiner of the masculine (*mom*, *svome*, *našem*, *kojem*:
    *Mom mačku smo dali ime*);
  - after one that is also the feminine instrumental (*tom*, *ovom*,
    *svakom*, *njegovom*), right before it or with two adjectives between
    (*jednom lijepom crnom mačku*), because *Tom četkom mačku češljaj* has
    the instrumental of a noun. *jednom*, *nijednom*, *nekom* right before it
    are "once", "never", "to someone";
  - after *prema*, *k*, *ka*, *pri*, *unatoč*, and after *o*, *na*, *po*,
    *u* with an adjective between (*o crnom mačku*), because these take the
    accusative too (*Spotaknuo sam se o mačku*);
  - in *objesiti mačku o rep*.

  *kome*, *tome* and the like are pronouns (*Prema tome mačku ostavljamo*).
- *provodi*, *provodio* (Školski *provòditi*, *pròvodīm*) are *provòdi* for
  carrying out, leading through and spending time (*Ovaj plan se upravo
  provodi*, *Ona provodi vrijeme s djecom*). They are *pròvodi*, *pròvodio*
  for having a good time:
  - the reflexive with an adverb of manner, before or after the verb
    (*Dobro se provodi*, *Provodi se odlično*);
  - with nothing else in its part of the clause but pronouns, clitics,
    adverbs, a person and phrases with a preposition (*Mama se dobro
    provodi*, *Na moru se lijepo provodi*, *Dobro sam se provodio u
    Beogradu*).

  *Projekt se dobro provodi* and *Dobro se provodi kontrola kvalitete* stay
  *provòdi*. The other persons (*provode*, *provodim*) keep their readings.

An independent review wrote some 300 sentences against the five readings.
Many of the signs above come from it. Its sentences are in the test.

Known, and left:
- *kraj*: a preposition with no sign stays the noun (*Kuća kraj rijeke*,
  *Čekao sam kraj vrata*, *kovnica kraj Solina*: *čekati kraj* is also
  waiting for the end), as does *Bio je kraj nas cijelu noć*.
- *Nama*: *Nama ima mjesta* has the store before *ima*.
- *provodi*: a name the table of names does not know, at the head of the
  clause, reads like a noun (*Ivana se lijepo provodi* has *provòdi*), and
  *Zakon je dobar, ali se loše provodi* has the good time.
- *klijenata* has the jat, as *ambijenata* had; *uskraćen* is on its first
  syllable, as Školski has it, beside the maintainer's *uskráte*; *NAMA* in
  capitals is the pronoun.

Tests: `the_accent_queue_of_2026_12_22` and
`readings_by_context_of_the_accent_queue_of_2026_12_22` in
`src/common/languages/tests.rs`.

**The accent queue, 21 December 2026.**

The first list worked through a queue (`ACCENT_QUEUE.md` of `hr`, `sr` and
`bs`; `ISSUES.md` I-78): twelve Croatian words, which the maintainer has
hold in Serbian and Bosnian too. The syllable is the maintainer's mark, the
tone and the length those of [Školski rječnik](https://rjecnik.hr) and of
Wiktionary's Serbo-Croatian entries, looked up the same day. As before,
Croatian leaves out the unstressed length and Serbian and Bosnian have it.

| Word | Reading | Notes |
|------|---------|-------|
| restoran | *restòran*, *restorána*, *restoránu* | the bare form and its cases were one stem, with the bare form's accent |
| dogovoriti | *dogòvorim*, *dogòvorimo*, *dogòvoren* | Croatian too now (`!`, the decision of 17 December for a verb marked in a form that shifts); *dogovòriti*, *dogovòrio*, *dogovòri* stay, and *Dogovorimo se* at the head of a Croatian clause is "let us", *dogovòrimo* |
| međuvremenu | *međuvrèmena*, *međuvrèmenu* | against the dictionaries (*međùvremena*, plural *međuvremèna*), as marked; *međuvrijéme*, *međuvréme* |
| smatrati | *smátrati*, *smátrao*, *smátraju*; *smȃtram*, *smȃtraš*, *smȃtran* | was short in every form |
| srdačan | *sȑdačan*, *sȑdačna* | the rule for -an had *srdàčan*; *srdàčniji* stays |
| bankarstvo | *bankárstvo*, *bankárstvom* | |
| naslovni | *náslovni*, *náslovnoj* | |
| redovan | *rȅdovan*, *rȅdovna* | the rule for -an had *redòvan* |
| uobičajen | *uobìčajen*, *uobìčajenom* | as Školski rječnik has it (*uobìčājen*, *uobičajènijī*), the maintainer's correction of 23 December; the queue had marked the long vowel (*uobičájen*), which is the verb's (HJP *uobičájiti*, present *uobìčājīm*, participle *uobìčājen*): the participle most often keeps the accent's place in the present (B. Martinović, *Naglasak glagola u najnovijim rječnicima hrvatskoga jezika*, Jezik 49, hrcak.srce.hr/file/367325). *neuobičajen* and the nouns *uobìčajenost*, *neuobìčajenost* the same (HJP and Školski *uobìčājenōst*) |
| blagosloviti | *blagòslovim*, *blagòslovljen*, *blagoslòviti* | *blagoslovi*, *blagoslove* past the head of a clause are the noun's |
| navod, navoditi | *návodi*, *návode* and *nàvodi*, *nàvode* | Croatian was right; Serbian and Bosnian have the noun and the rule of 17 December now, with their own words (*demantovao*, *izneo*, *zvanični*, *tužilaštva*) |
| pita, pitati | the pie *pȉta*, the verb *pȋta* | below |

*pita* was the verb everywhere. It still is unless the clause shows the pie:
all 8 tokens of hr500k are the verb. `pita_is_a_pie()` in `clause.rs` of
each language has the signs.
The pie is read before what it is made of (*pita od jabuka*, *pita s domaćim
sirom*, *pita bez glutena*), before *za* and a meal at the head of the clause
or after a word of time and *je* (*Danas je pita za ručak*, but *Mama je pita
za ručak* asks), after an adjective of food (*topla pita*), beside what is
done with it or said of it (*Jede mi se pita*, *Kako se pravi pita*, *Kad je
pita gotova*, *Pita je na stolu*), beside another food (*Burek i pita*) and
alone as a heading. After a number or *vrste* it is the genitive plural
*pȋtā*, long like the verb. *pite*, *pitu* and *pitama* are always the pie's.

An independent review wrote some 1,000 sentences against *pita* and *navodi*.
From it come most of the signs above and corrections of the rule for *navodi*
and *navode* in all three languages: not a sign any more are *o* where the
clause says what, or that nothing, is stated (*Evo što mediji navode o tome*,
*Izvješće ne navodi o uzroku*), *koji* without a participle (*navodi koji su
razlozi*), *iznose* after the verb (*Banke navode iznose*) and a noun in *-ti*
that looks like an infinitive (*Klijenti navode žalbe*); new signs are *u*
(*sumnja u navode*), the first person (*Odbacujemo navode*), *prihvatiti*,
*objaviti* and *navodi medija*, *policije*. *blagoslovi* is the verb after
*Bog*, *neka* or a pronoun (*Bog te blagòslovi*).

Known, and left: a claim's verb inside a relative clause (*Oni koji to
potvrđuju navode iste razloge* has the noun), *Oni sve navode detaljno*, and
pies named by a country or by what the list lacks (*Grčka pita*, *Pita stoji
na stolu* have the verb's long vowel). *naslovnica* (Školski *náslōvnica*)
and *neredovan* are words of their own and were not in the queue.

Tests: `the_accent_queue_of_2026_12_21` and
`readings_by_context_of_the_accent_queue_of_2026_12_21` in
`src/common/languages/tests.rs`.

**Emoji and One UI, 17 December 2026.**

Two more words of the Croatian tester for the bundled dictionary
(`ISSUES.md` I-77), for every language by the maintainer's decision, as
the words of I-46: *emoji* is *emodži*, with the case endings of Croatian
and Slovenian, the longer first (*emojija*, *emojiji*, *emojijem*,
*emojijima*; *emojijev*, *emojijih*), and *One UI*, Samsung's interface,
is *uanJuuAj*, as the tester wrote it: *OneUI* in any letters, *One UI*
only with its capitals, so that *one UI element* in a sentence of English
is left alone. The accent lexicons have *emodži* on its *o* in every form:
the rules had the bare word on the first syllable and its other forms on
the second in Croatian, Serbian and Bosnian, and Slovenian read
*emodžíja* by the rule for *-ija*. Slovenian *emódži* is the headword of
Sprotni slovar slovenskega jezika 2014-2017 on Fran ("emódži, emoji");
SSKJ², the Pravopis and Sloleks do not have the word. HJP and Školski
rječnik have neither *emoji* nor *emodži*. Tests:
`technical_words_of_the_bundled_dictionary_in_every_language` in
`tests/formant.rs`, `emodzi_is_stressed_on_the_o_in_every_form` in
`src/common/languages/tests.rs`, `slovenian_emodzi_on_the_o_2026_12_17` in
`src/common/languages/sl/tests.rs`.

The Slovenian tables were regenerated from Sloleks 3.1 and OptiLEX to check
that the new hand entry changes none of them, and it does not. The
regenerated `forms.txt` is one form shorter than the table had been since
9 December, 96,217: Sloleks's network-accented *kindlè*, which the hand
entry *kíndle* of 15 December (I-60) replaced, had stayed in it because
the tables were not made again then. The reading was the hand entry's
either way.

**Napredak and paket, 11 December 2026, evening.**

The Croatian tester's next list (`ISSUES.md` I-57), in the same marks:
*``napretka*, *``napredak*, *pa``keta*, every form. All three had the
default accent, short and on the first syllable. HJP and Školski rječnik
(looked up the same day) agree with each other: *nàpredak*, G *nàpretka*,
N pl *nàpreci* (Školski *nàpretci*), G pl *nàpredākā*, short rising; and
*pàkēt*, G *pakéta*, N pl *pakéti*, G pl *pakétā*. So *napredak* is
*nápredak*, *nápretka*, long rising: the tester's length and the
dictionaries' tone, as with *nárudžba* (both spellings of the plural).
*paket* is *pakéta*, *pakétu*, *pakétom*, *pakéti*, *pakéte*,
*pakétima*, as both the tester and the dictionaries have it, while the
bare *paket* stays *pàket*, the dictionaries' nominative. The tester's
marks would have moved it too; the maintainer decided for the
dictionaries. Two words of the same families, which the engine read
against both dictionaries, now follow them: the diminutive *pakètić*
(read on the first syllable) and the verb *nàpredovati*, *nàpredovao*,
*nàpredovānje*, which the rule for *-ovati* verbs (`ov_verb()` in
`hr/stress.rs`) had on the *o*. It is a lexicon stem with the verbal
noun and the fused future, like *vjȅrovati* and *ljȅtovati*; its present
*nàpredujem* was already right. The adjectives *nàpredan* and *pàkētnī*
keep the first syllable. Exact paradigms in Croatian's own part of
`hr/lexicon/entries.rs`: a stem *napred-* or *paket-* would have taken
the adjectives. Old against new over 23,852 words, only *paketi*,
*paketima* and *paketom* move (the list has no other form), in Croatian
alone. Serbian and Bosnian have it since 23 December (I-87). Test:
`napredak_and_paket_follow_the_tester_in_every_form` in
`src/common/languages/tests.rs`.

**The fifth list, 15 December 2026.**

The Croatian tester's list of about 150 words (`ISSUES.md` I-58), every
form of each. A mark gives the stressed syllable, a double mark a long one.
Before the round the engine read 16 of the 155 marked forms so. Each word
was looked up in HJP and Školski rječnik the same day, and the rules were:

- **The place and the length are the tester's**, the tone the
  dictionaries', and so is the length under a single mark (*kandìdat*,
  *kandidáta*). A short falling vowel the tester wants long becomes long
  falling (*zabrana* *zȃbrana*, *rasprava* *rȃsprava*, *lažno* *lȃžno*), a
  short rising one long rising (*poziv* *póziv*, *pregled* *prégled*,
  *zapis* *zápis*, *vlada* *vláda*).
- **Right as asked, but long rising**: *rukuje* and *Mirko* become long
  falling, *rȗkuje*, *Mȋrko*, as *tuga* did (I-51): the rising tone is
  heard on the next syllable.
- **With the dictionaries**: most of the list, among them *algorìtam*,
  *definícija*, *jednàdžba*, *katastrófa*, *koordináta*, *logarìtam*,
  *pogòtovo*, *poslùžitelj*, *porinúće*, *poteškòća*, *prèčac* *prečàca*,
  *pròmil* *promíla*, *pròfil* *profíla*, *račùnar* *računára*, *sìmbol*
  *simbóla*, *sljepòća*, *svjetlìna*, *upràvitelj*, *zemálja*,
  *podrazùmijeva*, *ìzgrađen*, *prilàgođen*, *ùpīsan*, *nàpišem*; *mȃlj*
  *málja*, *nȋz*, *plȃn* (*plȁnovi*), *pȗt* *púta*, *glȗp* *glúpa*, *svȏm*.
- **Against the dictionaries, at the tester's word**: *bója* (HJP *bòja*),
  *dáljinski* (*dàljīnskī*), *nápredan* (*nàpredan*), *pódručje*
  (*pòdrūčje*), *prézime* (*prèzime*), *lȃžan* (*lȁžan*), *dokumènta*
  (*dokùmenta*), *eksponènta*, *elemènta*, *dodátaka* (*dòdātākā*),
  *gluhoslijép* (*glȕhoslijēp*), *konkrètan* (*kònkretan*),
  *milisekúnda* (*milisekùnda*), *oblikovánje* (*òblikovānje*), and the
  verbs *próvjeriti*, *ponáša* as *pònaša*, *ponášati*, *razmíšljati*,
  *nastúpati*, *pristúpati*, *usvájati*, *uvláčiti*, *poráditi*, long.
- **Decided by the maintainer**: the bare *dokumènt* and *eksponènt* have
  the syllable of their other forms (left on the dictionaries' *dokùment*,
  *ekspònent* at first, and heard as wrong in build 64); the bare *element*
  stays *èlement*, as the tester asked on 10 December (I-43), beside
  *elemènta*; the bare *cìtat* stays, like *paket* (I-57); *oblíka* is
  long in the singular too, while *oblik*, *obliku*, *oblikom* stay on the
  first syllable; *pláća* is long as the noun and *plȃća* as the verb's
  other persons (the form *plaća* has the noun's tone).

Verbs: one mark keeps the syllable in every tense (*razmíšljati,
razmíšljam*); where the tester marks the present and the infinitive apart,
the present shifts (*nàpišeš, napísati*; *pònavlja, ponávljati*; *pònaša,
ponášati*). `VERBS` (`hr/lexicon/verbs.rs`) has them with `!` (the Croatian
present shifts too); the long falling presents of the dictionaries
(*jȃvljām*, *prȋmām*, *vlȃdām*, *gnjȃvīm*, *plȃćām*, *tȋčēm*, *prȏđēm*) are
exact forms. Other verbs of the same types keep the tester's answer of
2026-10-08.

What the clause decides (`hr/clause.rs`; the counts are of hr500k,
CLARIN.SI 11356/1792):

| Words | Rule | Measured |
|-------|------|----------|
| *uključi*, *isključi* | the command (*ukljúči*) by default, the third person (*ùključi*) after a pronoun or an adverb that stands by one, after its own *se* up to four words before (*Zaslon se nakon minute isključi*), in a clause that *da*, *kad*, *ako*, *koji* ... opened, or joined to a third person (*Ivan dođe i uključi*); a noun right before it is no such mark (*Tipka uključi*), nor an adverb that opens a label (*Automatski uključi titlove*) | the 4 of the corpus right |
| *boji, boje*; *pojavi, pojave* | the verbs *bòji se*, *pojávi se* by their *se*, after the word or up to four words before, unless it is another verb's (*Što se tiče pojave virusa*, *Boje se mijenjaju*); else the nouns *bóje*, *pȍjave* | 97 of 97 nouns, 28 of 31 verbs |
| *niz* | the noun *nȋz* unless a word in -u follows, the feminine accusative (*niz ulicu*), or another thing one goes down (*niz stepenice*) | 80 of 80 nouns, 4 of 5 prepositions |
| *nastupa*, *poziva* | the verbs *nastúpa*, *pòziva*, unless alone or after a word that calls for a genitive (*od posljednjeg nastupa*, *broj poziva*): then *nástupa*, *póziva* | *nastupa* 33 of 35, *poziva* 45 of 47 |
| *pristupa*, *pregleda*, *prekida* | the nouns, the verb only after its subject or *se* | 42 of 42 nouns, 1 of 7 verbs |
| *poradi* | the preposition *pȍradi* before its genitive (*poradi toga*), else *porádi* (*Poradi na tome*) | |
| *u planu*, *u nizu*, *u provjeri* | the locative *plánu*, *nízu*; the noun *prȍvjeri*, beside the command *próvjeri* | |

Names (`tools/formant/persons.tsv`; for Serbian and Bosnian too since
23 December, I-87): *Fáruk*,
*Kítić*, *Ívkić*, *Dívić*, *Vínković*, *Márković* (HJP *Màrković*),
*Zdrávković*, *Mȋrko*, *Tȏma* (HJP *Tȍma*), *Káta*. *Kata* and *toma* are
forms of *kat* and *tom* as well, so they need the capital; *Marko*, *Toma*
and *Kata* read as the name at the head of a sentence too (the table had
skipped *Marko* there as a form of the noun *marka*), while their other
forms are the common words there: *Marka je skupa*, *Tome se nadam*, *Katu
treba popravak*. The generator now marks such forms (`=`) for each
language apart.

Old against new over 131,000 spellings (hr500k, the Croatian Hunspell
list, the documents and tests of the repository): the Croatian readings
that move are forms of the list, of its relatives (*naredba*, *mog*,
*tvog*) and of I-60's app names; Serbian and Bosnian read all but the app
names as before (until 23 December, I-87). Tests: `a_croatian_testers_accents_of_2026_12_15`,
`croatian_readings_by_context_of_2026_12_15` in
`src/common/languages/tests.rs`. An independent review of the round found 14
readings that had become worse (*Tome se nadam* as the name, *Zaslon se
nakon minute isključi* as the command, *Što se tiče pojave virusa* as the
verb, the Slovenian *ribji file* as the English word); their sentences are in
the tests.

**App names in Croatian, Serbian and Bosnian, 15 December 2026.**

The maintainer's report (`ISSUES.md` I-60): many foreign app names are
stressed on a middle syllable instead of the first, among them *Messenger,
ChatGPT, Instagram, TikTok, Facebook, WhatsApp, Outlook, Notepad, Firefox*.
With the bundled dictionary all but *Notepad* were right in the four
languages. About 200 names of apps, makers and devices were read in each.
In Croatian, Serbian and Bosnian these moved to the first syllable, where
CMUdict has it (*Notepad* N OW1 T P AE2 D, *Amazon* AE1 M AH0 Z AA2 N,
*Acrobat* AE1 K R AH0 B AE2 T): *Notepad*, *Amazon*, *Acrobat*, *Deezer*,
*Foobar*, *Patreon*, *Binance*, in their case forms too. They are exact
entries of `entries.rs`, not of `english_extra.tsv`: a rerun of
`english_words.py` would drop *control* for Serbian and Bosnian
(`TODO.md`). *Amazona* is left as it was, since it is also the
river; *Amazonu* and *Amazonom* are the app (*na Amazonu*), so the river's
accusative and instrumental move with it. *Telegram* and *Mastodon* are rows of `persons.tsv`: *Telegram* with
a capital is the app, also at the head of a sentence, where a phone reads
its name. The telegram is *tȅlegram* in HJP and Školski rječnik, so in
Croatian the two are read alike; in Serbian and Bosnian *telegram* keeps its
*telègram*. *Android* stays *andròid*, HJP's accent: a question for the
testers. Test:
`app_names_are_stressed_as_in_english` in `src/common/languages/tests.rs`.

**The sixth list, 17 December 2026.**

The Croatian tester's list of 95 words (`ISSUES.md` I-76), vocabulary by
theme: colours, food, cutlery, the house, the words of a phone's screens.
The engine read 38 of them as marked already (*sustav, razvoj, stavka,
mlijeko, salata, kreni, voda, vilica, čaša, krevet, zelena, crvena* ...);
those are pinned in the test and the tester is asked what is still heard
as wrong. Each of the others was looked up in HJP and Školski rječnik the
same day, with the rules of the fifth list: the place and the length are
the tester's, the tone the dictionaries', and so is the length under a
single mark.

- **With the dictionaries.** Another syllable: *motòrika*, *vjetròvit*,
  *povjetárac* (G pl. *povjètaraca*), *palačínka* (*palàčinaka*),
  *smanjénje*, *jedànput*, *sistéma* beside *sìstem*, *prèvođenje*,
  *nàvođenje*, and the genitive plural of the nouns in -kt, which the
  rule for -ata had read like *kandidáta*: *ìnsekata*, *àspekata*,
  *èfekata*, *dèfekata*, *dijàlekata*, *kònflikata*, *arhìtekata*,
  *intèlekata*. Long where the engine was short: *zȃštita* (HJP; Školski
  *zàštita*) with HJP's *záštitnī*, *záštitnīk*; *žȇnka*, *pláža*, *mȇso*,
  *kȓv* (*kȑvi*, *kȑvav* stay short), *nȏž* *nóža*, *zȋd* *zȋda*
  (*zȉdovi* stays), *prózor*, *vráta*, *pódne* *pódneva*, *príkaz* (HJP;
  Školski *prìkaz*), *pótez* (HJP's second form beside *pȍtēz*),
  *dváput*, *tríput*, *zvȗčnīk*, *préthodan*, *rázvōjnī*, *národnī*,
  *rȃdnī*, *róza*; the adjectives *plȃv*, *žȗt*, *cȓn*, *slȃn*, *žȋv* with
  the rising feminine of the dictionaries (*pláva*, *žúta*, *cŕna*,
  *slána*, *žíva*, as *glȗh* *glúha* in the fifth list); *zlátna* *zlȃtnī*
  and *zlȃto*, *rávan* *rȃvnī* *rȃvno*, *kváran* *kvȃrnī* and *kvȃr*
  (*kvȁrovi* stays).
- **Between the dictionaries.** *razìna* is Školski rječnik's (HJP
  *ràzina*), *kùhača* HJP's (Školski *kȕhača*), *lìmun* *lìmuna* Školski
  rječnik's *lȉmūn* *lȉmūna*: the engine's *limúna* was its own error.
- **Against the dictionaries, at the tester's word.** Long: *smȇđ* (HJP
  *smȅđ*), *súnčan* (*sùnčan*), *táblica* (*tàblica*). The first syllable in
  every case, the maintainer's decision: *krùmpira* (HJP *krumpíra*),
  *plàfona* (*plafóna*), *nìvoa* (*nivòa*; so again since 25 December, I-171). *pokrétanje* with *okrétanje*,
  *zakrétanje*, *preokrétanje* (Školski *pòkretānje*, *òkretānje*);
  *skrétanje* and *krétanje* are the dictionaries' too.
- **The bare *zlatan*** is left as it was: it is also the name *Zlatan*,
  and the tester marked *zlatna*. The English *system*, which the lexicon
  sees as *sistem*, is why the bare *sistem* has no entry (it was on the
  first syllable already).

Verbs, by the maintainer's decision the whole verb as the dictionaries
have it where the tester marked one form with their shift. `!` in `VERBS`
(the present and the passive participle on the first syllable in Croatian
too; the infinitive, the past and the command stay): *dovŕšiti* *dòvršim*
*dòvršen*, *potvŕditi*, *utvŕditi*, *izvŕšiti*, *ponòviti* *pònovim*
*pònovljen*, *obnòviti*, *prevòditi* *prèvodim*, *navòditi* *nàvodim*,
*izgovárati* *izgòvaram* (the command stays *izgováraj*, as the fifth list
has it), *posáditi* *pòsadim*, *pokváriti* *pòkvarim*, and the family of
*držati*: *zàdržim* *zàdrže* *zàdržan*, *òdržim*, *sàdržim*, *pòdržim*,
*ìzdržim*, *prìdržim*. *sàdrži* is an exact form, since it is never a
command (*Sadrži oglase* at the head of a clause). *otvoriti* and
*zatvoriti* have only their present moved (*òtvorim*, *òtvoriš*,
*òtvorimo*): the tester marked *otvòreno*, against the dictionaries'
*òtvoren*. New stems with the dictionaries' accents: *pòpraviti*,
*pòpravljati*, *skákati*, *preskákati*, *dávati*, *skrétati*, *prúžati*,
*sáditi*, *kváriti*; their falling presents are exact forms (*skȃčem*,
*prèskačem*, *dȃjem*, *skrȇćem*, *prȗžam*, *sȃdim*, *kvȃrim*), and so is
*rȃdim*, which was long rising.

A command opens its clause or follows a conjunction in a clause a command
opened; past the head of a clause the *-i* of a verb with `!` is the third
person (*On pònovi pitanje*, *kad dòvrši posao*). With `!` on *zadržati*,
*ponoviti* and *dovršiti*, three verbs of every phone's screens, that rule
had to learn more of what a command looks like (`process()` in
`hr/clause.rs`; an independent review of the round wrote the sentences):

- A command may follow more words at the head of its clause: *dvaput*,
  *triput*, *potom*, *najprije*, *hajde*, *ajde*, *daj*, *barem*, *obavezno*,
  *svakako* (`OPENERS`); *dugo* and *kratko* only before the verb of a
  gesture (*Dugo pritisni i zadrži*, `GESTURES`), since elsewhere they are a
  narrative's adverbs or an adjective (*Kratko zaključi da je sve u redu*,
  *Dugo odgovori nisu stizali*).
- A conjunction right after a command that is no third person as well joins
  a second command wherever the first stands: *Za više opcija dodirni i
  zadrži*, *Ponovno pokreni i dovrši instalaciju*. Such commands are those
  in a consonant and *-ni* (*dodirni*, *pritisni*, *klikni*; not *objasni*,
  *kazni*, `THIRD_PERSONS_IN_NI`) and a list (*upiši*, *odaberi*, *unesi*,
  *povuci* ..., `COMMANDS_ONLY`). After a verb whose *-i* is a third person
  too the second verb stays the present: *On razmisli i zàključi*, *Dugo
  radi i zàvrši*.
- A name with a capital inside a clause is a button's or a menu item's:
  *Kliknite Dovrši*, *Odaberite Zadrži obje datoteke*, *Gumb Ponovi*.
- The object's clitic between a word of sequence at the head and the
  command: *zatim je zadrži*, *a onda je ponovi*. Only for the verbs with
  `!`: before a noun spelled like a command *je* is as well the auxiliary
  (*Zatim je prijavi dodao novi dokaz*).
- After *ne* the command stays in a clause a command opened and in an
  exclamation still at its head (*Pazi i ne ponovi grešku*, *I ne ponovi to
  više!*); after the pronoun *ti* at the head (*Ti ponovi za mnom*; *ti
  rasporedi* is the one noun so spelled). Before *li* the verb is a
  condition's, the present (*Ponovi li se pogreška*, *Izgubimo li*).
- *-imo* at the head of a clause is "let us", with the infinitive's accent
  (*Ponòvimo gradivo*, *Zadr̀žimo se na tome*, *Zavŕšimo s tim!*), and the
  present past it (*kad pònovimo*, *da zàdržimo*); the present too for a
  verb that lasts, whose present opens a clause as readily (*Gòvorimo o
  smrti*, *Prèvodimo knjige*; `LASTING` in `form_of()`), and for a word alone
  (`VerbCue::Alone`). *otvorimo* and *zatvorimo*, exact forms, follow the
  same rule in `homographs()`.

Known and left: a command after its object, an adverb or a phrase is read
as the present (*Tipku zadrži dvije sekunde*, *Polako ponovi rečenicu*,
*Nakon toga ponovi postupak*), as it has been for the verbs of 10 December
(*završiti*, *uključiti*): nothing in such a clause tells it from *Loptu
zadrži vratar* or *Nakon toga završi u bolnici*. It is a question for the
tester.

What the clause decides (`homographs()` in `hr/clause.rs`; hr500k, CLARIN.SI
11356/1792):

| Words | Rule | Measured |
|-------|------|----------|
| *navodi* | the verb *nàvodi* (the maintainer's decision; a command *navòdi* is not read). The noun *návodi*: after a word that agrees with it (*ti, svi, takvi, njegovi, medijski, novinski, ruski, teški* ...: a list, `AGREEING` and `ORIGINS`); before *su, nisu, će, neće, bi*; after *su, nisu, jesu, postoje* (*Ti su navodi netočni*, *Postoje navodi da*, *Pojavili su se navodi*, *Ovo su samo navodi*); before *o* and what they are about; with no word before that could state, before *iz*, before whose they are (*Navodi optužnice*) and before *koji su*; alone as a heading (no punctuation, a colon, a line break) | 84 of 84 verbs; the corpus has no noun |
| *navode* | the verb *nàvode*. The noun *návode*: after a preposition (*na, za, uz, kroz*); beside a verb of claims, before it up to two agreeing words back or after it (*odbacio je sve te navode*, *Te navode odbacio je ministar*; `claim_verb()`: whole forms of *odbaciti, demantirati, negirati, potvrditi, provjeriti, ispitati, sadržati* ...); after a word that agrees (*njegove, medijske, lažne*); right after an auxiliary (*Ministar je navode nazvao lažima*); before *o* and what they are about; before whose they are, with no word before that could state or after a participle or an infinitive (*Sud je razmotrio navode žalbe*) | 13 of 13 verbs, 3 of 3 nouns |

Before the round the 97 verbs were read as the noun 60 times and as the
command *navòdi* 37 times. Not cues, each tried on sentences written
against it: *te* alone (also "and": *izvijestila te navode kako*),
*isti*, *prvi*, *drugi* (who states: *Isti navodi kako*), a country in
*-ske* (*Iz Hrvatske navode*), a name in *-i* (*Toni navodi*). The
review of the round took out four cues that had passed the corpus: the
shape *-ski* (a surname's and an adverb's: *Zelenski navodi kako*, *Sustav
automatski navodi izvor*; now the list), a verb of claims by its first
letters (*istraživači navode*, *nakon provjere navode*, *ponovno navode*;
now whole forms), *ti* anywhere (*On ti navodi primjer*; now only where
it can open the noun's phrase), and the word alone with a period, which is
an attribution after a quotation (*Sve je u redu, navodi.*). *navode iz*
stays the verb (*Kako navode iz policije*), and so does a question after
the word (*Navodi o čemu se radi*, *Navodi iz kojeg je grada*).

Three more things from the review. *Crna Gora* and *Ravna Gora* have the
definite adjective, *Cȓnā Gòra* (HJP), beside *cŕna* and *rávna* of the
list: 32 of the corpus's 42 *crna* are the country. *u kvaru* and *na
zidu* are the locatives *kváru*, *zídu* of Školski rječnik, beside the
dative *kvȃru*, *zȋdu* (the rule of *u gradu*). In an exclamation the
commands of *raditi*, *saditi* and *kvariti* at the head of a clause are
rising, *Rádi!*, *Ne kvári mi dan!* (Školski rječnik: imp. *rádi*), beside
the falling present; with a period the present's tone is read (*Radi u
banci.*, but also *Radi što hoćeš.*). *nedavan*, which the new stem of
*dávati* took for *ne-* and a participle, is an exact form. Left as
they are: *posadi* at the head of a clause is the command, also where it
is the crew's (*Posadi broda prijeti opasnost*); *prikaza*, the
apparition (HJP *prȉkaza*), is read like the genitive of *príkaz*; *vrata*
of the neck (*vrȃta*) like the door (*vráta*).

Old against new over 105,000 spellings (hr500k, the golden corpus, the
documents, sources and tests of the repository) and the 24,763 sentences of
hr500k: 446 Croatian spellings and 2,320 sentences move, every one in a
form of the list or of a family named here; Serbian, Bosnian and Slovenian
read every spelling as before. Tests:
`a_croatian_testers_accents_of_2026_12_17`,
`croatian_readings_by_context_of_2026_12_17` in
`src/common/languages/tests.rs`.

**Ispuna, Hrvata, vatrogasci, kafanica, laganica, muškarci, policajci and nisi,
12 October 2026.**

Checked against the Institute of Croatian Language's *Školski rječnik*
(ŠR) and *Hrvatski jezični portal* (HJP). Where the web reader failed,
the public dictionary HTML was read directly. HJP's legacy `ẕ` in
*Hr̀vāt* was checked by rendering its official Libersina font: it is
short rising syllabic *r*, not a literal *z* or a falling accent.

| Word | Selected accent and inflection | Evidence and limits |
|------|-------------------------------|---------------------|
| ispuna | *ȉspuna, ȉspunē, ȉspune, ȉspūnā* | [ŠR](https://rjecnik.hr/search/?q=ispuna&strict=yes) explicitly marks the headword, G singular, N plural and G plural; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVlvXhI%3D) agrees on the headword. Initial short falling *i* extends through the noun cases. |
| Hrvata | *Hrváta*, from *Hr̀vāt*, N plural *Hrváti* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVtmXxU%3D) explicitly marks G singular and N plural. The regular oblique/plural forms use long rising *a*; the old broad stem incorrectly kept stress on *r*. *Hrvate* defaults to accusative plural; singular vocative is not disambiguated. The capitalized, lowercase and all-capital spellings share the correction. |
| vatrogasci | *vatrogásac, vatrogásca, vatrogásci*; G plural *vatrògāsācā*, V singular *vȁtrogāšče* | [ŠR](https://rjecnik.hr/search/?q=vatrogasac&strict=yes) explicitly supplies these forms; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19hURh8) agrees on nominative, regular obliques and plural genitive. The lost medial *a* must not erase the long rising root accent. |
| muškarci | *muškárac, muškárca, muškárci*; G plural *mùškārācā*, V singular *mȕškārče* | [ŠR](https://rjecnik.hr/search/?q=mu%C5%A1karac&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1dmXRc%3D) agree, including the retracted short rising genitive plural and initial short falling vocative. |
| policajci | *policájac, policájca, policájci*; G plural *polìcājācā*, V singular *pȍlicājče* | [ŠR](https://rjecnik.hr/search/?q=policajac&strict=yes) explicitly marks these forms. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVtiUBA%3D) agrees on the regular forms and plural genitive, but abbreviates the vocative ending; follow ŠR's explicit vocative accent. |
| nisi | *nísi*; also *nísam, níje, nísmo, níste, nísu* | [HJP nisam](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF1hXxY%3D) explicitly lists all six forms with long rising initial *i*. They retain an accent inside sentences. |
| kafanica, laganica | *kafaníca, laganíca* | Neither exact headword was found in ŠR or HJP. Long stressed *i* is the listener's explicit request, not an independently confirmed standard-dictionary accent. Rising tone follows the engine's native non-initial convention; case forms retain the requested root accent by analogy. The repeated *laganica* is one entry. |

Croatian continues to omit unstressed lengths: the rendered genitives are
*vatrògasaca, mùškaraca, polìcajaca*, while stressed long vowels remain long.
Exact noun paradigms leave longer derivatives alone. The noun *ȉspuni*
and the imperative *ìspuni* ([HJP ispuniti](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVlvXhM%3D))
use the existing clause-head noun/verb rule: *Ispuni obrazac* is verbal,
*u ispuni* nominal. Unmarked *ispune* defaults to the noun, as other exact
noun homographs do; an explicitly accented verbal reading remains possible.
The shared verb now records rising tone, and shared exact forms preserve
the verbal readings of *ispuni/ispune* outside Croatian's noun table.
This is a bounded homograph heuristic, not general syntactic parsing.

Frontend regressions cover the requested words, their case/person forms,
capitalization, phrases, noun/verb ambiguity and written/user-lexicon
overrides. Both recorded and formant voices use this frontend.

**Pivo, vino, sok, pelinkovac, medica and ćevap, 12 October 2026.**

This audit uses the Institute of Croatian Language's *Školski rječnik*
(ŠR) for accented principal forms, HJP for the less common drink/food
words, and the Institute's *Mrežnik* for *ćevapčić*. Sources were checked
on 12 October 2026; the ŠR pages were read directly because the web
search reader could not retrieve them.

| Word | Selected accent and inflection | Evidence and limits |
|------|-------------------------------|---------------------|
| pivo / piva | *pȋvo*, G singular and N plural *pȋva*, G plural *pȋvā* | [ŠR](https://rjecnik.hr/search/?q=pivo&strict=yes), [HJP](https://hjp.znanje.hr/index.php?id=eV1nXhI%3D&show=search_by_id). Long falling initial *i* throughout the neuter paradigm. The colloquial feminine forms *pive, pivi, pivama* receive the same root accent by analogy, not from a separate accented dictionary entry; [Sanda Ham's discussion](https://hkm.hr/ucimo-hrvatski/pijete-li-pivo-ili-pivu/) distinguishes regional feminine *piva* from standard neuter *pivo*. |
| vino / vina | *víno, vína, vínā* | [ŠR](https://rjecnik.hr/search/?q=vino&strict=yes), [HJP](https://hjp.znanje.hr/index.php?id=f19uURN0&show=search_by_id). Long rising initial *i*, retained in the regular cases. |
| sok | *sȏk*, G *sȍka*, N plural *sȍkovi*, G plural *sȍkōvā* | [ŠR](https://rjecnik.hr/search/?q=sok&strict=yes) explicitly gives the shortening and falling tone. [HJP](https://hjp.znanje.hr/index.php?id=d11hXhk%3D&show=search_by_id) instead has *sòkovi*. Follow ŠR; extend its short root to the remaining obliques and *soče*. |
| pelinkovac | *pèlīnkovac*, G *pèlīnkōvca* | [HJP](https://hjp.znanje.hr/index.php?id=eV9hXxE%3D&show=search_by_id): short rising initial *e*. Retain the root accent through the listed case spellings, including *pelinkovcem, pelinkovcima, pelinkovaca, pelinkovče*. |
| medica | *mèdica* | [HJP](https://hjp.znanje.hr/index.php?id=e1tiWxU%3D&show=search_by_id): short rising initial *e*, extended regularly to its case forms. HJP defines the regional honey-and-water drink (*gverc*); applying that accent to the modern honey liqueur uses the same word, not a separately verified liquor pronunciation. |
| ćevap | *ćèvāp*, plural *ćevápi*; obliques *ćevápa, ćevápu, ćevápom, ćevápima* | [HJP](https://hjp.znanje.hr/index.php?id=f1phXxI%3D&show=search_by_id) explicitly marks the nominative/plural alternation. The obliques follow the regular long-final-stem pattern. Unmarked *ćevape* defaults to A plural rather than V singular. |
| ćevapčić | *ćevàpčić, ćevàpčića, ćevàpčići* | [Mrežnik](https://rjecnik.hr/mreznik/cevapcic/) supplies the accented paradigm. Its short rising *a* must not inherit the long *á* of *ćevápi*. |

The entries are exact paradigms, leaving longer derivatives untouched
(Serbian and Bosnian have them since 23 December, I-88). As elsewhere in Croatian synthesis,
post-accent lengths are omitted; stressed quantity and tone are preserved.
Thus genitive plural *pȋvā/vínā* needs no separate contextual entry here.
Tests check all distinct case spellings, menu-style capitalization, vowel
length, tone, connected phrases and written/user override precedence.

**Razlikujemo, apsurdni, društvo and višednevni, 12 October 2026 follow-up.**

[ŠR razlikovati](https://rjecnik.hr/search/?q=razlikovati&strict=yes)
gives *rázlikovati, rázlikujēm, rázlikujū, rázlikūj, rázlikovao,
rázlikovān*: long rising initial *a* throughout. This selects
*rázlikujemo*. [HJP](https://hjp.znanje.hr/index.php?id=dltgXRE%3D&show=search_by_id)
agrees on the infinitive but has short *ràzlikujēm*; the Croatian
present follows ŠR. The existing `VERBS` class `t` on `r/a:zlikov`
handles the infinitive, active/passive forms and verbal nouns; the
bounded Croatian `r/a:zlikuj*` stem handles the present, imperative and
present participle without introducing a new conjugation class.

[ŠR apsurdan](https://rjecnik.hr/search/?q=apsurdan&strict=yes) and
[HJP](https://hjp.znanje.hr/index.php?id=el9hXg%3D%3D&show=search_by_id)
agree on *àpsurdan, àpsurdnī*: short rising initial *a*, where the
engine previously supplied neutral stress. Exact positive adjective
forms leave the comparative *apsùrdnijī* and its superlative alone.

For *društvo*, the listener explicitly selected HJP's long rising
[*drúštvo*](https://hjp.znanje.hr/index.php?id=fF9hXxE%3D&show=search_by_id).
This replaces the earlier short rising choice supported by
[ŠR](https://rjecnik.hr/search/?q=dru%C5%A1tvo&strict=yes) and
[Mrežnik](https://rjecnik.hr/mreznik/drustvo/), *drùštvo, drùštva,
drùštvu, drùštvom, drùštvima*. Long *u* now continues through the
regular cases. The distinct G plural *drȗštāvā* keeps its falling tone;
the alternative *drúštvā* is also long rising. Written *drùštvo*
continues to request the short variant.

The listener clarified that *višednevni* must have one accent on **VI**.
The Croatian adjective paradigm now has short falling *vȉšednevni*,
including *vȉšednevnog*. ŠR records *višèdnēvnī*, while Martinović and
Pudić, [“Naglasak pridjeva u govornoj praksi”, Tabula 11 (2013),
p. 152](https://hrcak.srce.hr/file/172721), contrast *višèdnēvnī* and
*vȉšednēvnī* in their questionnaire on accents used in speech.
The explicit listener choice overrides the ordinary time-compound
rule for this adjective only; *višemjesečni, petodnevni* and the
Serbian/Bosnian rules are unchanged. Written *višèdnevni* still selects
the other accent. Croatian still omits unstressed vowel lengths.
Frontend tests check position, tone, quantity, case/verb forms and
the contrasts above; synthesis tests compare the four requested words
and *višednevnog* with their explicitly accented equivalents.

**Višednevnog–Jugoslavija, 12 October 2026 follow-up.**

The Institute of Croatian Language's *Školski rječnik* supplies the
principal forms; HJP independently confirms the overlapping entries:

| Requested form | Dictionary accent and paradigm evidence |
| --- | --- |
| višednevnog | [ŠR višednevni](https://rjecnik.hr/search/?q=vi%C5%A1ednevni&strict=yes): *višèdnēvnī*, G *višèdnēvnōg(a)*. The existing time-compound rule matched this entry. The later listener clarification above selects *vȉšednevnog* instead. |
| sposobnosti | [ŠR sposobnost](https://rjecnik.hr/search/?q=sposobnost&strict=yes): *sposóbnōst*, G singular/N plural *sposóbnosti*, I *sposóbnošću/sposóbnosti*, G plural *sposóbnostī*. [HJP](https://hjp.znanje.hr/index.php?id=d1xjXxk%3D&show=search_by_id) agrees. Preserve long rising stress on the second *o*. |
| pojedine | [ŠR pojedini](https://rjecnik.hr/search/?q=pojedini&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?id=eVtnXxA%3D&show=search_by_id): *pojèdīnī*, G *pojèdīnōg(a)*, feminine *pojèdīnā*. The subsequent listener request below selects initial stress instead. Exact adjective forms leave *pojedìnac/pojedìnca* unchanged. |
| vještinu | [ŠR vještina](https://rjecnik.hr/search/?q=vje%C5%A1tina&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?id=f19vWhV1&show=search_by_id): *vještìna*, G singular *vještìnē*, N plural *vještìne*, but G plural *vještínā*. Accusative *vještìnu* and the regular oblique forms keep short rising *i*. The existing plural-genitive cue selects long *i* in *pet vještina / mnogo novih vještina*. |
| prvenstveno | [ŠR prvenstveno](https://rjecnik.hr/search/?q=prvenstveno&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?id=dl1mWhk%3D&show=search_by_id): *prvènstveno*, short rising *e*, after the initial syllabic *r*. |
| jugoslavija | [HJP Jugoslavija](https://hjp.znanje.hr/index.php?id=el9kXhA%3D&show=search_by_id): *Jugòslāvija*, short rising *o*. The regular singular cases retain it. Added to the Croatian place-name source table, with exact lowercase/all-capital fallback forms because the requested spelling has no common-word homograph. |

The original engine already gave *višèdnevnog*, but produced initial
short stress for *sposobnosti, vještinu, prvenstveno*, stressed the *i* in
*pojedine*, and stressed the *a* in *Jugoslavija*. The corrections are
Croatian-specific. As elsewhere in this voice, dictionary post-accent
lengths are omitted; that correction initially rendered *pojèdine*, and
*Jugòslavija* still follows the dictionary. Stressed length
is retained in *sposóbnosti* and genitive plural *vještína*. The isolated
spelling *vještina* defaults to singular. This is a bounded context cue,
not a full case parser; written accents and user lexicon entries override
it. Tests cover all six requested forms, their regular inflections,
capitalization, the distinct noun *pojedinac*, and the genitive-plural
quantity and override behavior.

**Svetac, sveci and nadati/ponadati, 12 October 2026 follow-up.**

The requested forms were checked against the Institute's dictionaries
and HJP, including the principal inflected forms:

| Forms | Evidence and selected accent |
| --- | --- |
| svetac, sveci | [ŠR svetac](https://rjecnik.hr/search/?q=svetac&strict=yes): *svétac*, G *svétca*, V *svȇtče*, N plural *svétci*, G plural *svȇtācā*. [HJP](https://hjp.znanje.hr/index.php?id=d1ljXBA%3D&show=search_by_id) also gives *svétac*, G *svéca*, N plural *svéci*, and lists both spellings of the inflections. Keep long rising *e* in the regular cases, long falling *e* in the singular vocative and plural genitive. |
| nadati | [ŠR nadati se](https://rjecnik.hr/search/?q=nadati%20se&strict=yes), [Mrežnik](https://rjecnik.hr/mreznik/nadati-se/) and [HJP](https://hjp.znanje.hr/index.php?id=e1diWxY%3D&show=search_by_id): *nádati*, *nádao/nádala*, but present *nȃdām* and imperative *nȃdāj*. ŠR/Mrežnik explicitly retain rising tone in *nádajū* and *nádajūći*. |
| ponadati, ponadali | [ŠR ponadati se](https://rjecnik.hr/search/?q=ponadati%20se&strict=yes): *ponádati*, *ponádao*, present *pònādām*, third-person plural *ponádajū*, imperative *pònādāj*. [HJP](https://hjp.znanje.hr/index.php?id=eVpmURE%3D&show=search_by_id) agrees on the infinitive, present and active participle. The regular active plural *ponádali* retains long rising stress on *na-*. |

Previously the engine shortened every requested stressed vowel, defaulted
to neutral tone in *svetac/sveci/nadati*, and misplaced stress in
*ponadaju*. Exact noun cases and whole verb stems now supply the accents;
the Croatian present/imperative of *nadati* has exact falling-tone
exceptions. As elsewhere, Croatian omits unstressed lengths (*svȇtaca*,
*nȃdam*, *pònadam*) while preserving stressed length.

The noun [náda](https://rjecnik.hr/search/?q=nada&strict=yes) must remain
rising. An adjacent *se* selects verbal *nȃda*, except when the following
word is a recognized verb (*Nada se nadala*, *nada se pojavila*).
Capitalized names inside a clause and user-supplied accents are preserved.
This is a bounded context cue, not full syntactic analysis. Unmarked
*nadati* defaults to “hope”; HJP's separate short-rising
[nàdati se](https://hjp.znanje.hr/index.php?id=e1diWxU%3D&show=search_by_id)
(“set off”, “present itself”) can still be requested with written accents.
Likewise, ambiguous *nadah* defaults to aorist *nádah*; written *nȃdah*
selects the imperfect. Tests cover the requested words, noun spelling
variants, verb inflections, the noun/verb contrast, explicit and user
overrides, and synthesis equivalence with accented text.

**Pojedini and ostare, 12 October 2026 follow-up.**

The listener explicitly requested stress on *po-* in *pojedini*. Both
[ŠR](https://rjecnik.hr/search/?q=pojedini&strict=yes) and
[HJP](https://hjp.znanje.hr/index.php?id=eVtnXxA%3D&show=search_by_id)
were checked again and give *pojèdīnī*, on *je-*. The Croatian adjective
paradigm now implements the requested initial stress as short falling
*pȍjedini, pȍjedine, pȍjedinima*. This is a listener preference, not a
dictionary-confirmed standard accent; the listener specified position,
and short falling tone is the implementation choice. Exact forms preserve
the separate noun *pojedìnac*. Written *pojèdini* still selects the
dictionary stress.

For *ostare*, [ŠR ostarjeti](https://rjecnik.hr/search/?q=ostarjeti&strict=yes)
explicitly lists *òstarīm, òstarē, òstari, òstarjeh, òstario,
òstarjela/òstarjelo/òstarjeli*.
[HJP ostarjeti](https://hjp.znanje.hr/index.php?id=eFhhXBc%3D&show=search_by_id)
agrees on the headword, present and active participle; its
[ostariti](https://hjp.znanje.hr/index.php?id=eFhhXBU%3D&show=search_by_id)
entry has the same initial short rising accent. Thus the *a* is short and
unstressed. The former engine output *ostáre* is corrected with the whole
verb stem `/ostar=i`, covering the shared present, imperative and *-iti*
forms. A bounded Croatian `/ostarje*` entry supplies the *-jeti* infinitive,
future stem, active participles, aorist and past adverb without extending
the correction to longer derivatives such as *ostarjelost*.

Croatian still omits unstressed lengths, hence the rendered *òstare*
rather than dictionary *òstarē*. This does not change stressed quantity.
The Institute's [accent notation](https://pravopis.hr/pravilo/znakovi-za-naglaske-i-duzinu/80/)
distinguishes the grave sign (short rising) from the macron (post-accent
length). Frontend tests cover verb forms, short *a*, capitalization and
explicit accents; synthesis tests compare both words and representative
inflections with their explicitly accented equivalents.

**Žal and ulaganje, 12 October 2026 follow-up.**

[ŠR žal](https://rjecnik.hr/search/?q=%C5%BEal&strict=yes) distinguishes
two nouns with the same long falling nominative *žȃl*: shore (G *žála*,
N plural *žálovi/žáli*, G plural *žálōvā/žálā*) and regret (G *žȃla*).
HJP confirms the two long falling headwords for
[regret](https://hjp.znanje.hr/index.php?id=f15iXhl8&show=search_by_id) and
[shore](https://hjp.znanje.hr/index.php?id=f15iXhl9&show=search_by_id), but
marks the shore's short plural *žȃli*, unlike ŠR's *žáli*.

The engine now lengthens *žal*. Ambiguous masculine singular obliques
*žala/žalu/žalom* default to the regret noun's falling accent, extending
its cited genitive by the regular paradigm. Long plural forms use the
shore reading's rising *žálov-*. No semantic classifier is introduced:
shore readings of the ambiguous singulars can be supplied with written
accents or user entries. Neither *žali* nor *žale* is added as an exact
noun form, because these spellings commonly belong to the short-vowel
verb *žaliti*. Feminine declension of the regret noun is likewise not
forced onto those homographs. Exact entries do not reach *žalac*.

[ŠR ulaganje](https://rjecnik.hr/search/?q=ulaganje&strict=yes) explicitly
gives *ulágānje*, G singular and N plural *ulágānja*, G plural *ulágānjā*.
The corrected noun and its regular cases have long rising stress on the
first *a*. Croatian continues to omit the following unstressed length,
rendering *uláganje*. Exact noun forms do not change the distinct
present/passive accents of *ulagati*. Regression tests cover quantity,
tone, case forms, capitalization, written shore accents and the absence
of noun-induced length in *žali/žale*.

**Vrag, mrak and zrak, 12 October 2026 follow-up.**

[ŠR vrag](https://rjecnik.hr/search/?q=vrag&strict=yes),
[mrak](https://rjecnik.hr/search/?q=mrak&strict=yes) and
[zrak](https://rjecnik.hr/search/?q=zrak&strict=yes) all specify long falling
*a*: *vrȃg, mrȃk, zrȃk*, with G singular *vrȃga, mrȃka, zrȃka* but
L singular *vrágu, mráku, zráku*. Exact noun entries fix the previously
short vowel. The existing locative-preposition cue, allowing up to two
agreeing modifiers, now handles these three nouns too; dative uses such
as *k vragu* and *prema mraku* retain the falling accent. ŠR explicitly
gives *vrȃže*, plural *vrȁgovi/vrȃzi* and G plural *vrȁgōvā/vrágā*;
the existing plural-genitive cue selects *vrágā* in *pet vraga*.

HJP confirms the three headwords:
[vrag](https://hjp.znanje.hr/index.php?id=f19vUBB%2F&show=search_by_id),
[mrak](https://hjp.znanje.hr/index.php?id=e1hjWRE%3D&show=search_by_id),
[zrak](https://hjp.znanje.hr/index.php?id=f15iXRJ%2F&show=search_by_id).
It also explicitly supplies plural *mrȁkovi* and literary *mrȃci*.
The long plural's other cases follow its regular stem; no accents are
guessed for the rare short-plural oblique forms. The mass nouns' rare
vocatives *mrače/zrače* are not added as exact entries because those
spellings also occur as verbs.

The noun [ŠR zraka](https://rjecnik.hr/search/?q=zraka&strict=yes), meaning
a ray, differs: *zrȁka*, G *zrȁkē*, DL *zrȁci*, N plural *zrȁke*,
G plural *zrȃkā*. The spellings *zraka/zraku/zrakom* default to air;
a small explicit set of adjacent feminine determiners and optical
adjectives selects the short falling ray reading (*jedna zraka*,
*sunčeva zraka*, *na lasersku zraku*, *tom zrakom*). This is a bounded
cue, not general grammatical or semantic analysis; unsupported contexts
retain the default and can be specified with written/user accents.
Unambiguous ray forms are short; *pet sunčevih zraka* retains long *a*.
The older masculine ray sense of *zrak* is not independently parsed.

Regression tests check stressed quantity, tone, the recorded plural
contrasts, locative versus dative, the air/ray distinction and explicit
and user-entry precedence. Croatian continues to omit unstressed length.

**Rastegnuti, protegnuti and pošiljatelj, 12 October 2026 follow-up.**

[ŠR rastegnuti](https://rjecnik.hr/search/?q=rastegnuti&strict=yes) and
[ŠR protegnuti](https://rjecnik.hr/search/?q=protegnuti&strict=yes) explicitly
give *rastégnuti/protégnuti*, imperative *rastégni/protégni*, active
*rastégnuo/protégnuo* and aorist *rastégnuh/protégnuh*. Their presents are
*ràstēgnēm/pròtēgnēm* (third plural *ràstēgnū/pròtēgnū*) and passives
*ràstēgnūt/pròtēgnūt*. HJP confirms the infinitives, presents and passives
for [rastegnuti](https://hjp.znanje.hr/index.php?id=dltmWhE%3D&show=search_by_id)
and [protegnuti](https://hjp.znanje.hr/index.php?id=dl5iUBM%3D&show=search_by_id).
Two whole-stem `VERBS` entries use the existing `-nuti` conjugation and
present/passive retraction, including Croatian, just like *zategnuti*.
No generic rule is widened to other prefixed verbs or derivatives.
The existing homograph defaults described below for *zategnuti* also
apply here; contracted active variants are not assigned guessed accents.

[ŠR pošiljatelj](https://rjecnik.hr/search/?q=po%C5%A1iljatelj&strict=yes)
gives *pošìljatelj*, G *pošìljatelja*, N plural *pošìljatelji* and
G plural *pošìljatēljā*. Exact noun forms keep short rising *i*, with
the remaining cases following the regular paradigm. This does not
extend to related adjectives or the feminine noun.

As elsewhere in Croatian, unstressed lengths are omitted while stressed
quantity and tone are retained. Regression coverage checks the supplied
words, all present persons, imperative and participial forms, the noun's
case forms and sentence-initial capitalization.

**Zvučna, anketa, zategnuti, kriva and Drina, 12 October 2026 follow-up.**

The primary source for the common words is the Institute's *Školski rječnik
hrvatskoga jezika*. HJP confirms the adjective headwords, the verb's accent
shift and the river name. The implementation preserves stressed quantity
and tone but omits unstressed length in Croatian, as elsewhere in this voice.

| Supplied word | Dictionary evidence and implementation |
| --- | --- |
| zvučna | [ŠR zvučan](https://rjecnik.hr/search/?q=zvu%C4%8Dan&strict=yes): *zvȗčan*, G and feminine *zvúčna*, neuter *zvȗčno*, definite *zvȗčnī*, comparative *zvùčnijī*. Use the indefinite feminine for isolated *zvučna*; keep the falling accent of the definite paradigm and the short rising comparative separately. |
| anketa | [ŠR anketa](https://rjecnik.hr/search/?q=anketa&strict=yes): *ankèta*, G *ankètē*, N plural *ankète*, G plural *ankétā*. Exact forms retain short rising *e*, and the existing plural-genitive cue selects long rising *e* in *pet anketa*, *nekoliko anketa* and *pet novih anketa*. |
| zategnuti | [ŠR zategnuti](https://rjecnik.hr/search/?q=zategnuti&strict=yes): *zatégnuti*, imperative *zatégni*, active *zatégnuo*, aorist *zatégnuh*, but present *zàtēgnēm*, third plural *zàtēgnū* and passive *zàtēgnūt*. One whole-stem `VERBS` entry generates the regular forms and retracts present/passive stress in Croatian too. [HJP](https://hjp.znanje.hr/index.php?id=f15kURh8&show=search_by_id) also gives contracted active *zàtēgao/zàtēgla*, encoded as exact exceptions. |
| kriva | [ŠR kriv](https://rjecnik.hr/search/?q=kriv&strict=yes): *krȋv*, G and feminine *kríva*, neuter *krȋvo*, definite *krȋvī*, comparative *krȉvljī*. Separate exact forms preserve those contrasts without reaching *krivac* or *krivica*. |
| Drina | [HJP Drina](https://hjp.znanje.hr/index.php?id=fF9jURA%3D&show=search_by_id) confirms *Drína*. The existing place-name entry already gives long rising *i*, including its generated case forms, and needs no correction. Regression tests now cover *Drina, Drine, Drini, Drinu, Drinom*. |

Unaccented adjective spellings are ambiguous: indefinite feminine
*zvúčna/kríva* and definite *zvȗčnā/krȋvā* cannot be distinguished in
isolation. Other ambiguous positive forms default to the definite accent;
the frontend does not infer adjective definiteness from arbitrary syntax.
Written accents and user entries remain authoritative. Similarly,
*zategnuti* defaults to the infinitive, *zategnu* to the present, and
*zategnut* to the passive; the homographic plural/definite passive,
second/third-person aorist and shortened future infinitive are not parsed
contextually. The remaining noun cases and adjective endings extend the
principal forms by their regular paradigms, rather than claiming that
every surface form is separately accented in the sources.

Proper names still require capitalization: lowercase *drina* does not
activate the place-name table. No common-word entry is added to bypass
that project-wide rule. Tests check the corrected forms' stress, tone and
quantity, the genitive-plural cue, and written/user accent precedence.

**Kriminalac and dosije, 12 October 2026 follow-up.**

[Školski rječnik](https://rjecnik.hr/search/?q=kriminalac&strict=yes)
and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elhiWRM%3D)
agree on *kriminálac*, G *kriminálca*, N plural *kriminálci*,
V *krȉminālče*, and G plural *krimìnālācā*. The remaining oblique
forms follow *kriminálc-*; exact entries keep these three accent patterns
separate and do not spread the noun's accent to *kriminalan*.

The requested spelling *dosije* is not the headword in either Croatian
dictionary consulted: [ŠR](https://rjecnik.hr/search/?q=dosje&strict=yes)
and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF9mWhg%3D)
list *dòsjē*, G *dosjèa*, instead. For the exact spelling, the original
page image of [Rečnik srpskoga jezika, Matica srpska (2011), printed p. 294](https://archive.org/details/recnik-srpskoga-jezika-2011/page/n295/mode/1up)
was inspected: it prints *dosìjē*, G *dosijèa* (Cyrillic *досѝјē*,
ending *-èа*). Do not infer its accent from the shorter Croatian form or
read its *ije* as a jat diphthong: it has three syllables, *do-si-je*.
The entry preserves the user's spelling. The Croatian voice renders
*dosìje*, omitting only the unstressed final length under its existing
policy. Other oblique forms (*dosijèu, dosijèom, dosijèi, dosijèe,
dosijèima*) follow the printed oblique stem; they are paradigm-based
inferences, not separately accented quotations. The homographic spelling
*dosijea* defaults to the sourced G singular; no unverified G-plural
accent is introduced here.

Regression cases verify position, tone, quantity and syllable count in
both requested words and these inflections, including the short vowels
in *krimìnalaca* and *krȉminalče* under the Croatian length policy.

**Collected words, 12 October 2026 (očajnički–povucite).**

The Institute's [Školski rječnik](https://rjecnik.hr/) supplies the primary
Croatian accents and principal forms, cross-checked against HJP. Its
[school grammar](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguishes position, tone and quantity: a monosyllable has falling
accent, but that alone does not tell us whether its vowel is long.
The entries below preserve all three properties. Dictionary macrons are
shown for reference; Croatian synthesis retains its existing omission of
unstressed length. Thus dictionary *póstojī* is rendered *póstoji*, while
its stressed first vowel remains long.

| Requested form | Selected dictionary accent and paradigm | Evidence |
|---|---|---|
| očajnički | *ȍčājničkī*, also *ȍčājničkā, ȍčājničkō* | [ŠR](https://rjecnik.hr/search/?q=o%C4%8Dajni%C4%8Dki&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFtlXRE%3D) agree. The adjective's exact case forms keep initial short falling *o*; the adverb has the same stress and is identical under the existing unstressed-length policy. |
| ispraviti | *ìspraviti, ìspravīm, ìspravi, ìspravio, ìspravljen* | [ŠR](https://rjecnik.hr/search/?q=ispraviti&strict=yes) explicitly accents the principal forms; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVluXxU%3D) agrees. One regular verb entry supplies the inflections. |
| budućnost | *budúćnōst, budúćnosti, budúćnošću* | [ŠR](https://rjecnik.hr/search/?q=budu%C4%87nost&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15hUBk%3D); plural *budúćnostima* follows that stem. |
| razočaranja | *razočaránja*, from *razočaránje*; G plural *razočaránjā* | [ŠR](https://rjecnik.hr/search/?q=razo%C4%8Daranje&strict=yes) explicitly accents the headword and these forms. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dltuWxU%3D) instead has *razočáranje*. Prefer ŠR for Croatian; do not describe the sources as agreeing. |
| pomislio | *pòmislio*, from *pòmisliti*; *pòmislīm, pòmisli* | [ŠR](https://rjecnik.hr/search/?q=pomisliti&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVtvXhc%3D) explicitly mark the participle. Feminine/plural participles retain the same accent through the regular verb rule. |
| postoji | *póstojī*, from *póstojati, póstojīm, póstojē*; imperative *póstōj*, participle *póstojao* | [ŠR](https://rjecnik.hr/search/?q=postojati&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVlmWxY%3D). The requested third person follows the present paradigm. [ŠR postojanje](https://rjecnik.hr/search/?q=postojanje&strict=yes) confirms *póstojānje*. Exact forms accommodate the mixed -ati/-im/-j paradigm without reaching the adjective *postojan*. |
| viri | *vírī*, from *víriti, vírīm, vírē*; imperative *víri*, participle *vírio* | [ŠR](https://rjecnik.hr/search/?q=viriti&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19uUBJ1); the requested third person follows the present paradigm. This verb must not take the noun's falling tone. |
| vir | *vȋr, vȋra, vȋrom*, but locative *víru* and plural *vȉrovi* | [ŠR](https://rjecnik.hr/search/?q=vir&strict=yes) explicitly supplies G/L/I and N/G plural. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19uURl1) agrees on *vȋr* but gives plural *vírovi*; Croatian follows ŠR. Unmarked *viru* defaults to dative *vȋru*. |
| sunce | *sȗnce, sȗnca*, G plural *sȕnācā/sȗncā* | [ŠR](https://rjecnik.hr/search/?q=sunce&strict=yes) confirms long falling *u* and both G plural spellings. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1puXhQ%3D) agrees; its legacy font encodes the long accented *u* as `ẉ` in extracted text. Other cases follow the stem, including capitalized *Sunce*. |
| noć | *nȏć*; G singular / N plural *nȍći*, I *nȍću/nȍći*, L singular *nòći*, G plural *nòćī*, D/L/I plural *nòćima* | [ŠR](https://rjecnik.hr/search/?q=no%C4%87&strict=yes) explicitly distinguishes these forms. The existing standalone *nȏć* was already correct; the inflections needed tone and case handling. |
| trud | *trȗd, trúda, trúdovi/trúdi* | [ŠR](https://rjecnik.hr/search/?q=trud&strict=yes) supplies these principal forms; other oblique forms follow the rising stem. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19lXBh4) agrees on the headword but gives alternative short plural *trȗdi*. Exact singular and expanded-plural entries avoid taking over *trudi/trude*, also finite forms of [truditi se](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19lXBl%2B); those ambiguous spellings are not disambiguated by this audit. |
| povucite | *povúcite*, plural of imperative *povúci*; *pòvūći, povúčem, povúkū, pòvūkao, povùčen* | [ŠR](https://rjecnik.hr/search/?q=povu%C4%87i&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVlhUBU%3D). Both explicitly mark singular *povúci*; *povúcimo/povúcite* retain that imperative stem. Exact irregular forms keep infinitive/active, present/imperative, and passive accents separate. |

Forms not individually printed with accents above are paradigm-based
inflections, not additional direct quotations. Exact Croatian noun and
adjective entries avoid spreading accents to derivatives. The existing
regular verb machinery handles *ispraviti, pomisliti, viriti*.

The existing Croatian locative cue also selects *víru* after a governing
*u/na/o/po/pri*, across up to two agreeing modifiers. A separate branch
selects short rising *nòći* in such locative contexts and after plural
quantity cues (*pet noći, nekoliko noći, pet dugih noći*). It must not
lengthen the vowel as the *víru* rule does. These remain local heuristics,
not a full syntactic parser: *noći* defaults to short falling without a
cue, and an ambiguous prepositional phrase can still need an explicit
accent. Written accents and user exact/stem/verb entries retain priority.
Tests in `src/common/languages/tests.rs` cover the twelve requested forms,
related inflections, context, stressed quantity and override precedence.

The Croatian *pobjednik* and *pobjednički* paradigms were checked on
8 October 2026 against [HJP's *pòbjednīk*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxmXxU%3D)
and [*pòbjedničkī*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxmXxM%3D).
Both retain short rising *o*: *pòbjednik, pòbjednika, pòbjedniku,
pòbjednikom, pòbjedniče, pòbjednici, pòbjednicima, pòbjednike* and
*pòbjednička, pòbjedničko, pòbjedničkoj, pòbjedničkima*, etc.
Exact noun and adjective paradigms prevent suffix rules from moving the
accent onto *-jed-* or *-nik-* and do not reach other derivatives.
As elsewhere in Croatian, the entries omit unstressed lengths.

The Croatian entries for *sučelje* and *otići* were checked on 8 October 2026.
[HJP gives *súčēlje*](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1pjWBU%3D),
with long rising *u*; its exact case forms share that accent.
[HJP gives *òtīći, òtišao, òtišla*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFdmXhI%3D),
with short rising *o*, agreeing with
[Školski rječnik's *òtīći, òtišao*](https://rjecnik.hr/search/?q=oti%C4%87i&strict=yes).
The irregular participle is listed as *òtišao, òtišla, òtišlo, òtišli, òtišle*,
alongside the past adverb *òtišāvši*, rather than guessed by a suffix rule.
These exact entries do not reach *sučèliti* or the imperative *otíđi*.
Unstressed lengths follow the Croatian voice's existing policy, so it says
*súčelje, òtići, òtišavši* while preserving the stressed vowel's length and tone.

The full noun paradigms of *sat* and *rad* were checked on 8 October 2026
against [Školski rječnik: sat](https://rjecnik.hr/search/?q=sat&strict=yes)
and [rad](https://rjecnik.hr/search/?q=rad&strict=yes), cross-checked with
[HJP: sat](https://hjp.znanje.hr/index.php?show=search_by_id&id=dldvWhI%3D)
and [rad](https://hjp.znanje.hr/index.php?show=search_by_id&id=dl1vXhE%3D).
The singular has *sȃt, sȃta, sȃtu, sȃte, sȃtom* and
*rȃd, rȃda, rȃdu, rȃde, rȃdom*, except for locative *sátu, rádu*.
The short plural has N/V *sȃti*, G *sátī*, A *sȃte*, D/L/I *sátima*
(also discussed by [Kapović, Filologija 54 (2010)](https://hrcak.srce.hr/file/77788)).
The expanded plurals have short falling accents: *sȁtovi, sȁtove,
sȁtovima, sȁtōvā* and *rȁdovi, rȁdove, rȁdovima, rȁdōvā*.
Croatian continues to omit unstressed lengths (*sáti, sȁtova, rȁdova*).

These are exact forms, so they do not spread to unrelated derivatives.
The front end selects locative *sátu/rádu* after *u, na, o, po, pri*, also
across up to two adjacent modifiers with dative/locative endings
(*o svom novom rádu*). It selects genitive *sáti* after numbers from five
upward, common quantity/genitive cues (*nekoliko sáti, raspored sáti*),
an adjacent *-ih* modifier (*do kasnih sáti*), and in *koliko je sáti*.
These are limited context heuristics, not a syntactic parser: without such
cues the defaults remain dative *sȃtu/rȃdu* and nominative *sȃti*.
Written accents and user accent entries take precedence over these rules.
The homographic adjective *rȁd* ‘willing’ and personal names require an
explicit accent or user entry. The noun's vocative *rȃde* also matches the
stressed vowel of present *rȃdē* ‘they work’; the rest of *raditi* is a
separate verb paradigm.

The collected Croatian words reviewed on 11 October 2026 use the following
accents. The output column follows the Croatian voice's existing omission
of unstressed lengths; a dictionary's *strȕčnjācima*, for example, becomes
*strȕčnjacima*, while a stressed long vowel remains long. Inflected forms
derived from a dictionary's paradigm are identified separately from forms
that the source actually prints with accents.

| Requested forms | Croatian output | Dictionary evidence |
|---|---|---|
| pomagalima | *pomágalima* | [Školski rječnik](https://rjecnik.hr/search/?q=pomagalo&strict=yes) gives *pomágalo*, G singular and N plural *pomágala*; D/L/I plural retains this stem accent. |
| nastradalim, nastradaloj, nastradalima | *nastrádalim, nastrádaloj, nastrádalima* | [Školski rječnik](https://rjecnik.hr/search/?q=nastradati&strict=yes) gives *nastrádati, nastrádao*. These adjectival forms retain the participle's accent; their endings follow [Institut's adjective paradigm](https://gramatika.hr/pravilo/opisni-pridjevi/21/). They are inflections, not separately accented dictionary citations. |
| kontakata | *kòntakata* | [Školski rječnik](https://rjecnik.hr/search/?q=kontakt&strict=yes) explicitly gives G plural *kòntakātā*, alongside *kȍntāktā*; singular *kòntakt, kòntakta* and N plural *kòntakti* retain the short rising accent. |
| Riječanka, Riječanin | *Rijéčanka, Rijéčanin* | [HJP](https://hjp.znanje.hr/index.php?id=dllgXBc%3D&show=search_by_id) explicitly gives *Rijéčanin, Rijéčānka*, N plural *Rijéčani*. Other cases retain this stem accent. The supplied lowercase spellings receive the same pronunciation. |
| prostire | *pròstire* | [Školski rječnik](https://rjecnik.hr/search/?q=prostirati&strict=yes) gives *pròstirati, pròstirēm, pròstirū*; regular present inflection yields third-person singular *pròstirē*. |
| pronađe, pronaći | *prònađe, prònaći* | [Školski rječnik](https://rjecnik.hr/search/?q=prona%C4%87i&strict=yes) gives *prònāći, prònāđēm*; third-person singular *prònāđē* follows the present paradigm. Its imperative *pronáđi* has a different accent. |
| pribadača | *pribàdača* | [Školski rječnik](https://rjecnik.hr/search/?q=pribada%C4%8Da&strict=yes) directly gives *pribàdača*, G singular *pribàdačē*, N plural *pribàdače* and G plural *pribàdāčā*. |
| odgovornostima | *odgovórnostima* | [Školski rječnik](https://rjecnik.hr/search/?q=odgovornost&strict=yes) gives *odgovórnōst, odgovórnosti, odgovórnošću*; D/L/I plural retains the long rising stem accent and short *-ost-*. |
| logopedi | *logopédi* | [Školski rječnik](https://rjecnik.hr/search/?q=logoped&strict=yes) directly gives *logòpēd*, G *logopéda*, N plural *logopédi*, and the distinct vocative *lȍgopēde*. |
| nas, vas | short *a* | The user's explicit preference sets short *a* by default. [Školski rječnik: mi](https://rjecnik.hr/search/?q=mi&strict=yes) and [vi](https://rjecnik.hr/search/?q=vi&strict=yes) distinguish stressed *nȃs, vȃs* from unstressed clitics *nas, vas*; the short default is a voice preference, not a claim that isolated dictionary forms have short accents. |
| tumačenje | *tumáčenje* | [Školski rječnik](https://rjecnik.hr/search/?q=tuma%C4%8Denje&strict=yes) directly gives *tumáčēnje*, G *tumáčēnja*; the noun keeps long rising *a*. |
| pedijatri | *pedìjatri* | [Školski rječnik](https://rjecnik.hr/search/?q=pedijatar&strict=yes) directly gives *pedìjātar*, G *pedìjātra*, N plural *pedìjātri*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eV9gWBI%3D) also lists the alternative *pedijȃtar*; this cycle follows Školski rječnik's short rising *i*. |
| svijetloplavo | *svijetloplávo* | [Školski rječnik](https://rjecnik.hr/search/?q=svijetloplav&strict=yes) explicitly distinguishes masculine *svijétloplāv*, feminine *svijetlopláva*, neuter *svijetloplávo* and definite *svijétloplāvī*. The headword's accent therefore cannot be applied to the entire adjective stem. |
| stručnjacima | *strȕčnjacima* | [Školski rječnik](https://rjecnik.hr/search/?q=stru%C4%8Dnjak&strict=yes) gives *strȕčnjāk, strȕčnjāka, strȕčnjāci*; D/L/I plural retains short falling *u*. [HJP](https://hjp.znanje.hr/index.php?id=d1pkWRg%3D&show=search_by_id) agrees on the stem accent and unstressed length. |

For this cycle, Školski rječnik supplies the Croatian default where the two
dictionaries differ: it has *pomágalo* against [HJP's *pomàgalo*](https://hjp.znanje.hr/index.php?id=eVtvWRY%3D&show=search_by_id),
and G plural *kòntakātā* against [HJP's *kȍntakātā*](https://hjp.znanje.hr/index.php?id=elpiUBk%3D&show=search_by_id).
These are documented choices between sources, not unanimous attestations.
The noun paradigms prevent the generic long-stem rules from producing
*pomagálima, kontakáta* or *stručnjácima*. In particular, *stručnjak* is a
lexical exception to the moving accent of words such as *čarobnjak*.

The same cycle also corrects the positive adjective *komplìciran* through
its gender and case forms (*komplìcirana, komplìcirano, komplìciranoj,
komplìciranima*). [Školski rječnik](https://rjecnik.hr/search/?q=kompliciran&strict=yes)
prints *komplìcīrān*, its inflected stem and the comparative *komplicirànijī*;
[HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhM%3D)
agrees on the short rising first *i*, although its unstressed lengths
differ. HJP also directly gives the adverb
[*komplìcīrano*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhQ%3D)
and noun [*komplìcīranōst*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhU%3D).
Exact positive adjective and noun paradigms keep that accent without
catching the verb *komplicírati* or comparative *kompliciràniji*. As above,
Croatian omits the dictionaries' unstressed lengths.

The Croatian *tiflo-* rule is the listener's explicitly chosen pronunciation
for **every compound beginning with this element**, including established
dictionary words. Each component receives its own accent: *tȉflo* plus the
ordinary pronunciation of the remaining word. This is a pronunciation
preference, not the accentuation recorded for the complete compounds in
HJP: [*tiflòlog*](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nWxd5),
[*tiflològija*](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nWxd6)
and [*tiflòloškī*](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nWxd7)
have one dictionary accent. [Tiflonova's own website](https://tiflonova.hr/)
explains its name as TIFLO plus NOVA, but does not mark pronunciation;
it supports that division of the name, not a prescribed accent.

`Frontend::process()` normalizes lowercase, uppercase and inner capitals
(*tiflonova, TIFLONOVA, TifloNova*) before splitting after *tiflo*. The tail
must be nonempty and contain a vowel or syllabic *r*. Both parts then pass
through the ordinary pronunciation and accent rules. The tail's
`joined = true` keeps both components under one word number, with no new
word boundary, pause or word-initial lengthening between them. Thus this
is two accents within one prosodic word, not two space-separated words.
The prefix's short falling *i* is the listener's choice; the component
*tèhnika*, including D/L *tèhnici*, is attested by
[Školski rječnik](https://rjecnik.hr/search/?q=tehnika&strict=yes).
Written accent marks and the user's whole-compound exact, stem and verb
entries take precedence over the split. The rule applies only to Croatian.

**Testament–nogomet: accent audit, 11 October 2026.**
Checked the Institute's *Školski rječnik hrvatskoga jezika* (ŠR) against
HJP's accented headwords and principal forms. As in the other audits,
prefer ŠR when the dictionaries disagree. The Institute's
[accent guidance](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguishes stress position, tone, stressed quantity and post-accent
length; general distribution rules alone do not determine a word's accent.
The table uses **dictionary notation**. The Croatian voice continues to
omit unstressed lengths, so *pòklanjām* is rendered *pòklanjam*, while
stressed long vowels in *sažétak, salóna, pedikéra* remain long.

| Requested family | Selected accent and inflection | Evidence |
|---|---|---|
| testament | *testàment, testàmenta, testàmenti, testàmenātā* | [ŠR](https://rjecnik.hr/search/?q=testament&strict=yes) explicitly accents these principal forms. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nWRZ8) also lists the alternative final falling *testamȅnt*; the default follows ŠR. |
| bogatstvo | *bògatstvo, bògatstva, bògatstāvā/bògātstvā* | [ŠR](https://rjecnik.hr/search/?q=bogatstvo&strict=yes) has initial short rising *o* throughout. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1dhXw%3D%3D) instead gives *bogàtstvo*, with G plural *bogàtstāvā/bogátstvā*. This is a documented source choice, not agreement between dictionaries. |
| sažetak / sažeci | *sažétak, sažétka, sažéci/sažétci*, but G plural *sàžētākā* | [ŠR](https://rjecnik.hr/search/?q=sa%C5%BEetak&strict=yes) prints *sažétci*; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dlZnWhg%3D) prints *sažéci*. Both agree on the moving accent in G plural. Support both plural spellings and their D/L/I forms. |
| salon / salona | *sàlōn → salóna, salóni, salónā*; adjective *sàlōnskī* | [ŠR salon](https://rjecnik.hr/search/?q=salon&strict=yes), [salonski](https://rjecnik.hr/search/?q=salonski&strict=yes), and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dldkWhk%3D). The noun's inflected long rising *o* must not spread to the adjective. |
| pediker / pedikerski | *pedìkēr → pedikéra*; adjective *pedìkērskī* | [HJP pediker](https://hjp.znanje.hr/index.php?show=search_by_id&id=eV9gWBk%3D) explicitly accents G and V *pȅdikēru*. [HJP pedikerski](https://hjp.znanje.hr/index.php?show=search_by_id&id=eV9gWxE%3D) retains short rising *i*. ŠR returned no entries for these headwords. Other noun cases follow the oblique stem, adjective cases its fixed accent. |
| poklanjam | *pòklanjām*, also *pòklanjati, pòklanjajū, pòklanjāj, pòklanjao, pòklanjān* | [ŠR](https://rjecnik.hr/search/?q=poklanjati&strict=yes) explicitly prints these forms; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVtkWxk%3D) agrees and gives *pòklanjānje*. A single regular verb entry generates the forms. |
| obzirom | *ȍbzīrom*, like *ȍbzīr, ȍbzīra, ȍbzīri* | [ŠR](https://rjecnik.hr/search/?q=obzir&strict=yes) explicitly accents the instrumental. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFtkXBg%3D) agrees on the headword. Initial short falling *o* remains in *s obzirom na*. |
| medicinska | *medìcīnskā*, like *medìcīnskī, medìcīnskō* | [ŠR](https://rjecnik.hr/search/?q=medicinski&strict=yes) explicitly gives these gender forms. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1tiWhI%3D) instead has initial falling *mȅdicīnskī*. Prefer ŠR's first *i*; keep the noun [*medicína*](https://rjecnik.hr/search/?q=medicina&strict=yes) separate. |
| nogomet / nogometna | *nȍgomēt, nȍgomēta*; *nȍgometnī, nȍgometnā* | [ŠR nogomet](https://rjecnik.hr/search/?q=nogomet&strict=yes) and [nogometni](https://rjecnik.hr/search/?q=nogometni&strict=yes) agree with [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF1vWhM%3D) on initial short falling *o*. HJP retains an additional unstressed length in the adjective, *nȍgomētnī*, which the Croatian voice omits. |
| Related football words | *nogomètāš → nogometáša, nogometáši*; *nogometàšica*; *nogomètāškī* | [ŠR nogometaš](https://rjecnik.hr/search/?q=nogometa%C5%A1&strict=yes), [nogometašica](https://rjecnik.hr/search/?q=nogometa%C5%A1ica&strict=yes), and [HJP nogometaški](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF1vWhY%3D). Each has its own paradigm, independent of *nȍgomet*. |

Forms not explicitly accented in the sources are regular inflections of
these principal forms, not separate accented attestations. Exact noun and
adjective entries cover cases, genders and both spellings of the *sažetak*
plural without extending to unrelated derivatives. The spellings
*pedikeru* and *nogometašu* default to D/L *pedikéru, nogometášu*, rather
than the less frequent vocatives *pȅdikēru, nȍgomētāšu*. Likewise *salone*
uses the accusative plural. No new syntactic vocative detection is added.
Written accents or exact user entries can select another reading. The
existing exact-before-stem lookup priority is unchanged.

Frontend regression checks cover stress, tone and vowel quantity across
the paradigms, phrase contexts, capitalization, the distinct noun
*medicína*, and written/user overrides. This audit changes lexical data,
not general stress or acoustic rules.

**Stablo, zelenilo, tobogan: follow-up audit, 11 October 2026.**
Cross-checked the Institute's *Školski rječnik hrvatskoga jezika* (ŠR)
against HJP. Prefer ŠR where they disagree, as in the preceding audits.
These are exact Croatian noun paradigms; unrelated derivatives retain
their own rules. Printed macrons below are dictionary post-accent lengths,
which the Croatian voice continues to omit.

| Word | Dictionary accent | Evidence and inflection |
|---|---|---|
| stablo | *stàblo*; *stáblo* since 25 December (I-171) | [ŠR](https://rjecnik.hr/search/?q=stablo&strict=yes) has short rising *a*, G singular/N plural *stàbla*, but G plural *stabálā/stáblā*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1xvURg%3D) instead gives long rising *stáblo*, with the same *stabálā* alternative. Follow ŠR: default *stàbla*, with the short spelling of G plural read *stábla* after existing number/quantifier/plural-modifier cues. *Stabala* always has long rising second *a*. |
| zelenilo | *zelènilo* | [ŠR](https://rjecnik.hr/search/?q=zelenilo&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15lXBV%2F) agree: short rising second *e*. ŠR explicitly gives G singular/N plural *zelènila* and G plural *zelènīlā*. |
| tobogan | *tȍbogān* | [ŠR](https://rjecnik.hr/search/?q=tobogan&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nXhd%2F) agree: short falling first *o*. ŠR gives G *tȍbogāna*, N plural *tȍbogāni*, G plural *tȍbogānā*. The generic loanword rules had incorrectly produced *tobògan/tobogána*. |

The frontend tests check tone and quantity across noun cases, distinguish
*dva stàbla* from G plural *stáblā/stabálā*, and retain written accents
(including HJP's *stáblo*) and user entries as overrides.

**Stanovnik–godišnjakinja: accent audit, 11 October 2026.**
The primary reference is the Institute's *Školski rječnik hrvatskoga jezika*
(ŠR), cross-checked directly against HJP. The Institute's
[accent rules](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguish stress position, falling/rising tone, stressed quantity and
post-accent length. The table records **dictionary notation**; the Croatian
voice continues to omit unstressed lengths. Inflections not printed as
principal forms are derived from the cited paradigms, not represented as
separately attested accented headwords.

| Requested form | Checked accent | Evidence and inflection |
|---|---|---|
| stanovnik | *stanòvnīk* | [ŠR](https://rjecnik.hr/search/?q=stanovnik&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1tnXBM%3D): G *stanovníka*, N pl *stanovníci*; ŠR V *stȁnovnīče*. The old broad stem incorrectly gave long rising *o* everywhere. Related [*stanòvnica*](https://rjecnik.hr/search/?q=stanovnica&strict=yes) and [*stanovníštvo*](https://rjecnik.hr/search/?q=stanovni%C5%A1tvo&strict=yes) need different accents. |
| stanar | *stànār* | [ŠR](https://rjecnik.hr/search/?q=stanar&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1tnWRE%3D): G *stanára*, N pl *stanári*. ŠR V *stȁnāru/stȁnāre* conflicts with the more frequent D/L singular and A plural spellings, which remain the defaults. |
| pretpostave | *pretpòstavē* | [ŠR pretpostaviti](https://rjecnik.hr/search/?q=pretpostaviti&strict=yes) explicitly prints 3pl, present *pretpòstavīm*, active *pretpòstavio* and passive *pretpòstavljen*; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVdgWBg%3D) agrees. This is the verb, not *prȅtpostāvke*. |
| tu | *tȗ* | [ŠR](https://rjecnik.hr/search/?q=tu&strict=yes): long falling *u*, as requested. HJP's HTML uses a legacy glyph for this mark; ŠR resolves it. |
| često | *čȇsto* | [ŠR](https://rjecnik.hr/search/?q=%C4%8Desto&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1tvWhc%3D): long falling *e*, but comparative *čȅšćē*. |
| magazin | *mȁgazīn* | [ŠR](https://rjecnik.hr/search/?q=magazin&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e11gXRA%3D): initial short falling accent throughout the common noun's paradigm. HJP separately records surname *Magàzīn*; this correction does not establish a pronunciation for every proper name spelled Magazin. |
| nebesa | N/A *nebèsa*, G *nebésā* | [ŠR nebo](https://rjecnik.hr/search/?q=nebo&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF9iXhE%3D) explicitly distinguish the plural forms. Default short *e*; a genitive preposition selects long *e* (*s nebésa*, versus *u nebèsa*). |
| događaju | verb *dogáđajū*, noun D/L *dȍgađāju* | [ŠR događati se](https://rjecnik.hr/search/?q=doga%C4%91ati%20se&strict=yes) explicitly gives 3pl *dogáđajū*, but singular *dògāđā*; [ŠR događaj](https://rjecnik.hr/search/?q=doga%C4%91aj&strict=yes) gives *dȍgađāj/dȍgađāja*. Default to the verb; a D/L preposition or agreeing modifier selects the noun (*o tom događaju*). |
| pad | *pȃd* | [ŠR](https://rjecnik.hr/search/?q=pad&strict=yes): G *pȃda*, L *pádu*, N pl *pȁdovi*. HJP instead has *pádovi*; prefer ŠR. [Verb padati](https://rjecnik.hr/search/?q=padati&strict=yes) has *pȁdām*: bare *pada* defaults to this short vowel, with long noun G after a genitive preposition (*nakon pȃda*). |
| osjećam | *òsjećām* | [ŠR osjećati](https://rjecnik.hr/search/?q=osje%C4%87ati&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFhjWhg%3D): short rising initial *o*, including active *òsjećao*. The [noun ȍsjećāj](https://rjecnik.hr/search/?q=osje%C4%87aj&strict=yes) is falling; *osjećaju* follows the same local noun/verb distinction as *događaju*. |
| ostavio | *òstavio* | Explicit active form in [ŠR ostaviti](https://rjecnik.hr/search/?q=ostaviti&strict=yes); [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFhhXxc%3D) agrees on initial accent. |
| mnom | output *mnȍm*; dictionary *mnȏm* | [ŠR ja](https://rjecnik.hr/search/?q=ja&strict=yes) explicitly gives I *mnȏm/mnóme*. Short *o* is the user's requested Croatian voice preference, not a dictionary correction. Written *mnȏm* and user entries still select long *o*; Serbian/Bosnian retain their existing long default. |
| radnik / radnica | *rȃdnīk / rȃdnica* | [ŠR radnik](https://rjecnik.hr/search/?q=radnik&strict=yes), [radnica](https://rjecnik.hr/search/?q=radnica&strict=yes); HJP agrees. Long falling *a* remains in case forms and plurals, including *rȃdnīci* and *rȃdnice*. |
| dokument | *dokùment* | [ŠR](https://rjecnik.hr/search/?q=dokument&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1ZjURE%3D): G *dokùmenta*, N pl *dokùmenti*, G pl *dokùmenātā*. Already correct; explicit noun entries and regression coverage preserve it without catching *dokumentárac*. |
| pokušala | *pòkušala* | Derived feminine of explicit *pòkušao* in [ŠR pokušati](https://rjecnik.hr/search/?q=poku%C5%A1ati&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVtlURE%3D). The verb family keeps initial short rising *o*. |
| zavod | *závod* | [ŠR](https://rjecnik.hr/search/?q=zavod&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15lWBZ6): long rising *a*, also in G and plural. |
| imovina | *imòvina* | [ŠR](https://rjecnik.hr/search/?q=imovina&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVtvWBY%3D): short rising *o*, retained in inflection. |
| susretao | *sùsretao* | Explicit active in [ŠR susretati](https://rjecnik.hr/search/?q=susretati&strict=yes); [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1lkWBE%3D) agrees. Present *sùsrećēm* uses its separate stem. |
| mirovina | *miròvina* | [ŠR](https://rjecnik.hr/search/?q=mirovina&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1lnXBA%3D): short rising *o*, retained in inflection. |
| ministarstvo | *ministárstvo* | [ŠR](https://rjecnik.hr/search/?q=ministarstvo&strict=yes): G *ministárstva*, G pl *minìstārstāvā/minìstārstvā*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1pvUBI%3D) instead has short *ministàrstvo*. Prefer ŠR, with G plural selected by number/quantifier cues for ambiguous *ministarstva*. |
| navod | *návod* | [ŠR](https://rjecnik.hr/search/?q=navod&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF9lWBY%3D): long rising *a* in G and plural. The existing clause-initial command handling for *navodi* remains. |
| godišnjak / godišnjakinja | *gòdišnjāk*; feminine component *-godišnjàkinja* | [ŠR godišnjak](https://rjecnik.hr/search/?q=godi%C5%A1njak&strict=yes) gives the yearbook with unchanged initial short rising accent. [Petogòdišnjāk](https://rjecnik.hr/search/?q=petogodi%C5%A1njak&strict=yes) and [petogodišnjàkinja](https://rjecnik.hr/search/?q=petogodi%C5%A1njakinja&strict=yes) attest the contrasting age compounds. Neither dictionary returned standalone *godišnjakinja*: its new component entry is explicitly an analogy, not a claimed headword citation. The existing compound rule was already correct. |

Exact noun paradigms avoid broad stem collisions, while `VERBS` supplies
regular verb forms. The local case cues are not a complete syntax parser:
unmarked ambiguous forms retain the documented defaults outside recognized
contexts. Written accents and user accent entries override every new cue.
Regression checks cover all supplied spellings, inflection contrasts,
context, quantity and override precedence in `src/common/languages/tests.rs`.

**Presvlačenje: accent audit, 11 October 2026.**
[Školski rječnik](https://rjecnik.hr/search/?q=presvla%C4%8Denje&strict=yes)
explicitly gives *presvláčēnje*, G *presvláčēnja*: long rising *a* in the
second syllable, followed by unstressed long *e*. The generic *-enje*
rule incorrectly stresses the following *e*. An exact Croatian noun
paradigm covers *presvlačenje, presvlačenja, presvlačenju, presvlačenjem*
and *presvlačenjima*, with the other cases derived from the cited
principal forms. Following Laprdus's existing Croatian policy, output
omits the post-accent length: *presvláčenje*. HJP corroborates the noun
under [presvláčiti](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVdjWRc%3D&keyword=presvla%C4%8Diti)
with verbal-noun ending *-čēnje*, though it has no separate noun entry.
The correction does not capture the related verb or
change the general rule for other nouns in *-enje*. The front-end
regression test checks position, tone, stressed length, the absence of
post-accent length and capitalization.

**Nouns in -ivac: accent audit, 11 October 2026.**
The four requested nouns have long rising *í*: *pozitívac, negatívac,
depresívac, emotívac*. Their singular oblique forms and ordinary plural
forms keep it (*pozitívca, pozitívcu, pozitívcem, pozitívci, pozitívce,
pozitívcima*), but the genitive plural shifts to the preceding vowel,
which is short rising. This is a lexical pattern, not a safe rule for
every spelling ending in *-ivac*. The checked dictionary paradigms below
are exact entries in the Croatian lexicon, so they do not also match
adjectives, derivatives, *-ivač* nouns or unverified compounds.

The primary sources are the Institute's *Školski rječnik hrvatskoga
jezika* (ŠR) and *Hrvatski jezični portal* (HJP). ŠR has no entries for
the four requested words; HJP supplies their accented principal forms.
The table retains dictionary post-accent lengths for reference; Laprdus
continues to omit those lengths in Croatian output. Ordinary case forms
are derived from the cited principal forms. HJP's unaccented automatic
declension expansion is not treated as independent accent evidence.

| Nominative | Genitive plural | Explicitly attested vocative | Source |
|---|---|---|---|
| pozitívac | pozìtīvācā | pozitívče | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVluXRg%3D&keyword=pozitivac) |
| negatívac | negàtīvācā | — | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF9gURc%3D&keyword=negativac) |
| depresívac | deprèsīvācā | dȅpresīvče | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1hlXhA%3D&keyword=depresivac) |
| emotívac | emòtīvācā | — | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFxlXhY%3D&keyword=emotivac) |
| agresívac | agrèsīvācā | — | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15iUA%3D%3D&keyword=agresivac) |
| kreatívac | kreàtīvācā | kreàtīvče | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elhnXxI%3D&keyword=kreativac) |
| primitívac | primìtīvācā | prȉmitīvče | [ŠR](https://rjecnik.hr/search/?q=primitivac&strict=yes); [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVZjWRM%3D&keyword=primitivac) instead retains the lemma accent in V *-vče*. Prefer ŠR. |
| operatívac | operàtīvācā | — | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFliXBU%3D&keyword=operativac) |
| konzervatívac | konzervàtīvācā | kȍnzervatīvče | [ŠR](https://rjecnik.hr/search/?q=konzervativac&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elphXxg%3D&keyword=konzervativac) |
| rekreatívac | rekreàtīvācā | — | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dlpgWxg%3D&keyword=rekreativac) |
| naívac | nàīvācā | nȁīvče | [ŠR](https://rjecnik.hr/search/?q=naivac&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1dvXRg%3D&keyword=naivac) |

A dash means the consulted entry does not explicitly accent its vocative;
this patch leaves that form to the existing fallback instead of assigning
it a guessed dictionary accent. The vocatives actually documented above
are exact entries, including the different shifts in *dȅpresīvče* and
*kreàtīvče*.

The audit also covers nine words that must not inherit a blanket suffix
rule. [ŠR krívac](https://rjecnik.hr/search/?q=krivac&strict=yes) has
V *krȋvče* and G plural *krȋvācā*;
[HJP sívac](https://hjp.znanje.hr/index.php?id=d19vXBQ%3D&show=search_by_id)
retains rising *sívče* but has G plural *sȋvācā*.
[ŠR žívac](https://rjecnik.hr/search/?q=%C5%BEivac&strict=yes) has long
rising *žívca/žívci* and G plural *žȋvācā*. This differs from
[HJP žìvac](https://hjp.znanje.hr/index.php?id=f15jWxR%2F&show=search_by_id),
whose singular/ordinary plural vowel is short; prefer ŠR, with written
*žìvac* still available as an explicit override.

The root accent stays short rising in
[sùmnjivac](https://rjecnik.hr/search/?q=sumnjivac&strict=yes),
[plàšljivac](https://rjecnik.hr/search/?q=pla%C5%A1ljivac&strict=yes),
[šùtljivac](https://rjecnik.hr/search/?q=%C5%A1utljivac&strict=yes),
[stìdljivac](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1tjXRU%3D&keyword=stidljivac),
[sramèžljivac](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1xhWRg%3D&keyword=srame%C5%BEljivac)
and [zavìdljivac](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15lWRh6&keyword=zavidljivac).
Their ordinary case forms and genitive plurals keep that accent; vocatives
are prescribed where the source explicitly gives them. Front-end tests
cover all twenty noun families, the attested vocative exceptions,
capitalization, and written/user accent overrides.

**Household words and adjectives: accent audit, 11 October 2026.**
The primary reference is the Institute's *Školski rječnik hrvatskoga jezika*
(ŠR), cross-checked with *Hrvatski jezični portal* (HJP, Znanje/Srce).
The Institute's [accent rules](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguish position, length and tone: first-syllable stress alone does not
determine which of the four accents a word has. Its
[orthography](https://pravopis.hr/pravilo/znakovi-za-naglaske-i-duzinu/80/)
also distinguishes stressed length from post-accent length. The output
column follows Laprdus's existing Croatian policy of omitting the latter.

| Supplied word | Croatian output | Evidence and paradigm |
|---|---|---|
| kontejnera | *kontèjnera* | [ŠR kontejner](https://rjecnik.hr/search/?q=kontejner&strict=yes) explicitly gives singular G, plural N and G with short rising *e*; [HJP](https://hjp.znanje.hr/index.php?id=elpjWBE%3D&show=search_by_id) agrees on the lemma. |
| komoda | *komòda* | [ŠR](https://rjecnik.hr/search/?q=komoda&strict=yes) has short rising singular/plural forms, but G plural *komódā*. [HJP](https://hjp.znanje.hr/index.php?id=elthXRg%3D&show=search_by_id) instead has long rising *komóda*: a real source disagreement. Prefer ŠR. |
| stan | *stȃn* | [ŠR](https://rjecnik.hr/search/?q=stan&strict=yes) gives long falling singular, L *stánu*, short falling *stȁnovi/stȁnōvā*. [HJP](https://hjp.znanje.hr/index.php?id=d1tmUBk%3D&show=search_by_id) agrees on singular/plural contrast. |
| ispuste | *ìspuste* | [ŠR ispustiti](https://rjecnik.hr/search/?q=ispustiti&strict=yes) explicitly gives 3pl *ìspustē*, present *ìspustīm*, passive *ìspušten*, but infinitive/active/imperative *ispùstiti/ispùstio/ispùsti*. The [noun ìspust](https://hjp.znanje.hr/index.php?id=fVlvURQ%3D&show=search_by_id) shares the initial short rising accent in its accusative plural. |
| sastav | *sástav* | [ŠR](https://rjecnik.hr/search/?q=sastav&strict=yes) gives the same long rising accent in G singular and N/G plural; [HJP](https://hjp.znanje.hr/index.php?id=dldvWRQ%3D&show=search_by_id) agrees. The [verb sàstaviti](https://rjecnik.hr/search/?q=sastaviti&strict=yes) has a short rising vowel. |
| rastava | *ràstava* | [ŠR](https://rjecnik.hr/search/?q=rastava&strict=yes) has short rising singular and N plural, short falling G plural *rȁstāvā*. [HJP](https://hjp.znanje.hr/index.php?id=dltmWBU%3D&show=search_by_id) instead has long falling *rȃstava*. Prefer ŠR. |
| tajna | *tȃjna* | Both the [noun](https://rjecnik.hr/search/?q=tajna&strict=yes) and [adjective tajni](https://rjecnik.hr/search/?q=tajni&strict=yes) have long falling *a*. |
| sjajna | *sjájna* | [ŠR sjajan](https://rjecnik.hr/search/?q=sjajan&strict=yes) explicitly gives indefinite feminine *sjájna*, definite *sjȃjnī*, comparative *sjàjnijī*. [HJP](https://hjp.znanje.hr/index.php?id=d19vUBA%3D&show=search_by_id) additionally records falling *sjȃjan* in the figurative sense. |
| bajna | *bȃjna* | [HJP bajan](https://hjp.znanje.hr/index.php?id=eF9jWw%3D%3D&show=search_by_id) gives *bȃjan*, definite ending *-jnī*; [bajno](https://hjp.znanje.hr/index.php?id=eF9hUQ%3D%3D&show=search_by_id) confirms the contracted stem. Feminine is derived from that paradigm. ŠR has no entry. HJP's automatic expansion incorrectly keeps the movable *a* ("bajani"); the accented principal forms take precedence. |
| trajna | *trájna* | [ŠR trajan](https://rjecnik.hr/search/?q=trajan&strict=yes) explicitly contrasts feminine/G singular *trájna* with masculine *trȃjan*, neuter *trȃjno*, definite *trȃjnī* and comparative *tràjnijī*. |
| jajna | *jȃjna* | [ŠR jajni](https://rjecnik.hr/search/?q=jajni&strict=yes) explicitly gives feminine *jȃjnā*: long falling. |
| jaje | *jáje* | [ŠR](https://rjecnik.hr/search/?q=jaje&strict=yes) gives long rising *jáje/jája*, but short rising alternative G singular *jàjeta*. Both singular stems are covered. [HJP](https://hjp.znanje.hr/index.php?id=fVdhWhY%3D&show=search_by_id) agrees on the lemma. |

Exact Croatian noun/adjective paradigms prevent broad stems from changing
verbs or derivatives. The existing case-context rules also recognize
*u stánu*, *pet komódā* and *pet rȁstāvā*. The verb table enables Croatian's
dictionary shift for *ispustiti* and distinguishes clause-initial command
*Sàstavi* from the noun in *glazbeni sástavi*. The noun's rare vocative
*stȃne* is deliberately not assigned to plain *stane*, which is normally
the verb. Written accents and user lexicon entries retain priority.

Unmarked text cannot always distinguish grammatical or semantic readings.
Isolated *sjajna/trajna* default to the cited indefinite feminine forms;
definite *sjȃjnā/trȃjnā* and the figurative *sjȃjan* can be selected with
written accents. Unambiguous definite endings get falling accents, and
comparatives remain short rising. The existing verb heuristic still cannot
fully distinguish present, imperative and noun readings of *ispusti*, or
present/imperative *ispustimo/ispustite*. These are not claims of full
syntactic analysis. Tests cover all twelve supplied spellings, related
forms, case cues, competing commands and explicit/user overrides.

**Collected words: accent audit, 11 October 2026.** The primary reference is
Institut za hrvatski jezik's *Školski rječnik hrvatskoga jezika*, cross-checked
against *Hrvatski jezični portal* (HJP, Znanje/Srce). The Institute's
[grammar](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/) describes
the four accents and their movement in inflection; its
[orthography](https://pravopis.hr/pravilo/znakovi-za-naglaske-i-duzinu/80/)
distinguishes accent marks from post-accent length. Stress position, tone and
stressed-vowel length are checked independently. The output below follows
Croatian's existing omission of explicit post-accent lengths; the phonetic
long *ije* reflex remains a diphthong even when unstressed.

A listed inflection need not be printed as an accented headword: where the
source gives only the lemma and principal forms, the remaining inflections
are derived from that paradigm. HJP's expandable forms are often **unaccented**
and are not treated as independent accent evidence. Exact paradigms prevent
a noun's accent from spilling into its verb or another derivative. Regular
*nàmignuti* uses `VERBS`; the irregular *-vesti* active participles and
*ukràden/obìjen/ubìjen/razbìjen/rèčen* use exact entries.

| Supplied word(s) | Croatian output | Evidence and qualifications |
|---|---|---|
| slavlje | *slȃvlje* | [ŠR](https://rjecnik.hr/search/?q=slavlje&strict=yes), G *slȃvlja*. |
| evenata | *evènata* | The user's latest listening preference on 11 October 2026 puts a short rising accent on the second *e*, with short *a* vowels. Implemented as an exact Croatian entry. [HJP event](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15jXhR0) gives foreign pronunciation *ivȅnt*, but no accented genitive plural; this is a listener preference, not claimed as a dictionary citation. |
| festivala | *festivála* | [ŠR festival](https://rjecnik.hr/search/?q=festival&strict=yes): headword *festìvāl*, G singular/plural with long rising *a*. |
| razloga | *rázloga* | [ŠR razlog](https://rjecnik.hr/search/?q=razlog&strict=yes): same stem accent in singular and plural, including *rázlozi*. |
| zahvalnost | *zahválnost* | [ŠR](https://rjecnik.hr/search/?q=zahvalnost&strict=yes), also G *zahválnosti*, I *zahválnošću*. |
| nasmiješeno | *nàsmiješeno* | [ŠR nasmiješen](https://rjecnik.hr/search/?q=nasmije%C5%A1en&strict=yes) explicitly prints the neuter *nàsmijēšeno*. |
| putovanja | *putovánja* | [ŠR putovanje](https://rjecnik.hr/search/?q=putovanje&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dl1hXxE%3D). ŠR also has *putòvānje* for movement of something between destinations; the travel sense is the default here. |
| krafna | *kráfna* | [ŠR](https://rjecnik.hr/search/?q=krafna&strict=yes). [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elluXhI%3D) instead gives *kràfna*: an actual source disagreement. |
| glas | *glȃs* | [ŠR](https://rjecnik.hr/search/?q=glas&strict=yes): long falling singular, L *glásu*, short falling plural *glȁsovi*. |
| izvela, odvela, zavela, dovela | *ìzvela, òdvela, zàvela, dòvela* | [ŠR izvesti](https://rjecnik.hr/search/?q=izvesti&strict=yes), [odvesti](https://rjecnik.hr/search/?q=odvesti&strict=yes), [zavesti](https://rjecnik.hr/search/?q=zavesti&strict=yes), [dovesti](https://rjecnik.hr/search/?q=dovesti&strict=yes) give active *ìzveo/òdveo/zàveo/dòveo*. HJP *izvesti* explicitly includes feminine *ìzvela*. The active paradigm retains the prefix accent; present/passive *izvèdem/izvèden* and their parallels differ. |
| strpljenje | *strpljénje* | [ŠR](https://rjecnik.hr/search/?q=strpljenje&strict=yes), also G *strpljénja*. Syllabic *r* precedes the stressed syllable. |
| pažnja | *pàžnja* | [ŠR](https://rjecnik.hr/search/?q=pa%C5%BEnja&strict=yes); G plural *pážnjā* differs, with alternative *pàžnjī*. |
| hrabrost | *hrábrost* | [ŠR](https://rjecnik.hr/search/?q=hrabrost&strict=yes), G *hrábrosti*, I *hrábrošću*. |
| samopouzdanje | *samopouzdánje* | [ŠR](https://rjecnik.hr/search/?q=samopouzdanje&strict=yes); both *o* and *u* are nuclei before stressed *a*. |
| samodopadan, samodopadnost | *samodòpadan, samodòpadnost* | HJP [adjective](https://hjp.znanje.hr/index.php?show=search_by_id&id=dldlXxE%3D) and [noun](https://hjp.znanje.hr/index.php?show=search_by_id&id=dldlXxM%3D). |
| nabava | *nàbava* | [ŠR](https://rjecnik.hr/search/?q=nabava&strict=yes); G plural *nȁbāvā*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1dkWxc%3D) has *nȃbava*. Prefer ŠR. |
| konobar | *kònobar* | [ŠR](https://rjecnik.hr/search/?q=konobar&strict=yes) *kònobār*, cases keep initial accent except V *kȍnobāru/kȍnobāre*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elplXRA%3D) has *kȍnobār*. Prefer ŠR. |
| namigne | *nàmigne* | [ŠR namignuti](https://rjecnik.hr/search/?q=namignuti&strict=yes) *nàmignēm/nàmignū/nàmigni/nàmignuo*. |
| ukraden | *ukràden* | Passive explicitly given by [ŠR ukrasti](https://rjecnik.hr/search/?q=ukrasti&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19jWRJ7). |
| obijene, ubijene | *obìjene, ubìjene* | [ŠR obiti](https://rjecnik.hr/search/?q=obiti&strict=yes), [ubiti](https://rjecnik.hr/search/?q=ubiti&strict=yes) give *obìjen, ubìjen*. The stressed *i* is separate from the following *e*: four syllables in each supplied form, not the three produced by the old jat heuristic. |
| razbijene (added subsequently) | *razbìjene* | [ŠR razbiti](https://rjecnik.hr/search/?q=razbiti&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dltlURU%3D) both give passive *razbìjen*. Short rising *i*, separate from *e*, remains in *razbìjena/razbìjeno/razbìjeni/razbìjene/razbìjenima*. Four syllables in *razbijene*. |
| počinitelji | *počìnitelji* | [ŠR počinitelj](https://rjecnik.hr/search/?q=po%C4%8Dinitelj&strict=yes) explicitly gives the plural. |
| špansko | *Špánsko* | [HJP špan, onomastics](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1diXRQ%3D) explicitly identifies *Špánsko (dio Zagreba)*. The list is interpreted as this neighbourhood; its lowercase spelling receives a matching alias. This differs from adjective *špȃnskī*. Place-case endings are adjectival (*Španskoga, Španskom*). |
| društvo | *drúštvo* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF9hXxE%3D), explicitly selected by the listener on 12 October. The earlier *drùštvo* followed [ŠR](https://rjecnik.hr/search/?q=dru%C5%A1tvo&strict=yes); its G plural *drȗštāvā/drúštvā* is preserved. |
| rečeno (listed twice) | *rèčeno* | Passive *rèčen* in [ŠR reći](https://rjecnik.hr/search/?q=re%C4%87i&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dlpkWhA%3D). |
| problema | *probléma* | [ŠR problem](https://rjecnik.hr/search/?q=problem&strict=yes): headword *pròblēm*, cases *probléma/problémi*. |
| travnjaku | *trȃvnjaku* | [ŠR travnjak](https://rjecnik.hr/search/?q=travnjak&strict=yes): *trȃvnjāk/trȃvnjāka/trȃvnjāci*. |
| terenu | *terénu* | [ŠR teren](https://rjecnik.hr/search/?q=teren&strict=yes): *tèrēn/teréna/teréni*. D/L continues the oblique stem accent. |
| trener | *tréner* | [ŠR](https://rjecnik.hr/search/?q=trener&strict=yes), same accent in G/V and plural. |
| smisao | *smȋsao* | [ŠR](https://rjecnik.hr/search/?q=smisao&strict=yes), G *smȋsla*; [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d11lXBk%3D) also gives plural *smìslovi*. |
| stanka | *stȃnka* | [ŠR](https://rjecnik.hr/search/?q=stanka&strict=yes), including D/L *stȃnci*. |
| ctvari | interpreted as *stvari*: *stvȃri* by default | [ŠR stvar](https://rjecnik.hr/search/?q=stvar&strict=yes): G singular/N plural *stvȃri*, L singular/G plural *stvári*, DLI plural *stvárima*. The spelling *ctvari* itself is not a dictionary word and is not silently rewritten by the engine. |
| neću | *néću* | [HJP neću](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF9jWhQ%3D) gives *néću* but *nȇćeš/nȇćē/nȇćemo/nȇćete*, with rising *néćē* in 3pl. Unmarked *neće* defaults to 3sg. |
| prilika | *prílika* | [ŠR](https://rjecnik.hr/search/?q=prilika&strict=yes), including D/L *prílici*. |
| komponenti | G plural *kompònenti*; D/L singular *komponènti* | [ŠR komponenta](https://rjecnik.hr/search/?q=komponenta&strict=yes): *komponènta*, G plural *kompònenātā/kompònēntā/kompònentī*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuURM%3D) instead gives *kompònenta*. Follow ŠR; isolated *komponenti* retains the G plural default. |
| kolačić, kolačići | *kolàčić, kolàčići* | [HJP kolačić](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltkWxY%3D); plural follows the headword's stem accent. |
| rep | *rȇp* | [ŠR](https://rjecnik.hr/search/?q=rep&strict=yes), L *répu*, plural *rȅpovi*. The animal's tail is intended; HJP also has short *rȅp* for unrelated loans. |
| krokodil | *krokòdil* | [ŠR](https://rjecnik.hr/search/?q=krokodil&strict=yes) keeps this accent in *krokòdila/krokòdili*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elhhXBk%3D) instead gives G *krokodíla*. Prefer ŠR. |
| zec | *zȇc* | [ŠR](https://rjecnik.hr/search/?q=zec&strict=yes); plural *zȅčevi*. |
| vuk | *vȗk* | [ŠR](https://rjecnik.hr/search/?q=vuk&strict=yes); plural *vȕkovi/vȗci*, G plural *vȕkōvā/vúkā*. |
| žirafa | *žiràfa* | [ŠR](https://rjecnik.hr/search/?q=%C5%BEirafa&strict=yes); G plural *žiráfā* differs in vowel length. |
| pantera | *pantéra* | [ŠR](https://rjecnik.hr/search/?q=pantera&strict=yes); singular and plural keep the long rising accent. |

Context handling remains deliberately local, not a complete morphological
parser. Existing locative cues now also cover *o glásu, po répu, o stvári*;
*u/na stvari* remains ambiguous with accusative plural and keeps the default.
Counts/quantifiers and immediately preceding *-ih* modifiers select the
marked genitive plural for *stvari, žirafa, pažnja, nabava, društva, vuka,
komponenta*. The definite singular cue in *o novoj komponènti* selects D/L
singular. *Bez stvari* can be singular or plural and keeps the default.
Written accents and user entries always override these choices. Regression
checks cover the supplied forms, inflection contrasts, hiatus, case cues,
and both override mechanisms in `src/common/languages/tests.rs`.

**Komarac–glavni list (11 October 2026).** Checked against the Institute's
*Školski rječnik hrvatskoga jezika* (ŠR) and HJP. As in the preceding audit,
prefer ŠR where the dictionaries disagree, record stress position, tone and
vowel length separately, and retain Croatian's existing omission of unstressed lengths.
The table gives the **dictionary notation**, including those lengths; it is
not a claim that the Croatian synthesizer realizes every printed macron.
The Institute's [accent rules](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
explain the four tones/lengths and the possibility of accent alternation.

| Requested spelling | Dictionary accent | Evidence and paradigm |
|---|---|---|
| komarac | *komárac* | [ŠR](https://rjecnik.hr/search/?q=komarac&strict=yes): G *komárca*, N plural *komárci*, G plural *kòmārācā*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltjXhg%3D) also specifies V *kȍmārče*. |
| žalac | *žȁlac* | [ŠR](https://rjecnik.hr/search/?q=%C5%BEalac&strict=yes): G *žálca*, N plural *žálci*, G plural *žȁlācā*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15iXhl%2B) instead has *žálac*, G plural *žȃlācā*. The disagreement is preserved here, not treated as a universal -ac rule. |
| samac | *sámac* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dldkUBQ%3D): G *sámca*, N plural *sámci*, G plural *sȃmācā*. |
| šarac | *šárac* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1hnXRc%3D): G *šárca*, N plural *šárci*, G plural *šȃrācā*. [Onomastics under šara](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1hnXRU%3D) independently confirms surname *Šárac*. |
| sokak | *sòkāk* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d11hURM%3D): G *sokáka*, N plural *sokáci*. The nominative and oblique stem have different stress and length. |
| planinarenje | *planinárēnje* | [ŠR](https://rjecnik.hr/search/?q=planinarenje&strict=yes), G *planinárēnja*. Override the generic -enje rule, which previously stressed *-re-*. The noun entry does not match *planinariti*. |
| rimac | *Rímac* | [HJP Rim, onomastics](https://hjp.znanje.hr/index.php?show=search_by_id&id=dllgUBk%3D). Capitalized *Rimac* was already correct; add exact lowercase aliases and contracted case forms *rimca/rimcu/rimcem*. |
| bare | *Báre* (name) | The user confirmed the name/nickname. [HJP Bartolomej](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFduWA%3D%3D) gives both the hypocoristic and surname *Báre*. Use the capitalization-sensitive personal-name table, with the regular e-declension (*Bárē/Bári/Báru/Bárom*); these cases are paradigm-derived. No claim is made for regional *Bareta* forms. Lowercase *bare* and all-capitals text retain their previous analysis; [ŠR bara](https://rjecnik.hr/search/?q=bara&strict=yes) is a different word, *bȁra/bȁre*. |
| općenito | *općènito* | [ŠR](https://rjecnik.hr/search/?q=op%C4%87enito&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFliWBM%3D). The adjective *općènit* has the same accent; its positive forms are listed exactly. |
| medijateka | *medijatéka* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1tiXBk%3D), D/L *medijatéci*. Include the k/c alternation. |
| rotor | *rȏtor* | [ŠR](https://rjecnik.hr/search/?q=rotor&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dlhlXRE%3D): long falling first syllable in the cases too. |
| aktivnost | *aktívnōst* | [ŠR](https://rjecnik.hr/search/?q=aktivnost&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1lhUA%3D%3D), including *aktívnosti/aktívnošću*. |
| element | *elèment* | [ŠR](https://rjecnik.hr/search/?q=element&strict=yes): G *elèmenta*, N plural *elèmenti*, G plural *elèmenātā*. The nominative was already correct; protect the full paradigm without taking *elementaran*. |
| snimka | *snȉmka* | [ŠR](https://rjecnik.hr/search/?q=snimka&strict=yes): G *snȉmkē*, D/L *snȉmci*, G plural *snȉmākā/snȋmkā/snȉmkī*. [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d11gWRI%3D) instead has nominative *snȋmka*. Prefer ŠR's short falling accent. |
| dodira | *dȍdīra* | [ŠR dodir](https://rjecnik.hr/search/?q=dodir&strict=yes) explicitly gives G singular *dȍdīra*, G plural *dȍdīrā*. Both have the same initial short falling accent; override the -ir loan rule without capturing *dodirati*. |
| naredba | *náredba* | [ŠR](https://rjecnik.hr/search/?q=naredba&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1ZhWRU%3D): long rising initial *a*, including G plural *náredābā*. |
| zvuk | *zvȗk* | [ŠR](https://rjecnik.hr/search/?q=zvuk&strict=yes): G *zvȗka*, L *zvúku*, plural *zvȕkovi/zvȗci*, G plural *zvȕkōvā/zvúkā*. |
| glavni | *glàvnī* | [ŠR](https://rjecnik.hr/search/?q=glavni&strict=yes) and [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFdhURM%3D): short rising *a* in *glàvnōg(a)/glàvnā/glàvnō* too. |

The entries were Croatian-only until 23 December (I-88); the established shared *Rimac* name entry
gets an additional primary-source citation. Exact noun paradigms keep
*dodirati, narediti* and unrelated derivations independent. The existing local
case-cue pass also selects locative *o zvúku* (including modifiers) versus
dative *prema zvȗku*, G plural *zvúkā* and the alternative G plural *snȋmkā*
after plural quantifiers. Ambiguous isolated forms keep their singular
reading. Written accents and user dictionaries still win. Frontend tests
cover every supplied word, principal inflection contrasts, name case,
capitalization, case cues and override precedence.

**Siguran and direktno (11 October 2026).**
[ŠR](https://rjecnik.hr/search/?q=siguran&strict=yes) and
[HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d19kXhc%3D)
give *sȉgūran*: short falling initial *i*, retained in the positive
adjective forms and adverb *sȉgūrno*. Exact Croatian entries supply that
accent without changing comparative *sigùrnijī* or the separate noun
[*sigúrnōst*](https://hjp.znanje.hr/index.php?show=search_by_id&id=d19kURA%3D).
As elsewhere in the Croatian lexicon, unstressed lengths are omitted.

For *direktno*, the user selected the second-syllable short rising variant
*dirèktno*, listed alongside *dìrektno* in
[HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1djWhU%3D).
HJP likewise lists
[*dirèktan*](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1djWhI%3D)
alongside *dìrektan*. Croatian exact entries apply the selected accent
throughout the positive adjective paradigm; the comparative *dirèktnijī*
already has it. This is an explicit listener choice among attested variants:
[ŠR](https://rjecnik.hr/search/?q=direktan&strict=yes) gives *dìrektan/dìrektno*.
Serbian and Bosnian retain their existing shared entries. Frontend tests
cover the paradigms, related accent contrasts, capitalization and explicit
and user-dictionary overrides; synthesis tests compare the unmarked words
with explicitly accented text.

**Pacijentima–duša and Dženana (11 October 2026).** The primary reference
is the Institute of Croatian Language's *Školski rječnik* (ŠR), checked
against HJP; *Mrežnik* supplies the complete *duša* paradigm. The
[Institute's accent rules](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguish position, tone and length. As in the preceding audits, prefer
ŠR where the dictionaries differ and retain the Croatian voice's omission
of unstressed lengths. Macron-bearing forms below are dictionary notation,
not a change to that synthesis policy. Accent entries were Croatian-only until 23 December (I-88);
the syllabification fix for *pacijenata* applies to the shared frontend.

| Requested form | Checked accent and related forms | Evidence / implementation decision |
|---|---|---|
| pacijentima | *pacìjentima*, *pacìjent/pacìjenta/pacìjenti/pacìjenātā* | [ŠR](https://rjecnik.hr/search/?q=pacijent&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFdhURc%3D). D/L/I plural follows the accented stem. Already correct by rule; exact noun forms now protect it. |
| veseli | Adjective *vȅselī*, *vȅseo/vȅsela/vȅselo*, comparative *vesèlijī*; verb *vesèlī* | User confirmed “veseli ljudi.” [ŠR veseo](https://rjecnik.hr/search/?q=veseo&strict=yes), [veseliti](https://rjecnik.hr/search/?q=veseliti&strict=yes), [HJP adjective](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19uWhl7) and [verb](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19uWhh5). The existing verb paradigm remains; nearby clitics select it in “to me veseli,” “veseli se,” and “veselim se.” |
| zaštita | *zàštita*, G plural *zȁštītā* | [ŠR](https://rjecnik.hr/search/?q=za%C5%A1tita&strict=yes); [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15kURN8) has *zȃštita*. This is a source disagreement; follow ŠR. Plural counting cues select the short falling G plural. |
| posjekotina | *posjekòtina/posjekòtine*, G plural *posjekòtīnā* | [ŠR](https://rjecnik.hr/search/?q=posjekotina&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVphXBE%3D). Short rising *o* in *-ko-*, not *-ti-*. |
| nepravilnosti | *nepravílnosti*, *nepravílnōst/nepravílnošću* | [ŠR](https://rjecnik.hr/search/?q=nepravilnost&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eF5jXhg%3D). Long rising *i* in the noun's cases. |
| nježno | *njȅžno*; *njȅžan*, feminine *njèžna*, definite *njȅžnī* | [ŠR adverb](https://rjecnik.hr/search/?q=nje%C5%BEno&strict=yes), [adjective](https://rjecnik.hr/search/?q=nje%C5%BEan&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFxjWBg%3D). The previous fallback had neutral tone; explicitly encode short falling. |
| poliklinika | *poliklìnika/poliklìnike/poliklìnici*, G plural *poliklìnīkā* | [ŠR](https://rjecnik.hr/search/?q=poliklinika&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVtjXBk%3D). Short rising *i* in *-kli-*, including k/c alternation. |
| cedevita | Short stressed *vi*: *Cedevịta* in the source; implemented *cedevìta* | Neither ŠR nor HJP returned a headword. Marija Flüchter-Krstulja, [*HRVATSKI!* 1/2023](https://d-nb.info/1279527307/34), p. 56, explicitly marks a short stressed *i*. Its notation key on pp. 3 and 5 omits tone. **Rising tone is inferred** from the standard internal-syllable rule, not directly attested by this source. Case forms keep the stem's stress by regular inflection. |
| dostojanstvo | *dostojànstvo/dostojànstva* | [ŠR](https://rjecnik.hr/search/?q=dostojanstvo&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF9nWBc%3D). Exact regular forms; no broad stem that could take *dostojanstven*. |
| gladan | *glȃdan*, *gládna*, *glȃdno*, definite *glȃdnī*, comparative *glàdnijī* | [ŠR](https://rjecnik.hr/search/?q=gladan&strict=yes). [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFdgXRQ%3D) has nominative *gládan*: follow ŠR's long falling masculine, preserve the rising feminine. |
| glad | *glȃd/glȃdi/glȃđu* | [ŠR](https://rjecnik.hr/search/?q=glad&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFdgWhk%3D). Long falling *a*. |
| dana | G singular *dȃna*, G plural *dánā*; L singular *dánu* | [ŠR dan](https://rjecnik.hr/search/?q=dan&strict=yes). Isolated *dana*, “svakog dana,” and “dva dana” use falling; “pet dana,” “nekoliko dana,” and “tjedan dana” use rising. “O danu” selects locative rising. The participle *dana* is a separate homograph, not inferred here. |
| biće | *bíće/bíća/bíćima* | [ŠR](https://rjecnik.hr/search/?q=bi%C4%87e&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dltjWA%3D%3D). Long rising noun. |
| dijeta | *dijéta/dijéti/dijétom/dijétama* | [ŠR](https://rjecnik.hr/search/?q=dijeta&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1dkWxg%3D). Three syllables in *di-je-ta*, long stressed *e*. The ambiguous spelling *dijete* keeps the existing child reading; diet G singular / N/A plural requires further disambiguation and is not claimed fixed. |
| duša | *dúša*, G *dúšē*, D/L *dȗši*, A *dȗšu*, V *dȗšo*, I *dúšōm*; plural NAV *dȗše*, G *dúšā*, DLI *dúšama* | [Mrežnik](https://rjecnik.hr/mreznik/dusa/) supplies all these accents; [ŠR](https://rjecnik.hr/search/?q=du%C5%A1a&strict=yes) agrees. Default *duše* is plural falling; a nearby genitive preposition or fixed “mirne duše” selects rising. |
| Dženana | Female name, middle *NA*, per the user's confirmation | No reliable fully accented entry was found in the consulted dictionaries. Add it to the capitalization-sensitive personal-name table with regular feminine cases. **Short rising *Dženàna* is provisional**: only the stress location was confirmed; short length is the fallback and rising tone follows the engine's internal-syllable policy. This is not presented as dictionary evidence. |

Local grammatical cues are deliberately bounded, not full parsing. Forms
such as *duše* without a decisive cue and indefinite/definite adjective
homographs retain the documented default; written accents and user accent
entries override it. The generated Dženana entry applies only to title-case
names in Croatian, leaving lowercase, all-capitals, Serbian and Bosnian
analysis unchanged. Regression tests cover every requested spelling,
principal forms, hiatus, context contrasts, and override precedence.

**Kolica–raspoloživ, Oliver and Dragojević (14 October 2026).** Checked
against the Institute of Croatian Language's *Školski rječnik* (ŠR), with
HJP as a second dictionary and its onomastics sections for the names.
The [Institute's accent rules](https://gramatika.hr/pravilo/naglasak-i-naglasne-cjeline/3/)
distinguish stress position, rising/falling tone and vowel quantity; the
entries below encode all three. The output column omits unstressed vowel
lengths, following the existing Croatian voice policy. Where the sources
disagree, ŠR takes priority for common words.

| Requested spelling | Croatian output | Evidence and paradigm |
|---|---|---|
| kolica | *kolíca* | [ŠR](https://rjecnik.hr/search/?q=kolica&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eltlXRU%3D). Long rising **i**, also *kolícima*; ŠR explicitly gives G plural *kolícā*. |
| dubinsku | *dùbinsku* | [ŠR dubinski](https://rjecnik.hr/search/?q=dubinski&strict=yes), [HJP adjective](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF9vWRU%3D). Dictionary *dùbīnskī/dùbīnskā/dùbīnskō*; accusative feminine *dùbīnskū* follows the adjective's fixed stem accent. The macrons are unstressed lengths, not long stress. |
| pogledati | *pògledati* | [ŠR](https://rjecnik.hr/search/?q=pogledati&strict=yes), [HJP perfective](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxvWhU%3D). Ordinary perfective “take a look”: *pògledām/pògledāj/pògledao/pògledān*. A distinct imperfective [*poglédati*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxvWhQ%3D), “look repeatedly,” also exists. Plain text defaults to the perfective; written accents or the user's verb entry can select the other paradigm. The old fallback *poglèdati* matched neither infinitive. |
| doći | *dȏći* | [ŠR](https://rjecnik.hr/search/?q=do%C4%87i&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1ZkURk%3D): long falling infinitive/present, *dȏđēm/dȏđū*; long rising imperative *dóđi* and aorist *dóđoh*. ŠR has *dòšao/dòšāvši*, HJP *dȍšao*: follow ŠR. Related active forms retain that stem accent. Ambiguous *dođe* defaults to the present, not the second/third-person aorist. |
| tiskara | *tȉskara* | [ŠR](https://rjecnik.hr/search/?q=tiskara&strict=yes) gives initial short falling through the paradigm (*tȉskarē/tȉskare/tȉskārā*). [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19nXBV%2F) instead has short rising *tìskara*. |
| podizanje | *pòdizanje* | [ŠR noun](https://rjecnik.hr/search/?q=podizanje&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxlURU%3D): *pòdizānje/pòdizānja*. The related [verb](https://rjecnik.hr/search/?q=podizati&strict=yes) has *pòdizati/pòdižēm/pòdiži/pòdizao/pòdizān*, handled by the existing two-stem conjugation classes. |
| element | *elèment* | [ŠR](https://rjecnik.hr/search/?q=element&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFxnXhc%3D). Already correct: short rising second **e**, including *elèmenta/elèmenti/elèmenātā*. Retain the existing exact entries and verify more case forms. |
| stanje | *stánje* | [ŠR](https://rjecnik.hr/search/?q=stanje&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=d1tnXBg%3D). Long rising **a** throughout the noun's cases; exact forms avoid the separate verb *stanjiti*. |
| raspoloživ | *raspolòživ* | [ŠR](https://rjecnik.hr/search/?q=raspolo%C5%BEiv&strict=yes), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dlxuUBI%3D). Short rising second **o** in positive forms; ŠR comparative *raspoložìvijī* keeps its separate suffix rule. |
| Oliver | *Òliver* | [HJP oliva, onomastics](https://hjp.znanje.hr/index.php?show=search_by_id&id=eFpvXhA%3D). Confirms the old entry's initial short rising accent. The Croatian name entry now also applies at clause head, where its former `=` flag suppressed it. Regular *Òlivera/Òliveru/Òliverom* retain that accent; the existing masculine default for forms shared with the female name *Olìvera* remains. |
| Dragojević | *Drȁgojević* | [HJP drag, onomastics](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF9lWBU%3D) lists *Drȁgojević (Dragójević)*. Use its first-listed short falling variant as the default, with regular singular cases. This is a dictionary surname default, not evidence that every bearer uses it; the long rising variant remains selectable with accent marks or a user entry. |

Common nouns, adjectives and irregular *doći* use exact Croatian forms;
*pogledati/podizati* use the shared regular verb table. The new surname
entry was Croatian-only until 23 December (I-88); the clause-head correction for the existing shared
*Oliver* entry applies to all three languages. Both use the
capitalization-sensitive generated table.
Tests inspect stress, tone, quantity, ordinary inflections, name placement
and explicit overrides. The built-in pronunciation dictionary also adds
case-insensitive whole-word `OK → Okej` and `nlo → En El O`; end-to-end
synthesis tests verify their casing, punctuation and substring boundaries.

**Word classes** (`StressRules::strong()`, after the suffix rules). The
single suffixes above cover a few hundred words each; the rules below cover
whole classes of words by their shape. Each covers an accent pattern that
the dictionaries give regularly, and is kept only where its shape is
reliable; where the same letters are also an inflection of common native
words, the rule is limited or left out, and the words that still collide
are lexicon entries.

- **Nouns with a long last stem syllable** (`long_stem()`): the loans
  (*telefon, restoran, kapetan, rezultat, aparat, programer, inženjer,
  kabinet, piramida, analiza, čokolada, motiv, Francuz*) and the derived
  nouns in *-ač, -ar, -aš, -njak, -ljak, -enik, -anac, -inac* (*prodavač,
  čuvar, slikar, košarkaš, čarobnjak, zemljak, zaposlenik, zarobljenik,
  Amerikanac, Dalmatinac*). In every case form the long vowel carries a
  rising accent, in all three voices: *telefóna, restorána, rezultáta,
  programéra, prodaváča, čuvára, zemljáka, zaposleníka, zaposleníci,
  Amerikánca*;
  so do the possessives (*čuvárov, zemljákova*). In the nominative, where
  that syllable is the last one and cannot carry a rising accent, the
  dictionaries move the accent one syllable back and leave the length
  behind it: *telèfōn, restòrān, prodàvāč, čaròbnjāk, inžènjēr, vitàmīn*.
  Stojan and Mirsad say exactly that; Zvonko leaves the unstressed length
  out (*restòran, prodàvač, čaròbnjak*), as with *sìgnal* and *kòntrolni*
  above. The nouns in *-enik/-anik* that are in no table keep the accent of
  their participle in the nominative, the syllable before the suffix
  (*uhìćenik*); the common ones have the dictionaries' *zarobljènik,
  zaposlènik, osigurànik* since I-201. Those of three
  syllables keep the first syllable in every case form (*ȕčenīk, ȕčenīka,
  pòznanīk, pòdanīk, ùstanīk*; see the fifth list below). The nouns in
  *-anac, -inac, -unac* keep the long vowel in the nominative too, because
  the fleeting *a* makes it the second-to-last syllable (*Amerikánac,
  Dalmatínac, bjegúnac*).

  The shapes and their limits: *-ač, -až, -ar, -ir, -un, -aš* always
  (*-aše* only from three syllables, because *gledaše, imaše* are the
  imperfect); *-on, -at, -ad, -iz* not after a verbal prefix (*zákon,
  nàslon, pòznat, zàhvat, nágrada, západ, ùgriz* keep the first syllable)
  and *-at* not before *-e/-i*, which are the present of every verb in
  *-ati* (*imate, gledati*); *-an* only with two syllables before it, not
  after a prefix and not after *-av-, -iv-, -ir-*, because of the passive
  participles (*pȍslana, pròdāvāna, planírana*) and the names (*Ìvana,
  Stjȅpana*), and in the nominative only for the nouns the rule lists, because
  that shape is mostly an adjective's (*kȕltūran, prȁvedan, stȁbīlan*, which had
  the accent of *kapètan* until I-201); *-er, -et, -id* with two syllables before them (*programéra,
  kabinéta, piramída*, but *jȅzera, vȅčera, sȅrvera, prȅdmeta, dȅteta,
  ȕvida*), *-et* not before *-e* (*odaberete*); *-ak* only as *-njak,
  -ljak*, with the plural *-njaci* (*jùnāk, čàrdak, pȅtak* go both ways);
  *-ik* only as *-nik* after
  a vowel in a prefixed word (*rȁdnīk, pȕtnīk, kȍrisnīk* keep the first
  syllable; *spȍmenīk, zàmjenīk, ùdžbenīk* are lexicon entries); *-iv* only
  as *-tiv, -hiv, -siv* (not the adjectives in *-ljiv* and *náziv, pȍziv*);
  *-al* only before *-u, -om, -ima* and in the nominative (*kanálu,
  generálom, festìval*), never before *-a, -i, -o, -e*, which are the
  participles (*gledala, čitali*); *-uz* not before *-i, -e* (*zȁdruzi,
  ȕsluzi*); *-in* only in the nominative of longer words whose letter before
  the suffix is not *n, c, č, k, j* (*vitàmin, magàzin*; the possessives
  *Ìvanin, kràljičin, bȁkin, Mȁjin* are not touched) and in *-inima* and
  the possessives (*vitamínima*); *-itak, -utak* in the oblique cases
  (*dobítka, trenútka*). The *e* of *ije* never counts (*svȉjeta,
  cvȉjeta*).
- **Prefixed verbs** (`prefixed_verb()`): a word that begins with a verbal
  prefix, has a thematic vowel (*a, i, u*, or *je*) before one of the
  verbal endings and at least one root syllable between the two gets the
  accent on the syllable before the thematic vowel: *poglèdati, poglèdala,
  poglèdavši, poglèdasmo, poglèdam, poglèdate; dočèkala, iskùsio,
  zahvàlio, pokùšamo, požèljeti* (not *napraviti*: HJP *nàpraviti,
  nàpravio*, in `VERBS` since 2026-11-26). The long infinitives already had
  that syllable from the antepenult rule; the other forms now follow the
  infinitive, as the verbs in `VERBS` do by name. The endings taken are the
  infinitive, the l-participle, the aorist and imperfect, the two verbal
  adverbs and the present in *-am, -aš, -amo, -ate*. The third person
  *-a/-aju*, the imperative in *-aj*, the present in *-im/-i/-e* and the
  passive participle in *-an* are left out: they are spelled like too many
  nouns and adjectives (*pȍkušāj, dȍgađāju, dòsljednim, pȍseban, dȍsadan,
  pȍznat*). (*ȍgledalo*, which looks like *dočekalo*, is a lexicon entry.)
- **Verbs in *-ovati*** (`ov_verb()`): the infinitive, the participle, the
  aorist and the Serbian and Bosnian fused future have the accent on the
  *o* (*kupòvati, putòvao, stanòvala, darovàsmo, poštòvati, poštòvaću*),
  next to the present in *-ujem* above (*pòštujēm*). *Vjȅrovati, vȅrovati,
  rȁdovati se, mìlovati, ljȅtovati* keep the first syllable and are lexicon
  entries, with their present (*vjȅrujēm*), verbal noun (*vjȅrovānje*) and
  the fused future forms longer than their stems reach (*vȅrovaćemo*).
- **Nouns in *-ica*** (`ica_noun()`) of four or more syllables built on
  *-ar, -on, -un, -ovn, -ern, -arn, -telj* have the accent on that syllable
  (*čuvàrica, radiònica, račùnica, cvjećàrnica,
  ravnatèljica, voditèljica*), like *-ačica*. The others are left alone,
  because many keep the first syllable (*pȍzornica, ȉskaznica, slȕžbenica,
  djèvōjčica*).
- **Inhabitants in *-čanin, -ćanin, -đanin, -šanin, -žanin, -janin,
  -ljanin, -njanin*** (`anin_noun()`): the accent is on the syllable before
  the suffix in the singular cases that keep the *-in-* (*gràđanin,
  Rìmljanin, kr̀šćanin, Lìčanin*).
- **Adjectives in *-izan, -ozan*** (`izan_adjective()`): the suffix, for the few that
  are in no list; those in *-ozan* keep the first syllable (*nèrvozan, rȅligiozni*;
  *nervózan* until I-201).
- **Measured endings** (`measured_ending()`, I-201): endings of which nine of ten
  words have one accent, by the recordings and dictionaries of "The table of
  common words". The syllable before the ending: *-ičar, -ičarka, -itelj, -atelj*
  and their *-ski, -nošenje, -vođenje, -voženje, -ajući*, the adjectives in *-iv*
  from verbs (*analìtičar, ròditeljski, dònošenje, odgovàrajuća, izvèdiv*). The
  ending itself: *redòvit, prvènstvo, čovječànstvo, gospodárstvo,
  profesionálac, konzervatívac, izgrádnja, stabílnost, aktívnost*. Not taken,
  because their words are divided: *-nost* after other consonants, *-ovina, -ica,
  -njak, -ski, -er*, compounds.
- **Adjectives in *-antan, -entan*** (`ant_adjective()`): the accent of
  *-ant-, -ent-* in every form, *interesàntan, interesàntno, elegàntna,
  toleràntnī, kompetèntan, inteligèntnōst* (HJP, Školski rječnik, Rečnik
  Matice srpske, twenty adjectives checked); the comparative
  *interesàntnijī* comes from the rule for *-ij*. The adjectives of nouns
  in *-ant, -ent* keep the noun's accent and are lexicon entries
  (*fòrmantnī, pàtentnī, gàrantnī, dijàmantan, cèmentnī, sègmentan,
  pìgmentnī, tàngentnī, prézentnī*), as is *mòmēntan*.
- **Adjectives in *-ljiv*** (`ljiv_adjective()`), their adverbs and the
  nouns in *-ljivost*: the syllable before the suffix, *vìdljiv, nevìdljiv,
  nevìdljivōst, čìtljiv, razùmljiv, prihvàtljiv, osjètljiv, snalàžljiv,
  nepopràvljiv, neodòljiv*; the comparative *vidljìvijī* from the rule for
  *-ij*.
- **Nouns in *-teljstvo*** (`teljstvo_noun()`): the accent of *-telj-* in
  every case, *prijatèljstvo, prijatèljstāvā, roditèljstvo, gledatèljstvo,
  ugostitèljstvo, pokrovitèljstvo* (Školski rječnik; HJP has
  *ròditēljstvo, gràditēljstvo* for two of them). The adjectives in
  *-teljski* go both ways (*prijatèljskī* but *ròditeljskī, ùčiteljskī,
  ugòstiteljskī*) and are not a rule.
- **Verbs in *-laziti*** (`laziti_verb()`): the syllable before *-la-*,
  usually the prefix, in the infinitive, the participles, the aorist and
  imperfect and the verbal noun: *dòlaziti, dòlazio, dòlazēći, nàlaziti,
  pronàlaziti, snàlaziti, obìlaziti; dòlažēnje, snàlažēnje, nesnàlažēnje*
  (Školski rječnik, Mrežnik). Without it the rule for long infinitives gave
  *dolàziti* and the one for *-enje* *snalažénje*. *-lazi, -laze* are also
  the plurals of the nouns (*prȍlazi, ȉzlazi*) and count only where the
  accent is not on the first syllable anyway (*pronàlazi*).
- **Adjectives in *-ijski*** (the rule for *-ija*): the accent of the noun,
  *simulácījskī, informácījskī, komunikácījskī, polìcījskī, enèrgījskī,
  kategòrījskī* (HJP, Školski rječnik; HJP's *rèvizījskī* is the one
  exception found). A noun whose accent is a lexicon entry needs its
  adjective there too, because a stem reaches only three letters further
  (*àustrījskī, aùstrālījskī*, where the rule alone gave *aùstrijskog*).
- **Negated participles** (`form_of()` with `negated`): *ne* + a passive
  participle of a verb from `VERBS` or `IJE_VERBS` is an adjective with the
  accent the dictionaries give the participle, in every voice: *nepròčitan,
  nedòvršen, nepòvezan, nedòkazan, nenàplaćen, neìspunjen, neòtvoren,
  neùređen, nepròmijenjen* (one syllable before the root vowel, as in
  *pròčitān, dòvršen, pòvezān*), *neprèslušan, neprègledan, nezàustavljen*
  where the verb already carries its accent on its prefix, and *nȅplaćen,
  nȅpisan, nèsrēđen* for an unprefixed verb. Zvonko makes no exception
  here: the negated forms are adjectives, not verb forms, and Croatian
  does not say *nepročìtan*. The lexicalized adjectives that put the accent
  on *ne-* against this pattern (*nȅpregledan, nȅpoznat, nȅpotreban,
  nȅprekidan*) are lexicon entries or come out of the default. The rule for
  nouns with a long last stem syllable skips every *ne* + prefixed word
  (`negated_prefixed()`), so *nepoznata, nepotpisana, nepotrebna,
  neutralna* no longer get a loan's long syllable (*nepoznáta*).
- The **-ina** rule now starts at four syllables and skips the possessives
  of nouns in *-ica, -ka, -ja* (*kraljičina, bakina, Majina*), the
  inhabitants (*građanina*) and the augmentatives in *-etina, -urina,
  -ština, -avina, -čina*, which have the accent on the syllable before the
  suffix (*kućètina, ptičùrina, čakàvština, junàčina*). The
  common three-syllable nouns (*brzìna, planìna, širìna, ravnìna, trećìna,
  čistìna*) are lexicon entries, because the rest of that shape are mostly
  possessives and nouns with the first syllable stressed (*mȁmina,
  sȅstrina, Ȁnina, nȍvina, mȁlina, Tùrčina*). The rule for *-ija* also
  covers the possessives (*Màrijin*).

A few verbs whose forms are spelled like the case forms of these nouns went
into `VERBS` so that the verb reading wins (*ùdara, ìspune, ùmire, ìskače,
spȁda*), and *računa, izračuna, obračuna* carry the noun-twin flag, so that
*računa* alone is the genitive of *ràčūn* (*račúna*) and the verb only at
the head of a clause.

**Users can do the same without recompiling.** `accents.json` next to the user
dictionaries (`%APPDATA%\Laprdus`, `~/.config/Laprdus`, the Android and Apple
dictionary directories) holds entries in the same notation, as JSON:
`{ "word": "kontr'o:l*" }`, `{ "word": "sign'a:l|a|u|om" }`,
`{ "verb": "ur'e:d=i<p" }`, `{ "verb": "dijel:i" }`, each optionally with
`"language": "hr" | "sr" | "bs"` and a `"comment"`. `UserLexicon::parse()`
(`src/common/text/frontend/user_lexicon.rs`) reads the file once, checks every entry (one stress
mark, length only after a vowel, known verb classes) and counts the ones it
skips; `laprdus_get_accent_lexicon_report()` returns the counts and the first
reason. `Frontend::set_user_lexicon()` copies the entries for its language
into hash maps of its own that are consulted before the built-in ones at every
step (user exact form, built-in exact form, then stems by falling length, the
user's first at each length), and the user's verbs are tried before the
built-in verb tables. The whole cost is one or two extra hash probes per word;
the file is capped at 20 000 word forms and 2 000 verbs so that the linear
verb scan stays short. The lexicon lives in the engine, survives voice
changes, and is replaced wholesale by the next load, so a removed entry is
really gone. `laprdus_load_user_config()` (`Engine::apply_user_config()`,
which SAPI5 and Speech Dispatcher use too) and every platform's
user-dictionary loader pick the file up; the C API is `laprdus_load_accent_lexicon()`,
`laprdus_load_accent_lexicon_from_memory()`, `laprdus_clear_accent_lexicon()`,
and `laprdus_check_accent_lexicon()` runs the parser over JSON without an
engine, for the dictionary editors of the Windows Configurator, the Android
app and the Apple app, which offer the file as the Accent dictionary (entry,
word or verb, language, comment) and refuse an entry the parser would skip,
with its reason.
Suffix rules (the next layer down) remain code: most of what they would say
can be written as a stem entry.

**A word is more than its dictionary form.** The accent often sits somewhere
else in the other cases and persons, and a stem entry (`kontr'o:l*`) gives
every form the same accent. Before adding a word, look at its whole paradigm:

- *Rules have a lower limit.* The rule for verbal nouns in *-enje* starts at
  four syllables, because the three-syllable ones go both ways: *rođénje,
  rješénje, kršténje, pošténje, snižénje* are lexicon entries, *ùčenje,
  mìšljenje, vȉđenje* are right by default. (*Rȍđendan* is not *rođénje*.)
- *Moving accent*: *sìgnal* but *signála, signálu, signáli*; *telèfon* but
  *telefóna, telefónom* (while *mȉkrofon, sȁksofon, mȅgafon* stay on the
  first syllable in every case); *novčànīk* but
  *novčaníka, novčaníci*; *podátak, podáci* but genitive plural *pòdātākā*;
  *obavijéstiti, obavijéstio* but present *obàvijēstīm*. Such words are
  written as a list of forms, `sign'a:l|a|u|om|e|i|ima`, which makes one exact
  entry per ending.
- *Forms a stem does not reach*: *podaci, zadaci, počeci* have lost the *t* of
  *podatk-*, so the stem `pod'a:tk*` never matched them.
- *Derived words caught by a stem*: *kòntrolnī* is not *kontróla*, *dȍdatno*
  is not *dodátak*. An exact form beats a stem and a longer stem beats a
  shorter one, so the derived word gets its own entry.
- *One spelling, two words*: *obavijesti* is the noun's genitive, dative and
  plural (*ȍbavijēsti*) and the verb's imperative (*obavijésti*). The noun
  gets the spelling; the verb's other forms (*obavijestiti, obavijestio,
  obavijestite*) have their own entries.

The words handled this way in October 2026 (*obavijest* with *obavijestiti*
and *obavještavati* and their ekavian forms, *dodatno, mogućnost, sigurnost,
privatnost, kontrolni, podatak, signal, pozadina, novčanik*, the plurals of
the nouns in *-tak*, the verbs, the names *Zvónko* and *Vládo*; later
*Tìjana, Zvȍnimir, emòtikon, nȅpregledan, zaùstavljanje* with *zaùstavljati,
prèslušati, prègledati* and the negated participles *nepròčitan,
neprèslušan*, see "Word classes") follow
Hrvatski jezični portal and the declension and conjugation
tables of Wiktionary. Two of them are not in any dictionary: *Tìjana* is
accented like the other female names of that shape (*Mìrjana, Bòjana,
Zòrana, Gòrdana, Dràgana*; the earlier entry had *Tijána*), *emòtikon* like
*emòcija*, and both keep that syllable in every case. *Pregledati* is the
perfective *prègledati* (*prègledaj, prègledao*), which is what a screen
reader meets; the imperfective *preglédati* is spelled the same. *Nàtaša*
(Wiktionary) is a lexicon entry, every case and the possessive. *Sad* is the
adverb *sȁd* everywhere, short; the town *Nȍvī Sȃd* (*Novog Sáda, Novom
Sádu*) gets its long vowel only from the preceding *novi* (a phrase rule in
the front end), because the adverb is the far commoner word. The numerals
were checked against HJP and the Serbo-Croatian entries of Wiktionary
(October 2026) in every voice: *nȕla, nȕltī* (the default gave a rising
*nùla*), *dȅvet, dȅset* (Zvonko without the final length, Stojan and Mirsad
with it, *dȅsēt*), *čȅtiristo* (was *čètiristo*), *tìsuća, tìsuću, tìsuće,
tìsućītī* (was *tȉsuća*), *milìjārda* (was *milijárda*), *milìjūntī*, the
ordinals *pȇtī, šȇstī, sȇdmī, ȏsmī, dèvētī, dèsētī, stȏtī, dvjȅstōtī*, and
*dvȍje, trȍje, ȍba, ȍbje, dvòjica, tròjica, četvòrica, petòrica*. After a
number the thousand and million words are in the genitive plural, whose
accent is not the dictionary form's: *pet tȉsūćā, sto hȉljādā, pet
milijúnā, pet milijárdī* are a phrase rule of the front end (any cardinal
from five up, the teens, the tens and the hundreds before *tisuća, hiljada,
milijuna, miliona, milijardi*); *tisuća* on its own, after one (*dvadeset
jedna tisuća*) and *tisuće* after two to four keep *tìsuća*.

Croatian *dvadeset* was checked again on 8 October 2026 against Mrežnik:
[*dvádesēt*](https://rjecnik.hr/mreznik/dvadeset/) is indeclinable;
the ordinal [*dvádesētī*](https://rjecnik.hr/mreznik/dvadeseti/) retains
that long rising accent in *dvádeseta, dvádesetog(a), dvádesetom(u),
dvádesetima*, etc. These exact entries replace the earlier Croatian
falling-accent rendering override. The stressed *a* stays long; Croatian
still omits the unstressed lengths (*dvádeset, dvádeseti*).
Related forms have separate entries: Mrežnik's
[*dvadesétak*](https://rjecnik.hr/mreznik/dvadesetak/) stresses the second
*e*, whereas [Školski rječnik's *dvádesetero*](https://rjecnik.hr/?letter=d&page=28)
keeps the first syllable. A blanket *dvadeset* stem would confuse them.
These entries also apply when the number converter produces *dvadeset*
from digits, including compound numbers such as *21* and *120*.

The remaining shared rendering of *dvadeset* (Stojan and Mirsad) and
*trideset* retains its earlier long falling accent, chosen in listening
tests to avoid a perceived split into two words. Stojan and Mirsad also
retain their separate ordinals *dvadèsētī, tridèsētī*. The earlier acoustic
fix for the closure of *d* remains: between vowels it dipped 21 dB
below the vowels, where synthesizer A's *d* between vowels dips 7-9 dB and a
recorded speaker's 10 dB, so the voice bar of *d* and *g* now has the level
of *b*'s (see "p and b once more"). *Četrdeset* to *devedeset*
stress the *de* in every dictionary (*četrdèsēt*); Zvonko has them without
the final length, Stojan and Mirsad with it. *Ȉnače* (the rule for *-ač* gave *ináče*),
*uòstalom* and *ionàko* are lexicon entries (HJP). *Slȍbodan, slȍbodno* are told
apart from the noun *slobòda*, whose stem had taken them; the name
*Slobòdan* keeps its oblique cases, and the nominative, spelled like the
adjective, goes to the adjective. *Snága, snázi, snážan* (the default gave
*snȁga*). Adjectives in *-alan* keep the first syllable whatever their
length in HJP (*lègālan, nȍrmālan, lòjālan, ȉlegālan, ȉdeālan, ȍriginālan,
prȍfesionālan*); the rule for nouns in *-an* no longer takes them
(*legàlan, normàlan*), and *legalan, ilegalan, jednostavan* have entries
with their tone, their comparatives (*jednostàvniji*) and their nouns in
*-nost* (*legálnōst, jednostávnōst*). *Jednostavan* had been *jednòstavan*
by an earlier entry; HJP has *jȅdnostāvan*. *Ȉnstagram* is not in the
dictionaries and follows *ȉnternet* rather than the *-gram* rule
(*instàgram*). *Ubrzánje* (the stress had gone to the syllabic r), the
participle and adverb *ȕbrzan, ȕbrzano* and the present *ùbrzām* (Zvonko
keeps *ubr̀zam*, as for every verb); *mȍnoton, mȍnotono* with *monotònija*;
*pàuza* with *sȁuna* and *fàuna* (the long-stem rule had read "au" as a long
*u*, *paúza*); *kòrisnički* with *kòrisnīk, kòrisnica, kȍristan, kȍrisno,
kȍrīst, kòristiti*; *rédak, rétka, réci, récima, rȇdākā*, also spelled
*redka, redci* (Croatian orthography) and the Serbian adjective *rédak,
rétka* "rare", which has the same accent. *Reci* stays the imperative *rèci*
and *reče* the aorist *rȅče*, both far commoner than the noun's plural and
vocative. *Podèsiv, podèsivo* and *podesívōst* are in no dictionary and
follow the adjectives in *-iv* from prefixed verbs (*izvèdiv, dokàziv,
podnòšljiv, prilagòdljiv; održívōst*); the verb is *pòdesiti, pòdesīm,
pòdešen*. *Rȍđendān* (the default rules had *rođèndan, rođendána*) in every
case. *Zauzet* is *zȁuzēt, zȁuzēta, zȁuzēto* in every voice, as the
adjective "busy" and as the passive participle, with *zȁuzeo, zȁuzētōst* and
the verbal noun *zauzéće* (HJP, Školski rječnik hrvatskoga jezika); an
earlier entry had given it the infinitive's *zaùzet* like *preùzet*, and
*zauzéta*. The infinitive and imperative keep *zaùzēti, zaùzmi*, so the
plural adjective *zȁuzēti* ("zauzeti smo") is read as the infinitive.
Three choices go with common Croatian
speech rather than the dictionary, at the request of a native listener:

- unstressed length is left out where it is not heard (*dȍdatno, kòntrolni,
  sìgnal* for the dictionaries' *dȍdātno, kòntrōlnī, sìgnāl*);
- (until 27 December 2026 nouns in *-itet* kept the long *e* in the nominative
  too, *kapacitét*; the maintainer chose the dictionaries' *kapacìtet,
  identìtet* next to *kapacitéta* then, in the three languages;)
- of *obavijestimo* and *obavijestite*, which are both present and
  imperative, the first is read as present (*obàvijēstīmo*) and the second
  as imperative (*obavijéstite*), the more frequent use of each.
- verbs generally keep the accent of the infinitive in every form for
  Zvonko, with lexical exceptions (see below).

**Verbs.** The accent of a verb's infinitive stays on its root in most other
forms: *uréditi, urédi, urédio; otvòriti, otvòri, otvòrio; pročìtati,
pročìtaj; pokrénuti, pokréni; podijéliti, podijéli*. The rule for long
infinitives found the infinitive, but nothing told the front end that
*uredi, uredio, uredim, uređen* belong to the same verb, so every other form
got the first syllable: *Ùredi, Òtvori, Ìsključi, Pòdijeli* on every button.
Two tables in `lexicon/verbs.rs` (`IJE_VERBS`, `VERBS`) now name the verbs, and
`StressRules::verb_form()` recognizes their forms (infinitive, future,
present, imperative, aorist, both participles, verbal noun; the passive
participle with its consonant change: *uređen, zamišljen, očišćen,
podijeljen*):

- `IJE_VERBS`: roots with a long *ije* (*dijel, mijen, lijep, cijen, slijed,
  miješ, htijev* ...). After a prefix the spelling *ije* marks the verb,
  because the nouns beside it have the short *je* (*podjela, promjena,
  zamjena*), so these roots take any verbal prefix: *raspodijeliti,
  iskorijeniti*. Where a free prefix would match a noun, the root lists its
  prefixes (*izvijestiti* but not *povijesti*; *zapovijedati* but not
  *zapovijedi*); *prelijepi, pretijesni* are lexicon entries.
- `VERBS`: about 360 common verbs as whole stems with the accent of the
  infinitive and the conjugation class (*ur'e:d=i*, *proč'it=a*, *pokr'e:=u*,
  *pok'a:z=t* with *pok'a:ž=e*), and the common ekavian counterparts of the
  *ije* verbs (*podéliti, proméniti*). The stems were generated from the
  entries of Hrvatski jezični portal; `=` is followed by what the dictionary
  says about the present and the passive participle.

Three things to know:

- **Dictionary and common speech.** In the present and the passive participle
  the dictionaries usually move the accent one syllable back (*ùrēdīm,
  ùrēđen, òtvorīm, pòdijēlīm, pòkrēnēm*). Stojan and Mirsad do that. Zvonko
  generally keeps the accent of the infinitive (*urédim, uréđen,
  otvòrim, pokrénem*), as Croatian is commonly spoken and as a
  native listener asked for the verbs with a long vowel; the verbs with a
  short one follow for consistency. *Obavijestiti, razumijevati* and the
  present of *započeti, preuzeti*, which are lexicon entries, do the same.
  The exceptions carry a `!` and follow the dictionaries in every voice:
  *uključiti, isključiti, zaključiti, priključiti* (*ùključeno*,
  *ìsključeno*, the status words of every settings screen, which the same
  listener heard as wrong with the accent on *-klju-*), *rasporediti*
  (*raspòređeni*), *osnažiti*, *potaknuti*, *zaštititi* (*zàštićen*),
  *podijeliti* (*pòdijelim, pòdijeljen*) and *proslijediti*
  (*pròslijedim, pròslijeđen*, October 2026). Zvonko gets
  the shift without the length after it (*ùključen* for the dictionaries'
  *ùkljūčen*).

  Checked on 8 October 2026: [Mrežnik's *ideja*](https://rjecnik.hr/mreznik/ideja/)
  gives *idéja, idéjē, idéji, idéju, idéjōm, idéjā, idéjama*;
  [*besplatan*](https://rjecnik.hr/mreznik/besplatan/) gives *bèsplatan,
  bèsplatna, bèsplatno, bèsplatnī*. These have exact Croatian paradigms so
  the entries do not catch derivatives.
  [HJP's *podijeliti*](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxlXhY%3D)
  gives *podijéliti*, present *pòdijēlīm* and passive *pòdijēljen*.
  The restricted `dijel:i!:po` entry precedes the generic `dijel:i` root;
  it corrects the present and passive without changing other prefixes.
  The infinitive, active participle and imperative keep their root accent.
  Ambiguous *podijeli/podijelite* retain the front end's imperative reading;
  *podijelimo* retains its present reading. The spelling *ije* supplies its
  length even after the accent; other unstressed lengths follow the voice's
  existing policy.

  The same check for [HJP's *proslijediti*](https://hjp.znanje.hr/index.php?show=search_by_id&id=dl5lWRA%3D)
  confirms *proslijéditi*, present *pròslijēdīm* and passive *pròslijēđen*.
  The infinitive was already correct; `slijed:i!:pro`, before the generic
  `slijed:i`, enables the present/passive shift in Croatian without
  changing other prefixes. It covers *pròslijedim, pròslijediš,
  pròslijedimo, pròslijede* and the passive's case/gender forms
  (*pròslijeđena, pròslijeđenima*). The active participle keeps
  *proslijédio, proslijédila*. As with *podijeliti*, ambiguous
  *proslijedi/proslijedite* retain their imperative reading
  (*proslijédi, proslijédite*); present readings of those spellings need
  explicit accent marks. The imperfective remains *prosljeđívati,
  prosljèđujem*, as given in [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dl5lWRQ%3D).
- **Noun twins.** The imperative is often spelled like a case of a noun:
  *potvrdi* (*potvrda*), *uredi* (*ured*), *otvori* (*otvor*), *objavi,
  prijavi, načini*. Such a form is read as the command only at the head of
  its clause, alone or after a word like *ne, i, molim* (*Potvrdi. Ne
  zaboravi lozinku.*); anywhere else the noun has priority (*u potvrdi, svi
  uredi*). The twins were found by asking the dictionary for the imperative
  form; they carry an `n`.
- **Imperfectives in *-ivati*, *-ovati* and *-avati*** are too many to list
  and regular enough for rules (`StressRules::strong()`):
  - the present, imperative and present participle in *-ujem* have the accent
    on the syllable before *-uj* in all three voices: *ukljùčujem, prikàzuje,
    urèđuju, kùpujem, pùtujući*. The few verbs in *-ovati* that keep the
    first syllable are lexicon entries (*nàpredujem, sùdjelujem, sávjetujem,
    pósjedujem*), as are *olúja* and *kravàta*, which look like such forms;
  - the same forms of the verbs that keep the suffix (*označavam,
    obavještavaju, uživaš, pokrivaj*): the dictionaries have the accent one
    syllable before it (*oznàčāvām, ùžīvām*), which Stojan and Mirsad say;
    Zvonko keeps the infinitive's (*označávam, užívam*), as with the other
    verbs. The third person plural keeps the infinitive's accent in the
    dictionaries too (*označávajū, održávajū, doživljávajū, užívajū*; also
    *otvárajū, ponávljajū* of the verbs in `VERBS`), in every voice. The
    third person is spelled like many nouns and adjectives
    (*država, zabava, krvava; osjetljiva, perspektiva*), so *-ava* counts
    only from four syllables on (*označava, održava, podržava*) and *-iva*
    not at all; the short verbs are in `VERBS` (*rješava, uživa, pokriva,
    dobiva*). *Poziva, naziva* stay with the nouns (*poziv, naziv*);
  - the infinitive, the future, the participle and the verbal noun were
    covered by the rule for *-ivati/-avati* before (*uključívati,
    uključívao, uključívanje*).
- **What is not covered.** A verb in neither table and outside these rules is
  right in the infinitive, or if its accent is on the first syllable anyway
  (*prìhvati, prèmjesti, pòdesi, òčisti, pròvjeri* are, by the dictionary).
  Irregular verbs have lexicon entries for the forms a screen shows most
  (*započni, preuzmi, pronađi, prevela*). The participle of verbs in
  *-ovati* (*putovao*) and the passive participles in *-ivan, -avan* are not
  covered: adjectives like *pozitivan* have the same ending.

**The list of October 2026.** A native listener sent about eighty words,
pronouns and names collected from what the voices read. Each was looked up
with its whole paradigm in Školski rječnik hrvatskoga jezika (rjecnik.hr),
Hrvatski mrežni rječnik, HJP, Wiktionary and, for Serbian, the scans of
Rečnik srpskoga jezika (Matica srpska, 2011); names without an entry got the
accent of names of the same shape. What came out of it:

- Most were plain lexicon gaps: *pòtpuno, mȁslinov, mòbitel* (the entry had
  *mobìtel*), *oáza, rakèta, krȃlj, ùistinu, higijéna, jȃvno, srȅdnjī,
  ekípa, žèljezničār, streljáštvo, dìrektno, međunárodnī, odr̀živ,
  kampànja, zȁjednički, òbrazovānje* (the entry had *obrázovanje*), *vȋd,
  iskústvo* (genitive plural *ìskūstāvā*), *àlāt / aláti, mòdel / modèli,
  progràmērskī, èkrān / ekrána, záslon, znánje, modèrātor, surádnja,
  saràdnja*, and the verbs *rasporéditi, osnážiti, potàknuti, podstàknuti,
  razvíjati, prèdstaviti, nàstaviti, inspirírati, inspìrisati* in `VERBS`.
  Their derivatives were checked too, where the accent differs or a stem
  would not reach the longer forms: *jávnōst* (against *jȃvnī*), *pòtpunōst,
  odr̀živōst, iskùstven* (against *iskústvo*), *srȅdnjoškolskī*.
  Where the dictionaries differ, the choice is the Školski rječnik's
  (*mȁslinov, surádnja, òbrazovānje*), with the Serbian dictionary's first
  form in the Serbian and Bosnian tables (*màslinov, rakéta*).
- The personal pronouns had no length: *jȃ, tȋ, ȏn, mȋ, vȋ, nȃs, vȃs, njȋh,
  njȋm, mnȏm* are long, *òni, òna, òno* rising. The clitics spelled like
  them (*Kažem ti, Daj mi*) keep a short vowel: an enclitic loses any length
  now. A one-syllable word spelled with a foreign letter skips the lexicon,
  so *Wi-Fi* is not read with the pronoun *vȋ*.
- *Danijel(a)* and the participles of *viti* (*razvìjen, zàvijen*) were read
  with the jat diphthong (*Danjel*, *razvjen*); they are now excluded from
  it.
- Names from the dictionaries: *Sȃndra* (the entry had the stress mark
  before the r), *Sìniša* (was *Siníša*), *Dànijel* (was *Danìjel*),
  *Marijàna* (was long), *Mìhājlo, Ànita, Ȇva, Mája, Máto, Mátić,
  Teodóra* (the man's *Tèodor* keeps only the nominative), *Crnògorac* /
  *Crnogórci, Ivànščica, Bȑkljača*, *Bèla* (Croatian voice only; in
  Serbian *bela, bele* is the adjective); by analogy *Nàida,
  Adrijàna, Mȉlosava, Márkovina, Prȗgovečkī, Vládić, Tȉhić,
  Rȍtić, Lȅtić, Jȕsić*.
- Several words were already right in place and tone (*istòvremeno,
  inteligèncija, sùdjelujete*) and were heard as wrong because the rising
  accent put its pitch peak on the next syllable; that was fixed in the
  intonation (see "Pitch" in section 5).
- *Proteza* is *protéza* in every form (HJP, Školski rječnik), with
  *protètika, protètičār* and the words it comes with, *zȗbnā, òčnā*.
- **Superlatives** follow the rule of Hrvatski mrežni rječnik and Školski
  rječnik (no exception among about fifty forms they print): the superlative
  of a two-syllable comparative with a short falling accent (*bȍljī, vȅćī,
  mȁnjē, ljȅpšī, jȁčī, bȑžī, gȍrī*) has the long falling accent on *naj-* and
  none on the rest (*nȃjboljī, nȃjmanjē, nȃjjačī*); the superlative of a
  comparative in *-iji* keeps the comparative's short rising accent, *naj-*
  unaccented (*najnòvijī, najvàžnijī, najjednostàvnijī*). Before, *naj-*
  had a short, neutral accent (and *najjači* came out *najjáči*). The rule is
  `StressRules::superlative_of_short_comparative()`: *naj* + a consonant +
  one syllable + an adjective ending, the stem ending in a palatal or being
  *gor* (*najam, najava, najlon, najmiti* are not superlatives). The
  grammars (Vukušić, Zoričić and Grasselli-Vukušić 2007, Jonke; Klajn for
  Serbian, Alić for Bosnian) also describe a second, long falling accent on
  *naj-* of the longer superlatives (*nȃjstàrijī*); the voices have one
  accent per word and follow the dictionaries. *Nȃjposlije, nȃjposlē,
  nȃjprē, nȁjzad, pònājprije* are lexicon entries.
- *modela* is read as the genitive singular *modèla*, not the genitive plural
  *modélā*; *Teodora* as the woman's name; *vidu* as the locative *vídu*
  (*u vidu*).

To add a verb, run `tools/formant/verb_accents.py urediti otvoriti ...`: it
looks each infinitive up and prints the table entry, the dictionary's forms
and any noun twin (or says that the verb needs no entry, or that it is
irregular and belongs in the lexicon). Then check the forms at the head of a
clause and inside one.

**The second list, checked 8 October 2026.** The following corrections use
the Institute for Croatian Language's normative *Školski rječnik hrvatskoga
jezika*, cross-checked against *Hrvatski jezični portal* (HJP). These are
lexical accents, not a new rule inferred from twenty words. The table gives
the dictionaries' lengths; Zvonko keeps the existing policy of shortening
unstressed vowels, so, for example, *dȍlāra* is synthesized as *dȍlara*,
*automòbīl* as *automòbil*, but the stressed vowel in *automobíla* stays long.

| Collected spelling | Dictionary accent and paradigm | Primary entry |
|---|---|---|
| dolara | *dȍlāra* (G singular), *dȍlārā* (G plural); initial falling accent throughout | [dolar](https://rjecnik.hr/search/?strict=yes&q=dolar) |
| eura | *ȅura* (G singular), *ȅūrā* (G plural) | [euro](https://rjecnik.hr/search/?strict=yes&q=euro) |
| naravno | *nárāvno*; HJP has *náravno*, same stressed vowel and tone | [naravno](https://rjecnik.hr/search/?strict=yes&q=naravno) |
| priča | N singular *prȋča*; G plural and present *prȋčā* | [priča](https://rjecnik.hr/search/?strict=yes&q=pri%C4%8Da), [pričati](https://rjecnik.hr/search/?strict=yes&q=pri%C4%8Dati) |
| djelomično | *djȅlomično*, *djȅlomičan*, *djȅlomična* | [djelomičan](https://rjecnik.hr/search/?strict=yes&q=djelomi%C4%8Dan) |
| činjenica | *čȉnjenica*, G plural *čȉnjenīcā* | [činjenica](https://rjecnik.hr/search/?strict=yes&q=%C4%8Dinjenica) |
| nemoguće | *nȅmogūće*, *nȅmogūć*, *nȅmogūća*; the noun keeps *nemogúćnost* | [nemoguć](https://rjecnik.hr/search/?strict=yes&q=nemogu%C4%87) |
| popodne | *popódnē*, *popódnēva*; same stressed long o in *popodnevima* | [popodne](https://rjecnik.hr/search/?strict=yes&q=popodne) |
| proslaviti | *pròslaviti*, *pròslavīm*, *pròslavio*, *pròslavljen* | [proslaviti](https://rjecnik.hr/search/?strict=yes&q=proslaviti) |
| europska | *èuropskā*, unlike *Európa* | [europski (HJP)](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFtjWRI%3D) |
| osiguranja | *osiguránja* (G singular/N plural), *osiguránjā* (G plural) | [osiguranje](https://rjecnik.hr/search/?strict=yes&q=osiguranje) |
| veselimo | *vesèlīmo*, from *vesèliti*, *vesèlīm*; noun *vesélje* | [veseliti](https://rjecnik.hr/search/?strict=yes&q=veseliti) |
| automobil | *automòbīl*, G *automobíla*, N plural *automobíli*; adjective *automòbīlskī* | [automobil](https://rjecnik.hr/search/?strict=yes&q=automobil), [automobilski](https://rjecnik.hr/search/?strict=yes&q=automobilski) |
| tekučina | Standard spelling *tekućina*, accented *tekùćina* | [tekućina](https://rjecnik.hr/search/?strict=yes&q=teku%C4%87ina) |
| kafić | *kàfīć*, *kafíća*, *kafíći* | [kafić](https://rjecnik.hr/search/?strict=yes&q=kafi%C4%87) |
| pomoćnici | *pomoćníci*, from *pomòćnīk*, *pomoćníka*; vocative *pȍmoćnīče* | [pomoćnik](https://rjecnik.hr/search/?strict=yes&q=pomo%C4%87nik) |
| tamo | *tȁmo*, short falling, not the former *támo* | [tamo](https://rjecnik.hr/search/?strict=yes&q=tamo) |
| prognoza | *prognóza*, *prognózē*, *prognóze* | [prognoza](https://rjecnik.hr/search/?strict=yes&q=prognoza) |
| kabanica | *kabànica*, *kabànicē*, *kabànīcā* | [kabanica](https://rjecnik.hr/search/?strict=yes&q=kabanica) |
| slojevita | *slojèvita*, *slojèvit*, *slojèvito*; noun *slojèvitōst* | [slojevit](https://rjecnik.hr/search/?strict=yes&q=slojevit) |
| kišobran (follow-up) | *kȉšobrān*, *kȉšobrāna*, *kȉšobrāni*, *kȉšobrānima*: short falling i throughout | [Mrežnik](https://rjecnik.hr/mreznik/kisobran/), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=elxnXRg%3D) |
| zaštićen (follow-up) | *zàštīćen*, *zàštīćena*, *zàštīćeno*; infinitive *zaštítiti*, present *zàštītīm* | [zaštititi (HJP)](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15kURN9) |

For *euro* the sources disagree in tone: Školski rječnik gives *ȅuro*,
[HJP gives *èuro*](https://hjp.znanje.hr/index.php?show=search_by_id&id=fFtiXhg%3D).
The Croatian entry follows Školski rječnik, as in the earlier list. Neither
source puts the accent on *u* in *eura*. The spelling *tekučina* is treated
as a typo in this report; the engine entry is for *tekućina*, without an
automatic č-to-ć substitution in input text.

The noun corrections are in `CROATIAN`, leaving the other language tables
alone. `VERBS` gains *proslaviti* and *veseliti*. Whole verb stems now accept
`/` and `^` as explicit rising/falling tone, just like word entries:
`pr/oslav=i` carries the rising accent through the paradigm. Existing `'`
entries retain their automatic tone. `pr/i:č=a` gives *príčati, príčao,
príčajū*; exact Croatian forms supply *prȋča, prȋčam, prȋčaj, prȋčan*.
A broad *prič-* stem would have swallowed both patterns.

Homographs still need a reading choice: *pomoćnici* defaults to the
masculine N plural (*pomoćníci*), not D/L singular of *pomòćnica*;
*proslavi/proslave* default to the noun *prȍslava*, not the verb. Explicit
accent marks override those choices. This change adds no grammatical
disambiguator. Regression checks compare synthesized audio with explicitly
accented text for all twenty items and the follow-ups *kišobran* and
*zaštićen*, their case and verb forms, contrasting derivatives, and short phrases. *Kišobran*
uses exact noun forms to avoid assigning its accent to derived words;
Zvonko renders *kȉšobran*, following the same unstressed-length policy.

For *zaštićen*, the existing `zašt'i:t=i<pn` verb entry already encoded
the dictionary's present and passive shifts, but applied them only outside
Croatian. Adding `!` enables them for Zvonko too: *zàštićen, zàštićena,
zàštićeno, zàštićenima, zàštitim*. The infinitive, active participle and
imperative retain *zaštítiti, zaštítio, zaštíti*. The noun
[*zàštīćenōst* (HJP)](https://hjp.znanje.hr/index.php?show=search_by_id&id=f15kURJ0)
has a separate Croatian entry, without unstressed length. The existing
negative *nezàštīćen* (also confirmed by
[Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=neza%C5%A1ti%C4%87en))
and the Serbian/Bosnian shifted forms keep their existing behaviour.

**Battery, listening, reading and app names (8 October 2026 follow-up).**
The Croatian noun and verb forms were checked against Školski rječnik,
Mrežnik and HJP. The same policy of omitting unstressed lengths applies.

| Word | Chosen accent and related forms | Evidence |
|---|---|---|
| baterija | *batèrija*, *batèrijē*, *batèrije*, *batèrījā*, *batèrijama*; adjective *batèrījskī* | [Mrežnik](https://rjecnik.hr/mreznik/baterija/), [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=baterija), [baterijski](https://rjecnik.hr/search/?strict=yes&q=baterijski) |
| poslušati | *pòslušati*, *pòslušām*, *pòslušāj*, *pòslušao*, *pòslušān* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=poslu%C5%A1ati), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVpuWhI%3D) |
| pročitati | *pročìtati*, *pročìtām*, *pročìtāj*, *pročìtao*, but passive *prȍčitān* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=pro%C4%8Ditati), [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f1plWRA%3D) |
| Messenger | First-syllable stress; the existing *Mesindžer* transcription now has explicit *Mȅsindžer* | [Collins](https://www.collinsdictionary.com/us/dictionary/english/messenger), British /ˈmɛsɪndʒə/ |
| TikTok | First-syllable stress, rendered *Tȉktok* | [Oxford Advanced Learner's Dictionary](https://www.oxfordlearnersdictionaries.com/definition/english/tiktoktm), British /ˈtɪktɒk/ |
| WinTalker | *Vintòker*, with stress on *to*, also in *Vintòkera, Vintòkeru, Vintòkerom* | User's explicit pronunciation choice, **vin-TO-ker**; no authoritative accent entry found |

HJP gives *bàtērija*; the Croatian entry follows the Institute's two
dictionaries, which agree on *batèrija*. Exact noun forms and a separate
adjective stem cover the cases without assigning their accent to arbitrary
derivatives. `p/osluš=a` supplies the listening verb's rising tone throughout
its paradigm. The existing `proč'it=ap` already gives the correct infinitive,
present, imperative and active participle. A Croatian passive paradigm in
the lexicon supplies its exceptional falling tone, *prȍčitan*; the negative
*nepròčitan* and the Serbian/Bosnian readings are unchanged.

English stress does not specify a Croatian rising/falling pitch accent.
The short falling tones of *Mȅsindžer* and *Tȉktok* are explicit synthesis
adaptations of initial English stress, not claims of dictionary-prescribed
Croatian brand accents. *Vintòker* uses a short rising vowel to realize the
user's chosen non-initial stress. These name entries are shared by the
voices. `internal.json` transcribes Messenger and WinTalker with bounded
whole-word patterns and optional Croatian case endings; TikTok needs no
spelling replacement. Regression tests load the actual bundled dictionary
and compare the names, capitalization variants, cases and phrases against
explicitly accented input in all three formant voices. Longer unrelated
words are checked to remain outside the replacement patterns.

**Enida, Isaković, Greblički and Spasojević (8 October 2026 follow-up).** The listener specifies
a long stressed *i* in *Enída*. This replaces the earlier *Ènida* guess by
analogy; no dictionary entry for Enida was found. The shared lexicon now
keeps *Enída, Eníde, Enídi, Enídu, Enídom* and the possessive *Enídin*,
including longer forms such as *Enídinima*.

The listener clarified that *Isaković* is stressed on its **initial i**:
*Ìsaković*, with a short stressed *i* and a short **unstressed a**. Cases
and possessives retain this reading (*Ìsakovića, Ìsakovićem,
Ìsakovićevima*). The explicit entry overrides the generic surname rule in
`COMMON`, which every language loads; it was never Bosnian-only. The earlier long
reading came from [HJP's entry for Alija
Isaković](https://hjp.znanje.hr/index.php?show=search_by_id&id=fVllWhM%3D)
and Stipe Kekez's study of surname accents,
[*Prezime na naglasnoj razini kao razlikovni, identifikacijski čimbenik.
Kako ga očuvati?*](https://hrcak.srce.hr/file/122620), *Fluminensia* 23/2
(2011), 57–70, which records *Ìsāk → Isáković*. Those examples do not
establish the pronunciation of every bearer; the listener's correction
determines this entry.

The same listener places the stress of *Greblički* on the first *i*,
*gre-BLIČ-ki*. Its entry is now *Greblìčki*, retaining the existing short
vowel and using the engine's rising tone for non-initial stress. Its case
forms follow the same stem (*Greblìčkoga, Greblìčkim, Greblìčkima*).
No authoritative accented entry was found for this surname.

The listener clarified *Spasojević* as **SPA-so-je-vić**: *Spàsojević*,
with initial stress and a short **unstressed o**, also in *Spàsojevića,
Spàsojevićem, Spàsojevićevima*. Merely shortening the previously stressed
*o* did not implement that pronunciation. Explicit name and possessive
entries in `COMMON` prevent the generic *-ević* rule from restoring stress
and length on *o*. Both recorded and
formant voices use this front end. Tests cover cases, possessives,
capitalization, Cyrillic input and phrases in Zvonko, Stojan and Mirsad;
dedicated tests also check Josip, Detence, Baba and Đedo. Audio must
match explicitly accented input. Duration comparisons keep Enida's *i*
long, Isaković's unstressed *a* short and Spasojević's unstressed *o* short;
separate comparisons reject the previous stress on Isaković's *a* and on
Spasojević's *o* (both the short and long readings).

**Knezović and Knežević (8 October 2026 follow-up).** [HJP's onomastics
under *knez*](https://hjp.znanje.hr/index.php?show=search_by_id&id=elxuXBQ%3D)
records *Knȇzović* (long falling initial *e*) and *Knéžević* (long rising
initial *e*). Both match the listener's request for stress on *KNE* with
long *e*. HJP also records *Knezòvić*; the requested initial-stress variant
is used here. Shared entries retain the accent in cases and possessives
without matching the noun plurals *knezovi/kneževi*. Tests compare explicit
accents, vowel duration and tone in all eight speaking voices, including
Cyrillic input.

**Prijateljstvo, nevidljiv, potencijal, snalaženje, simulacijski, doživjeti,
poštovanje, interesantno (9 October 2026).** Each word was looked up with its
whole paradigm and family in HJP, Školski rječnik, Mrežnik, Wiktionary,
Rečnik Matice srpske (2011, page images on archive.org) and Alić's
*Akcenat u standardnom bosanskom jeziku* (2017), and every form was checked a
second time against the sources. Where a word showed a fault of a whole
class, the class became a rule (see "Word classes" above).

| Word | Chosen accent and related forms | Evidence |
|---|---|---|
| prijateljstvo | *prijatèljstvo* in every case, G pl *prijatèljstāvā*, in all three languages since 26 December 2026 (before that Serbian *prijatéljstvo*, RMS, and Bosnian *prìjatelj*, Alić). *prȉjatelj, nèprijatelj* on the first syllable; *prijatèljica, prijatèljskī, neprijatèljstvo* (G pl *neprijàtēljstāvā*), *sprijatèljiti, sprijàteljīm* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=eVZnUBE%3D), [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=prijateljstvo), [RMS](https://archive.org/details/recnik-srpskoga-jezika-2011/page/n1024/mode/1up) |
| nevidljiv | *nevìdljiv* in every form, *nevìdljivo, nevìdljivōst*, comparative *nevidljìvijī*; *vìdljiv* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=nevidljiv), HJP, RMS *невѝдљив* |
| potencijal | *potencìjāl*, every other case *potencijála*; *pȍtencijālan, pȍtencijālno*, but *potencijálnōst*; also *materijála, serijála, memorijála, tutorijála* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=potencijal), HJP, RMS *потенцѝја̄л, -а́ла* |
| snalaženje | *snàlažēnje* in every case; *snàlaziti, snàlazīm, snàlazio*; *snȃći, snȃđēm, snáđi, snàšao* (Serbian *snáći* until 26 December 2026); *snalàžljiv* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=snala%C5%BEenje), HJP *snàlaziti*, RMS *сна̀лаже̄ње* |
| simulacijski | *simulácījskī* in every form; *simulácija, simulírati, simùlātor* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=simulacijski), HJP |
| doživjeti | *dožívjeti, dožívio, dožívjela*, imperative *dožívi, dožívite*; present *dòživīm* (until 26 December 2026 *dožívīm*); *dòžīvljen, dȍživljāj, doživljávati*; the same for *preživjeti, proživjeti, nadživjeti*; *poživjeti, oživjeti* and *žívjeti* keep the accent in the present | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=do%C5%BEivjeti), [Mrežnik](https://rjecnik.hr/mreznik/dozivjeti/), HJP, RMS *дожи́вети, -вӣм* |
| poštovanje | *poštovánje* in every case, *nepoštovánje, samopoštovánje*; the verb *poštòvati, pòštujēm, poštòvao*; *pȍštovān, pȍštovānī*; *poštòvatelj, poštòvalac* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=po%C5%A1tovanje), HJP, RMS *поштова́ње* |
| interesantno | *interesàntno, interesàntan* in every form; *ȉnteres*; Serbian and Bosnian *ȉnteresovati, ȉnteresujēm, zàinteresovati, nezàinteresovān* | [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=interesantan), HJP, RMS *интересàнтан* |

Choices where the sources or the voices differ:

- *poštovanje* is also the verbal noun of *poštòvati*, which HJP and
  Wiktionary accent *poštòvānje*; every dictionary has the noun
  *poštovánje* (respect, the greeting), and that is what the voices say.
  The old lexicon entry *pȍštovati* was a variant of Rečnik Matice srpske
  only; HJP, Školski rječnik and Wiktionary have *poštòvati*.
- The Croatian dictionaries move the present of *doživjeti* to the prefix
  (*dòžīvīm*); Rečnik Matice srpske and Rječnik bosanskoga jezika do not
  (*dožívīm*). All three voices said *dožívīm* until 26 December 2026; since
  then every verb follows the Croatian dictionaries (`ISSUES.md` I-199):
  *dòživim*, and *doživi, doživite* are the command *dožívi, dožívite* at the
  head of a clause only. The passive participle *dòžīvljen* is the
  same in all the dictionaries and moves in every voice.
- *snašao* follows Školski rječnik (*snàšao*); HJP has *snȁšao*.
- Rečnik Matice srpske prints the Serbian *prijatéljstvo* and
  *neprijatéljstvo* (long rising), where the Croatian dictionaries and
  Wiktionary have *prijatèljstvo*, and Alić gives *prìjatelj* as the Bosnian
  form (*prȉjatelj* in the Croatian and Serbian dictionaries). Stojan and
  Mirsad followed them until 26 December 2026; the three languages have the
  Croatian accents since.
- The spelling *potencijale* is read as the accusative plural
  (*potencijále*), not the rare vocative (*pȍtencijāle*).

An independent review of the change found that the new rules and stems
also reached words outside them; these now have entries of their own:
*austrijskog, australijski* (above), *cementni, segmentni, pigmentni,
tangentni, prezentni, momentna*, *prijatèljujū* (of *prijateljèvati*),
*preživljénje, doživljénje*, *poštovatèljica*, the declined participles
*prežívjelīh, dožívjelōg*, and the long fused futures of the
first-syllable *-ovati* verbs. *Snàlazī, dòlazī* get the rising accent of
the rest of their paradigm; only the prefixes that also make a noun
(*prȍlaz, ȉzlaz, ȕlaz, nȁlaz*) leave the third person to the default.

**Egipat, proizvodnja, vodič, napomene (9 October 2026).** Looked up with
their paradigms and families in HJP, Školski rječnik, Wiktionary (en and
sh) and Rečnik Matice srpske (page images); the sources agree on all four.
Alić's handbook has none of them, so Mirsad follows the other two.

| Word | Chosen accent and related forms | Evidence |
|---|---|---|
| Egipat | *Ègipat, Ègipta* in every case (the rule for *-at* gave *egìpat*); *ègipatskī, Ègipćanin, Ègipćani, Ègipćānka* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=fF1kWxM%3D), Wiktionary *Ègipat*, RMS *ѐгипатскӣ, Ѐгипћанин* |
| proizvodnja | *proizvòdnja* in every case (was *prȍizvodnja*); *proìzvod, proìzvoda, proìzvodi*; *proìzvesti, proìzveo, proizvèdēm, proizvèden*; *proizvòditi, proizvòdio, proìzvodīm* (Zvonko *proizvòdim*, his verb policy), *proìzvođēnje*. The adjective stays *prȍizvodnī* (HJP; Školski rječnik has *proìzvodnī*) | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=dl9gXRI%3D), [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=proizvodnja), RMS *произво̀дња и произво́дња* |
| vodič | *vòdīč*, but *vodíča, vodíču, vodíčem, vodíči, vodíče, vodíčima* (was *vȍdič, vȍdiča*); *poluvòdīč, poluvodíča* | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=f19vXBh1), [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=vodi%C4%8D), RMS *во̀дӣч, -и́ча* |
| napomena | *nȁpomena* in every case, G pl *nȁpomēnā*; *napoménuti, napòmēnēm* (Zvonko *napoménem*), imperative *napoméni*; *napòminjati, napòminjēm, napòminjao* (was *napomìnjati*) | [HJP](https://hjp.znanje.hr/index.php?show=search_by_id&id=e1ZjWhg%3D), [Školski rječnik](https://rjecnik.hr/search/?strict=yes&q=napomena), RMS *на̏помена, напомéнути* |

*Napomene, napomenu* and *napomeni* are also the present and the imperative
of *napoménuti*. The noun has them (the `n` flag of `VERBS` now covers the
verbs in *-nuti*: their third persons go to the noun, their imperative is
the verb only at the head of a clause), so "Dodaj napomene", "u napomeni",
"kad napomene" have *nȁpomene*, and "Napomeni mu" has *napoméni*. Since
the noun has a lexicon entry, the front end now skips the lexicon for a
word that is a command only because it opens its clause; the one other
word this changes is a clause-initial *Koristi*, now the verb rather than
the noun *kȍristi*. The proizvod- family had the same fault as
*proizvodnja* (the accent on *pro-*), so *proizvod*, *proizvesti* and the
present of *proizvoditi* were fixed with it; *proizvodi* and *proizvode*
are the noun's (*proìzvodi*), which is also the dictionaries' present (the
noun is *pròizvod* since 27 December 2026).

Found along the way and left as they are: *kanala, generala, kapitala* and
the other genitives in *-ala* of nouns in *-al* still have the first
syllable stressed (*kanála*), because a rule for *-ala* would take the
participles (*gledala, razvijala*); only the nouns in *-ijal* are lexicon
entries now. The *-irati* verbs keep their accent in the present
(*simulíram, interesíram*), as decided earlier.

**Age words and čestitka (9 October 2026).** The listener asked for
*čestitka* and for *petogodišnji, šestogodišnji, sedmogodišnji,
osmogodišnji, desetogodišnji, stogodišnji* "and similar words concerning
age". HJP, Školski rječnik and Rečnik Matice srpske (page images) agree:

| Words | Accent | Before |
|---|---|---|
| *-godišnji, -godišnjak, -godišnjica, -godište* after any first part | on *go*, as in *gòdišnjī*: *petogòdišnjī, stogòdišnjī, dvadesetogòdišnjī, dvadesetpetogòdišnjī, novogòdišnjī, dugogòdišnjī, desetogòdišnjāk, stogòdišnjica, polugòdīšte*; *petogodišnjàkinja* (Školski rječnik) | the first syllable (*pȅtogodišnjī*) |
| *-mjesečni, -dnevni, -tjedni* after a number or *više-, jedno-* | on the linking vowel: *šestòmjesečnī, devetòmjesečnī, višèmjesečnī, tròmjesečnī, petòdnēvnī, jednòdnēvnī, tròtjednī*. Rečnik Matice srpske has *šestomèsečnī, devetomèsečnī* after two syllables (but *dvòmesečno, tròmesečno*) and *dvonèdēljnī*, which Stojan and Mirsad follow | the first syllable |
| *maloljetan, punoljetan* and their nouns | *malòljetan, malòljetnīk, malòljetnica, punòljetnōst*, Serbian *malòletan, punòletan* (Školski rječnik, Rečnik Matice srpske; HJP has *mȁloljetan*) | *maloljètan* |
| *godišnjak* | *gòdišnjāk, gòdišnjāka* | *godìšnjak* |
| *čestitka* | *čèstitka, čèstitke, čèstitākā* (Školski rječnik *čèstītka*, Rečnik Matice srpske *чѐститка и чѐстӣтка*; HJP *čȅstitka*) | *čestítka* (the rule for a long last stem syllable) |
| *čestitati* | *čestítati, čèstītām, čestítajū, čèstītāj, čestítao, čèstītān* in every voice (`VERBS`, `<p!`) | *čestìtati*, *čestìtaš* |

The compounds are a rule (`StressRules::time_compound()`), not lexicon
entries, because they are built freely from any number. The first part
must be a number or *jedno-, više-, malo-, puno-, polu-, sto-* for the
month, day, week and *-ljetan* compounds, so *pȍlētan* (*po-* + *let*)
is not taken; *-godišnji* takes any first part (*novogòdišnjī*).

**The fifth list (9 October 2026).** 24 words the listener collected:
*odabir, odabrano, asistenta, asistenata, učenici, izgleda, komentar,
prekini, živote, spava, nema, lica, kredita, stavka, krećete, kreni,
prikvači, dokumentarac, vlasti, novcem, sustav, radnje, dar, važi*. They
were looked up with their paradigms in Školski rječnik, HJP, Hrvatski
mrežni rječnik (where it has them), Wiktionary and Rečnik Matice srpske
(page images); the sources agree on all of them. Alić's handbook has only
*život* (*žìvot, živòta, živòte*, as the others). Stojan and Mirsad have
the lengths after the accent where the dictionaries write them; Zvonko
leaves them out, as everywhere.

| Word | Accent now | Before |
|---|---|---|
| odabir | *ȍdabīr, ȍdabīra, ȍdabīru* in every case | *odàbir, odabíra* (the rule for *-ir*) |
| odabrati | *odàbrati, odàberēm* in every voice (`!`), *odabèri, odàbrah*, but *ȍdabrao, ȍdabrān, ȍdabrāno*; *odàbirati, odàbirēm* and *izàbirati* | Zvonko *odabèrem*, *odàbrao*, *odabírati* |
| asistent | *asìstent, asìstenta* (unchanged), G pl *asìstenātā*, *asìstentica* (HJP also *asistȅnt*) | *asistenáta*, *asistèntica* |
| učenik | *ȕčenīk, ȕčenīka, ȕčenīci*, *ȕčenica, ȕčeničkī* | *učeníka, učeníci* |
| izgled, izgledati | *ȉzglēd, ȉzglēda* in every case; *ìzglēdām, ìzglēdāj*; *izglédati, izglédao, izglédajū* (unchanged) | *izgléda, izglédam* |
| komentar | *komèntār, komentára* (unchanged: already right) | |
| prekinuti | *prèkinuti, prèkinēm, prèkini, prèkinuo, prèkinūt* in every form; *prekídati, prèkīdām* (Zvonko *prekídam*, his verb policy) | *prekíni, prekínuo*: two wrong lexicon stems |
| život | *žìvot*, but *živòta, živòtu, živòte, živòti*; *žìvotnī*; *živòtinja* | *žìvota, žìvote*, *žȉvotinja* |
| spavati | *spávati, spávao, spávajū*, but *spȃvām, spȃvā, spȃvāj* | short *spȁva* |
| nemati | *némati, némao, némajū*, but *nȇmām, nȇmā, nȇmāj* | short *nȅmā* |
| lice | *líce, líca, lícem* in every case | short *lȉca* |
| kredit | *krèdīt*, but *kredíta, kredíte*; *krèdītnī* | *krȅdita* |
| stavka | *stȃvka, stȃvci, stȁvākā* | short |
| kretati, krenuti | *krétati, kréći, krétao, krétānje*, but *krȇćēm, krȇćēte, krȇćē*; *krénuti, kréni, krénuo*, but *krȇnēm, krȇnē* | short |
| prikvačiti | *prìkvačiti, prìkvačīm, prìkvači, prìkvačen*; *zàkvačiti, òtkvačiti*, and *prìkačiti, zàkačiti, òtkačiti* | *prikváči, zakváči, otkáči* (the rule for *-ač*) |
| dokumentarac | *dokumentárac, dokumentárca*, G pl *dokumèntārācā* (*dȍkumentārnī* unchanged) | *dȍkumentarac* |
| vlast | *vlȃst, vlȃsti, vlȃšću, vlástima*; locative *vlásti* after *u, na, o, po, pri* (Zvonko) | short |
| novac | *nòvac, nóvca, nóvcu, nóvcem*; *nȏvci, nȏvce, nȍvācā* | short |
| sustav | *sústav, sústava, sústāvan, sústavno*, but *sustàvnijī* | short |
| radnja | *rádnja, rádnje, rádnji* in every case | short |
| dar | *dȃr, dȃra, dȃru*; locative *dáru* after a preposition (Zvonko); *dȁrovi, dȁrōvā* | short |
| važiti | *vážiti, vážio, vážēćī*, but *vȃžīm, vȃžī, vȃžē* | short |

Most of the short ones were not wrong in place but in length and tone:
the default puts a short accent of no particular tone on the first
syllable, and these words have a long one there. The present of
*spavati, nemati, kretati, krenuti, važiti* is falling and the rest of
the verb rising, so the verb is in `VERBS` with the rising accent and its
present persons are lexicon entries with the falling one.

*Izgleda* is both the noun's genitive (*ȉzglēda*) and the verb's third
person (*ìzglēdā*); the noun has it, as for *obavijesti*, although the verb
is far more frequent (both stress the first syllable). *Odabire* and
*odabiru* are both the noun's (*ȍdabīre, ȍdabīru*) and *odàbirati*'s
(*odàbirē, odàbirū*); the noun has them too.

Two rules were at fault. The nouns in *-nik* after a vowel in a prefixed
word moved the accent to the long *i* in every case but the nominative
(*učeníka*). That is right for the longer ones (*zaposleníka,
zarobljeníka, povjereníka, sudioníka, zatvoreníka*), but those of three
syllables keep the first syllable throughout in HJP and Školski rječnik:
*ȕčenīk, ȕčenīka; pòznanīk, pòznanīka; pòdanīk; ùstanīk; ìzgnanīk;
prògnanīk*; also *pòslanīk* (HJP, Rečnik Matice srpske; Školski rječnik
has *poslànīk, poslaníka* for the envoy). `StressRules::long_stem()` now
leaves them on the first syllable, which also fixed *spȍmenīci,
zàmjenīci, zàmenīka*; *ugljènīk, ugljeníka* (Rečnik Matice srpske) is a
lexicon entry. The rule for *-ač* took the prefixed verbs in *-kvačiti*,
*-kačiti* (*prikváči*); they are in `VERBS` now. The verbal noun
*némānje* (HJP) made *nemanja* *némānja*; the name *Nèmanja* (Wikipedia
[němaɲa]) went into `tools/formant/persons.tsv` so that it keeps its own
accent.

**The sixth list (9 October 2026).** The words the listener collected:
*karijera, umjetnik, umjetnost, umjetnički, album, jedinstven,
beskompromisan, kompromisan, kompromis, zanima, plačenik, povijest,
ostavština, odjelo, obilježila, gubitak, gubici, gubicima, debitantski,
neukrotiv, ljubav, debil, izdanje, nezaobilazan, boja, teško, odmori, bol,
bolno, neprekosnoven, krhotine, tuga, tužno, tužan, tužna, tužni, tužne,
duga, šalata, važno, lažno, laž, ruža*. Sources: Školski rječnik, HJP,
Hrvatski mrežni rječnik (*karijera, album, ljubav, izdanje, duga*),
Wiktionary, Rečnik Matice srpske (page images) and Alić's handbook
(*ùmjetnīk, ljúbav, gubítak, bȏlan, zanímānje*).

| Word | Accent now | Before |
|---|---|---|
| karijera | *karijéra* in every case; the same rule gives *premìjer, premijéra, barijéra, rivijéra, hotelìjer, interìjer, financìjer, atelìjer* (oblique *-ijéra*), and *prȅmijērnī, hotelìjērskī, hijèrātskī, hijeròglīf, arhijèrej* are entries | *kàrjera*: the *ije* was taken for jat |
| umjetnik | *ùmjetnīk, ùmjetnīci, ùmjetnica, ùmjetnōst, ùmjetničkī*; ekavian *ùmetnīk, ùmetnōst* | first syllable, no tone; *umjètnički* |
| album | *àlbūm*, but *albúma, albúmi, albúmima* | *àlbuma* |
| jedinstven | *jedìnstven, jedìnstvenōst*, but *jedínstvo* | first syllable |
| kompromis | *kompròmis, kompròmisan* (HJP, RMS, Wiktionary; Školski rječnik *kȍmpromis*); *bèskompromisan* (Školski rječnik, Wiktionary), Stojan and Mirsad *bȅskompromisan* (HJP, RMS) | *kȍmpromis*, *beskompromìsan* |
| zanimati | *zanímati, zanímao, zanímajū, zanímānje*, but *zànīmām, zànīmā, zànīmāj, zànīmān* in every voice (`!`) | *zaníma* (a lexicon stem) |
| plaćenik | *plȃćenīk, plȃćenica, plȃćeničkī*, also as written *plačenik* | short |
| povijest | *pȍvijēst, pȍvijesnī* | no tone, so the long *ije* after it was heard as the stress |
| ostavština | *ostávština* (HJP, RMS; Školski rječnik *òstāvština*) | short *ostàvština* |
| odijelo | *odijélo* in every case, *odélo*, and *odjelo* as written; *odjela, odjelu* stay *òdjel*'s | *òdijelo* |
| obilježiti | *obìlježila* (unchanged: already right); ekavian *obèležiti, obèležen* in `VERBS`, also *zabèležiti* | *òbeležen* |
| gubitak | *gubítak, gubítka, gubíci, gubícima*, G pl *gùbītākā*; Mirsad *gubítākā* (Alić: the type keeps the accent in every case). The same for *dobítak, užítak, primítak, odbítak, razvítak, boljítak, zgodítak, probítak, imútak, osnútak* (HJP) | *gùbitak, gùbici* (the rule covers only *-itk-*) |
| debitant | *debìtant, debìtantica, debìtantskī* | *dèbitantskī, debitàntica* |
| neukrotiv | *neukròtiv* | *nȅukrotiv* |
| ljubav | *ljúbav, ljúbavlju, ljúbāvnī, ljúbāvnīk* | short |
| debil | *dèbīl*, but *debíla, debíli* | first syllable |
| izdanje | *izdánje* in every case | *ìzdanje* |
| nezaobilazan | *nezaobìlazan, zaobìlazan*; Stojan and Mirsad *nȅzaobilāzan* (RMS) | *nȅzaobilazan* |
| boja | *bòja, bòje, bòjōm* (the noun has *boji, boje* over *bòjiti, bȍjati se*) | no tone |
| težak | *tȇško, tȇškī*, but *téžak, téška* (HJP, RMS, Wiktionary; Školski rječnik *tȇžak*); *tȅžē, tȅžī* | short |
| odmor | *òdmor, òdmori*; *odmòriti, òdmorīm, òdmoren* in every voice; "odmori" is the imperative *odmòri* at the head of a clause | no tone |
| bol | *bȏl, bȏla, bȏli, bólima, bȍlovi* (Školski rječnik; HJP *bólovi*); locative *bólu, bóli* after a preposition (Zvonko); *bȏlan, bȏlno, bólna, bòlnijī* | short *bȍl* |
| neprikosnoven | *neprikosnòven*, also as misspelled *neprekosnoven* | first syllable |
| krhotina | *kr̀hotina* (HJP, Wiktionary; Školski rječnik *kȑhotina*) | *krhotína* (the rule for *-ina*) |
| tuga, tužan | *túga, túzi, túgōm; túžan, túžna*, but *tȗžno, tȗžnī* and *tùžnijī*; Stojan and Mirsad *tȗžan, tȗžna* (RMS's first form) | short |
| duga | *dùga*, the adjective (*duga noć*), far commoner than the rainbow *dúga* and the debt's genitive *dȗga* | no tone |
| važan | *vážan, vážna, vážnōst*, but *vȃžno, vȃžnī* and *vàžnijī* | short |
| lažan, laž | *lȁžan, lȁžno, làžna, làžnijī; lȃž, lȁži, làžima* | short *lȁž* |
| ruža | *rúža* in every case | short |

*Boli* is both *bȏl*'s case and *bòljeti*'s *bòlī* (it hurts). The noun has
it, but where the words around make the verb plain it is the verb: a
pronoun clitic right after it or before it with at most two adverbs
between (*Bòli me glava, Bòli li te, Što te bòli, Glava me i dalje bòli*),
*je* after it at the head of the clause (*Bòli je glava*), and before it
negation, an adverb, a conjunction, a stressed pronoun or a part of the
body (*Ne bòli, To jako bòli, Gdje bòli, ako bòli, Mene bòli glava, Srce
bòli*). Within two words after a preposition it stays the noun (*bez bȏli,
zbog jake bȏli ga je…*), and so it does with the demonstrative *te* (*Te
bȏli su prošle*); *na bȏli* is the accusative, not the locative *u bóli*.
*Šalata*
(the Zagreb park, or a regional word for salad) is in no dictionary and
was left as it was (*šaláta*, like *saláta*).

*Obilježila* was already right (*obìlježila*). Inside a sentence its
stressed *bi* peaks only 0.7 semitones above the *lje* after it (the
rising accent's "55.53", see "The melody of read Croatian"), which may be
what is heard as *obiljéžila*; the model was not changed in this round.

**The seventh list (9 October 2026).** *nikad, nikada, poboljšanja,
reproducirano* (HJP, Školski rječnik, Rečnik Matice srpske):

- *nȉkad, nȉkada*: *nikada* was *nikáda*, taken by the rule for loans in
  *-ad* (*komád, limunáda*), and so were *ikada, nekada, katkada,
  kadikada*. The adverbs are exact entries (*ȉkad(a), nȅkad(a),
  kȁtkad(a), òtkad(a), dòkad(a), dòsad, pònekad(a), kadìkad(a),
  svȁgda*); the rule is unchanged, because the loans in *-kada* need it
  (*blokáda, barikáda, kaskáda*). *Dosada* is also the noun *dȍsada* and
  was left alone.
- *poboljšánje*: the verbal nouns of the prefixed perfectives in *-ati*
  with a short accent and the passive one syllable back (`ap` in `VERBS`:
  *pobòljšati, pȍboljšān*) have a long rising *-ánje* in HJP, Školski
  rječnik and Rečnik Matice srpske: *poboljšánje, povećánje, uvećánje,
  pojačánje, ojačánje, pogoršánje, obećánje, olakšánje*. They had the
  verb's accent (*pobòljšanje, obèćanje*); `StressRules::form_of` now
  gives every voice *-ánje* for that class.
- *reproducírati, reprodùcīrām, reprodùcīrano, reproducírānje* (HJP) in
  every voice, as *inspirírati* already was; the other verbs in *-irati*
  keep Zvonko's *-írano* (*aktivírano*). *rȅproduktīvan* (HJP).

**The eighth list (9 October 2026).** *karte, zdravlje* (HJP, Školski
rječnik, Wiktionary, Rečnik Matice srpske; all agree): *kȃrta, kȃrte* in
every case and the genitive plural *kȁrātā* (it was *karáta*, the rule for
loans in *-at*), *kàrtica*; *zdrȃvlje* in every case, *zdràvstvo,
zdràvstvenī*. They had been short, with no tone. *privitak, privici*: *privítak, privíci, privícima*, G pl *prìvītākā* (HJP,
Školski rječnik, Wiktionary), with the other nouns in *-itak* of the sixth
list (Mirsad *privítākā*, as Alić has the type); they had *prìvitak,
prìvici*. *prìvijen* (of *priviti*) is no longer read with the jat
diphthong: *pri-* joins the prefixes of *viti* in `is_ije_diphthong`.

**The ninth list (9 October 2026).** *dokumenti, različit, strana, strane,
stranama, Danijela* (HJP, Školski rječnik, Wiktionary, Rečnik Matice
srpske):

- *rázličit, rázličitōst* in every form, but *različìtijī*; it was
  *razlìčit* or a short first syllable.
- *strána, stránē, stránama*, G pl *stránā*; A *strȃnu*, N pl *strȃne*, D
  *strȃni* and the locative *stráni* after a preposition (Zvonko). They
  had been short. *Strane* is read as the genitive (*s druge stráne, od
  stráne, dvije stráne*), far commoner than the plural *strȃne*;
  *strani, stranu, strano, stranom* have the falling accent of the
  adjective *strȃn* (*strȃnī jezik*), which is also that of the noun's
  dative, accusative and plural.
- *dokùment, dokùmenti* and *Dànijela* (Wiktionary, like *Dàniel* in HJP)
  were already right; only the genitive plural *dokùmenātā* was on the
  first syllable. Inside a sentence the syllable after their rising accent
  stays as high as the stressed one (*Dànijela*: +3.2 and +3.4
  semitones), as the rising accent of standard Croatian has it; the
  listener chose that over a lower post-tonic syllable.
- *vijest* (Školski rječnik, HJP, Wiktionary): *vijȇst, vijȇsti, vijȇšću*
  with the long falling accent, but *vijéstima* and the locative *vijésti*
  after *o, po, pri* (not after *u, na*, where it is the accusative plural:
  *reagirati na vijȇsti*); ekavian *vȇst, vȇsti, véstima*. Only *vijest*
  itself had a tone before; the other forms had none, and *vest* was short.
- *rázmak, rázmaci*, G pl *rázmākā*, and *rázmaknica* (HJP, Školski
  rječnik); they had been short. *razmàknuti, razmàkni, razmàknuo*, but
  *ràzmaknēm, ràzmaknūt* in every voice (`!`; Zvonko had *razmàknem*), and
  *ràzmicati, ràzmičēm* (was *razmìcati*).
- The name of Y is *ȉpsilōn* (HJP), in running text and when spelled; the
  rule for loans in *-on* had made it *ipsìlon*. *èpsilōn* the same.
- *cȃrstvo, cȃrskī* and *králjevstvo* in every case, G pl *cȃrstāvā,
  králjevstāvā* (HJP, Školski rječnik, Wiktionary): they had been short,
  and *kraljevstava* was *kraljevstáva*.
- *ćȃr; čȃr, čȃri, čárima* and the locative *čári* after a preposition
  (Školski rječnik); *čárati, čárao, čárajū*, but the present *čȃrām,
  čȃrā, čȃrāj* (as *spávati, spȃvām*); *čȁroban* (was *čaròban*);
  *očárati, začárati*, but *òčārām, òčārān* in every voice. They had been
  short.
- *prìtisnuti* on the first syllable in every form (was *pritìsnuti,
  pritìsnuo*), *prìtisak*; *pritískati*, but *prìtiskām, prìtīšćēm*;
  *ujedíniti, ujedíni, ujedínio*, but *ujèdīnīm, ujèdīnjen* in every voice
  (was *ȕjedinjen*), so *Ujèdinjeno Králjevstvo*.
- *minimálac, minimálca, minimálci, minimálācā* (HJP, jargon for the
  minimum wage): the nominative and genitive plural were on the first
  syllable; the rule for the other cases cannot take the nominative,
  since the agent nouns in *-alac* keep the verb's accent (*glȅdalac,
  čìtalac*). The adjective *mȉnimālan* had no tone; *minimálnōst* was on
  the first syllable.
- *fȋrma* in every case (HJP, Školski rječnik, Wiktionary); it had been
  short.

**The eleventh list (10 October 2026).** *trenutaka, sitnice, nezapaženo,
zanat, pismo, stari, mladi, tužno, detalji* (Školski rječnik, HJP, Rečnik
Matice srpske page images, Wiktionary; they agree except where noted):

- *trenútak, trenúci*, G pl *trènūtākā* had the dictionaries' accent
  already, but Zvonko read the three lengths after it, which the lexicon
  leaves out for Croatian everywhere else (*gùbitaka*): Zvonko now says
  *trènutaka*, and the same for *pòdataka, dòdataka, zàdataka, òstataka,
  pòčetaka, zavr̀šetaka, izùzetaka*. Stojan keeps *trènūtākā* (RMS, HJP);
  Mirsad has *trenútākā, podátākā*, since Alić gives the type of
  *gubítak* its accent in every case, as for the nouns in *-itak*.
- *sitnìca* in every case (was *sȉtnica*).
- *nezàpažen, zàpažen*: *zàpaziti, zàpazīm, zàpazio* are in VERBS
  (*zapàziti* before; the participles were on the first syllable with no
  tone), and the negated participle follows from them. With them
  *zapážati, zapážao, zapážānje* and the present *zàpāžām*, *zàpāžān* in
  every voice; *òpaziti, òpažen* (was *opàziti*) and *opážati, òpāžām*.
- *zànāt, zanáta, zanáti*, G pl *zanátā*; *zànātskī* (all were on the first
  syllable without tone or length).
- *písmo, písma, písmima*, G pl *pȋsāmā* (were short); *pȉsmen* is
  untouched.
- *stȃrī, mlȃdī* and the other definite forms (*stȃrōg, stȃrā, stȃrō,
  mlȃdōg*); they were short. The indefinite *stàra, stȁro* is the rarer
  predicate, so *stara, staro* are read as the definite (*stara lozinka*).
  *mlȃd* is now long (it was *mlȁd*), and *mlada* is *mláda*, the
  indefinite and the bride.
- *túžno* for Zvonko (Školski rječnik, adverb and neuter); HJP, Rečnik
  Matice srpske and Wiktionary have *tȗžno*, which Stojan and Mirsad
  keep. The same split is in *vážno* (Školski) / *vȃžno* (HJP), which was
  not changed.
- *dètālj, detálja, detáljem, detálji*, G pl *detáljā* (all were on the
  first syllable); *dètāljan, dètāljna* (was *detàljan*), the adverb
  *dȅtāljno*.

On the open question of
the rising accent (*obilježila*, see the sixth list) the listener asked for
what is most accepted for Croatian; the model keeps the post-tonic syllable
high, as the phonetic descriptions of standard Croatian have it.

### Place names

The listener also asked to check the accents of the towns, villages and
regions of Croatia, Bosnia and Herzegovina, Serbia, Montenegro, North
Macedonia and Slovenia. The lists of places came from the GeoNames country
files (every populated place with a population: 6,633 in Croatia, a few
hundred towns in each other country; for Kosovo the Serbian names), from
Wiktionary's categories of places in the six countries, and from a list of
regions, islands, mountains, rivers and counties. Their accents came from:

- **HJP**, which has some 1,100 Croatian settlements, down to villages of a
  few hundred people (*Kȕmrovec*, *Lòvinac*), with the genitive where the
  accent moves (*Knȋn, Knína*; *Trògīr, Trogíra*; *Hvȃr, Hvára*), and the
  larger towns of the other countries;
- **Wiktionary** (the Serbo-Croatian entries of some 800 places, often from
  HJP or from Raskovnik);
- **Vuk's Srpski rječnik** through Raskovnik, for Serbian, Bosnian and
  Montenegrin towns (only entries whose definition names a place; Vuk writes
  the length after the accent with the same mark as the long falling accent,
  *Mòstȃr* for *Mòstār*).

The Croatian voice takes HJP first, then Wiktionary, then Vuk; the Serbian
and Bosnian voices take Wiktionary first for places in Serbia, Montenegro,
Bosnia and Herzegovina, Kosovo and North Macedonia, and HJP first for
Croatia and Slovenia. Where HJP gives two accents (*Vȁraždīn* and
*Varàždin*, *Vȕkovār* and *Vukòvār*) and the engine already says the second,
it was left alone.

Every place was declined (nominative, genitive, dative/locative,
accusative, instrumental; plurals such as *Vȋnkōvci, Vȋnkovācā*;
adjectival names such as *Mȁkarskā, Mȁkarskōj*) and each form was run
through the front end twice, once plain and once with the dictionary's
accent written on it; a place whose plain forms came out with the stress on
another syllable, another length of the stressed vowel or another tone went
into the table. Of the 1,477 places with a dictionary accent (1,133 in
Croatia, 94 in Bosnia and Herzegovina, 104 in Serbia, 61 in Montenegro, 25
in North Macedonia, 46 in Slovenia, 14 Serbian names in Kosovo) the front
end had 624 wrong in at least one form for the Croatian voice (501, 37, 42,
22, 3, 18 and 1), mostly the length of the stressed vowel (*Sìsak* for
*Sísak*, *Pùla* for *Púla*), the accent of the oblique cases (*Knìna* for
*Knína*, *Sòlina* for *Solína*), the long-stem rule (*Slavónija* for
*Slàvōnija*) and the default first syllable (*Ìlidža* for *Ilìdža*). After
the exclusions below, 580 places with some 2,500 spellings are in the
table. The other 5,100 Croatian settlements and most villages of the other
countries are in none of the three sources and keep the rules; going by the
places that are, about four in ten of them have a wrong accent in at least
one form.

The forms are in `src/common/languages/{hr,sr,bs}/tables/places.txt`
(and `persons.txt` for the personal names below), generated by
`tools/formant/proper_names.py` from `tools/formant/places.tsv` (one row per
place with its accented nominative and genitive, gender, the voices it is
for and the source). To add or correct a place, edit the TSV and run the
script.
The table is used for **words written with a capital letter**, so a
village does not change the common word it is named after (*Púla* /
*pȕla*, *Bȃr* / *bȁr*), and not in text written all in capitals (a
heading or a button, "ZATVORI PROZOR", is not the town *Prózor*). A place
or a person none of whose forms is a common word is read from the table in
any case (see "Names in any case" below). The
user's own accent entries, stems included, come before it. A place spelled
like a frequent word (among the 50,000 commonest forms of the Croatian,
Serbian and Bosnian subtitle frequency lists, or any word of HJP when the
place is small) is marked `=` and is not used for the first word of a
clause, where its capital says nothing: "Bar ću doći" keeps *bȁr*, "u
Baru" has *Báru*. (The front end sees one clause at a time, so after a
comma such a place keeps the common reading too; that errs on the safe
side.) Since a capital does not tell a place from a person,
forms that are also personal names of another accent are left out (*Lúka*
of Banja Luka and Vela Luka against the name *Lȗka*, the genitives *Bora*
of Bor and *Nína* of Nin against the names Bora and Nina), and so is every form of a word of a place
under 10,000 people one of whose forms is among the 30,000 commonest words
(*Sèlo, Sèlom* of Bicko Selo), and villages under 1,000 people named like
one of the 10,000 commonest words; the noun *Tùrčin*, *Tùrčina* keeps its
accent against the village *Tùrčīn, Turčína*. Where two places give one
spelling two accents, the bigger place keeps it (*Kȃrlovca* of Karlovac,
not *Karlovca* of Karlovec Ludbreški), and `proper_names.py` refuses to
write such a pair. A one-syllable name with a long falling accent whose genitive
no source gives keeps only its nominative, since the accent of these often
moves (*Knȋn, Knína*; *Nȋš, Níša*). In a name of several words the head noun
and the adjectives are declined (*Slàvōnskī Brȏd, u Slàvōnskōm Brȏdu*;
*Bȁbina Gréda*); generic adjectives (*Nova, Veliki, Donji, Sveti*) and
personal names inside a name (*Marija Bistrica*) keep their own accents.

The adjectives of the county names are common words and went into the
lexicon itself: *zágrebačkī, kȃrlovačkī, kòprīvničkī, kríževačkī,
prímorskī, lȋčkī, knȋnskī, dalmàtīnskī, nerétvanskī, međìmurskī* (HJP; the
other county and canton adjectives were already right). Older lexicon
entries that disagreed with HJP were corrected for lowercase text and
derived words as well: *Bjȅlovār* (was *Bjelòvār*), *Virovìtica*
(*Viròvitica*), *Ȍgulīn* (*Ogùlīn*), *Ivánec* (*Ivànec*), *Slàvōnija*
(*Slavónija*), *Dàlmācija* (*Dalmácija*), and *Bȅograd* for the Croatian
voice (Serbian *Beògrad*). *Osijek* stays two syllables with the diphthong,
*Ȍsjēk*, as HJP and Wiktionary write it (*Ȍsijēk*, /ôsjeːk/), although many
speakers say three.

### Personal names

The listener then asked for the given names and surnames of the
ex-Yugoslav countries, "as many as you can". The same method as for places:

- **Lists**: the given names and family names of every person in Wikidata
  with the citizenship of Croatia, Serbia, Bosnia and Herzegovina,
  Montenegro, North Macedonia, Slovenia, Kosovo or one of the Yugoslavias
  (14,800 names, with the number of people bearing each), and Wiktionary's
  1,500 Serbo-Croatian given names and surnames. All of them were looked up
  in HJP, the 2,500 commonest Serbian, Bosnian and Montenegrin ones also in
  Vuk's dictionary.
- **Accents**: HJP, whose answer for a given name lists every notable person
  of that name with the surname accented (*Ìvan*: *Arȁlica, Bérčić, Búnić,
  Belosténec, Cànkar* ...), and which writes given names either bare
  (*Tòmislav*, *Jòsip (Jósef)*) or with gender and genitive (*Máte m 〈G
  Mátē〉*); Wiktionary; Vuk's Srpski rječnik through Raskovnik (*Mȉlōš*,
  *Jòvan*, *Đȏrđe*), whose accents are those of the 19th century and come
  last. The Croatian voice takes HJP first, the Serbian and Bosnian voices
  Wiktionary first. Where the engine already says one of the sources'
  accents (HJP *Jovánović*, Wiktionary *Jòvanović*), the name is left alone.

2,052 names and surnames had an accent in one of the sources (1,681 from
HJP, 301 from Vuk, the rest from Wiktionary). The front end had 736 of them
wrong in at least one case form for the Croatian voice, three in five of
them by the length or tone of the first syllable (*Dàrko* for *Dárko*,
*Màrko* for *Mȃrko*, *Jùrić* for *Júrić*, *Stàrčević* for *Stárčević*),
the rest by the place of the accent (*Tamára* for *Tàmara*, *radòmir* for
*Rȁdomīr*). 636 are in the table. Left out: 281 names the lexicon already
had, 136 that the engine already reads as one of the sources has them, and
99 rare names (fewer than ten people in Wikidata) one of whose forms is a
common word (in the 50,000 commonest forms, or a word of HJP: *Kolega*,
*Era*, *Lasta*, *Suton*, *Gala*, *Mirne* of *Mirna*), since a capital
letter would then turn that word into the name in a title or at the start
of a sentence. Most surnames of private people are in none of the sources;
for them the rules stay, which for the commonest shapes (*-ić*, *-ović*,
*-ević*) give the right syllable and often the wrong length.

Names and surnames keep the nominative's accent in every case (*Ìvan,
Ìvana*; *Màrija, Màrije*; *Kováčević, Kováčevića*; *Kránjec, Kránjca*);
names in *-a* decline like *Màrija* (*Nìkola, Nìkole*; *Kȑleža, Kȑleže*),
in *-ije* like *Ìgnācije, Ìgnācija, Ìgnācijem*, those in *-ko* like *Mȃrko,
Mȃrka*, and men's names in *-e* borne mostly in Croatia like *Ánte, Ánti,
Ántu*. The other names in *-e* (*Pȃvle, Pȃvla*; *Đȏrđe*), in *-o* (*Ìvo,
Ìve* or *Mȃrko, Mȃrka*) and those that may lose a vowel (*Pètar, Pètra*,
but *Nòvāk, Nòvāka*) get only their nominative unless a dictionary gives
the genitive; Pètar's possible cases still count when another name has the
same spelling (*Pétra*, the woman's name, gives way to *Pètra*).

The table of names is used like the table of places, for words written
with a capital letter and, for a name that is only a name, in any case;
a name wins over a place of the same spelling. A name spelled like a frequent common word of another
accent is not used for the first word of a clause: every case form that is
among the 50,000 commonest words (*Ìde, Ìdi* of *Ìda* against *ide, idi*;
*Lȗke, Lȗku*; *Máti* of *Máte*), and the nominative when it is among the
10,000 commonest (*Lȗka, Véra, Náda* against *luka, vera, nada*) or a word
of HJP with another accent (*Áli*, *ali*). Names the lexicon already had
from the listener's corrections (*Zvónko*, *Vládo*, *Ìsaković*,
*Spàsojević*, *Enída* ...) are not touched.

**Names in any case (December 2026).** A Slovenian tester found that
*Kristína* was right only with a capital, and asked that the stress not
depend on the case of the letters, in Croatian, Serbian and Bosnian too
(`ISSUES.md` I-36, with I-41 for Slovenian); a Croatian tester's list had
*katić* written small with the accent of *Kátić*. The maintainer's rule
(8 December 2026): a word that is only a name is the name in small letters
and in capitals too; a name spelled like a common word keeps the common
word in small letters and is the name with a capital inside a sentence, as
before. `proper_names.py` marks `+` the forms of a name none of whose
forms is a common word, and `Lexicon::proper_any` holds them. A form is a
common word when the Hunspell dictionary of Croatian or Bosnian
(LibreOffice's `hr_HR`, `bs_BA`) accepts it written small, or the Serbian
one (`sr-Latn`) accepts it and another form of the same name (that
dictionary lists many places small with the suffixes of their adjectives
but not their cases: *drina*, *zagreb*, *knin*), or HJP has the
nominative as a common word (*pȕla* beside *Púla*, which Hunspell does not
know); and *neda*, *ne da* written as one word, is one too. One common form
is enough for the whole name, since Hunspell may know one form of a common
word and not another. The verdicts are kept in
`tools/formant/proper_names_common.tsv`, so the tables are made without
Hunspell or HJP. The table of a form that is only a name is not used where
the built-in lexicon has the spelling, nor for a letter's name. 3,507 forms
of the Croatian tables are only names, 3,503 of the Serbian and Bosnian.
Every word of the golden corpus, `docs/laprdus.md`, the Croatian changelog
and the tests' strings, read as written, small and in capitals, old against
new: 53 forms move in Croatian and 47 in Serbian and Bosnian, every one a
name (*Kátić, Knȋn, Drína, Velèbit, Vlàdimir, Rȁdomīr, Ilìdža, u
Zvorníku*). An old/new run of `golden.py`: 9 of 45,700 renderings differ,
each a name written small (*dženana*, the *velebit* of the voice id
`lika_velebit`, *rimac*). Tests: `a_word_that_is_only_a_name_is_the_name_in_any_case`
in `src/common/languages/tests.rs`, and
`place_names_follow_the_dictionaries_in_their_case_forms` in
`tests/formant.rs`.

Two-part Slavic names in *-mir*, *-dar* and *-zar* (*Rȁdomīr, Vlàdimir,
Krȅšimir, Tȉhomir, Bȍžidār, Svȅtozār*) are a rule of their own
(`StressRules::slavic_compound_name()`), so that names outside the
dictionaries are right too: the rule for loans with a long last stem
syllable had *radòmir, radomíra, krešìmir, božìdar*. It applies only to
words written with a capital letter, since *gospòdār*, *deprimíra* and
*uznemíri* have the same shape, and not to a form in *-a* at the head of a
clause ("Deprimira me").

An independent review of the names found the faults fixed above (the
country *Mȃli* in *Mali Lošinj*, *Kolega* in "Dragi Kolega", *Pétru* for
*Pètru*, rare names that are common words, the *-mir* rule on *Deprimira*,
*-ec* surnames without their fleeting vowel, *-ije* names declined like
*Ante*, and *Vera* or *Nada* at the start of a sentence).

### English words

English words and names turn up in Croatian, Serbian and Bosnian text all
the time (app names, labels, quotes), and in October 2026 the listener
heard them stressed "strangely": *croatian* as croa-TI-an, *Ableton* as
a-BLE-ton, *ElevenLabs* as E-leven-labs, *ChatGPT* as chat-g-PT. Two
things were wrong. The rules for native words took the English words for
loans: *Ableton* got the accent of *telèfon* (the loans in *-on*),
*Croatian* that of *Kristìjan*, and a word no rule knew, *eleven*, the
first syllable. And a stress off the first syllable is always rising in a
native word, whose following syllable starts as high as the peak (section
5, the melody): in *ČetDžipiti*, the pronunciation dictionary's spelling of
ChatGPT, the stressed *dži* rose to +4.5 semitones and *pi* after it
stayed at +4.6, so *pi* was heard as the stressed syllable.

The voices still read an English word with the sounds of their own
letters (*croatian* is *kro-a-ti-an*); what changed is where it is
stressed and how:

- **Where English stresses it.** The table `tables/english.txt` (the same file in
  `src/common/languages/hr/`, `sr/` and `bs/`) holds the
  stressed vowel letter of 5,600 English words (*cro'atian, e'leven,
  comp'uter, notific'ation, techn'ology*). The voices read every vowel letter
  as a syllable, so the letter is all they need: the English stress of
  *croatian* is on the *a* of *kro-a-ti-an*. A word spelled the English way
  that is not in the table gets the English rules (`english_rule()`): the
  syllable before *-tion, -sion, -cian, -tian, -ian, -ial, -ious, -ium,
  -ia, -ic, -ical, -ity, -ify, -ogy, -ography* (*Croàtian, musìcian,
  Austràlia, elèctronic, univèrsity*), the ending itself for *-eer, -ese,
  -ette, -esque, -oon, -ique* (*engineèr, Chinèse*), and otherwise the
  first syllable, where most English words of two and three syllables and
  most names have it (*Ábleton, Sámsung, Hílton*); *-ography, -ology,
  -ometer, -onomy* carry it on their own *o* (*biòlogy, photògraphy*). A
  native word made from an English stem keeps the accent of its native
  suffix (*chatírati, photoshopírati, thatcherìzam*), and a verb of the
  user's accent dictionary its own accent.
- **A plain stress.** An English word gets the neutral accent wherever its
  stress is, with the pitch peak inside the stressed vowel and falling
  after it, not the rising accent of a native word; monosyllables keep the
  falling accent. In *Croatian* the stressed *a* now peaks at +3.5
  semitones and *ti* after it lies at -1.2; in *ChatGPT*, *dži* peaks at
  +2.1 and *pi* lies at -2.2.
- **Words with a capital after small letters** are read as their parts:
  *ElevenLabs* as *Eleven Labs* (*e-LE-ven LABS*), *ChatGPT* as *Chat GPT*,
  and the dictionary's *ČetDžipiti* as *Čet Džipiti*. Only after two small
  letters: a single one is a prefix or part of a letter (*iPhone, eUprava,
  BiH, PhD, McDonald*, and *Lj, Nj, Dž*, which is how Serbian Cyrillic
  capitals *Љ, Њ, Џ* come out of the transliteration: *ЉУБАВЉУ* is
  *LjUBAVLjU*), and capitals followed by small letters stay one word too
  (*PDFom, SMSati, KONZUMklik*: a case ending or a word written onto an
  abbreviation). A word a
  lexicon knows as a whole stays one word (*TikTok, TikToka*: the
  lexicon's *Tȉktok*; *JavaScript* if the English table has it, or a word
  of the user's accent dictionary), as does one whose parts are all one
  syllable (*TalkBack, GitHub, PayPal*, the dictionary's *SnepČet*), a
  compound stressed on its first part as before; so does a word with a single
  letter before the capital (*iPhone, eUprava*), *Mc* (*McDonald*), a
  single capital at the end (*BiH, PhD*), or a case ending written onto an
  abbreviation (*PDFom, USBovi, SMSima*).
- **Inflected forms.** The table needs only the base form where an ending
  leaves the English stress where it was: *darkness, basically,
  companies* find *dark, basic, company*. A word spelled the English way
  also loses *-s, -es, -ed, -er, -ing, -ment, -est* (*settings, created,
  stopping*); a word spelled the native way does not, since native words
  end that way too and some are English words without the ending
  (*operater, distributer*, which would have become *òperater* and
  *distrìbuter*). Any word loses a Croatian case ending (*managera,
  computeru, Jacksona, Chicagu*), down to a word of the table itself when
  it is spelled the native way. Native words that would then be taken for
  English ones (*reforma, republici, dominanta, nadala*: *reform,
  republic, dominant, Nadal*) are in the table without a stress mark,
  which keeps them native; the generator finds them by asking the Hunspell
  dictionaries about every such form of every word of the table.
  `english_word()` and `lookup()` in the generator have to agree on all
  of this.

**Spelled the English way** (`english_spelling()`) means a spelling no
native word has: the letters *q, w, x, y*; *th, ch, gh, ph*; *ck* not
before a vowel; *-sh*, *-tion*, *-sion* at the end; *i* before *a, e, u*
(the languages write *ija, ije, iju*); a doubled consonant. A native word
has some of these where a prefix meets its root, and those places do not
count: *prethodni, pothvat, othraniti, neophodan, najneophodniji,
preothraniti* (*pret-, pot-, ot-, op-* before *h*, also after *ne-, naj-,
pre-*), *iako, priupitati, antialergijski, poliester, arhiepiskop*, also
inside a compound (*aerotriangulacija*), *izvannastavni, posttraumatski,
transseksualan*; *dd, jj, zz* are native (*oddaljiti, najjači,
bezzvučan*). *cl* at the start is not a sign, since *clanak, clanarina*
are *članak, članarina* typed without the háček. Checked against 182,000 native word forms (the
Hunspell dictionaries' stems, the 50,000 commonest words of Croatian,
Serbian and Bosnian subtitles, a Serbian frequency list): the rules flag
English names and words in the subtitles, and of native words only rare
compounds (*gumielastika, ovariektomija*), which then get the first
syllable, and loans in *-sion* (*pansion, losion, bastion*), which the
dictionaries stress on the first syllable anyway (*pȁnsion*).

**The table** is made by `tools/formant/english_words.py` from the Carnegie
Mellon University Pronouncing Dictionary (BSD licence; the notice is in
`english.rs` of the three languages, which read the table):

1. The 30,000 commonest English words of the `wordfreq` package that are
   written with *a-z*, are in the pronouncing dictionary, and are words of
   none of the three languages: the LibreOffice Hunspell dictionaries
   `hr_HR`, `sr-Latn` and `bs_BA` reject them, so *general, hotel, time,
   more, banana* keep their native accent (3,040 words left out this way).
   Words read letter by letter there (*usa, fbi*) are left out too, and so
   are the spellings of the place and personal names of the native tables,
   also without the *j* of *-ija, -ije, -iju* (*Sofia, Emilia, Maria*). The
   rows of `tools/formant/english_extra.tsv` are added: *Ableton*, which the
   pronouncing dictionary does not have, and *Wikipedia, WhatsApp, cafe,
   email*, which it stresses otherwise than they are said here.
2. The dictionary's vowels are matched with the vowel letters of the
   spelling, which gives the letter of the main stress: one run of vowel
   letters per vowel where the numbers agree (*cer-tain, es-pe-cial-ly*),
   otherwise an alignment in which each vowel takes one to three adjacent
   vowel letters or none and letters may be silent, with costs from the
   usual spellings of each vowel (*cro-a-tian*). Where a noun and a verb of two
   syllables differ (*record, update, present, import*), the noun's, which a
   label or a heading usually is; a vowel spelled with two letters is
   stressed on the first (*heart*, not *he-ART*).
3. The front end, built with an empty table (`examples/english_stress.rs`), says
   where it stresses each word. A word goes into the table when that is
   another syllable, or the right one with a rising accent, and the front
   end does not already find it through a shorter word of the table and an
   ending. Of 24,400 words, 5,600 needed an entry; the rest the rules or
   the native default already stress as English does.
4. Every spelling that reaches a word of the table through a case ending
   is put to the Hunspell dictionaries, and the 400 that are native words
   (*reforma, republici, nadala, Alfreda*) go in without a mark, with the
   48 names of the native tables spelled without their *j* (*Emilia,
   Julia, Mia*). The table is 71 KB of source.

The script ends by building the helper with the new table and checking
every word again; only *Antonia*, a name of the native lexicon, is left to
that lexicon. The test "English words are stressed where English stresses
them" checks the pitch peak of *Croatian, Ableton, Eleven* and the reading
of words with inner capitals.

## 4a. Slovenian (`src/common/languages/sl/`)

Slovenian was added in October 2026 as a fourth language of every voice
(`Language::Slovenian`, "sl-SI", LCID 0x0424). It shares the tokenizer,
the clause structure, the clitic grouping and the flattening into one phone
string with the other three languages (the shared `src/common/text/frontend/`,
called from `process()` in `src/common/languages/sl/frontend.rs`), but its letters, its stress and its function words
are different enough that the rules and the lexicon live in a module of
their own. The sources are the normative ones: the Slovenski pravopis 2001
(Pravila, "Glasoslovje", §§ 615-744 on the vowels, l, v, the schwa and the
assimilations, §§ 896-911 on stress, § 7-9 on the letter names, § 536 and
§ 253 on numbers), Toporišič's Slovenska slovnica (the clitics), SSKJ and
the Pravopis dictionary on Fran.si for the accents of individual words, the
Jezikovna svetovalnica of ZRC SAZU for dates and decimals, and the Sloleks
3.1 lexicon (CJVT, CLARIN.SI) for the generated pronunciation table. The
measurements are Tivadar's (2004), Toporišič's (1978) and Petek,
Šuštaršič and Komar's (1996).

### Sounds

Standard Slovenian has eight vowels. The close *e* and *o* occur only long
and stressed (*mésto*, *góra*); every unstressed *e* and *o* and every short
stressed one is open (*člôvek*, *otròk*, *vôda*); the schwa is always short
(Pravopis § 618). Four phones were added for them: `Ph::Eh` [ɛ] and `Ph::Oh` [ɔ],
`Ph::Ee` [eː] and `Ph::Oo` [oː] (the shared `Ph::E` and `Ph::O` of the other languages lie
between the two qualities), and `Ph::Ax`, the schwa as a syllable of its own
(the `Ph::Schwa` of the syllabic r stays the brief vocoid it was; this document
also writes the phones in capitals, EH, AX, SH, as the tables of the C++
engine named them). Their
targets are the means of Tivadar's adult male speakers (i 351/2218, e
397/2169, ɛ 526/1821, a 603/1324, ɔ 551/1000, o 397/872, u 385/754 Hz),
the open vowels moved a little towards Toporišič's more peripheral values
(ɛ 585/1849, ɔ 565/993); the schwa is Toporišič's 539/1376 and Petek's
456/1370 averaged. Jurgec (2006) measured the unstressed *e* and *o* as mid,
closer before the stress and opener after it; the open target is a
compromise the listener can judge. A fifth phone, `W`, is the [w] ([u̯])
that *l* and *v* become.

- **l** (Pravopis § 648-658) is [w] at the end of a word in the *-l*
  participle (*bil*, *delal*, *videl*), after a schwa (*rekel*, *misel*,
  *topel*), and in the nouns and adjectives the rules list (*stol*, *sol*,
  *pol*, *bel*, *gol*, *cel*, *vesel*, *žal* ...); before a consonant only
  in the roots with *-ol-* that § 650 enumerates (*dolg*, *volk*, *polž*,
  *solza*, *poln*, *jabolko*, *molčati* ...) and in the *-lc-*, *-lk-*,
  *-lsk-*, *-lstv-* of agent nouns (*bralec*, *igralka*). Everywhere else it
  is [l], loanwords included (*kultura*, *film*, *hotél*, *kanál*): Čibej
  (2023) found [l] in 71% of the pre-consonantal cases of the Sloleks
  lexicon, so [l] is the safe default and the lexicon marks the [w] words.
- **v** (§ 642-645) is [v] only before a vowel of the same word (*voda*,
  *vrt* [vərt]); after a vowel, before a consonant and at the end it is
  the glide [u̯] (*nov*, *avto*, *pravljica*); at the head of a word before
  a consonant it is [w] or, before an obstruent, the vowel [u] (*vlak*
  [wlák], *vsak* [usák], *vzeti*), which the rules allow and which a formant
  voice is understood by: that syllable never takes the stress. The
  preposition *v* is [w] before a vowel and [u] before a consonant (*v
  šoli*).
- **The [l] itself is a clear l** (2026-12-02, I-24).
  - **The report.** A tester heard the l of *zaposlenost, zaposlenosti* as too hard: "in live speech the l is soft".
  - **The norm.** Slovenski pravopis 2001, § 636-637: "Zvočnik l … izgovarjamo ga zmeraj enako, ne npr. trdo (t. i. trdi l)". Until then Slovenian had the l of Croatian (`Ph::L`), a dark l made to sound "Croatian and Serbian rather than Slovenian" (see "l, n and č"). Boštjan's F2 was 1110 Hz in *ala*, 1240 in *ele*, 1050 in *olo* and 1220 in *zelena*.
  - **The softened l.** SP's only softened l ("mehčani l") is an optional one for a written *lj* at the end of a word or before a consonant (*polj, poljski*; "tu se izgovarja tudi le navadni l", p. 136). Nothing softens l before e or i.
  - **References.** No acoustic measurement of the Slovenian l was found in the literature, so it was measured on Apple's Slovenian voice Tina and on the Slovenian words of Lingua Libre (speaker Zupanurska, Wikimedia Commons), both female. The tool is `tools/formant/laterals.py` (Praat's Burg tracker through praat-parselmouth).
  - **Tina's F2 at the middle of the l:**

    | Context | F2 (Hz) |
    |---|---|
    | *ala* | 1650 |
    | *ela*, *ila* | 1690-1710 |
    | *ele*, *bela* | 1700-1830 |
    | *ali* | 1960-2000 |
    | *ili* | 2510 |
    | *olo*, *kolo* | 1340-1410 |
    | *ulu* | 1600 |
    | *lep*, *lipa* | 2030 |

  - **Lingua Libre** (Zupanurska, F2 where F1 dips): *bela* 1690-1760, *luža* 1760-1900 (the l at the head of the word, before u), *pisalo* 1260-1300 before o. In *deklica* the l cannot be told from the i after it.
  - **Male speakers.** Recasens 2012 (as quoted by Kochetov 2026, JIPA 56, table 5) has the clear l at 1404 Hz before a and 1752 before i. Bakran's Croatian l is 1100 / 1170.
  - **The model.** Tina's values fit an l of F2 1620 Hz coloured 35 % of the way to the vowels. The vowel after the l colours it more than the one before: *ali* is 350 Hz above *ala*, *ila* only 60. Croatian's dark l does the opposite: 70 % of its colour comes from the vowel before.
  - **`Ph::ClearL`** is that l on a man's scale (`phones.rs`): F2 1450 Hz with `tgt_coart` 0.35, against the dark l's 1100 and 0.15. In the builder's mix the vowel before weighs 0.3, against 0.7 for the dark l. F1, F3, the levels, the quick contact and the final l's F1 are the dark l's. The Slovenian front end turns every l into it at the end of `process()` and in `letter_sound()` (`clear_l()` in `sl/frontend.rs`); [w] stays [w].
  - **Measured on Boštjan now** (F2 at the middle of the l, Hz):

    | Word | Before | Now | Tina ÷ 1.17 |
    |---|---|---|---|
    | *ala* | 1110 | 1360 | 1410 |
    | *ela*, *ila* | – | 1460 | 1445-1460 |
    | *zelena* | 1220 | 1600 | 1540-1770 |
    | *olo* | 1050 | 1260 | 1150-1200 |
    | *ulu* | – | 1200 | 1370 |
    | *ali* | 1150 | about 1580 | 1700 |
    | *lep* (before close é) | 1270 | 1710 | 1735 |

    The ÷ 1.17 puts Tina's values on a man's scale.
  - **The name of the letter l** is *èl* with its l (SP 2001, the entry *l*: "[lə̀ lə̀ja tudi èl êla]"; SP writes [u̯] where it means it, as in the entry *..l [u̯]* of the participle). The engine had read it [ɛw], because a word of one syllable with a vowel before a final l looks like a participle (*bil*, *dal*) to `finish_word()`: *HTML* ended in *ew*. A letter name now keeps its l.
  - **Unchanged:** Croatian, Serbian and Bosnian keep `Ph::L`.
  - **Tests:** `tests/formant.rs` `the_slovenian_l_is_clear` (F2 of the l of *ala* with each voice, Croatian against Slovenian: 1077-1136 and 1306-1371 Hz); `sl/tests.rs` `the_slovenian_l_is_the_clear_one_2026_12_02`.
- **lj, nj** are the two sounds l + j, n + j before a vowel (*Ljubljana*,
  *polje*) and a plain [l], [n] before a consonant and at the end (*konj*,
  *Kranj*, *cilj*, *manjši*: § 664-666). SP also allows a softened or
  lengthened l and n there (p. 75, p. 136); the plain ones are kept, and the
  softened l is a question for the tester.
- **Syllabic r** is [ər] wherever r has no vowel next to it, including
  before j (*prst*, *vrt*, *Trst*, *rdeč*, *rjav*, *četrtek*); *i* before
  another vowel is [ij] (*pacient*, *radio*, *socialen*: § 701).
  **Its release (December 2026).** A tester heard *nova vrsta* as *nova
  vsta* (`ISSUES.md` I-39). Croatian renders its syllabic r as a schwa, a
  contact of the tongue tip and a second, weaker schwa; the Slovenian [ər]
  is the schwa `AX` and an r marked `nucleus_tail`, and the builder gave
  that r a lone 18 ms contact, so the s came right after the dip.
  Measured frame by frame (5 ms frames of 20 ms), Apple's
  Slovenian Tina has after the contact 20-40 ms of voice, mostly 25-30,
  some 6-7 dB under the schwa, before the next consonant, in *vrsta, vrt,
  prst, črka, smrt, vrstica* alike. The builder now adds a release vocoid
  of 30 ms (before the rate) at level 0.55 after the contact of a syllabic
  r that has no second schwa, which only Slovenian has
  (`SL_SYLLABIC_R_RELEASE_MS`, `SL_SYLLABIC_R_RELEASE_LEVEL` in
  `formant/builder.rs`); Boštjan's *vrsta* has 30-35 ms of it, 4-6 dB
  under the schwa. The phoneme recognizer of `tools/formant/phones.py`, on
  20 words with a syllabic r in the three voices at rates 1.0 and 1.7,
  plain and high-passed at 500 Hz (240 trials): an r heard 16 times
  before, 54 with 24 ms, 62 with 30 ms, 65 with 34 ms (longer than Tina);
  a louder release (0.62) did worse, 48. Zvonko's Croatian syllabic r:
  59; Tina 40 of 40, Apple's Croatian Lana 25 of 40. Croatian, Serbian and
  Bosnian are sample for sample what they were: an old/new run of
  `golden.py` changes 336 of 45,700 renderings, all Slovenian, each with a
  syllabic r (written, or in a number's word: *prvi*, *četrti*). OptiLEX writes an
  unstressed *vr* as [u@r] (*u@rst"i:tsa*); SP 2001 has [vərt] and SSKJ²
  and SP give *vrstíca* no transcription, so the [v] stays. Test:
  `the_slovenian_syllabic_r_is_released_before_a_consonant` in
  `tests/formant.rs`.
- **The schwa** written *e* (§ 703-744): the fleeting vowel of an
  unstressed final *-er, -el, -en, -ek, -ec* after a consonant (*veter*,
  *misel*, *lačen*, *petek*, *konec*), of *-ev* after k or t (*cerkev*,
  *molitev*) and of *-em* after z or t (*absolutizem*, *algoritem*); the
  instrumental *-em* and the genitive plural *-ev* keep their [ɛ]
  (*delavcem*, *delavcev*). Everything else (*pes*, *sem*, *vendar*, *megla*)
  comes from the lexicon. Sloleks's transcriptions, from which the tables are
  made, write [ɛ] in many of those words; "The audit of the schwa" below has
  the list that puts it right.
- **Sandhi** (§ 668-696): regressive voicing assimilation between
  obstruents inside words and across clitic boundaries (*odkod* [otkot],
  *k bratu* [gbratu], *kdo* [gdo]); final devoicing before a pause and
  before a word that begins with anything but a voiced obstruent (*grad*
  [grat], *sad ostane* [sat]), except for a preposition, which is spoken as
  part of the word after it (*od orača*, *iz okna*); *s, z* before *š, ž, č*
  (*s časom* [ščasom]); *n* before k, g, h is [ŋ]; identical consonants
  across a clitic boundary are one long one (*s sinom* [s:ínom], § 689; one
  short one until 2026-12-29, which left nothing of the preposition: *izberi s
  seznama* was *izberi seznama*). The long one has 1.6 times the length of a
  single one (`LONG_CONSONANT`), what two equal ones in a word have together, and a stop or
  a *z, ž* 2.05 times (`long_consonant()`): the tester heard *s seznama* as right and the *d* of
  *pod tem* and the *z* of *z že* as lost (29 December 2026, I-328). On 30 December the length
  was found not to be the point: *z že* was heard as a doubled *ž*, and *d* and *t* as neither
  fluent nor loud. So a *z* and an *s* over the border of a word keep their place before *ž* and
  *š* (*z že* [zʒe], *iz šole* [sʃ], against § 696), 55 ms of [z] with its hiss above 5 kHz; and the
  closure of *pod tem*, until then 130 ms of silence, begins with the voice of the *d* for 45 % of
  its length (`VOICED_ONSET`), is 1.85 times as long as one and released 3 dB stronger
  (`LONG_STOP_BURST`). The voice and the release hold in Croatian, Serbian and Bosnian too (*pod
  tim*), where the maintainer asked to look after the same.
- **h before a consonant** (*do treh dni*): the tester heard it as weak. It was 45 ms between the
  vowel and the closure of the *d*, with its friction 11 to 15 dB under the vowel's upper bands.
  It is 1.45 times as long and 3.5 dB stronger now, in Slovenian only (`SLOVENIAN_H_LENGTH`,
  `SLOVENIAN_H_STRENGTH`; I-328).
- **The length of the stressed long a (December 2026).** A native speaker
  heard the Slovenian long a as a little too long, "Bosnian", drawn out
  (`ISSUES.md` I-56). The voices gave Slovenian Croatian's lengths: the
  stressed long vowel of a word of more than one syllable 1.90 times its
  base. Srebot-Rejec (1988, *Word Accent
  and Vowel Duration in Standard Slovene*, 3.7.1.3-3.7.3.3; nonsense words of
  the shape of real ones, three speakers) measured the stressed long vowels
  against the same vowel before the stress: á 2.00, 1.62 and 1.40 times
  (16.8 : 8.4, 12.5 : 7.7 and 8.8 : 6.3 cs), 1.67 on average, the largest
  ratio of the vowels (í 1.43, 1.15, 1.08; all vowels 1.82, 1.46, 1.30,
  1.53 on average); Petek et al. (ICSLP 1996) found the long/short contrast
  of stressed vowels kept only by the a. A Slovenian stressed long a now
  keeps 0.88 of its length (`SL_LONG_A_SHARE` in `formant/builder.rs`;
  1.90 x 0.88 = 1.67), also after the factors of a function word and of a
  word of one syllable (the a of *kaj* 139 ms instead of 158): the stressed
  a of Boštjan's *táta* now lasts 134 ms against the 145 of the é of *téta*
  (153 before; the words 383 against 393 ms), while Croatian keeps 153
  against 141. The other vowels were left as they are, as the report asked
  about the a alone; by the same measurements they would keep 0.80 of
  their length, a question for the listener. Croatian, Serbian and
  Bosnian are sample for sample what they were. Test:
  `the_slovenian_stressed_long_a_is_shorter_than_croatians` in
  `tests/formant.rs`.

### Stress

Slovenian stress is dynamic: a stressed vowel is long or short, there are
no tones (the tonemic standard is an alternative the dictionaries give in
brackets), and short stressed vowels stand almost only in the last or only
syllable. Every Slovenian word gets the plain (neutral) accent, the same
one English words get: a peak inside the stressed vowel and a fall after
it. Length follows the dictionary mark: acute and circumflex long, grave
short, the schwa always short.

The place of the stress is lexical. Hand-written rules get about half of
the words wrong (Šef, Škrjanc and Gams 2002: 47.9% word error for
Toporišič's rules), so the lexicon carries most of the load:

1. **Marks in the text**, in the notation of the dictionaries: acute =
   long, close *e*/*o* (*mésto*), circumflex = long, open (*člôvek*), grave =
   short (*otròk*). A word with two accents (*nàjlépši*) has its main stress
   on the last of them.
2. **The lexicon.** The tables in `src/common/languages/sl/tables/`
   (`forms.txt` and `stems.txt`, the lexicon, and fourteen word lists the
   rules of context and of names read; each is a static of the module named after its file,
   `FINAL_L` for `final_l.txt`) are generated by
   `tools/formant/slovenian_words.py` from Sloleks 3.1 (CJVT, University of
   Ljubljana; CLARIN.SI, http://hdl.handle.net/11356/2080; CC BY-SA 4.0),
   with the stress of OptiLEX (ZRC SAZU 2022, CC BY-SA 4.0) in its
   network-accented forms since December 2026:
   the word forms of 101,000 lemmas, every one of the 100,000 entries whose
   accents were corrected by hand and the neural-net accented rest from a
   Gigafida 2.0 lemma frequency of 100 (`--manual-min 0 --auto-min 100
   --form-min 1`; until 2026-10-30 only the 25,000 most frequent lemmas,
   which left *karambol*, *zobobol* and their like to the rules). It holds
   81,000 stems, each for a paradigm whose forms the rules of unstressed
   endings read correctly (*déla\**: délam, délal, délala), and 96,000
   whole forms for the rest (*jêzik*, *jezíka*; *člôvek*, *človéka*), and
   the tables of names (see "Names" below). The
   tables are sorted by spelling, front-coded in blocks of sixteen (an
   entry after the first of its block starts with a byte that says how
   many leading bytes it shares with the one before) and searched in
   place, so the lexicon costs nothing at start, 1.3 MB of source and
   less in the library than the 74,000 uncompressed entries of the first
   version did (the macOS library went from 2.4 to 1.9 MB). The accented
   form gives the stress, the length and the quality; the IPA of Sloleks
   (an automatic grapheme-to-phoneme system) is used only for what the
   accented form does not show, which *e* is a schwa and which *l* is [w].
   Since December 2026 the network-accented forms take the stress of
   OptiLEX where it covers them (see "OptiLEX" below).

   How the generator decides, since 2026-10-30:

   - **A spelling shared by two forms** is read as its more frequent form,
     counted by the Gigafida frequency Sloleks gives every form, not by the
     frequency of the lemma: the adjective *vesél* is the commoner lemma,
     but *veselím* "I look forward" is eight times as frequent as its
     *vesélim*. One spelling may be two forms of one word (*lásti* the
     dative, *lastí* the genitive of *lást*), each counted. A proper name
     is read only where no common word is spelled like it, because the
     lexicon is looked up without the capital (*sobóta*, not *Múrska
     Sóbota*; *jeléna*, not *Jêlena*); a capital reads the name from the
     tables of names (until 2026-10-30 a name counted a tenth of a common
     word, so the commoner names still won).
   - **A form with two spellings** (*mesca* and *meseca*) lists the accents
     of both; the generator takes the one that spells the form. It used to
     take the first, which dropped *meseca*, *mesecih* and every other
     such form from the table.
   - **The fleeting e is the schwa** (Pravopis § 1061): the *e* of a last
     syllable that another form of the same word drops, *rékel rêkla*,
     *začétek začétka*, *hláden hládna*, *septêmber septêmbra*, *cérkev
     cérkve*, *vès vsà* [vəs]. Sloleks's transcription has it for some
     words only. Of a verb only the *-el* participle qualifies: *vídel
     vídela* keeps its *e*, and *črkujem* is not a fleeting form of
     *črkujmo*.
   - **`CORRECTIONS`** in the tool holds the lemma-level readings in which
     SSKJ² or the Pravopis differ from Sloleks's first accentuation: the
     schwa of *dánəs*, *rázən*, *kônəc* the preposition, *sédəmdeset*,
     *ósəmdeset*, and the teens on their first syllable
     (SSKJ² *dvánajst in dvanájst*, *pétnajst in petnájst*, SP 2001 only
     *-nájst*; the user heard *-nájst* as strange), with *sédəmnajst*,
     *ósəmnajst* and their ordinals. Two deviations come from a native
     listener (November 2026): *seznàm -áma* with the open e, the second
     variant of SSKJ² and SP (*[səznam in seznam]*; until then the schwa,
     the first), and *posodobiti* on the i in every form of the verb
     (*posodobíti, posodobím, posodobí, posodobíl, posodobíla*), against SSKJ²
     and SP (*posodôbiti -im*); the passive *posodôbljen* has no i to carry it
     and stays, and so does the command *posodôbi* at the head of a clause
     (the listener's second report, 2026-11-03; `HEAD_IMPERATIVES`
     below takes Sloleks's imperative before the correction).
   - **The final l of a participle.** A final *l* after a vowel is [w] in the
     participles and [l] in the loanwords stressed on the last syllable
     (`finish_word()`: *delal* [w], *kanál, hotél* [l]). A participle stressed
     on the last vowel looks like those, so it needs telling apart, and until
     November 2026 the tool hid the difference: `norm()` treats *w* and *l*
     alike, so *sledíl* from the stem *sledíl\** passed for the *sledíw* of the
     transcription, and 269 of the 6,000 commonest masculine participles were
     read [l] (*želel, sledil, rodil, učil, gradil*). Now a stem and the ending
     *-l* alone is [w] in `phonemize()` (*posodobí\** + *l*), the check lists a
     form whose transcription ends in [w] and whose lookup gives [l]
     (`loses_final_w()`), and a transcription that cannot be aligned still gives
     its final [w] (*oddal* [ɔˈdːau̯], one *d* sound, is *oddàw*). Of the 10,885
     hand-accented spellings in a vowel and *l*, 10,598 now agree with the
     transcription (10,104 before; 97.3 % by corpus count, 94.4 % before), and
     496 changed, one of them against it. Of those 6,000 participles 46 stay [l],
     nearly all because a noun's genitive plural is the commoner reading (*brez
     vozil, pravil, zdravil*; *je vozil* is the verb, by `context_reading()`).
     Where a noun and a participle have one accent the commoner decides, so the
     rarer *predal* "drawer" and *nadomestil* (of *nadomestilo*) now read [w]
     with the verb.
   - **The final l of everything else.** The other way round the engine read
     [w] where the word has [l], because a word of one syllable, or not stressed
     on the last, or with a schwa before the l, looks like a participle. A native
     listener confirmed it in November 2026 (*ángel, módul, móbitel* end in
     [l]). Sloleks's transcription cannot decide alone, since it also writes [l]
     for *misel, vesel, stol*. The dictionaries can: SSKJ² and SP mark the
     pronunciation where the l is [u̯] (*mísel -sli [-u̯]*, *vesél [-u̯]*, *tôpel
     [-u̯]*, *žival [-u̯]*) and mark nothing where it is [l] (*ángel*, *módul*, *stíl*,
     *strél*, *ansámbel*, *kábel*, *dízel*, *cíkel*). Of the 352 spellings where the
     engine said [w] and Sloleks [l], Fran's entries put about 75 lemmas among
     the marked (`tools/formant/slovenian_final_w.tsv`; a [u̯] given only as a
     second variant, *véčidel [tudi -u̯]*, *vítel*, does not count). The others go
     into the generated table `FINAL_L` (300 spellings), which
     `finish_word()` consults: those loanwords, names (*Izrael, Daniel, Emil,
     Istanbul, Pavel, Karel*) and the genitive plurals, whose l belongs to the
     stem (*sil, žil, kril, škatel, gesel*). A verb's participle stays out whatever
     its transcription says. A capitalized word in no lexicon reads [l] too,
     being nearly always a foreign name (*Michael, Excel*), and a few foreign
     words without an accent in Sloleks are a hand list (*Paul, email, cocktail*).
     A small word in no lexicon is still read as a participle (*zadeklamiral*).
     231 of the 352 changed; about 40 very rare forms remain, of frequency two.
     Where a noun in *-l* shares its spelling with a rarer participle the noun
     decides: *je kril* now reads [l] with *kril*, the genitive plural of *krilo*.
   - **Every form is checked.** The tool simulates `Lexicon::find_exact()`
     and `find_stem()` of the engine, the hand-written entries included (it
     reads `HAND_ENTRIES` from `src/common/languages/sl/lexicon.rs`), over every
     form, and lists whole any form the lookup misreads. A stem of one word
     caught the forms of another: *postavít\**, the stem of *postavítev*,
     read *postaviti* as *postavíti*, and likewise *preveriti*,
     *preprečiti*, *uresničiti*; a form the stems read right is not listed,
     so the table shrank while it grew fourfold.

   The hand-written entries (`HAND_ENTRIES`) win over the table. Since the
   table covers Sloleks, about sixty are left: words Sloleks lacks (*pétdeset*,
   *trilijárda*, *žívjo*, *láprdus*) and readings the dictionaries give
   otherwise or that listeners asked for (*otròk*, *dní*, *gôzda*, *glasú*,
   *naglàs* the accent, the first variant of SSKJ² in *písati*,
   *potrdíti*, *shraníti*, *menu* [mení]). The participle of *biti* is the
   table's *bíl bilà biló bilí bilè*, the standard of SSKJ² ("bíl bilà biló
   in bilò bilì in bilí bilè stil. bilé, stil. bíla") and SP 2001; the
   stylistic *bíla bílo bíli bíle* were hand entries until a listener asked
   for the last syllable (2026-10-30). The listener still heard *bila* on
   its first syllable: as a function word it had the small movement of
   one, which the raised start of a sentence buried under a higher *bi*
   ("Bila je doma.": *bi* +2, *la* +1 semitones). *Bila*, *bilo*, *bili*,
   *bile* are no longer function words and move like any verb (*bi* +1.5
   to +2, *la* +3); the monosyllable *bil* still is. The first version of
   the list was written from memory: on 2026-10-29 a comparison found 281
   of its 1,605 forms contradicting Sloleks, and on 2026-10-30 another 183
   entries, among them *béseda* (SSKJ² *beséda*; *béseda* is the old
   social evening), *víšina*, *séstra*, *septémber*, *amérika*, *móški*,
   *nemčíja*, *hitrôsti*, *písali* (*pisáli*), *čému*, *sámo*, *lépo*,
   *slábo* (the adverbs are *samó*, *lepó*, *slabó*), and in every case
   checked SSKJ² and the Pravopis on Fran.si sided with Sloleks. Hand stems
   were the worse fault: *gôr\** read *goreti* as *gôreti*, *séstr\** read
   *sestradati*, *vôd\** decided 316 forms of other words. A new hand entry
   needs a reason in the dictionaries, should be a whole form rather than a
   stem, and a deviation for every form of a word belongs in `CORRECTIONS`.
   The notation of an entry (`Lexicon` in
   `src/common/languages/sl/lexicon.rs`) is the word spelled as it is pronounced: the
   accented letters of SSKJ, *ə* for the schwa, *w* for an *l* that is [w], *ł* for one that stays [l],
   `*` for a stem, `|` for a list of forms, `spelling=pronunciation` where
   the two cannot be matched letter by letter; `'` and `:` are accepted as
   the ASCII marks. Users write the same notation in `accents.json` with
   `"language": "sl"`.
3. **Rules**, from the counts over the manually accented lemmas of Sloleks
   and from Pravopis §§ 897-901: the suffixes that always carry the stress
   (*-írati, -ováti, -ávati, -eváti, -éti; -íšče, -ílo, -ízem, -átor, -úra,
   -étje, -ína, -álen, -ljív, -íst, -áč*), the syllable before a suffix where
   that is the rule (*-ščina*, *-ica*, *-ičen*, *-niti*; *-cija, -zija,
   -sija*; a comparative in *-ejši*), *-íja* on the i, a verb in *-ati* of
   four or more syllables on its stem (*poslúšati*), and otherwise the
   second-last syllable, the commonest position (57% of the lemmas and of
   the running text; Gros 2000 gives the same picture for word forms). A
   stressed *e* or *o* placed by rule is long and close, the quality of
   most long stressed *e*, *o* and of every loanword (§ 222). In *-ováti*,
   *-ovánje*, *-eváti* and *-evánje* the accent is on the *a* (*kupováti*,
   *črkovánje*, *izpolnjeváti*, *poučevánje*; until 2026-10-29 the rule put
   it on the *o*, *črkóvanje*), in *-ávati* and in the *-évati* whose *e*
   belongs to the stem, after a non-palatal consonant, on the first vowel
   (*predávati*, *zahtévati*, *ogrévati*). A stem of the lexicon followed
   by a derivational suffix that begins with *l* before a consonant does
   not keep the stem's accent: in *-lec, -lka, -lnik, -lnica, -lski,
   -lstvo* the stress moves to the vowel before the *l* (*zagánjati* but
   *zaganjálnik*, *napajálnik*, *brálec*, *gledálec*, *poslušálec*,
   *učílnica*, *spálnica*: SSKJ), and before *-lišče* to its *í*
   (*gledalíšče*); `stress_derived_l_suffix()`. Before that, *zaganjalnik*
   was read with the accent of *zagánja\**. The same for a stem before
   the suffix of a verb in *-írati*: the stress is on that *í* in every form
   (*resèt* + *iraj* is *resetíraj*, *skadríral*, *sedimentírane*; SSKJ², SP
   2001: *kopírati -am*; `stress_derived_ir_suffix()`, a listener's report
   of 2026-11-18, mirrored by `ir_suffix()` of the generator, which no longer
   lists such forms whole). Of the 105,000 word types of SUK 1.1, alone and
   inside a clause, 16 readings moved, every one to the *í*. At the end of a word of one
   syllable after a vowel, *l* is [w] (*bil*, *stol*, *sol*) except in
   *dél* (SSKJ: "[tudi deu̯]", the [l] first) and the loans *šál*, *bál*,
   *gél*, *mól*.

A few spellings read differently by their place in the clause
(`HEAD_READINGS`, `head_reading()` in `sl/readings.rs`): at the head of the clause,
or after a conjunction or an adverb that opens a request (*in, pa, zdaj,
potem, prosim, samo, raje ...*), *živijo* is the greeting *žívijo* and
*naredi*, *govori*, *odgovori*, *dobi*, *zapusti*, *spusti*, *stori*,
*deli*, *uredi*, *ponovi*, *obnovi*, *naloži*, *osveži* are the
imperatives of the dictionaries (*narêdi*, *govôri*, *dôbi*, *zapústi*,
*dêli*, *urêdi*, *ponôvi*, *obnôvi*, *nalôži*, *osvéži*: SP 2001), the
labels of buttons; elsewhere they are the present tense (*oni živíjo*,
*program naredí kopijo*, *uporabnik zapustí skupino*) or the other word
spelled the same (*déli* "parts"). The reading is passed to
`phonemize()` as `pron_override`; the user's entries still win.

The verbs software commands the user with (a listener's report of
2026-11-03: *Posodobi*, *Nadgradi*, *Namesti*, *Izvrši* alone or as the
command of a sentence are *posodóbi, nadgrádi, namésti, izvŕši*; in
*Aplikacija naj se posodobi*, *to moraš nadgraditi*, *to naj se takoj izvrši*
the last syllable) are the same thing, generated: the imperative of a verb in
*-íti -ím* retracts the stress (SP 2001: *namestíti -ím, namésti -íte*;
*gradíti -ím, grádi -íte*, so *nadgrádi*; *vršíti -ím, vŕši -íte*, so
*izvŕši*; *dovolíti -vólim, dovôli -íte*; *prosíti prósim, prôsi -íte*;
*posodôbiti -im*), and its 2nd person spells like the present (*nadgradí*
"it upgrades", *dovólite* "you allow"). `tools/formant/slovenian_commands.tsv`
lists about 90 such verbs (Save, Install, Update, Allow, Confirm, Export,
Log in ...), chosen by hand; the generator writes
`HEAD_IMPERATIVES` from Sloleks's hand-accented second-person
imperatives (`Gg?vde`, `Gg?vdm`; the first accentuation, before
`CORRECTIONS`, so the command is *posodôbi* while the present is
*posodobí*; the listener answered that *Posodobite* as a command is
*posodobíte* too, so a spelling `CORRECTIONS` hold at his word gets no entry
but *posodobi*) wherever the accent differs from the reading the lexicon
gives the spelling: 45 entries (*posodôbi, nadgrádi,
namésti, izvŕši, obvêsti, poskŕbi, prilagôdi, spremêni, zgrádi, dovolíte,
prosíte, uvozíte* ...; *Namestite* needs none, SP *-íte*; the first person
plural is left out, since *Prosimo, počakajte* is the present *prósimo*; a
hand-written form such as *vŕnite*, SP's first variant *vŕni -te in -íte*,
is left to the hand). `head_reading()` consults the hand table, then this
one. Why only these verbs: of the 2,154 Sloleks spellings whose 2sg
imperative and 3sg present differ, the one at the head of a sentence of SUK
1.1 is the present 68 times and the imperative 10 (*Sledi del njene
razlage*, *Živi v plitvih vodah*, *Vodi društvo*, *Drži pa tudi, da*), so the
class as a whole must not be read so; the commands at a clause head in SUK
are the present 21 times and the imperative 4, 14 of the 21 with the hand
table's old entries (*govori* 7, *dobi* 3, mostly after a comma in a relative
clause: *, ki ..., dobi po dve vstopnici*), 4 new (*obdrži, obvesti, omeji*,
*osveži*). Two refinements of the same report: the head is the first word
with only the request's conjunctions and adverbs before it (*in, pa, zdaj,
potem, prosim, takoj, nemudoma, najprej ...*: *Nemudoma posodobi to
aplikacijo!*, *Takoj nadgradi Dodavo*), no longer any word after one of them
(*to naj se takoj izvrši* is the present), and a verb of saying (*govori,
odgovori, prosi*) before a comma and a clause of *da* is the present
(*Govori, da bo prišel*; `BEFORE_COMPLEMENT_MARK`), while *Poskrbi, da bo
delovalo* keeps the command.

*Meni* is three words (`clause_reading()` in `sl/clause.rs`): *mení* the menu
(SSKJ² "mení tudi menu [mení]", SP *mení -ja*), *mêni* the dative and
locative of *jàz* (SSKJ², SP: *mêne, mêni*) and *méni* the present of
*méniti* "think" (SP *meníti in méniti -im tudi méniti -im*). Alone in its
clause it is the menu, the name of a button or a screen ("Meni", "Meni,
gumb"); in a sentence it is on its first syllable, as the listener asked:
the pronoun *mêni* after a preposition or before *se*, *je*, *ni* (*k
meni*, *meni se zdi*, *meni je všeč*), the verb *méni* of the lexicon
elsewhere (*minister meni*, *kaj meni o tem*, *meni gumb*). In SUK 1.1 the
verb is 200 of its 242 occurrences and the pronoun 37, every one of them
after a preposition (17 of 17) or before *se* or *je*. Until 2026-10-30
*meni* at the head of any clause was the menu, which read *Meni je všeč*
as *mení*.

*Lepo* is the adverb and the predicative *lepó* and the adjective *lépo*
(SP 2001 *lepó* nač. prisl., *lepó* povdk.: *lepo mi je*, *lepo je, da si
prišel*; *lép -a -o tudi -ó*), read by the next word (`clause_reading()`,
`END_READINGS`, `adverb_before()`, `adjective_after_adverb()` in
`sl/clause.rs`). Three reports of one listener made the rule. On
2026-10-30: *lepó* at the end of its clause and *lépo* before another word (*Hvala lepo.*, *To je lepo.*, *Lepo, da si
prišel.* but *Lepo vreme*, *lepo hišo*, *Lepo pozdravljeni*, *Lepo je.*),
which read every adverb before a word on the stem, against the
dictionaries. On 2026-11-18: *lepó* also before a pronoun or a verb at the
head of a sentence (*Lepo mi je s tabo. Lepo se imejte. Lepo bodi. Lepo
vas pozdravljam. Lepo pišeš.*: open e, the stress on a close o), *lépo* in
"all other cases" (*Lepo majico nosiš. Lepo mačko imaš. lepo obalo imajo na
Hrvaškem.*). The second report is what the dictionaries have, and it takes
back the first one's *Lepo je.*, which is the construction of *Lepo bodi*
and *Lepo mi je*. On 2026-11-24: *Lepo pozdravljeni* on the last syllable
of *lepo*, which takes back the last place where the first report departed
from the dictionaries (SSKJ² *lepó* prisl.: *lepo oblikovane roke*, *lepo
zelena trava*; SP 2001 *lepó* nač. prisl.: *~ pameten bodi*).

The word is *lepó*

- at the end of its clause;
- before a short pronoun or *se* (*mi, ti, mu, vas, se, si* ...), a form
  of *biti* or *ne* (*je, so, ni, bo, bi, bodi, bodite*), with *pa*
  between or not (*Lepo pa je*);
- before a verb: an infinitive or an l-participle by its ending (*-ti,
  -či, -l, -la, -li, -le*; not *proti, niti* and the nouns *misel,
  žival, vrzel, dekle, finale* ...), a present, an imperative or a neuter participle in
  *-lo* by the generated table `FINITE_VERBS` (`tables/finite_verbs.txt`,
  `is_finite_verb()` in `sl/readings.rs`): the 16,729 such forms of
  Sloleks's main verbs of frequency 100 or more, without a spelling that is
  a third as often or more a noun or adjective the word could agree with,
  a feminine accusative or instrumental singular or a neuter nominative or
  accusative singular (*prodajo, vozilo, steklo, sporočilo*). The endings
  alone would not do: *pesem, zimo, mamo, šolo* end as verbs do, and they
  are exactly the nouns of *lepo zimo*;
- before an adjective or a participle it modifies, after a preposition too
  (`adjective_after_adverb()`): *Lepo pozdravljeni*, *močno zadolžena*,
  *tesno povezane*, *lepo urejen vrt*, *z lepo urejenimi vrtovi*. The
  adjective *lepo* is a feminine accusative or instrumental or a neuter
  nominative or accusative singular, and what it agrees with ends in *-o*,
  *-e* or, a feminine noun of the i-declension, a consonant (*lepo majico*,
  *lepo vreme*, *lepo pesem*, *lepo novo hišo*). So the endings tell the
  forms it cannot agree with: *-a*, *-i*, *-ih*, *-im*, *-em*, *-emu* of any
  word but a function word or a number, and, unless it is written with a
  capital (*lepo Catherine*), *-e* after a consonant no neuter noun of
  Sloleks ends in before it (*-ne*, *-ke*, *-te*, *-ve*, *-še*, *-re*,
  *-de*, *-ge*, *-he*, *-pe*: *povezane*, *kapitalistične*, *gibljive*; not
  *vreme*, *življenje*, *srce*, *dekle*) and the masculine *-en*, *-an*,
  *-it*, *-et*, *-ut*, *-rt*, *-iv* (*urejen*, *plačan*, *zavit*,
  *marljiv*), but for the feminine and neuter nouns of Sloleks 3.1 of form
  frequency 10 or more spelled so in the accusative (*jesen*, *ljubezen*,
  *bolezen*, *stran*, *smrt*, *pamet*, *pesem*, *dete*, *popoldne*, *mati*
  ...) and the possessives *naše*, *vaše*. A participle in *-o* or *-e*
  (*lepo urejeno stanovanje*, *tesno povezano*, *močno dišeče*) is told by
  the generated table `PARTICIPLES` (`tables/participles.txt`,
  `is_agreeing_participle()` in `sl/readings.rs`): the 1,601 feminine
  accusative and instrumental and neuter nominative and accusative singular
  forms of Sloleks's participles (JOS Pd) of frequency 100 or more, without
  a spelling a noun has a third as often or more in those cases.

It is *lépo* before any other word, and after a preposition whatever else
follows (*z lepo mislijo*, *na toplo gredo*: the nouns *misel*, *greda*,
spelled like *mislijo*, *gredo*). Before a relational adjective in *-o* and
its noun it stays the adjective (*težko finančno situacijo*, *trdo jajčno
lupino*), as SUK has it in all 18 of its tokens of an adjective before an
adjective; before a gradable adjective in *-o* (*težko razumljivo*, *težko
dostopno mesto*, *slabo razvito območje*) the adverb is still read on the
stem (10 tokens of SUK), because no ending tells *razumljivo* from *novo*.
Found while checking: *dekle* and *finale* had been read as l-participles
(*Lepo dekle* was *lepó*); the nouns of Sloleks whose accusative ends like
one (*misel*, *žival*, *vrzel*, *dekle*, *finale* ...) are left out of that
ending now.

The rule is the same anywhere in the clause (*On lepo piše*, *Imaš lepo
majico*) and for the other spellings Sloleks reads as an adverb on *-ó*
and an adjective on its stem, to which the listener said yes on
2026-10-30: *težko* (*To je težko.*, *Težko mi je*, *Težko je reči* /
*Težko delo*), *močno*, *slabo*, *hudo*, *tesno*, *ostro*, *trdo*, *toplo*,
*grdo*, *grenko*, *tenko* and their *pre-* forms (*pretežko*, *premrzlo*);
the readings are Sloleks's, the adverb's *-ó* and the first stem variant of
the adjective (*óstro*, not *ôstro*). Not *lahko*: the modal *lahkó* "can"
has a rule of its own; and not *nelepo*, whose adverb Sloleks does not
accent.

Measured on SUK 1.1 (`tools/formant/slovenian_suk.py`, the old side the
build of the commit before; 1,150 tokens of these spellings, 657 in the
sentences the tool can count off). By tag, a noun never follows the adverb
(0 of 115 nouns) and a verb in the present follows the adjective once
(*jed še toplo postrežemo*). The rule moves 319 tokens, all to *-ó*: 267
adverbs (*močno vpliva*, *težko dobili*, *ostro zavrnil*, *lepo vas
prosim*: *močno* 90, *težko* 85, *lepo* 32, *slabo* 21, *ostro* 14, *hudo*
10), 50 predicatives the corpus tags as adjectives (*Težko je reči*, *je
težko najti*, *Lepo je biti skupaj*, *Hudo bo*: SP povdk.), and 2 it gets
wrong (*jed še toplo postrežemo*, *vse hudo spremenil v dobro*). Of the 116
presents after an adverb the table misses one (*se močno prisesajta*, read
by its ending *-a* since 2026-11-24). On 2026-11-24 the adjectives and
participles moved 93 more tokens, all tagged adverbs and all to *-ó*
(*močno* 32, *slabo* 15, *hudo* 11, *težko* 10, *lepo* 10, *tesno* 9 ...:
*tesno povezana*, *lepo urejena*, *močno zadolžena*, *hudo bolan*, *težko
pričakovani film*, and two presents the table misses, *se močno
prisesajta*, *se močno kuja*), none wrong; of the 99 adverbs before an
adjective 10 are left on the stem, and the 14 adjectives before one stay.
GaMS 9B, asked on 2026-10-30, gave *lépo* in all six test sentences
(*Hvala lepo.* included), against both the listener and the dictionaries;
on 2026-11-18, asked to accent the listener's eight sentences and
*Lepo pozdravljeni* and to say what *lepo* is in each, it put the stress on
the first syllable in all nine, and called *lepo* an adverb where it
answered, *Lepo majico nosiš* included: no help with the accent, again.
On 2026-11-24, asked to accent *lepo* and to say what it is in *Lepo
pozdravljeni!*, *Stanovanje je lepo urejeno.* and *Imamo lepo vreme.*, it
wrote no accent in any of them and called *lepo* an adverb in the first
and an adjective in the other two, *lepo urejeno* against SSKJ²'s *lepo
oblikovane roke*.

***Čast*, *částiti*, *častíti* (2026-11-18).** A listener's report: *To je
hiša časti.*, *Kriminalci nimajo nobene časti.* and *Časti ne moreš z
lahkoto dobiti nazaj.* on the last syllable, *Mama časti vse nas!* and
*Danes lahko ti častiš!* on the first, *Počasti se s hrano in pijačo!* on
the second. The noun was right already; the verb was read on the *í* in
every form. The dictionaries have what the listener asked for:

| Word | Source | Reading |
|------|--------|---------|
| the noun *čast* | SSKJ², SP 2001 *část -í*; Sloleks | *častí* the genitive and the plural, *části* the dative and the locative (`GENITIVE_I`) |
| *částiti¹ -im* dov. in nedov., pog., "to treat, to pay the bill" | SSKJ²: *danes te častim jaz; častiti komu pijačo; častiti večerjo* | on the stem in every form: *částim, částiš, části, částil* |
| *častíti² -ím* nedov., "to honour, to worship" | SSKJ²: *častijo ga kakor boga; častiti spomin slavnih mož; častiti križ, svetnike*; SP 2001 *častíti -ím, části -íte, -íl -íla* | *častím, častí, častíl*; the imperative *části* |
| *počastíti -ím* | SSKJ² *počástil*; SP 2001 "drugo gl. častiti"; Sloleks | the present *počastí*, the imperative *počásti* |

Sloleks has only *častíti*, so the lexicon knew nothing of the colloquial
verb. The rules (`sl/clause.rs`: `CASTITI`, `castiti_sense()`,
`castiti_reading()`, `casti_is_verb()`, `casti_reading()`, called by
`clause_reading()`):

- **Which verb** (*častim, častiš, častimo, častite, častijo, častil,
  častila, častili, častile, častilo, častiti*): *častíti* where the clause
  has *kot* or *kakor* after the verb, *po božje*, something honoured (*boga,
  bogove, svetnike, Marijo, križ, spomin, prednike, junake, tradicijo* ...)
  or someone who worships (*verniki, kristjani, muslimani, hindujci,
  Slovani, cerkev, ljudstvo* ...); *částiti* where it has a first or second
  person or the company as the object (*me, te, nas, vas, vse, vso družbo,
  sodelavce*), something one pays for (*pijačo, rundo, večerjo, kosilo, s
  pivom*), or *danes, nocoj, kdo, jaz*. With no cue, *částiti* for the
  forms of conversation and of one person (*častim, častiš, častimo,
  častite, častil, častila, častiti*) and *častíti* for *častijo, častili,
  častile, častilo*. That default is ours, not the listener's: in written
  text the plural forms are worship (every token of SUK; Sloleks counts
  *častijo* 1,852 and *častili* 1,861 times in Gigafida, *častiš* 39).
- ***časti*** is the verb after someone who treats (*on, ona, kdo, mama,
  oče, šef, kolega* ..., a given name: *Mama časti. Kdo časti? Janez
  časti.*), after an object clitic, *ne, naj, rad, lahko, danes* (*Danes
  časti Janez*), before an object clitic, *vse, vso*, or something one pays
  for (*Časti me! Časti pijačo! Mama časti vse nas!*), and alone with an
  exclamation mark (*Časti!*). The verb is *části*, the treat and the
  imperative of both verbs (*Časti očeta in mater!*), and *častí* inside a
  clause with a cue of worship (*Katoliška cerkev ga časti kot svetnika*).
  Everywhere else it is the noun, by its case as before: after a
  preposition, an adjective, another noun (*hiša časti, stvar časti,
  razžalitev časti*), before *ni, je, ne* (*Časti ni več. Časti ne moreš
  dobiti nazaj.*), and alone.
- ***Počasti*** at the head of a clause before *se* or *si*, or in a
  sentence that exclaims, is the imperative *počásti*; elsewhere the
  present *počastí* (*Predsednik počasti goste*).

A mistake between the noun's genitive and the present of *častíti* is not
heard (both *častí*), nor one between the dative and *částiti* (both
*části*). Limits: *Hiša časti!* ("it is on the house") reads the noun, as
the listener's own first sentence asks; a subject that is no pronoun, name
or one of the listed persons before a bare *časti* reads the noun (*Naš
novi sosed časti.*); the adjective *častite* (*častite sestre*) reads as the
verb. SUK 1.1 has 5 tokens of the noun *časti*, 6 of the verbs' forms above
and 6 of *počastiti*: all read as before, all right; it has no token of
*částiti*, so the treat is checked by the dictionaries' examples and the
listener's alone. GaMS 9B, asked what the word is and where its stress
falls in the listener's six sentences, *Katoliška cerkev ga časti kot
svetnika* and *Kolegi častijo*, said the first syllable in all eight (the
genitive *časti* included), called *častiš* and *častijo* nouns and found
the treat only in *častiš* and *počasti*: against the dictionaries and the
listener, and no help. Tests: `src/common/languages/sl/tests.rs`
`slovenian_listeners_report_of_2026_11_18_cast_castiti`, rows of `READINGS`
in `tests/formant.rs`.

A spelling that is a verb's form in one reading and a noun's, an
adjective's or an adverb's in another, with a different accent, is read by
the words around it (`VERB_NOUN`, 941 spellings the generator
finds where both readings occur at least 20 times in the corpus;
`context_reading()` in `sl/readings.rs`). Without a cue the lexicon's reading, the
more frequent one, stays. The cues were chosen on the tagged corpus SUK 1.1
(see Checking): of the 6,863 tokens of these spellings there, the more
frequent reading alone is right for 93.3 %, the cues below for 94.8 %.

- A preposition or *dve*, *dva*, *obe*, *oba* right before it: the noun
  (*na poti*, *dve leti*).
- *ne* right before it: the verb.
- Before the spelling of a participle, an auxiliary that agrees with it,
  *sem, si, je, bi, ni* with *-l*, *-la*, or *smo, ste, so, sva, sta* with
  *-li*, *-le*: the participle (*je vozil*, *so sporočili*); not *-lo*, which
  after *je* is a noun (*to je besedilo*, *pravilo*). An adjective in *-ih*
  before it: the noun (*brez novih vozil*).
- At the head of a clause, or after a conjunction (*in, pa, ter, ki, ampak, a,
  toda*; *Toda žalosti nas, da* in SUK, the sample text's *in veseli me, da*),
  before an object clitic, any spelling of the table
  is the verb: *Veseli me, da sva se spoznala*, *Žalosti me, da nisi prišel*, *Skrbi
  me*, as SSKJ² has it (*veseli nas, da delo napreduje*) and SP (*~i me, da vas
  vidim*; *žalostíti -ím*). All 20 occurrences in SUK 1.1 are verbs, two of them
  these very words; a noun there has a form of *biti* after the clitic (*Pomoči mi
  ni*). An object clitic right before a present makes it the verb too (*To me
  žalosti*, *si ga deli*, *se me krivi*), except *ti* and *te*, also the
  demonstratives (*ti pogoji*, *te dobe*), and after an auxiliary other than the
  reflexive *si*, where only a participle could be the verb (*so nas levi in desni*,
  *so ga poleti*). A listener's report of November 2026. These two rules move 13
  words of SUK, and the corpus tags all 13 as verbs (*deli, žalosti, odgovori, lasti,
  krivi, hrabri, kolovrati, veseli*).
- *veseli*: the verb *veselí* with *se* or *si* in the clause, an object
  clitic anywhere before it (*To me veseli*, *Me zelo veseli vaš obisk*, *To
  me srčno veseli*, *in me veseli*: the listener's second report, 2026-11-03,
  which had the clitic right before it until then) or right after it (*rojen
  sem bil leta 2026 in veseli me, da se lahko spoznava*, the sample text, which
  he heard with the adjective; not *ti*, the demonstrative of *veseli ti
  ljudje*), *ne* right before it, or at the end of the clause (*On se zelo
  veseli*); the adjective *veséli* after
  a form of *biti* in the three words before it (*Otroci so veseli*, *Otroci
  so ga veseli*, *smo bili zelo veseli*) and elsewhere (*veseli ljudje*). The
  imperative *vesêli* (SP 2001 *veselíti -ím, vesêli -íte*) at the head of a
  clause before *se* or *si* in a sentence that ends in an exclamation mark
  (*Veseli se!*, *Veseli se novega dneva!*, *Veseli se, dragi prijatelj!*), the
  cue the listener named; without it the shape is the present (*Veseli se
  novega dneva.* "he looks forward to the new day"). The exclamation mark of a
  later clause reaches the front end as `IN_EXCLAMATION_MARK`, appended by
  `Engine::segment()` like `IN_QUESTION_MARK`.
- *leti*: the noun *léti* (the dual and instrumental of *léto*, the plural
  of *lèt* "flight") only with a preposition, a number or a word in *-imi*,
  *-ema* among the three words before it (*dve leti*, *pred leti*, *pred
  desetimi leti*) or a form of *biti* after it (*leti so odpovedani*), the
  verb *letí* otherwise (*ptič leti*, *letalo leti nad mestom*). The noun is
  98 % of the corpus, and every occurrence of it there has such a word.

- *gori* (a listener's report of 2026-11-02: *Na gori gori ogenj. Peč gori
  vsak dan.*): the verb *gorí* by default, at the head of a clause too
  (*Gori!*), against the more frequent noun; *gôri*, the locative and the
  dative of *gôra*, after a preposition or an adjective (*na gori*, *v Kranjski
  Gori*, *Črni gori*), and the adverb *gôri* "up there" (SSKJ² *gôri* prisl.:
  *tam gori na hribu*, *daleč, visoko gori*, *gori v bregu*, *hiša stoji na
  hribu in gori je veliko sonca*; SP 2001 *gôri* mestov. prostor. prisl.) after
  *tam, tu, tukaj, visoko, daleč*, before a form of *biti* anywhere in the
  clause (*Gori je lepo*, *in gori je veliko sonca*: a present tense is never
  followed by the auxiliary), and, since the listener's second report
  (2026-11-03: *Gori na gori gori. Gori na seniku je lepo. Gori na podstrešju
  je krama.*, the first syllable in all but the last word of the first
  sentence), at the head of a clause before a preposition of place (*na, v,
  pri, pod, nad, ob, za, pred, med, sredi, vrh, blizu, poleg, zraven, okoli,
  okrog, nasproti, onkraj, do, proti, k, h*; not *s, brez, zaradi, po*: *gori s
  plamenom*, *gori brez dima*, *gori po vsej hiši* burn) when the clause goes on
  past the phrase of place, so the place is where something is or happens.
  Two guards keep the fire: an exclamation mark (*Gori na podstrešju!*, the
  alarm, read from the clause's own punctuation or the sentence's mark) and
  nothing after the place (*Gori v hiši.*). SUK 1.1 has no *gori* at the head
  of a clause (3 verbs inside one, 1 adverb after *tam*), so the listener's
  description and the dictionaries decide, and the change moves no corpus
  word. GaMS was not asked: it had *góri* for *Peč gori* in an earlier round.

Cues that look as good did worse than no cue over all 909 spellings and
were left out: the end of the clause (*pred milijoni leti*, *čez dve leti*,
*smo lahko toliko bolj veseli* end with the noun as often as *zato nas
veseli* with the verb: 590 nouns broken for 25 verbs fixed), *se* earlier in
the clause (it belongs to another verb as often as not), a determiner and a
copula before the word.

A listener's reports of November 2026 added more words of this kind
(`clause_reading()`, `context_reading()`). Every list below is checked on SUK
1.1 by the sense of each token (its lemma and tag), and the words were taken from
SSKJ², SP and the Collocations Dictionary of Modern Slovene at CJVT (Kolokacije,
`viri.cjvt.si/kolokacije`, where each headword's page lists what goes with *lahek*,
*meni*, *rok* and *roka*).

| Spelling | SUK tokens right, before | after |
|----------|--------------------------|-------|
| The 350 spellings in -l that are a noun and a participle | 2,208 of 2,309 | 2,245 |
| *meni* | 194 of 242 | 231 |
| *roki* | 15 of 23 | 23 |
| *roke* | 60 of 64 | 63 |
| *roka* | 34 of 35 | 35 |
| *lahko* | 1,943 of 1,944 | 1,943 (no modal read as the adjective) |

- **The commands, *veseli se!* and the name Pero** are the listener's second
  report (2026-11-03), under `HEAD_READINGS`, *veseli* and "An address"
  above; SUK 1.1 changes only at the clause heads of the command verbs
  (4 presents newly read as the command, listed there).
- **A spelling in -l that is a noun's genitive plural and a verb's l-participle**
  (*obvestíl* "of notifications" with [l] and *obvéstil* "notified" with [u̯],
  *vozíl* and *vôzil*, *sporočíl* and *sporóčil*, *zdravíl* and *zdrávil*,
  *sêdel* and *sedél*; the listener's *Ni obvestil* and *On me ni obvestil*). The
  generator lists them in `VERB_NOUN`, 153 spellings with the share
  of the noun in percent of their uses in Gigafida (Sloleks's form frequencies:
  73 for *vozil*, 30 for *obvestil*, 3 for *pojasnil*), also where only the final
  l differs (*predál* the drawer, *predáw* "handed over"), leaving out those whose
  rarer reading is under 1 % (*del* "part" and the participle of *deti*; *moral*
  and the genitive of *morala*). `participle_or_genitive()` reads them by the main
  difference between the two: **a participle needs an auxiliary**. The noun after
  a preposition, a word in *-ih*, a number or a quantity (*pet obvestil*, *veliko
  obvestil*, from a share of 3 %), a form of *nimam*, a noun that takes such a
  genitive (*seznam obvestil*), with no auxiliary before it from a share of 5 %
  (*Odpri center obvestil*, *Seznam obvestil je prazen*), after another participle
  that has the auxiliary (*Nisem dobil obvestil*, not *Je prišel in obvestil*),
  and after *ni* alone or with a word that says something is not there, from a
  share of 20 %, ending the clause or before a preposition (*Ni obvestil*,
  *Trenutno ni obvestil*, *Ni vozil na cesti*; *opravil*, 12 %, stays the verb). The
  verb with an auxiliary and clitics right before it (*On me ni obvestil*, *Ni me
  obvestil*, *Janez ni obvestil*), at the head of a clause before clitics and
  an auxiliary (*Obvestil me je*), with *se* in the clause (*ki se je pred pol leta
  poročil*), and last in a clause when a comma and *da*, *kako*, *kdaj* ... follow
  (*Ni obvestil, da pride*); and with an object after *ni* (*Ni obvestil policije*).
  Otherwise an auxiliary further back means the verb, up to a share of 40 %. A first
  version read *je del* "is part" as the verb, which is why the 1 % floor is there.
  Trade-off seen: a sentence that goes on after a comma with a participle and no
  auxiliary (*..., obvestil vlado*) is read as the noun.
- **The notation ł** is an l that stays [l] whatever the rules would say, as *w*
  is one that is [u̯], for the nominal reading of those spellings where the shape
  of the word would make it a participle in `finish_word()` (*sêdəł*, *kríł*);
  it can be written in `accents.json` too.
- *lahko*: the modal and the adverb *lahkó* in 2,703 of its 2,718 occurrences
  in SUK 1.1, the adjective *láhko* (SP *láhek -hka -o*) in the rest, so the
  adjective needs evidence. A noun right after it is not enough: the modal
  stands before its object in 63 of those tokens (*Lahko kuhinjo prepleskamo*,
  *Preboliš lahko bolezen*). *láhko* is read in *lahko noč*; after a
  preposition (*z lahko nogo*, *na lahko*; SP *na láhko tudi na lahkó*), not
  before a word in *-ljiv-* (*lahko prebavljiva hrana*, the adverb); after a
  verb of obligation, which the modal never follows, unless an infinitive
  comes next (*Jesti moraš lahko hrano*, not *mora lahko dostopati*); and
  before one of about 170 nouns things are called light by (SSKJ², SP, Kolokacije,
  the corpus, and what has a weight, is food or clothes or takes little effort:
  *torbo, obleko, hrano, vino, nalogo, delo, juho, jakno*), alone or after an
  adjective of its own (*lahko rdečo torbo*, *lahko in hladno obleko*), when the
  noun ends the clause or stands before a preposition, a conjunction or a copula.
  A sentence opening with *lahko* and such a noun goes by its end, as the native
  listener answered: a question asks whether something can be done, *lahkó*
  (*Lahko delo opravi vsak?*, *Lahko delo?*, also with commas before the question
  mark, `IN_QUESTION_MARK`), a statement says something of the light thing, *láhko*
  (*Lahko delo opravi vsak.*, *Lahko torbo nosi.*), unless the verb has a subject of
  its own in another person (*Lahko hrano kupite v trgovini*, *Lahko hrano kupijo*);
  the only such sentence of SUK 1.1 is a question, *Lahko kuhinjo prepleskamo
  drugače, ...?*. Elsewhere a verb after the noun makes it the modal. The verb
  before *lahko* then decides: an imperfective verb that
  carries, eats or wears such a thing is the adjective in any person (*On nosi
  lahko torbo*, *Nosim lahko torbo*, *Pijem lahko vino*); a perfective present,
  which needs the modal to be a present at all, or any other verb in the first or
  second person, is the modal (*Kupim lahko hrano*, *Kupi lahko hrano*, *Izberete
  lahko nalogo*, *Vidimo lahko delo*). A degree word goes with the adjective (*Zelo
  lahko torbo imam*). The adjective has a content word's full accent. No modal
  token of the corpus changes, and 6 of its adjectives become right; those left
  are predicative (*ga pa ni lahko*), which SP reads *lahkó*.
- *je*: the auxiliary of *bíti* "is", or the verb of eating *jé* (a listener's
  report of 2026-11-03: *On je krompir*, *Ona je palačinke*, *Marko zelo veliko
  je* with the close e; *On je priden*, *Ona je zelo pametna* with the open one).
  SSKJ² and SP 2001: *jésti jém, 3. os. jé* (ẹ́), a long close e; *bíti sem si je
  …, poudarjeno sèm sì jè*: the auxiliary is unstressed, [jɛ], and even
  stressed it is the short open *jè*. Sloleks 3.1 has the same (*jè* [ˈjɛ],
  *jé* [ˈjeː]). Until this round `HAND_ENTRIES` held *jé*, so every *je* at the
  head of a clause, which is not a clitic there, was read long and close:
  *Je to res?*, *Je bilo lepo.*, *«…,» je dejala*; 2,772 sentences of SUK 1.1.
  The entry is gone, the table's *jè* reads there, and `je_reading()` gives *jé*
  by the clause. SUK 1.1 has *je* as the auxiliary 24,471 times and as "eats"
  107 times, so "is" is the reading unless the clause says otherwise, by cues
  measured there (each with the auxiliaries it also caught in the corpus):
  *ne* right before it (the negated auxiliary is *ni*; 10 of 10 "eats"; SSKJ²
  *od skrbi ne je*, SP *Kdor ne dela, naj ne jé*); a food noun as its object
  (`FOOD`, generated from `tools/formant/slovenian_food.tsv`, about
  180 lemmas from the collocations of *jesti* in Kolokacije of CJVT, SSKJ²'s
  examples and the corpus, with every Sloleks form and its cases), in the
  accusative, or in the genitive after an amount or *ne* (*veliko sadja*,
  *premalo mesa*), also after adverbs, an adjective or *za kosilo* (*je
  nezdravo hrano*, *je korenčkovo juho*); an adverb of amount or manner of
  eating before a *je* that ends its clause, after a subject (*Marko zelo veliko
  je*, *On rad je*; SSKJ² *dosti, rad, zmerno je*; the four auxiliaries SUK had
  after such an adverb, *Lepo je, …*, *Normalno je, da*, have no subject); and a
  utensil after it (*Kralj, ki je z vilicami*; not *roko*: *Gospa je z roko
  segla*). Guards, from the auxiliaries the object cue caught: no l-participle
  in the clause (*Videla je ribe*, *Podala jima je kavo*, *je hrano darovala*:
  the perfect tense, 5 of 5); no clitic, question word or *to/tisto* right before
  *je* (*se je*, *jo je*, *Strah ga je*, *Kaj je?*, *To je krompir*); no food
  noun as the subject (*Kosilo je krompir*); and where the form of the object
  is the nominative too (masculine and neuter singular, every plural: *krompir,
  meso, palačinke, kosilo*) a subject: a pronoun or any word that is not a
  function word or an adverb of time (*Hrvoje je krompir*, *Pes je meso*, and
  *Priloga je krompir* too, at the maintainer's word: a food noun after *je* is
  the eating), so that only *Zdaj je kosilo*, *Jutri je kosilo* and *Ob
  dvanajstih je kosilo*, where no subject is left, stay "is". A first version
  asked for an eater there (a pronoun, a given name of the Wikidata table, a
  person or animal of a hand list), and *Hrvoje je krompir* read "is" because
  the name is not in that table; Sloleks marks every proper noun alike
  (`type=proper`), so it cannot supply given names without surnames and places.
  An unambiguous accusative (*juho, hrano, palačinko*) needs no subject (*Za
  kosilo običajno je korenčkovo juho*). Between *je* and its object a participle
  in *-l, -la, -lo, -li* is the perfect tense (*je izgubilo Žito*, *je zmanjkalo
  hrane*), *-le* is left to the adjectives (*je zrele banane*), at most two
  adjectives are crossed, and the dual is not in the table, since its accusative
  is spelled like the genitive singular (*krompirja*, the partitive after *je*;
  *dva krompirja* reads through *dva*, an amount). *Je* at the head of a clause
  stays the auxiliary: *Je krompir.* "It is potato." and *Je veliko solate.* "There is a lot of salad."
  are as good as the eating. Result: 29 of the 107 "eats" of SUK read *jé*
  (the rest are *kaj je*, *kako je*, *ki jo je*, clause-final after a clitic,
  which the spelling does not tell apart), two auxiliaries move (*poljščina je
  krompir*, the identity the rule accepts, and *Slovenija je Grčiji prvi obrok,
  …, nakazala*, whose participle the commas hide; *plod* and *sadež*, "the fruit
  of", left the food list for *roman je plod študija*), and
  the reading has a content word's accent (`clause_reading_is_content()`).
  Not done: a question "what does he eat" (*Kaj on je?*) and a clause whose
  only cue is a clitic object (*ki ga je*) read the auxiliary; asked of the
  listener.
- *roka*: *rôka* the hand (HAND_ENTRIES; SSKJ², SP) though the genitive *róka*
  of *rók* "deadline" is the commoner form in the corpus behind Sloleks (26,817
  against 16,241), and that genitive after a preposition, a genitive in
  *-ega* or a noun of time limits (*do roka*, *vojaškega roka*, *podaljšanje
  roka*); the name's *Róka* inside a clause, from the tables of names (*Čakam na
  Roka*), and at the head of a clause where no hand can be meant
  (`roka_is_absent_or_object()`, the listener's *Roka že ni*, *Roka ni več*): a noun
  after a negated verb of being is in the genitive (*Roka ni doma*, *Roka ni bilo
  na sestanku*, *Roka ne bo več*), a hand there is in the nominative with an
  adjective (*Roka ni zlomljena*, *Roka ni več bolna*, *Roka ne bo bolela*); and a
  verb in the first or second person or the plural has another subject (*Roka nisem
  videl*, *Roka poznam*, *Roka so našli*).
- *roki*, *roke*: the hand's unless a word around them says deadlines, in the
  plural (*rôki*, *róki*; 12 of 87 tokens in SUK 1.1): an adjective that goes with
  deadlines (Kolokacije: *plačilni roki*, *izpitne roke*), the instrumental (*z
  roki*, *prijavnimi roki*), the plural verb (*roki so kratki*, *da so roki*; a
  hand's dual has *sta*) or what a deadline is for (*roki za prijavo*, *roki
  plačila*). *Rok*, in the genitive plural of the hand too, is close in SP and
  Sloleks (*iz rók*, *brez rók*) and needs nothing.
- *meni* after any adjective is the menu (*zaprti meni nedavno*, a listener's
  report of November 2026; *odprti meni*, *skriti meni*, *najboljši meni*): the
  verb's subject is no adjective and a pronoun has no use for one. The endings
  *-ni, -ski, -ški, -čki, -nji, -oči, -eči* show it, and for the rest the generator
  writes the table `DEFINITE_ADJECTIVES` (Sloleks's masculine definite
  adjectives of frequency 10 or more, 1,479, without those another lemma's verb
  form outweighs, such as *pravi*, the present of *praviti*). *Zaprt meni* and *Meni
  zaprt* name its state. The Kolokacije of CJVT give the adjectives and the verbs
  that go with it. SUK 1.1 has only 5 tokens of the menu, so it cannot show that this
  catches every menu; it does show the cost, since none of the 237 tokens of the
  verb and the pronoun changes.
- *meni*: the menu *mení* also after a preposition whose pronoun would be
  *mano* or *mene* (*pod meni*, *za meni*), after *v* or *na* when a verb of
  motion or clicking comes before them (*Pojdi v meni*, *Kliknite na meni*,
  *Nazaj v meni*) or a capital after it (*v meni Start*), after an adjective
  or a possessive (*glavni meni*, *vaš meni*, *padajoči meni*, *dober meni*, *ta
  meni*), a noun it names (*Gumb meni*), a verb that takes a menu (*Odpri meni*,
  *Restavracija ima meni*), with a capital inside a clause (*Gumb Meni*) and, itself
  with a capital, before a capital (*Meni Datoteka*). Also what a menu does and is,
  which the pronoun's *se* and *je* would otherwise catch: *Meni se odpre*, *Meni je
  prazen*, *Meni ima pet možnosti*, *Meni aplikacij*, *Meni za kosilo*. The pronoun
  *mêni* is the one a preposition asks for (*Ti si v meni*), and after a word that
  stresses it or an auxiliary or a participle, since a present cannot follow those
  (*Tudi meni*, *Daj meni*, *To je meni znano*, *Ponudili so meni*), before what is
  said of whom (*meni ne*, *meni je všeč*, *meni se zdi*, *Meni za to ni mar*). A
  small *meni* before a capital is the verb of the news (*meni Kučan*, *tako meni
  Križanič*: 30 occurrences in SUK 1.1, which a first version read as the menu), and
  so is one after a surname that looks like an adjective (*Franco Frattini meni*).
  **Across a comma:** *Meni, da je prav* is the commonest *meni* of the news,
  and alone in its clause it would be the menu (26 of 32 such tokens are followed
  by *da*). `Engine::segment()` puts `BEFORE_COMPLEMENT_MARK` (a Unicode
  noncharacter, U+FDE8, consumed by `process()` of `sl/frontend.rs`, as is `IN_QUESTION_MARK` for a clause
  of a sentence that ends in a question mark; the five marks of `sl/marks.rs` are U+FDE8 to
  U+FDEC, and were the private use characters U+E000 to U+E004 until 2026-12-23, when a
  review found that an icon font's glyph in a host's text was taken for one: *Meni* and
  U+E000 was read as the verb) at the end of a clause whose comma
  comes before one of *da, naj, kdaj, kako, kje, zakaj, ali, kaj, kdo, koliko, kam,
  če*, and then *meni* last in its clause is the verb, unless the rules made it the
  menu (*Odprite meni, da izberete*, except alone or after *ta*) or a preposition
  has it (*k meni, da*). *Meni tudi, da; Meni pa, da bo; Meni namreč, da* are the
  verb too: capitalized at the head before only particles and the mark (SUK 1.1: 5 of
  5; *Meni pa, da bo* used to read the pronoun).
  **The pronoun before a request, and the menu of a program (a listener's report
  of 2026-11-03):** *Meni daj žogo, Meni prinesi kavo, Meni podari ljubezen, Meni bo
  hladno* are *mêni* (SSKJ², SP: *jàz, mêne, mêni*, the open e; they read the verb's
  close *méni*). Three cues: a verb that gives, brings, shows or tells to someone
  after it (*daj, prinesi, podari, pokaži, povej, pošlji, vrni, posodi, pomagaj ...*,
  in any position and case: *meni daj žogo*, *potem meni prinesi kavo*); an
  auxiliary after it (*Meni bo hladno*, *Meni so povedali*, *Meni bi bilo všeč*: the
  verb's present cannot take one); and a capitalized *Meni* at the head of its clause
  before any word (*Meni pomoč ni potrebna*), since in SUK 1.1 the verb at a clause
  head before a word is written small after a comma before its subject (*, meni
  župan*, *, meni Kučan*: 36 tokens, unchanged) or stands before a particle and a
  clause of *da* (above), and never before a verb or an auxiliary (0 of 242); a
  capitalized *Meni* before *gumb, ikona, tipka* ... is a name and its role, the menu.
  The menu *mení* also after an acronym, written in capitals or spelled letter by
  letter (*NVDA meni*, *JAWS meni*, *USB meni*; `acronym` of `clause_reading()`), after
  the kind or the program of a menu (*kontekst meni*, *context meni*, *start meni*,
  *Start meni*, *Windows meni*; the spellings after `rewrite_foreign()`, *contekst*,
  *vindovs*) and before the name of one in small letters (*meni start*, *Meni orodja*;
  a short list, because *Meni pomoč ni potrebna* and *Meni nastavitve niso všeč* are
  the pronoun), also when the name stands in quotation marks or brackets that a
  screen reader names because its punctuation is on (*meni narekovaj Start
  narekovaj*, *meni dvojni začetni narekovaj start dvojni zaključni narekovaj* for
  *meni »start«*, *meni okrogli oklepaj start okrogli zaklepaj*, *narekovaj start
  narekovaj meni*; `after_symbol_names()` / `before_symbol_names()` read through
  NVDA's Slovenian symbol names and the engine's own spelled names: *narekovaj,
  oklepaj, zaklepaj, kljukica, opuščaj, manjše, večje, zvezdica, navpičnica,
  podčrtaj, pomišljaj* with their qualifiers *začetni, končni, zaključni, dvojni,
  enojni, spodnji, levi, desni, okrogli, oglati, zaviti*; a listener's report of
  2026-11-03, *meni "start"* read the pronoun; the marks themselves are silent in
  the engine, which the listener's *meni "start"* with the punctuation off shows:
  *mení start*). The same report: Laprdus seemed to speak quotation marks with the
  screen reader's punctuation off. The engine never names a quotation mark; NVDA's
  own Slovenian symbol table (`locale/sl/symbols.dic`) gives the Slovenian marks »
  and « the level *none*, spoken at every punctuation level, while every other
  quotation mark, and these two in NVDA's English table, have *most*. The add-on
  therefore ships a mandatory speech symbol dictionary,
  `src/platform/windows/nvda/addon/locale/sl/symbols-laprdus.dic` (`symbolDictionaries` in
  `buildVars.py`; NVDA reads that key from 2024.4 on, and for 2019.3 to 2024.3
  the global plugin loads the file itself: "NVDA before 2024.2" below),
  with » and « at *most*, named *dvojni začetni narekovaj* and *dvojni zaključni
  narekovaj*, NVDA's own names without their stray English *double*. *SDS meni, da je prav* keeps the verb: an acronym before it, last in
  its clause before a clause of *da*, no verb of menus earlier in the clause. SUK 1.1:
  no acronym stands before *meni*. A menu named by a number with nothing after it
  (*Meni 1*, *Meni 2*, *Meni 21*; `is_number_word()` over the rest of the clause) is
  the menu, as the listener answered; *Meni ena stvar ni jasna* and *Meni 1 je prazen*
  keep the pronoun.
- *vprašaj* is the command *vprášaj* (SP 2001 *vprášati tudi vprašáti, vprášaj -te tudi
  -ájte*) unless the question mark *vprašáj* (SSKJ², SP *vprašáj -a*) is meant: alone in
  its clause, which is how a screen reader names the character (*Vprašaj!* alone is the
  command), after a preposition (*pod vprašaj*), a quantifier or an adjective (*en
  vprašaj*, *velik vprašaj*, *dvojni vprašaj*), a verb that writes or sets one (*napiši
  vprašaj*, *postavlja pod vprašaj*), and last in a clause of a sentence ending in a
  question mark when no object clitic comes before it (NVDA's punctuation reading
  puts the name before the mark, *Kako si vprašaj?*; *Vedno me vprašaj, kaj?* stays
  the command). `vprasaj_reading()`. The table had read the noun everywhere: Sloleks
  counts the noun 7,105 times and the imperative 11, its tagger's work, while SUK 1.1
  has the imperative once (*Daj no, vprašaj že*) and the noun never; a listener's
  report of 2026-11-03 (*Vprašaj me, če ne boš znal*). The participles *vprášala,
  vprášali, vprášale, vprášalo* follow the first syllable of *vprášal* in `CORRECTIONS`
  (SP *vprášal -ála tudi vprášala*, SSKJ² "tudi vprášala", the listener's reading;
  Sloleks puts *vprašála* first for this verb alone and *povprášala, izprášala,
  prášala* first for the prefixed ones, so the family now agrees). SUK 1.1: 21 tokens
  change, all of them.
- *podariti* is in `slovenian_commands.tsv` (SP 2001 *podaríti -ím, podári -íte*), so
  *Podari mi to!* and *Meni podari ljubezen* read *podári* and *On mi naj podari to
  stvar*, *Program podari sistemu čas* the present *podarí* (the listener's examples).
  For the second, a capitalized dative pronoun opening the sentence (*Meni, Tebi,
  Njemu, Njej, Nam, Vam, Njim, Mi*) counts as a head word before the command, like
  *takoj* and *prosim* (`HEAD_PRONOUNS` in `sl/frontend.rs`): *Meni podari
  ljubezen*, *Nam pokaži pot*. Not the accusatives (*Nas deli samo meja* is the present
  *déli*) and not *ti* (*Ti deli so ...* are parts). SUK 1.1 has no such pronoun at a
  clause head before a verb of the class.
- *afna*: the noun *áfna* (SSKJ², SP, eSSKJ), also the name of @, as a hand
  entry, since the verb's *afná* has more occurrences in the corpus than the
  noun; the verb next to *se*.
- *glasu* **is the genitive** *glasú* **and the dative and locative** *glásu*
  (a listener's report of 2026-11-10: *Nisem imel glasu* and *Glasu ne morem
  preveriti* on the last syllable, *V glasu je hripavost* and *V tvojem glasu je
  slišati toplino* on the first). The dictionaries say the same:
  [SSKJ²](https://fran.si/iskanje?View=1&Query=glas) *glás -ú tudi -a*, SP 2001
  *glás -ú tudi glás -a m, prva oblika dalje -u -- -u -om* (dative -u, accusative
  as the nominative, locative -u, instrumental -om, the stem stressed), Sloleks 3.1
  *glasú* for the genitive and *glásu* for the dative and the locative. The lexicon
  has one reading for a spelling, the commoner form's, and that was the genitive's
  (13,764 against 8,714 in Gigafida), so every *v glasu* and *po glasu* was wrong.
  `genitive_u_reading()`, called from `clause_reading()`, reads the case from the
  clause (`case_before()`):

  | The words before it | Reading | Examples |
  |---|---|---|
  | *v, na, o, ob, po, pri* (locative), *k, h, proti, kljub, nasproti, navkljub* (dative), right before it or before its adjectives in *-em* (up to six words; *čigar*, and an adverb or *in, ali* before an adjective) | *glásu* | *v glasu, po glasu, na dobrem glasu, v tvojem glasu, v zelo tihem glasu, v tihem in mirnem glasu, v čigar glasu, proti glasu* |
  | an adjective in *-emu* | *glásu* | *svojemu notranjemu glasu* |
  | what takes the dative (`governs_dative()`): *prisluhniti, prisluškovati, zaupati, verjeti, prepustiti se, pripadati, podoben, namenjen, posvečen, hvaležen, bližje*; for *glasu* also *slediti* | *glásu* | *Prisluhni glasu srca. Sledi glasu vesti. Glasu ne zaupam. Glasu je prisluhnil.* |
  | *brez, do, iz, od, zaradi, okoli, okrog, razen, poleg, z/s, glede, namesto, mimo, blizu, sredi ...* (genitive), or an adjective in *-ega* | *glasú* | *brez glasu, iz glasu, do njegovega glasu, z mostu, s tekočega traku* |
  | *in, ali, ter, oziroma, niti* after another noun: that noun's case | either | *v strahu in glasu* (stem), *zaradi strahu in glasu*, *šola diha in glasu* (ending), *ušesih in nosu* (stem, by the locative plural) |
  | adjectives in *-em* opening the clause | *glásu* | *(stala na nasprotnem,) levem voznem pasu* |
  | nothing of these | *glasú* | *Nisem imel glasu. Glasu ne morem preveriti. Barva glasu. Hitrost glasu. Zmanjkalo ji je glasu. Spomnim se glasu.* |

  The locative never stands without a preposition and the dative rarely without
  one of these words, so what has none is the genitive: of another noun, of a
  negation, of a quantity, of its verb. The contexts are those of the
  [Collocations Dictionary of Modern Slovene](https://viri.cjvt.si/kolokacije/slv/headword/57510)
  for *glas*: *samostalnik + GLASU* (*barva, ton, zven, zvok, jakost, razpon glasu*),
  *NE + glagol + GLASU* (*ne imeti, ne slišati, ne dati, ne povzdigniti*), *brez, do,
  iz, od, zaradi, poleg, namesto, glede + GLASU* for the genitive; *v, na, po, pri, o,
  ob + GLASU* for the locative; *h, proti + GLASU*, *glagol + GLASU* (*prisluhniti*
  330, *slediti* 106, *zaupati* 38, *verjeti* 16) and *pridevnik + GLASU* (*podoben,
  namenjen, posvečen, hvaležen*) for the dative. *sledi* is also the traces of
  something (*sledi prahu*, *ni sledi strahu*: the genitive), so it counts only
  before *glasu* and not after *ni, brez, nobene*; the nouns of these verbs take the
  genitive (*podobnost glasu, prisluškovanje glasu*). An accent written in the text
  and the user's entry win as everywhere; the rest of the paradigm (*glás, glása,
  glásom, glasôva, glasôv, glasôvi, glasôve, glasôvih*) was right and is unchanged.

  **The class.** *glas* is one of the masculine nouns of one syllable with the
  genitive in a stressed *-ú*, and SP 2001 gives each of them the same "dalje -u --
  -u -om". The lexicon read each by its commoner form, so *pri miru, v strahu, na
  mostu, v medu, v pasu, na vratu* had the genitive's accent and *do gradu, kocka
  ledu, iz nosu, s tekočega traku* the locative's. The table `GENITIVE_U` holds the
  36 nouns for which Sloleks has both readings and SSKJ² or SP the genitive in *-ú*
  (read on Fran, every entry): *glas, strah, mir, grad, pas, most, zid, led, rod,
  nos, prah, trak, vrat, plod, plaz, sad, tat, dar, med, sram, sled, slap, stan,
  pot* ("sweat"), *mah, jez, smrad, god, plot, hlad, lan, sat, tram, slad, lat,
  glad*. The dative and locative of *most* and *rod* have the open o (SSKJ² *daj.,
  mest. ed. môstu in móstu*, *rôdu tudi ródu*; SP *môstu*, *rôdu tudi ródu*). Left
  out, with the stem everywhere as before: *rob, val, cvet, drog, drob* (Sloleks
  lists a genitive in *-ú*, the dictionaries only *-a*), *žar* and *žleb* (SSKJ²
  has *-ú* as a variant, SP not; the genitive in *-u* is 2 and 7 of their 6,716 and
  907 forms in *-u* in Gigafida, so a form without a cue is no genitive), *sin*
  (*sinú* is "stil." and 375 of 10,443) and *prastrah* (two accents). A
  capitalized word inside a clause with nothing to tell its case is left to the
  lexicon and the tables of names (*Povej to Miru*, the dative of *Miro*).

  **Measured on SUK 1.1**, the case from the tag (genitive and the animate
  accusative = the ending, dative and locative = the stem), every sentence through
  the engine before and after: of the 305 forms of these nouns the one reading per
  spelling had 200 right, the rule has 304; 104 readings change, every one to the
  tagged case, and all 14 of *glasu* are right (11 before). Nothing else in the
  48,594 sentences changes but one genitive of the place name Grad (*od Pirana do
  Kočevja in Gradu*, now *gradú*, the only reading a genitive in *-u* has). The one
  left: *z dotiki na vratu, pasu in ramenskem obroču* (the preposition is in the
  clause before the comma, and no adjective opens this one). Other limits: a
  dative without a preposition, an adjective or one of the listed words is read as
  the genitive (*Gradu grozi propad*, *Glasu Zvonko nastavite hitrost*); *Ob tem glasu ni bilo
  slišati* is the locative also where *ob tem* means "meanwhile"; a first-person
  verb in *-em* opening the clause before the noun (*Vzamem medu*) looks like an
  adjective. Croatian, Serbian and Bosnian are untouched (the code is in the
  Slovenian module; 180 renderings of six voices hashed before and after).
  GaMS (GaMS-9B-Instruct-Nemotron, IQ4_XS, local) was asked 14 questions and
  decided nothing. Asked for the case of *glasu* it answered "imenovalnik" for
  *Nisem imel glasu*, *V glasu je hripavost*, *V tvojem glasu je slišati toplino*
  and *barva glasu*, and "dativ" for *Glasu ne morem preveriti*; only *Prisluhni
  glasu srca* (dative) was right. Given the paradigm in the question it chose
  *glasú* for *Nisem imel glasu* and *glásu* for *V glasu je hripavost*, as the
  listener; asked for the stressed syllable alone it agreed on *Glasu ne morem
  preveriti* (last), *pri miru* and *na gradu* (first) and disagreed with the
  dictionaries on *V tvojem glasu* (last; against the listener too), *brez strahu*
  and *do gradu* (first).
  Tests: `src/common/languages/sl/tests.rs` "Slovenian glasu: the genitive on the ending, the
  dative and locative on the stem", and the listener's four sentences as audio in
  `tests/formant.rs` "Slovenian reads a word by the clause after the comma".
- *meja* **is the nominative** *mêja* **and the genitive plural** *mejá*, *vasi*
  **the genitive** *vasí* **and the dative and locative** *vási* (a listener's
  report of 2026-11-17: *Levo od tebe je meja* on the first syllable, *igre brez
  meja* on the last; *On je iz vasi* on the last, *V tej vasi je veliko hiš* on the
  first). His own rule of thumb, "the second syllable only where the word ends the
  sentence", does not hold for his examples (*Levo od tebe je meja.* ends in
  *meja*); the examples are the cases of the dictionaries, so the rules go by
  case: [SSKJ²](https://fran.si/iskanje?View=1&Query=meja) *mêja -e, rod. mn. mêj in
  mejá*, SP 2001 *mêja -e tudi mêja -é ž, druga oblika dalje ... -é -á -áma*;
  [SSKJ²](https://fran.si/iskanje?View=1&Query=vas) *vás -í ž*, SP 2001 *vás -í ž
  -i -- -i -jó; -í -í -éma -í -éh -éma; -í -í -ém -í -éh -mí* (dative and locative
  *vási*, every other form in *-i* *vasí*). The lexicon had one reading for a
  spelling, the commoner form's: *mejá* (33,323 genitive plurals against 28,247
  nominatives in the corpus behind Sloleks) and *vasí*.

  **The genitive plural in -á** (`GENITIVE_PLURAL_A`, `genitive_plural_a_reading()`
  in `sl/clause.rs`). No preposition takes the nominative, so the spelling is the
  genitive plural after one, right before the noun or before its adjectives in
  *-ih* (*brez meja*, *do skrajnih meja*, *onkraj naših meja*), after such an
  adjective alone (*odprtih meja*; `is_plural_adjective()`, not a pronoun, *ki jih
  meja loči*, nor a locative plural noun, *v teh krajih meja poteka*) and after a
  quantity (*veliko meja*, *pet želja*). Of *meja* and *želja*, which name no
  person, also after a noun of an action (*spreminjanje meja*, *izpolnitev
  želja*; `is_verbal_noun()`) and a verb that has none (*Domišljija ne pozna meja*,
  *nima meja*, *Tu ni meja*; *To ni meja* names it). Everything else is the
  nominative. The class is Sloleks's feminine nouns whose genitive plural and
  nominative singular share a spelling and differ in accent, checked on Fran:
  *meja, želja* (SSKJ² *rod. mn. žêlj in željá*), *žena* (*žên in žená*), *steza*
  (*stèz tudi stezá*), and *gora, sestra, solza, zemlja*, whose plural *-é -á
  -àm* SP 2001 gives. Not *voda*: the spelling is also the genitive of the
  masculine *vòd*, and Sloleks's count of the genitive plural (12,961) is that
  word's. For the seven others the nominative is what the lexicon had, so only a
  cue changes them. SUK 1.1: 116 → 140 of 149 tokens of the eight nouns, *meja*
  19 → 36 of 38 (29 tokens moved, 26 to the reading of their tag, 2 genitive
  plurals of *meja* after a noun away from it). What is left is the genitive plural after another noun (*seznam
  želja*, *dan žena*, *prijatelji gora*, *varstvo žena*), which looks like a
  subject after an object.

  **The feminine nouns in -i** (`GENITIVE_I`, `genitive_i_reading()`,
  `feminine_case_before()`). 37 nouns of Sloleks (hand-accented, lemma frequency
  10,000 or more) whose genitive singular is on the ending and whose dative and
  locative singular on the stem, the same spelling: *strani, poti, pomoči, stvari,
  moči, ravni, rasti, oblasti, noči, smeri, vasi, luči, lasti, krvi, skrbi, snovi,
  klopi, jedi, soli, časti, vesti, kleti, plati, vezi, cevi, kosti, sledi, plasti,
  dlani, strasti, laži, peči, pesti, zvrsti, vrvi, osi, zmesi*. Every form of
  theirs in *-i* but those two is on the ending in Sloleks (the plural, the dual).
  This is the case the section on what is left named as unsolved (*straní*,
  *stráni*; *póti*, *potí*). Left out: *obrti* (Sloleks's first genitive is
  *obŕti*), *prsti* (also the fingers, *pŕsti*), *reči, pasti, smeti, kadi, kapi,
  premoči* (other words of the same spelling) and *gospe*.

  | Before the noun | Reading |
  |---|---|
  | *v, na, o, ob, po, pri, k, h, proti, kljub, nasproti* right before it (*v vasi*, *na strani*, *po poti*) | stem |
  | the same before words in *-i* that agree with it (*v tej vasi*, *po očetovi strani*, *na državni, regionalni in lokalni ravni*, *na približno enaki ravni*), unless one has the shape of a noun (*v bližini vasi*, *v dobi rasti*, *na strani osi*) | stem |
  | an adjective in the dative alone (*sosednji vasi*; only the shapes of adjectives: *veji oblasti*, *sledovi krvi*, *videti krvi* are not) | stem |
  | a word that takes the dative (*bližje pomoči*, *namenjen predvsem pomoči*; `governs_dative()`) | stem |
  | *in, ali, ter, oziroma* after a noun in the locative plural (*o specifikacijah in moči*), or after one in *-i* or *-u* that has a locative preposition (*pakt o stabilnosti in rasti*, *o delu in moči*; not *na ljudi in zveri*, the accusative) | stem |
  | *na stvari*; *v, na kosti* (the accusative plural: *vpliva na stvari*, *strah v kosti*; SUK 5 of 5) | ending |
  | an adjective in *-e*, another preposition, a numeral (*iz te vasi*, *v te vasi*, *z druge strani*, *v tri vasi*) | ending |
  | nothing of these (*prebivalci vasi*, *sredi vasi*, *vasi so majhne*, *del poti*) | ending |

  A spelling that is also a verb's form (*moči, rasti, peči, poti, noči, lasti,
  vesti, pomoči*; `VERB_NOUN`) is the verb where `context_reading()` says so;
  otherwise the rule decides, and the form on the ending is the verb's reading
  too for most of them (*potí se*, *nočí*, *lastí si*, *častí*). *peči*, whose
  infinitive is *pêči*, becomes the ending's form only by a cue.

  **Measured on SUK 1.1** with `tools/formant/slovenian_suk.py` (new: it reads the
  sentences of given spellings through `examples/slovenian_stress.rs` and scores
  the phones by lemma and tag; the earlier rounds measured with scripts that were
  never checked in), the reading of each tagged form from Sloleks: of 1,761 tokens
  of the 37 nouns and of the eight left out (which keep the lexicon's reading and
  stay in the count) the one reading per spelling had 1,334 right, the rule has
  1,727; *strani* 266 → 351 of 352, *vasi* 22 → 38 of 38, *poti* 78 → 136 of
  136. 416 tokens moved: 402 to the reading of their tag, 9 away from it, 5 of
  the nouns left out. What is left: the accusative plural after *na* (*pritiska
  na oblasti*, *naslonil se je na dlani*, *polagajo cvetje na peči*), which only
  the verb shows; a dative with no cue (*nagajala oblasti*); adjectives the
  shapes miss (*na oni strani*, *po dobro preživeti noči*). Every token that
  moved away from its tag was read; they are these.

  **The conjunction *in* (2026-11-18).** The row of the table for a noun joined
  to another had never applied to *in*, only to *ali, ter, oziroma*: *in* is a
  number word (`is_number_word()`: the *in* of *ena in dvajset*, which the front
  end writes as three words), and `feminine_case_before()` took the *in* before
  the noun for a numeral, which says "another case" (*v tri vasi*). *O
  specifikacijah in moči* was *močí*, the very sentence of SUK the comment
  named, and no test read it. A numeral there is now any number word but *in*
  (right before a noun or its adjectives it is never part of one). The rule of
  *leti* had the same fault the other way round: any *in* in the three words
  before it counted as a number and made it the noun (*Ptič poje in leti* was
  *léti*). Measured in three steps, each read token by token:

  | Step | Measured on | What moved |
  |---|---|---|
  | *in* no numeral | the tokens of the 50 nouns and *leti* (`slovenian_suk.py`) | 2: *o specifikacijah in moči* (tagged locative) to the stem, right; *pomislila nisem na ljudi in zveri*, an accusative plural, to the stem, wrong: *na* takes the accusative too |
  | the noun before the conjunction must itself end as a dative or locative singular does, in *-i* or *-u*, and not be *ljudi* | all 48,594 sentences through the old and the new build | 3 sentences: *moči* as above and *pakt o stabilnosti in rasti* to the stem, right; *dogovori s srbskim Jatom in poskusni leti v Beograd* to the verb, wrong: the *in* had made it the noun by accident |
  | *leti* right after its adjective (*poskusni, redni, čarterski*: `-ni`, `-ski`, `-ški`) is the noun | the same | 2 sentences, the two right ones; *leti* 141 of 141 as before, the 50 nouns 1,727 → 1,728 of the 1,742 tokens tagged as their noun |

  The second and third rows hold sentences with a number in them, which
  `slovenian_suk.py` leaves out: a whole-corpus comparison of two builds finds
  what the token count cannot. *jeseni* and *strani* have the adjective's shape
  too and are left out of it (*Lastovka jeseni leti domov* is the verb). GaMS,
  asked for the case of *moči*, *rasti* and *zveri* in the three sentences,
  answered "nominative singular" each time (they are the locative, the locative
  and the accusative plural by SUK's tags), and told the verb and the noun
  *leti* apart in both of its sentences; it decided nothing.

- **The imperative and the present of** *izgovoriti, govoriti, sprostiti* (the
  same report: *Izgovori prosim pravilno!* on the third syllable, *On to pogosto
  izgovori* on the last; *Govori razločno!* on the second, *Ona govori razločno*
  on the last; *Sprosti prostor na telefonu!* on the first, *Glasba me sprosti* on
  the last). SP 2001: *govoríti -ím, govôri -íte*; *izgovoríti*, "drugo gl.
  govoriti"; *sprostíti -ím, sprôsti -íte*; *oprostíti -ím, oprôsti -íte*
  (*Oprosti, nisem mislil tako*). *govori* was right already (`HEAD_READINGS`).
  *izgovori* was the noun's *izgôvori* in both sentences (the stem of *izgôvor*;
  in SUK the three tokens of the spelling are all the noun), *sprosti* the present
  in both. Four changes:
  - `tools/formant/slovenian_commands.tsv` has *izgovoriti, sprostiti, oprostiti*,
    so their imperatives are in `HEAD_IMPERATIVES` and read at the head of a
    clause.
  - **A request**: with *prosim* before the verb, after it, or alone between
    commas next to its clause (`REQUEST_MARK`, U+FDEC since 2026-12-23, set by `mark_clauses()`),
    a verb at the head of the clause is the imperative whatever verb it is:
    *Razloži prosim to*, *Prosim, položi telefon*, *Položi, prosim, telefon*
    (*razlôži, polôži*; alone *Razloži to* stays the present, as the class is at
    the head of a sentence of SUK, 68 to 10). The readings are the new generated
    table `tables/imperatives.txt` (`IMPERATIVES`, `imperative_reading()`): every
    hand-accented second person imperative of Sloleks that the lexicon reads
    otherwise, 4,187 forms. An exclamation mark alone is not taken for a command
    (*Gori!*, *Drži!* are presents); SUK has one sentence in `!` that opens with
    a spelling of the table, and it is no verb, so nothing could be measured.
  - A head reading is not taken before a plural auxiliary or a genitive plural,
    where the spelling is the noun's plural (*Odgovori so bili taki*, *Izgovori
    odgovornih ne opravičujejo*: both misread as commands before), and a verb of
    saying not before *se* (*Govori se o tem, da ...*, the impersonal present;
    SUK 4 of 4) unless the sentence exclaims.
  - `context_reading()`: a third person in *-i* that a noun's plural is spelled
    like is the verb with a subject in the singular before it in the clause
    (*on, ona, ono, kdo, kdor, nekdo, vsakdo, nihče*), an adverb of how or how
    often right before it (*pogosto, vedno, hitro, pravilno, razločno, denimo,
    lahko ...*) or *naj*; never with a plural verb of being in the clause (*To
    so samo izgovori*) or after an adjective (*v prvi vrsti*, *pod enakimi
    pogoji*). A verb of saying (*trdi, potrdi, sodi, dvomi, pravi* ...) is the
    verb last in a clause before its clause of *da* (*Einhard trdi, da ...* was
    the adjective *tŕdi*; a noun stands there as well, *nimam več moči, da bi*,
    so only those verbs).
  SUK 1.1, the 510 verb/noun spellings that are no noun of the table above:
  2,963 → 2,986 of 3,201 right; 25 tokens moved, 24 to the tagged reading (19
  of them *trdi, da*) and one away, *Izgovori.* alone in its sentence, a noun
  there and a command at the listener's word. *Prosto*, which the report names
  without a sentence, is unchanged: SSKJ² and SP 2001 give the adverb as *prôsto
  tudi prostó*, the adjective's form first, which is what the lexicon reads.

- *vas* **the village and** *vas* **the pronoun**, found while the report was
  checked. The noun *vás* ([SSKJ²](https://fran.si/iskanje?View=1&Query=vas) *vás
  -í ž*) was never read for a word written small: the spelling is in the list of
  clitics. `vas_is_village()` (`sl/clause.rs`) reads it after a word that agrees
  with a feminine noun (*ta vas, naša vas, sosednja vas, v našo vas*; a list, and
  the shapes of adjectives no noun before the pronoun has: *Srednja vas,
  zanimiva vas, v Šegovo vas, v deveto vas*), after *skozi*, after *v* with a verb
  of going before it (*Grem v vas*; *Zaupam v vas* is the pronoun) and at the
  head of a clause before what a village does or is (*Vas leži ob reki*, *Vas je
  majhna*; *Vas je strah*, *Vas je mama klicala* are the pronoun). A noun before
  it says nothing (*Ana vas čaka*, *občina vas obvešča*), nor an adverb in *-o*
  (*lepo vas prosim*). SUK 1.1: 20 of the 28 tokens of the noun (none before)
  and none of the 139 of the pronoun; what is left is the village as an object
  or after *na* (*zapusti vas*, *na vas*), which the pronoun is as well.
  **The pronoun after a preposition** (*Zaupam v vas*, *Pridi k nam*, *V nas je
  upanje*, *za vas*) is the full form *vàs, nàs, nàm, vàm* (SP 2001), spelled
  like the clitic, and a preposition of one consonant leans on it. The shared
  tokenizer takes a consonant before a clitic for a letter (*S je slovo*), so
  *v vas* had been read *vé vas*, the letter's name, since Slovenian was added:
  `LanguageWords::is_pronoun_after_preposition()`, which only Slovenian answers
  (the other three languages give the same audio as before), and the pronoun
  keeps a function word's accent after any preposition. *Pogovori se z njim*,
  *Dogovori se z njo* at the head of a clause are the commands *pogovôri,
  dogovôri*, unless a plural verb follows the *se* (*Pogovori se bodo
  nadaljevali*, *Pogovori se nadaljujejo*: the nouns); not the other verb/noun
  spellings before *se*, which at the head of a sentence of SUK are the present
  or another word (*Zgodi se*, *Poleti se sprostim*). And `GENITIVE_I` has 13
  rarer nouns of the same declension, 50 in all (*zveri, gredi, brvi, masti,
  polti, slasti, vzmeti, gosi, čeri, osti, rži, nravi, uši*; not those spelled
  like another word: *kadi, kali, poči, draži, tesni, gazi*); SUK has too few of
  them to measure, the declension is Sloleks's.

- **GaMS** (GaMS-9B-Instruct-Nemotron, IQ4_XS, llama.cpp b12004 on this machine)
  was asked to write sixteen sentences of this report with the accents of SSKJ,
  after five examples. It agreed with the listener on *Izgovôri prosim*, *Govôri
  razločno*, *Sprôsti prostor*, *V tej vási* and *na drugi stráni*; it wrote
  *méja* with the close e (the dictionaries' *mêja*), rewrote *brez meja* as
  *brez méj* and *iz vasi* as *iz váse*, stressed *On to pogosto izgovóri* on the
  third syllable and *z druge stráni* on the first (the listener's and SP's last),
  wrote *pétega* (the listener's and the dictionaries' *pêtega*) and left the
  presents *govori* and *sprosti* without a mark. It decided nothing.
  Croatian, Serbian and Bosnian are untouched: the code is in the Slovenian
  folder, and of the 80,267 renderings of `tools/golden/golden.py check`, old
  build against new, 14 differ, all Slovenian (*petega* in ten texts, *strani*
  in two Croatian phrases of the corpus read as Slovenian); those four texts
  are the `INTENDED` differences of `tests/frontend_against_cpp.rs`.
  Tests: `src/common/languages/sl/tests.rs`
  `slovenian_listeners_report_of_2026_11_17_meja_vasi_izgovori_sprosti`, the
  Slovenian date rows of `src/common/text/numbers/tests.rs`, and the listener's
  sentences as audio in `tests/formant.rs` (`READINGS`, `NUMERALS`).

**The Slovenian tester's report of 9 December 2026** (`ISSUES.md` I-37 to
I-39; the syllabic r is under "Syllabic r" above).

- *naglasi* (I-37): "Laprdus večino besed naglasi pravilno" had the noun's
  *naglási*; the tester wants the verb *naglasí* inside a sentence and
  *naglási* at its head and as the noun (*Afriški naglasi so zanimivi*). The
  third person in *-i* of `context_reading()` was the verb only after a
  subject pronoun or a how-adverb before it. A masculine noun's plural
  (*naglási, odgôvori, gôsti*) needs a verb in its clause, so in a clause
  with no other verb (no form of *biti* but the reflexive *si*, nothing of
  `FINITE_VERBS`) the spelling is now the verb, unless the word before it
  agrees with the noun (*ti, te, vsi* ..., and the numerals *trije* and
  *štirje*, also written as digits, *3 gosti*: a review of the round found
  them missing), is a conjunction (*Vprašanja in
  odgovori*) or a degree word (*dokaj gosti*, the adjective). The head of a
  clause is left to the lexicon (the noun; the imperative *naglási* is spelled
  and stressed the same). Only the spellings whose other reading is mostly a
  masculine noun's nominative or instrumental plural: the generator marks
  them `m` in `tables/verb_noun.txt` from Sloleks's tags (`Somm` with case
  `i` or `o`), 139 of the 315 non-participle spellings in *-i*. The rule over
  all of them lost 7 tokens on SUK: a feminine genitive (*brez moči*) or an
  adjective (*so ravni, svetli*) needs no verb of its own. SUK 1.1, every
  sentence with one of the 315 spellings: 2,352 → 2,358 of 2,680 right; 8
  tokens moved, all read: *naslovi, gosti* (twice), *odgovori* (twice),
  *spoji, dopusti* to the tagged verb, and *Bojan Stopar (bobni)* away from
  the noun, a list in brackets that reads like a verb without them.
  GaMS (asked as in November) took *naglasi* in the tester's sentence for a
  noun, though the clause then has no verb, and in *Afriški naglasi so
  zanimivi* for the noun too; *odgovori* of the Zlobec sentence for the verb,
  stressed on its first syllable (SSKJ² *odgovoríti -ím*: the last), and
  *dokaj gosti* for the adjective. It decided nothing.
- *dvopičje* and *podpičje* (I-38): "the stress goes to the i, the second part
  gets it; it should be on the o: dvópičje, not dvopíčje". SSKJ² and SP 2001
  give both words two accents, *dvópíčje* (ọ̑ȋ) and *pòdpíčje* (ȍȋ), which
  the engine reads with the main stress on the last, as it does every
  compound of two accents (*nàjlépši*); eSSKJ has *dvópíčje in dvopíčje* and
  *podpíčje* alone. The tester's spelling has one accent, on the first part,
  and is followed: `CORRECTIONS` in `slovenian_words.py`, *dvópič-* and
  *pòdpič-* in every form (*dv'ó:pičjE, p'OtpičjE*); only the two stems of
  `tables/stems.txt` changed. The names of the colon and the semicolon are
  the same words. For *podpičje* this departs from eSSKJ, which puts its one
  accent on the *i*. The lexicon has 11,408 entries with two accents more
  (*nè-, nàd-, pòd-, sò-, sámo-, prèd-, próti-, dvó-, trí-, prá-* ...); they
  are unchanged; whether they should go the same way is a question for the
  tester. **On 2026-12-30 this was taken back** (I-345): the maintainer and the
  tester were no longer sure and asked for what the sources say. SSKJ² and SP
  2001 also have *trópíčje* and *trípíčje*, Sloleks and OptiLEX the same
  two accents, and none has the first alone, so the two
  corrections are gone and all three have their main stress on *-píč-*.
- **The audit of the schwa, of the open and close *e* and *o* and of the *l***
  (I-342 to I-344 and I-347, 2026-12-30). The maintainer: check every source once more, see what
  they all agree on, find the groups, and leave alone what is not sure. The
  readings of the engine were compared with SSKJ² and SP 2001 on Fran, with
  Sloleks 3.1 and with OptiLEX, lemma by lemma:
  - *Open and close.* OptiLEX differs from the engine in 370 lemmas. SSKJ² or
    SP allows what the engine says in all but five, which were put right
    (`CORRECTIONS_OF_FORMS`): *gnôjen -jna* (ó, open), *snežén -a*, *brodolómec*,
    *krép*, *polnomóčje* (close). The rest is as it was.
  - *The schwa.* SSKJ² and SP write it in brackets (*temen* [təmən], *dež*
    [də̀ž]), and OptiLEX has it; Sloleks's IPA has [ɛ], and so had the engine.
    `tools/formant/slovenian_sounds.tsv` holds 493 such lemmas with the source
    of each: *vendar, dež, temen, steber, steza, deska, megla, pekel, bezeg*, the
    adjectives in *-enski, -emski, -eljski* (*tedenski, sejemski, zemeljski*),
    those in *-seln-* (*smiseln, brezposeln*), nouns whose fleeting vowel stays
    (*razmislek, tekmec, mrtvec, jezdec*) and diminutives (*okence, kamenček*).
    Of the 205 with a schwa in SSKJ² that SP has too, SP writes it in 204
    (*mezga* is left as it was). In *dizelski, kabelski, geselski, stebelce,
    trupelce* they also give an [l] before the k and the c, against the rule
    for *igralski*. The numerals *sedem* and *osem* have it inside every word
    (`SEVEN_EIGHT`): *sédəmdeset* had been so, *sedemdesetih* and *osemletnik*
    not. A word whose full *e* a dictionary allows too (*mečkati, mežikati,
    sestoj, sestati, bezljati, sesljati, mezda, ščepec, semkaj, prišlek, izven,
    modrec*) keeps it.
  - *The l before a consonant.* Sloleks has [l] for every one, OptiLEX and the
    brackets of SSKJ² ([bou̯nik]) and SP ([u̯n]) tell the two apart, and the
    engine had a rule: [u̯] in *-alka, -ilka, -alski, -ilski, -elski, -stvo*
    and their nouns in *-lec*, and [l] elsewhere but for a list of roots. The
    rule is right for persons (*bralca, igralka*), and it had *števiwka,
    letawski, hotewski, tožiwstvo, oddewka, spowna* on one side and *bolnik,
    bolnišnica, dolžnost, popoldne, polčas, čoln, bolha* with [l] on the other.
    681 lemmas in which OptiLEX and both dictionaries agree, or the one that has
    the word, are in `slovenian_sounds.tsv` now, 394 with [l] (ł) and 287 with
    [u̯] (w), and every form of theirs in `forms.txt`. Left as they were: a word
    with both in a dictionary (*gasilec* [tudi gasiu̯ca], *sesalka, plezalski,
    pralka, vršilka, polmer, solnica*), one on which they differ (*zibelka,
    stopalka, tolst, polkovnik, folklora*), one with the forms of another word
    (*volek*: *volk*; *zdravilce*: *zdravilec*), and the rule for a word in no
    table. Of the 3 million forms of Sloleks some 6,700 changed, and 2,418
    places in the 48,146 sentences of SUK 1.1, all read. The rare forms of these
    words are in the table too now, whatever their count, and with them their
    accent (*meglama, zatemnjujete*), which the rules had guessed.
  - *Participles in -en.* The generator held *poročèn -êna* and *poróčen
    -čna* for one word and gave the participle the adjective's fleeting vowel,
    under the stress. They are two lemmas now, and the spelling is read as the
    commoner of the two (75 participles), except for the adjectives of
    `ADJECTIVE_IN_EN` and the participles of `PARTICIPLE_IN_EN`.
  - *The final l.* *spòl, dôl* and the noun *gól* were in the list of words
    with a final [u̯] (`l_final_w_word()`), against every source. The pole
    *pól* and the naked *gòl* are told from *pôl* "half" and the goal by the
    words around them (`pol_is_pole()`, `gol_is_naked()`).
  - *What moved.* The stems of `tables/stems.txt` are Sloleks's own, without
    any of this, so that a word no table has keeps its reading (with a schwa in
    the stem of *kamenček* the surname *Kamenčič* had one); the forms that then
    differ are listed whole in `tables/forms.txt`. Of three million spellings
    4,236 changed, each read by its group; in SUK 1.1 2,676 words of 485
    spellings in 48,146 sentences, all read.

  An old/new run of `golden.py` for the two: 640 of 45,700 renderings differ,
  all Slovenian, each with a colon or a semicolon read by its name (the
  corpus has many: the notation's length marks, *25:00*, *A1:B5*) or one of
  the 139 spellings. The tables regenerate byte for byte from Sloleks 3.1
  (checked on this round: 14 of 15 did, and `forms.txt` lacked one form,
  *hrvòj*, which Sloleks has as a name of its own and the generator listed
  because the hand stem *hŕvoj\** reads it otherwise; *hŕvoj* is a whole hand
  form now, which reads as before). Tests:
  `slovenian_testers_report_of_2026_12_09` in
  `src/common/languages/sl/tests.rs`.

**App names, 10 December 2026** (`ISSUES.md` I-47). The tester: "Laprdus
stresses many foreign app names on the middle syllable instead of the
first: \`messenger, chat\`gpt, \`Instagram, \`TikTok, \`Facebook,
\`Whatsapp...". A word in no table takes the second-last syllable, and
Slovenian has no rules for English words, so *instágram*, *mesíndžer* (the
bundled dictionary's *Mesindžer*) and the *GPT* of *ChatGPT* (*Čet
Džipiti*), *džipíti*. The maintainer asked for the named apps, every name
the bundled dictionary rewrites and about twenty other common apps, each
with the stress of its English pronunciation, in Slovenian only.

- **The stress**: the syllable English stresses, from CMUdict (*Messenger*
  M EH1 S AH0 N JH ER0, *Spotify* S P AO1 T AH0 F AY2, *Telegram* T EH1 L
  AH0 G R AE2 M ...) and Wiktionary (*macOS* /ˌmækoʊˈɛs/, whose last
  syllable *ajoès*, *mék oès* follow). Every name here but these two has it
  on the first.
- **The vowel**: Fran has none of the names; the English loans of SSKJ²
  and SP 2001 have the stressed e and o long and close (*ménedžer*, *ténis*,
  *véstern*, *séndvič*, *džéz*; *pilót*, *krós*), and so have these. An
  unstressed English *-er* is a full e and the noun goes by *-ja*:
  *kompjúter -ja [kompjúter]*, *skéner*, *póster*, *láser -ja* (*Twitter*,
  *Viber* had a schwa).
- **Where**: whole forms in `HAND_ENTRIES` (`sl/lexicon.rs`), with the
  Slovenian case forms: *mésindžer*, *džípiti*, *ínstagram*, *tíktok*,
  *féjzbuk*, *vátsap*, *jútjub*, *gúgl*, *džímeił*, *májkrosoft*, *áutluk*,
  *lúkaut*, *víndous*, *spótifi*, *fírefoks*, *cópilot*, *pínterest*,
  *úber*, *póver* (*PowerPoint*), *tvítter*, *víber*, *nétfliks*,
  *díscord*, *dròpboks*, *réddit*; the keys are spelled as the lexicon sees
  them, with *x*, *y* and *w* rewritten (*spotifi*, *firefoks*, *pover*).
  The bundled dictionary rewrites only the whole word, so *Facebook*,
  *Microsoft*, *WhatsApp*, *YouTube*, *Google*, *Gmail*, *Outlook* and
  *Windows* have their case forms spelled the English way too, and
  *Facebook*, *Microsoft*, *Google* and *YouTube* their possessives, with the
  dictionary's sounds (SUK 1.1 has *Microsofta*, *pri Microsoftu*,
  *Microsoftovih*, *Facebooka*, *na Facebooku*, *Facebookove*, *YouTubu*,
  *Googla*). A form list after *spelling=pronunciation* now puts the ending
  on both sides (*facebook=féjzbuk|a* is *facebooka=féjzbuka*; it had given
  every form the same key), in `Lexicon::add()` and in
  `slovenian_words.py`, which mirrors it. The possessives are whole forms:
  under a hand stem *facebookov\** the generator had listed Sloleks's
  network-accented *faceboókov* whole, and a whole form of the table wins
  over a stem. *Messenger* and *WinTalker* take the Slovenian endings in the
  bundled dictionary (*Messengerja*, *z Messengerjem*), the longer endings
  first: the whole-word check does not take a match back for a shorter one.
- **Telegram** is spelled like *telegrám* (SSKJ², SP 2001), so the app's
  *télegram* is read only with a capital inside a clause (*Pošlji na
  Telegram*, *na Telegramu*; `APP_NAMES_INSIDE`, `name_reading()` in
  `sl/readings.rs`); *Telegram je prišel* and *telegram* stay *telegrám*.
- **WinTalker** is *Vintóker*, on its second syllable as the maintainer
  asked for it (*vin-TO-ker*, the Croatian accent lexicon's *Vintòker*, and
  the English stress of *talker*); Slovenian had read it on the first,
  *víntokər*. A question for the tester.
- **Netflix** was right alone; its case forms now follow it (*na Netflixu*
  had been *netflíksu*).
- **Kept**: *Glovo*, *Wolt*,
  *Bolt*, *Android* (SSKJ² *andróid*), *Signal* (*signál*). *Copilot* keeps
  its *c*, read [ts]: a question for the tester.

The tables regenerate byte for byte. SUK 1.1, every sentence through the
build before and this one: 66 tokens move, all forms of *Facebook* (17),
*Microsoft* (41), *Twitter* (6) and *Google* (2), each to the first
syllable. The golden corpus, every set rendered by the library and the
dictionary before the round and after it: 28 Slovenian renderings differ,
each with one of these names or their forms (*Instagram*, *Messenger*,
*ChatGPT*, *TikTok*, *WinTalker*, *gmail*) or a word the bundled dictionary
gained in the same round (*boost*, *iPhone*). Tests:
`slovenian_app_names_on_the_first_syllable_2026_12_10` in
`src/common/languages/sl/tests.rs`,
`slovenian_app_names_through_the_bundled_dictionary` in `tests/formant.rs`.

**More app names, 15 December 2026** (`ISSUES.md` I-60). The maintainer's
report names *Notepad*, which the second-last syllable had (*notépad*).
About 200 names of apps, makers and devices were read; some fifty that the
rules stressed in the middle or at the end are now whole forms in
`HAND_ENTRIES`, with their case forms, on the syllable English stresses:
*nótepad*, *ámazon*, *ácrobat*, *pájpal*, *phótoshop*, *blúetooth*,
*gármin*, *mínecraft*, *dísnej*, *ícloud*, *ítunes*, *duolíngo*,
*perpléksiti*, *audáciti* ...; *pôdcast* with the open *o* of eSSKJ's
*pôdkast*. *PayPal*, *Tidal* and the *Virtual* of *VirtualBox* keep [l] at
the end. A whole name in the lexicon is not split at its inner capital, so
*PowerPoint*, *OneNote*, *OneDrive* and *LinkedIn*, right as two words, are
not listed. *Android* and *Proton* are left on their last syllable (Fran *androíd*).
Test: `slovenian_app_names_on_the_syllable_of_english_2026_12_15` in
`sl/tests.rs`.

**Compounds of samo-, 15 December 2026** (`ISSUES.md` I-59). The tester:
*samodokončanje* must have the stress on the *a* and both *o*'s open, in
every case; *samopovezovanje* and *samopoškodovanje* are right. Sloleks has
the last two and not the first, so the rule for nouns in *-anje* put the
stress on the third-last syllable, *samodokónčanje*, whose long *o* is
close. A compound of *samo-* that the lexicon does not know now has the
accent of its second part, when the lexicon knows that
(`samo_compound()` in `sl/phonemize.rs`): *samodokončánje* like
*dokončánje*, and *samodokončáti*, *samodokončáj*. SSKJ² accents such words
so (*sámoocenjevánje*, *sámoobtoževánje*, *sámopoškodovánje*,
*sámozdrávljenje*), with a first, weaker accent on *samo-* that is not
spoken here, as in the lexicon's own words; 398 of the 430 *samo-* words of
the tables that can be compared have the accent of the second part. The
words of the tables are not touched, *samolástnost* is an entry of its own
(SSKJ²), and a second part of one syllable is left to the rules. The tester
thought it had been right once; the first version with Slovenian (e3abb20)
has the same rule for *-anje*, so no version is known that read it so. Test:
`slovenian_compounds_of_samo_take_the_accent_of_the_second_part` in
`sl/tests.rs`.

Clitics (Toporišič: the monosyllabic prepositions and conjunctions, *ne*,
*naj*, the forms of *biti* and the future auxiliary, *bi*, the short
pronouns) lose their stress and length; *ti* and *mi* at the head or the end
of a clause, or after a conjunction, are the pronouns. An acronym spelled
letter by letter is stressed only on its last letter (*SP* [espé], *RTV*
[ertevé]: § 1022). The letter names are those of Pravopis § 7: *á é í ó ú*,
*bé cé čé dé ef gé há jé ká èl èm èn pé èr ès èš té vé zé žé*, *kú, dvojni
vé, íks, ípsilon*, *mehki čé* and *mehki džé* for ć and đ. Pravopis § 7 also allows
the names by sound (*bə, cə*), which is what letter-sound mode reads, so *w* is
*dvojni və* there and *dvojni vé* in name mode, spelled and in running text (a
listener's report of November 2026, who said the same for *duplo v* and *duplo ve* in
the other languages; which mode he means by "spelling off" is my reading, see the
report). *ć* and *đ*, which are no letters of the Slovenian alphabet, are *mehki ć*
and *mehki đ* by sound when they are spelled or typed, the letter by its sound (the
maintainer's requests of 2026-12-02; `spelled_by_sound()` of `sl/words.rs`, through
the `Rules` hook of the same name, which `Engine::spell_character()` asks before a
letter's sound), and *mehki čé*, *mehki džé* by name as before; a lone *ć* or *đ* in
running text and the letters of a word (*Katić*, *Đurić*) are read as they were. The prefix of a web address is read letter by letter with an accent on each
letter, in every language: *www* is *ve ve ve*, *https* *ha te te pe es*, *http*, *ftp*,
*ftps*, *sftp* likewise (`address_letters()`). They used to run together with the
rest into one accent, *hatétépéEzdvójnivédvójnivé...*. Two abbreviations written
apart are now two (*USB PDF*, *SLS SKD*, *EUR USD*).

### Names

Names of persons and places were the second listener report (2026-10-30:
"surnames in -vič or -vic are always stressed on the first syllable, not
the second: Srebrović, Petrović, Turković"). Four things read them now.

**Surnames in -ović, -ević** (-ovič, -evič, -ovic, -evic, in any case and
as possessives: *Petrović, Petroviću, Petrovićeva*): the syllable before
the suffix (`vic_surname()` and the first rule of `default_stress()`).
That is the first syllable of the commonest, three-syllable ones, as the
listener said (*Pétrović, Túrković, Srébrović, Pópovič*), and the second
of four (*Stojánović, Kováčević, Milóšević, Jovánović*), as the
hand-accented names of Sloleks have them: 63 of 65 with three syllables,
69 of 72 with four, 12 of 13 with five (the exceptions are *Crnkovìč*,
*Mokrovìč*, *Čáušević*, *Úroševič*, which stay as Sloleks has them).
Before *-ijević* the syllable before that (*Antónijević*), an *i* after a
vowel stands for *j* (*Mihailović* as *Mihájlović*), and with no vowel
before the suffix its *o* (*Kôvič*). The rule applies to a word written
with a capital and to any word with ć or đ (no Slovenian common word has
them), and there a stem of the lexicon does not count (*petr\**, *turk\**
of common words read *Petrović* as *Petróvić* before): only a whole form
of the table decides. The neural network's accents of Sloleks for these
names (*Akrapóvič*, *Laškevíč*: 864 lemmas of frequency 100 or more
marked AUTOMATIC) are not taken; the hand-accented ones stay.

**The tables of names**, consulted for a word with a capital letter
(not in text written all in capitals) before the context readings
(`name_reading()` in `sl/readings.rs`, the generated tables `NAMES` and
`NAMES_INSIDE`, `tables/names.txt` and `names_inside.txt`), and for a
spelling that is only a name in any letters (see "Names in any letters"
below). The lexicon is looked up
in small letters, and since 2026-10-30 a name never takes a spelling a
common word has there (until then a name counted a tenth of a common word
and could still win: *jelena* read as the name *Jêlena*, not *jeléna* "of
the deer"). The tables hold the forms whose name differs from the common
word or that the lexicon reads otherwise:

- from the hand-accented names of Sloleks (persons, places, regions,
  countries) where a common word is spelled like them: *Sóbota* (*Múrska
  Sóbota*) and *sobóta*, *Róman* and *román*, *Zóran* and *zorán*. A name
  at least three times as frequent as the common word (Gigafida
  frequencies) is read at the head of a clause too (*Zóran*, *Jêlena*,
  *Angéla*); a rarer one only inside the clause, and so is the second word
  of a multi-word place (*Sobota je lep dan* is the day); one whose
  clashing forms are together a hundred times rarer than the common word's
  not at all (*Kót* and *kòt* "as"). Not where a common adjective more
  frequent than the name is spelled like it, because adjectives begin many
  names with their own reading (*Stáre Žále*, *Béla krajína*; *Starè*,
  *Belè* are surnames), and not the words of God and the Holy Spirit (*v
  Boga*, *Svetega Duha* are *bogá*, *duhá*, not the names *Bógo*, *Dúh*:
  `COMMON_CAPITALIZED` in the generator).
- from Slovenski pravopis 2001, the norm: `tools/formant/slovenian_places.tsv`
  (1,003 settlements, municipalities, regions, rivers and mountains of the
  GeoNames list that SP has an entry for) and `slovenian_persons.tsv` (167
  surnames and given names of Slovenian citizens in Wikidata that Sloleks
  does not accent), with the genitive and gender of each entry, from which
  the generator declines every case (`place_forms()`: *Bôhinj -hínja* gives
  *Bohínja, Bohínju, Bohínjem*; *Trbôvlje -velj* gives *Trbôvelj,
  Trbôvljah*; *Lescè Lèsc* gives *v Lescáh*; *Nôvo mésto -ega -a*; *Kozár
  -ja*, *Jóže -ta* append; *Vás -í* gives *vasjó*, *Lókev -kve* *Lókvijo*,
  *Grád -ú* *grádu*; an indeclinable name, *Mêri --*, only itself; a
  genitive without an ending replaces the tail of the stem, *Ráteče -eč*
  *Ráteč*, or puts the ending's fleeting vowel into it, *Répnje -enj*
  *Répenj*, *Podbrézje -ij* *Podbrézij*; the adjective of a plural name
  declines as one, *Vélike Lášče -ih*: *Vélikim, Vélikimi*). SP
  replaces Sloleks where they differ (*Bôhinj*, not *Bohínj*; *Litíja*,
  *Sôlkan*, *Áfrika*), except where SP itself accents the word otherwise in
  another entry (*Cerkljè na Gorenjskem*, *Cérklje ob Krki*; the surname
  *Léskovec* and *Leskôvec pri Krškem*) or the spelling is a form of
  another name in Sloleks (*Koréna* of the surname *Korén*; *Zgórnja
  Kórena*). A form a common word has is the name only inside a clause (SP
  gives no frequencies). Of the 735 words of places SP and Sloleks both
  accent, they agree on 713. SP covers about a sixth of the 5,700
  settlement names; the rest are left to the lexicon and the rules.

**OptiLEX (December 2026).** The tester asked (`ISSUES.md` I-40) that what
the lexicon leaves out of Sloleks be looked at, and filled from OptiLEX
(Slovar izgovarjav OptiLEX: Jerneja Žganec Gros, Tanja Mirtič, Miroslav
Romih, Kozma Ahačič; ZRC SAZU, Inštitut za slovenski jezik Frana Ramovša,
Ljubljana 2022; DOI 10.3986/9789610506720; CC BY-SA 4.0): the 698,357
inflected forms of the headwords of SSKJ², each with its pronunciation in
MRPA (`"` before a stressed vowel, `:` after a long one, `E O` open, `e o`
close, `@` the schwa, `U` [u̯]). It is a PDF of 3,514 pages, three columns
a page; `tools/formant/slovenian_optilex.py extract` reads it with poppler's
`pdftotext -bbox` (every word with its place, so a column and a reading
wrapped to the next line are put back together) and checks what it read: the
preface's count of forms, the alphabetical order, a closed set of letters
and MRPA symbols, one or two stresses in every transcription, and the share
of forms also in Sloleks per band of 100 pages, where a page read wrong
would show as a dip.

`compare` set it against Sloleks, form by form, on the place of the stress
counted from the end of the word (OptiLEX writes an initial *v* before a
consonant as the vowel [u], Sloleks as [ʍ]) and, where the place agrees, the
quality and length of the stressed vowel:

- the 601,928 forms of Sloleks's hand-accented (MANUAL) entries: the same
  place in 97.95 % of them, 99.39 % by Gigafida frequency. Where the two
  disagree, OptiLEX is often the one that is wrong (*storíl*, *ugotovíl*
  against SSKJ²'s *stóril*; *ênkrat*; *želél*), and the hand-accented forms
  stay first;
- the 25,538 network-accented (AUTOMATIC) forms with no hand-accented
  spelling: the same place in 87.86 %, 93.14 % by frequency; 3,100 differ.

Of those 3,100, 120 were looked up on Fran, 40 from each band of frequency
(10 or more, 1 to 9, 0), with the rule set before: OptiLEX goes before the
network if Fran sides with it at least two to one. Fran sided with OptiLEX
105 times, with the network twice (*sosežig*, which SSKJ² accents twice,
*sòsežíg*), with both 10 times (variants: *grózdnat* and *grozdnàt*), and
had 3 words not at all (`tools/formant/slovenian_optilex_checks.tsv`). The
network's errors are systematic: an adjective's stress a syllable to the
right (*davíšnji* for *dávišnji*, *trapistóvski*), a verb's on the ending
(*dotiskáli* for *dotískali*), a negated participle without its *nè-*, and
one accent where SSKJ² has two (*prèdzímski*, *ávtoodpàd*). So the order is
MANUAL, OptiLEX, AUTOMATIC.

What OptiLEX is not taken for: it reduces an unstressed *e* to a schwa
where SSKJ² and the hand-accented forms keep [ɛ] (with the stress in the
same place: in *-em* 22,600 forms, *mórjəm*, *svétəm*; inside a word
10,187, *aristotelski*; in *-ev* 4,376; in *-en* 1,184), which is its
convention, not the norm the voices follow. `merge` therefore takes from
OptiLEX only the stress: the place, and the quality and length of the
stressed vowel; every other sound of a form, its schwas and its [w], stays
the one of Sloleks's transcription. It touches only the lemmas of
network-accented common words whose citation form and four of five forms
OptiLEX lists (4,709), and of those only the forms it lists; only lemmas
written small (Sloleks does not tag *RAM*, *Srečko* or *Rudo* as names):

- 84,703 rows where one of OptiLEX's readings stresses the vowel the network
  stresses keep their reading and are marked OPTILEX, which the generator
  takes like a hand-accented form, whatever the lemma's frequency (until
  then only network lemmas of frequency 100 or more);
- 31,744 rows where its readings stress one other vowel take that stress;
- 98 rows where they stress two other vowels (the readings of two words,
  which OptiLEX does not tell apart) and 1,014 whose transcription cannot be
  set against the spelling (*surferjev*, which OptiLEX writes the English
  way) stay as they were.

The tables grew by 16 KB (forms 95,128 → 96,218, stems 79,671 → 81,278).
All of SUK 1.1 through the last build and this one (616,395 tokens of the
sentences without numbers and symbols): the tokens that match a
hand-accented form of the same lemma and tag are stressed as it 408,826 and
408,827 times of 412,131 (99.20 %, `slovenian_suk.py score-all`), and 21
tokens move, every one to the reading of the dictionaries where Fran has the
word (*algébrski*, *nikógaršnji*, *razdolžújemo*, *preplášeno*,
*pojenjújejo*, *milosŕčju*, *prešprícali*, *évribor*, *ávtoodpádov*). The
first run had moved a 22nd, *mirovališče*: the new stem *mirovál\** of the
adjective *mirovalen* caught it and took the stress off *-íšče*;
`stress_derived_l_suffix()` (and `l_suffix()` of the generator, which
mirrors it) now gives the í of *-išče* after a stem that ends in its l as it
did after a stem before *-lišče* (*mirovalíšče*; *obratovalíšče* and
*poskuševalíšče* no longer need to be listed whole). The golden corpus:
Croatian, Serbian and Bosnian as before; in Slovenian 7 renderings of
Croatian sentences read in Slovenian (*gubitka*, *rekao*) reach new stems.

Two audits came with it, and neither changed the engine this round:

- **Homographs** (`slovenian_optilex.py homographs merged.tsv optilex.tsv
  report.tsv examples/slovenian_stress`): 4,393 spellings whose
  hand-accented or OptiLEX forms are stressed in more than one place, each
  form by its first accentuation and the place of its last accent (22,094
  more have two accentuations of one form, variants such as *sícer* and
  *sicèr*, which are not homographs). 2,053 of them are read by context
  already (`verb_noun.txt`, the imperative tables, or a word the rules
  name), and they carry 2.29 of the 2.57 million Gigafida occurrences of
  the readings other than a spelling's commonest. Of the 2,340 read one way
  only, the commonest are *model* (modél, módel), *zlato*, *zlata*, *sedel*
  (sedél of sedeti, sédel of sesti), *voda*/*vodá*, *nalog*, *pošten*,
  *sveta*, *domov*, *srca*; the first hundred went to the tester before any
  rule is written for them.
- **The sounds.** OptiLEX's schwa for an unstressed e is not taken (above).
  A final l or v as [u̯], set against the engine on every OptiLEX form in
  -l or -v that Sloleks counts: the only pattern above 0.1 % of the tokens
  is the genitive plural of a noun in -lo or -la (*del*, *vozil*,
  *zdravil*, *pravil*, *letal*: 4.8 % of the tokens in -l), [u̯] in OptiLEX
  and [l] in the engine and in Sloleks's transcription. Neither SSKJ² nor
  SP 2001 says how those forms are pronounced (their entries mark [u̯] only
  in the head word), so the rule of the plan, act where the dictionaries
  side with OptiLEX in 8 of 10 samples, keeps [l]; the question went to
  the tester. The rest is below 0.1 %: *tal*, *dol*, *bal*, *spol* (a noun
  and another word's [u̯] in one spelling) and the final v and l after u
  (*barv*, *zasul*), where OptiLEX writes the vowel [u].

To make the tables, `slovenian_optilex.py extract OptiLEX.pdf optilex.tsv`
and `merge optilex.tsv forms.tsv merged.tsv` between the `extract` of
Sloleks and `generate merged.tsv` (see "Checking" below); an empty
OptiLEX gives the extract of Sloleks byte for byte. The PDF is at the DOI
above (16.9 MB).

**Names in any letters (December 2026).** The tester found *Kristína*
(SP 2001 Kristína -e) right only with a capital: *kristina*, *KRISTINA*
and *videl sem kristino* were read on the first syllable, as the
lexicon's whole form *krístina*, the possessive "Krista's" (Sloleks
*Krístin*). The maintainer's rule of 8 December 2026, the same as for
Croatian, Serbian and Bosnian (`ISSUES.md` I-36, I-41): a word that is only
a name is the name in small letters and in capitals too, anywhere in the
clause; a name spelled like a common word keeps the common word in small
letters (*v murski soboti* sobóti, *pero*, *roman*, *vera*, *samo*). The
generated `tables/name_only.txt` (`is_name_only()` in `sl/readings.rs`)
holds the spellings of the two tables of names that are no common word:
no form of a lemma of Sloleks written small has the spelling with a form
frequency above 0, whatever the lemma's own frequency (a form of frequency
0 is no word in use: *péter* "fivefold" beside *Péter*; a lemma written
with a capital is a name's word, as the possessive *Krístin*), no form of OptiLEX (Slovar izgovarjav OptiLEX, ZRC
SAZU 2022, CC BY-SA 4.0: every form of the headwords of SSKJ²; the 641
spellings of the tables it lists, *triglav*, *zoran*, *afrika*, *ženeva*,
are kept in `tools/formant/slovenian_names_common.tsv`, which
`slovenian_optilex.py names-common` writes from the PDF, so the tables are
made without it), no whole form of `HAND_ENTRIES`, and not *cafe*, *des*,
*kat*, found below. 1,732 of the 2,471 spellings are only names. Such a
spelling takes the tables' reading in small letters and in capitals, at the
head of a clause too (where `NAMES_INSIDE` is otherwise not read: a common
word could be meant there, and here none can); a user's accent entry still
wins. Measured on SUK 1.1: every sentence with one of these spellings (817)
read as written, in small letters and in capitals through the last build and
this one, the words that moved listed with their tags. As written, 9
sentences moved, each at a proper noun written small; in small letters and
in capitals 291 each, each at a proper noun but *Novomeščanov*, the
possessive of a name, which now reads as written with its capital. The first
run had found *cafe* (rock cafe), the German *des* and *kat*, now left out.
The 1,072 spellings whose reading moves inside a clause in small letters were
read one by one: each is a name taking the reading of the tables
(*bohínju*, *Ambrúsa*, *Apolónija*, *Kristína*). The golden corpus has no such
word: all four languages render as before. Test:
`slovenian_names_in_any_letters_2026_12_09` in `sl/tests.rs`.

**The audit of the tables of names (2026-11-18).** The generated tables were
read against the entries of Slovenski pravopis 2001 they come from. Four
faults were found, each checked against the generator, the tables and Fran:

- **Genitives that were not words.** `place_genitive()` replaced the end of
  the nominative from the last occurrence of the ending's first letter. Where
  the nominative's own ending is that letter the ending was appended instead
  (*Ráteče -eč* gave *rátečeč*, *Hrpélje -élj* *hrpeljélj*, *Stóperce -erc*
  *stópercerc*), and where the ending opens with a fleeting vowel the
  nominative lacks there was no such letter at all (*Podbrézje -ij*
  *podbrézjeij*, *Répnje -enj* *répnjenj*, *Žáblje -elj* *žábljelj*): 15 of
  the 1,340 genitives, all of plural names whose genitive has no ending, all
  in `names.txt`. The split is now found from the stem, the nominative without
  its last vowel: the tail the ending repeats, or that tail with the vowel put
  in. Ten of the fifteen the lexicon and the rules of names read right by
  themselves; *Stóperc* (*stopérc* by the rule for *-rc*), *Šebrélj*
  (*šébrelj*), *Črnéč* (short before), *Répenj* and *Žábelj* are new in the
  table. The generator now stops when a genitive's consonants are not its
  nominative's, with at most the one of *-ja, -ta, -ih, -ega, -ev* after them,
  which would have caught every one of the fifteen.
- **The fleeting e of such a genitive is a schwa**, and the spelling does not
  show it (`bare_genitive_sounds()`). SP 2001 says so in the entry, in
  brackets that `slovenian_places.tsv` does not carry: *Répnje -enj [pə]*,
  *Vélike Žáblje -ih -elj [bə]*, *Kôtlje -telj [tə]*, *Pékre -ker [kə]*,
  *Móšnje -šenj [šə]*, *Déskle -kel [kə]*, *Trbôvlje -velj [və]*; it has no
  bracket where the vowel is an i (*Podbrézje -ij*, *Brézje -zij*). All 15
  forms with the schwa that are in the tables were read against SP's
  bracket. The hand-accented Sloleks has the same: *Trbôvelj*
  [təɾˈbɔːʋəlʲ], *Cérkelj* [ˈʦeːɾkəlʲ], *Dúpelj* [ˈduːpəlʲ], and the common
  *čéšenj* [ˈʧeːʃənʲ], *ôken*, *písem*. The names Sloleks lacks had the full e
  of SP's spelling: *Kôtelj, Péker, Móšenj, Dobrávelj, Névelj, Sávelj,
  Drávelj, Srómelj, Táter, Vátovelj, Hrastôvelj, Dobrôvelj, Déskel*, 13 forms.
  An *i* stays an i (*Gôrij*, as *ládij*), an accented vowel a full one
  (*Cerkèlj*). The *l* after that schwa stays [l], as in every genitive plural
  (Sloleks *ígel* [ˈiːɡəl], *škátel* [ˈʃkaːtəl]): *Déskel* had been read with
  [w], as a participle.
- **The adjective of a plural name** (*Vélike Lášče -ih*, *Béle Vôde*,
  *Slovénske Konjíce*, *Górnji Petróvci*: 23 words) had the noun's endings.
  Most of the wrong forms never reached a table, because the lexicon reads the
  stem alike; *vélikah, vélikam, vélikami, bélah, bélam, bélami* did. They are
  *-im, -imi* now (and *-e*, the masculine accusative).
- ***Veliko*.** The engine said *Velíka Británija* but *nad Véliko
  Británijo*. SP 2001 has **Vélika Británija -e -e**,
  as it has *Vélika planína*, *Vélika Pólana*, *Vélike Lášče*: the definite
  adjective *véliki -a -o* (SP: "véliki -a -o, v zvezi velika noč velíka"),
  where the plain adjective is *vêlik -íka -o*. So the table's *véliko* was
  SP's. What was wrong is that it stood there alone: the generator leaves a
  name's adjective to the lexicon where the spelling is mostly a frequent
  common adjective (*velika, velike, veliki*), and *veliko*, mostly the adverb,
  slipped past that test, so the engine said *Velíka Británija* and *nad
  Véliko Británijo*. The test is now made word by word, not spelling by
  spelling: where one form of the adjective that begins a name of several
  words is a frequent common adjective, all its forms are the lexicon's.
  **By the maintainer's decision of 2026-11-18 that is *velík-* in every case,
  which departs from SP 2001** and agrees with Sloleks's commoner form. A
  name of one word that an adjective is spelled like is not
  touched (*Kózje, Jezêrsko, Trnôvo*, whose adjectives are *kôzji, jézerski,
  tŕnov*: the first draft of the test had taken *Kózjemu, Jezêrskim, Trnôvim*
  with it). In SUK 1.1 sixteen tokens of *Veliko* move: 14 *Veliko Britanijo*
  from SP's reading to the lexicon's, and two that were wrong by every source,
  *pred Veliko nočjo* (SP *velíka nóč*) and *Veliko, če ne kar vse, je
  odvisno* (the quantifier, which the address rule had handed to the table of
  names). *Velika Britanija* (27), *Veliki Britaniji* (26), *Velike Britanije*
  (14) were *velík-* already.

Regenerated with the committed generator first, whose 14 tables came out
byte for byte as committed; with the changes only `names.txt` (1,982 → 1,966
entries: 21 out, 5 in, 12 with their schwa) and `names_inside.txt` (506 →
505: *véliko* out, *Móšenj* with its schwa) differ. Test: `src/common/languages/sl/tests.rs`
`slovenian_place_genitives_and_the_conjunction_in_2026_11_18`.

**That nothing else moved** was checked by reading through the build before
the change and the build after it, and reading every line that differs:

| Read through both builds | Lines | Differ |
|---|---|---|
| Every sentence of SUK 1.1 | 48,594 | 18: the two of the rule for *in*, 14 *Veliko Britanijo*, *pred Veliko nočjo* and *Veliko, če ne kar vse* |
| Every string of the tests, every example of this file, of `CLAUDE.md` and of the manual, every commit message and source comment of the Slovenian rounds, each also with a capital, inside *To je ...* and with a period | 116,545 | 24: *o specifikacijah in moči*, *po učinkovitosti in moči* (the rule's own examples) and a capitalized *Veliko* put inside a sentence |
| Every Slovenian text of the Android and Apple apps, the NVDA add-on, the Configurator, the installer and the emoji names, each also inside a sentence | 13,545 | 0 |
| The audio of the golden corpus, Zvonko in hr, sr, bs and sl, Josip in hr and sl (hashes of the old and the new library) | 38,078 | 0 |

No sentence a listener reported reads otherwise than before. The forms were
read again in the dictionaries: SP 2001 has each of the fifteen genitives as
the table now has it (*Ráteče -eč*, *Stóperce -erc*, *Hrpélje -élj*, *Senožéče
-éč*, *Črnéče -éč*, *Šebrélje -élj*, *Podbrézje -ij*, *Zgórnje Gôrje -ih -ij*,
*Répnje -enj [pə]*, *Vélike Žáblje -ih -elj [bə]*, *Kapéle -él*, *Pišéce -éc*,
*Koséze -éz*, *Gostéče -éč*, *Rádeče -eč*), *móč -í ž môči -- môči -jó* and
*rást -í ž -i -- -i -jó* (the dative and the locative on the stem), SSKJ² *zvér
-í ž, daj., mest. ed. zvéri*, *lèt léta m* and *letéti -ím*; every word of
the new test rows is the hand-accented form of Sloleks or, where Sloleks only
guesses (*Stóperc, Šebrélj, Kôtelj*), SP's.

**A stem inside a clause.** A capitalized word inside a clause takes a
stem of the lexicon only with an ending of the declension or of a
possessive adjective, also after one consonant (*Koróšca* of *koróš\**,
*Cánkarjev*, *Jóžetov*: `declension_ending()`), not with another word's
beginning: *Ferdolenc* was *férd\** of *Ferdo* + *olenc*, and is now read
by the rules of names.

**The rules of names** (`default_stress()`, for a capitalized word the
lexicon does not know): the patterns of the 5,000 hand-accented one-word
names of Sloleks that the rules of common words miss, each kept only where
it beats them on those names; together they raise the rules alone from
74 to 80 % on them.

| Pattern | Stress | Right by the pattern / by the common rules |
|---|---|---|
| *-ič* of 3+ syllables, after a consonant *-čič* | second-last (*Zupánčič, Miklávčič*) | 117 / 64 (with the next row) |
| other *-ič*, *-ić* of 3+ syllables | third-last (*Gólobič, Tómažič, Kóstelić*) | 76 / 67 for *-ić* |
| *-nc, -vc, -jc, -lc, -rc, -mc* | last (*Dolénc, Debévc, Dobrájc*) | 39 / 13 |
| *-ovec, -evec*; the oblique *-ovca, -evcu* ... | before it (*Ájdovec, Búkovec, Gábrovca*) | 34 / 6; 226 / 100 |
| *-mir, -bor, -slav, -dar, -gor* after a vowel, 3+ syllables | first (*Bógomir, Dálibor*) | 23 / 1 |
| *-in* | its *i* (*Albín, Avguštín, Martína*) | 56 / 21 |
| *-ak* of 3+ syllables | its *a* (*Cerkvenják*) | 18 / 0 |
| *-ij*; *-ija* inside a clause | before it (*Júrij, Albánija, Ávstrija*) | 18 / 3; 85 / 30 |
| *-aj, -ej, -oj, -uj*, not *-iraj, -irajo* | that vowel (*Andréj, Jernéj, Cigój*) | 29 / 14 |
| *-iraj, -irajo* | the *í* of the verb in *-írati*, as a button writes it (*Minimíraj, Kopíraj*; 2026-11-18) | |
| *-al, -il, -ul* of two syllables | that vowel (*Kanál, Ciríl, Abdúl*) | 19 / 3 |
| *-iel, -ael* | first (*Gábriel, Ízrael*) | 6 / 0 |

A feminine in *-ija* follows its rule only inside a clause: at the head the
word may be a common noun the lexicon lacks, stressed on the *i*
(*biologíja*). Patterns that did worse than the common rules were left out:
*-šek* and *-ček* on the third-last syllable (14 against 47), a final *-e*
(58 against 88), *-ovnik* before the suffix, *-an*, *-el*, *-ol* and *-r* at
the end.

**What the sources gave.** On the forms of the hand-accented names of
Sloleks, written with a capital inside a sentence, the engine had 94.2 %
of the 40,000 forms (98.7 % weighted by frequency) right before these
changes and has 97.3 % (99.9 %) now, with SP overriding Sloleks where they
differ; what is left are the names the tables leave to the common word on
purpose (adjectives, the words of God, names a hundred times rarer than the
common word: *Meja*, *Nikoli*) and rare forms of zero frequency. GaMS was
asked about sixteen names with a dictionary answer, each in a sentence, in
the setup described under Checking: it got four (*Jeseníce, Kováčič,
Áfrika, Domžále*) and wrote *Turkóvić*, *Bohínj*, *Lítija*, *Sobóto*,
*Trbovljé*, *Zúpančič* and unaccented *Petrović*, *Stojanović*, *Golobič*.

The generator also lost forms it should have kept, and these were fixed
at the same time: a form whose automatic transcription could not be
aligned with the spelling was dropped although its accent was
hand-corrected (*Afgánistan*, transcribed [aʋɡ...]: such a form now takes
its notation from the accent alone, without the schwa and [w] only the
transcription shows, but a transcription that agrees still chooses between
two accentuations: *dèžju*, not *dežjù*); a form with two accents was
dropped whenever the transcription marked the other one as its stress
(*Bánjalúka*, *Ístrabénz*, *géofízičen*; either now agrees); and the
spellings with ć and đ were not letters of the notation at all (*Pétrović*,
*Kóstelić*, *Dónčić* of Sloleks are now in the table). Two older faults
showed up on the way: the test for comparatives and superlatives, which
are kept out of an adjective's stem, read the second letter of the JOS tag
(the type) instead of the third (the degree), so it caught the possessive
adjectives and let *nàjpopôlnejši* break the stem of *popôln*; and the
generator's check of every form did not know that a stem before *-lc*,
*-lk*, *-ln*, *-ls*, *-lt* is stressed on its last vowel
(`stress_derived_l_suffix()`), so *popôlnoma* read through the stem *popô\**
came out *popólnoma* unnoticed (`l_suffix()` of the generator now mirrors it). On the
corpus below the stressed syllable stays at 99.40 % and the quality and
length at 99.84 %; the table has 96,000 forms and 80,000 stems (81,000
since OptiLEX, December 2026).

**Surnames in -e** (a listener's report of 2026-11-02: *Jani Perše, Drago
Lekše, Vesna Smode*, "all surnames in -e are stressed on the last, open e"):
the hand-accented names of Sloleks agree: of its 182 nouns in *-e* with a
proper name's tag, 85 are final and nearly all surnames (*Peršè, Lekšè,
Peterlè, Šukljè, Bolè, Starè, Zorè, Nosè*), while the 97 others are places and
given names (*Cêlje, Velênje, Jóže, Tóne*) with a few surnames (*Lapájne,
Bárle*). A word the lexicon does not know read so generally would be wrong,
though: of the 1,030 capitalized words in *-e* of SUK 1.1 that it does not
know, most are foreign names (*Melbourne, Google, Hesse*) or oblique cases
(*Španije*). So `surname_reading()` applies only after a given name
(`tools/formant/slovenian_given_names.tsv`, Wikidata, CC0, without foreign
names and those spelled like common words), where the word is a surname whatever
common word it is spelled like (*Janez Stare* is *Starè*, not the adjective's
*stáre*): a consonant and *-e*, two or more syllables, nothing foreign in the
spelling (no q, w, x, y, doubled letters, vowel pairs but *au*, ch, sh, ck ...),
not one of the hand-accented exceptions, not in the tables of names, which win.
The list leaves out names in *-a* with less than half the bearers of the man's
name whose genitive they are spelled like (*Miroslava Krleže*, *Bojana Korsike*,
*Metoda Dragonje* are genitives), so *Marija Smode* and *Tjaša Mrgole* are
surnames, while *Bojana Smode* and *Petra Smode* are not recognized. In SUK 1.1 the rule changes 40-odd readings,
nearly all Slovenian surnames (*Peterlè, Povšè, Lovšè, Šukljè, Rodè*). Titles were
tried and dropped: all six cases in SUK 1.1 were wrong (*gospa Stone*, *profesor
Stare zaveze*, *gospe Urške*). Alone, *Smode* keeps the second-last syllable.
Foreign surnames after a given name Slovenian speakers also have can still be
misread (*David Trimble*).

**An address** (the listener's second report, 2026-11-03: *Pero, pridi sem!*,
*Pero, kje si?*, *Peter, ki ga vsi kličejo Pero, bo tudi prišel* are the name
*Péro*, first syllable; *Lahek si kot pero* the pen *peró*). The name is in
Sloleks only with the network's accent (*Pêro*, 690 times), which never enters
the tables, and SP 2001 has no entry for it, so it is a row of
`slovenian_persons.tsv` with Sloleks's accent and the listener's syllable, and
lands in `NAMES_INSIDE` because the pen holds the spelling: inside a
clause the name (*kličejo Pero*, *Dragi Pero*), at the head the pen (*Pero je
na mizi*). The address is the head of its own clause, so
`Engine::segment()` marks it (`VOCATIVE_MARK`): a clause of one
capitalized word (`is_address()` in `sl/marks.rs`) before a comma or after one
(*Pero, pridi sem.*, *Hvala, Pero.*, *Veseli se, Pero!*) is read by the tables
as inside a clause, and so is a given name (`GIVEN_NAMES`,
`is_given_name()` in `sl/readings.rs`) at the head of a clause followed by another
capitalized word, its surname (*Pero Novak je prišel*, *Roman Jančič*, *Vera
Šolinc*; the maintainer's note of 2026-11-03), except *samo*, which is "only"
there (*Samo Janez je prišel*). Any capitalized head word before a capital
was tried first and changed 180 words of SUK, among them *Pripravil Janez*,
*Torej Janez* and *Financial Times*; with the given names it changes 10, all
names. The first version asked for an exclamation
or a question mark at the end of the sentence; the listener answered that
*Pero, pridi sem.* must be the name too, so any such clause is. SUK 1.1 has no vocative; of its
341 sentences that open with a capitalized common noun and a comma, three are
spellings of the inside table and now read as names (*Vid, sluh, vonj*;
*Izidi, moški*; *Gorenje, ki je*), the price of his rule.

**Hrvoje and Katić** (the maintainer's request of 2026-12-02): the Croatian
given name *Hrvoje* is stressed on its first syllable, the syllabic r (*Hŕvoje*),
always ("Hrvoje is always stressed at first syllable", the answer to whether
*Hrvoja* or *Hrvojeta*: both are read so), and the surname *Katić* on its first
with a long a (*Kátić*), in every form; the
other three languages had them so already (*Hȑvoje*, *Kátić* of `persons.tsv`).
Neither is in Sloleks or in the tables of names, so the rules of names read them:
*Hrvoje* as an oblique case of a name in *-oj* (*Hrvóje*, as *Cigója*), *Katić* on
its last syllable. They are whole forms of `HAND_ENTRIES` (`sl/lexicon.rs`), the
Slovenian declension of a masculine name with *Hrvojeta* (as *Jožeta*) and the
possessive adjectives (*Hrvojev*, *Hrvojetov*), with the stem *hŕvoj\** for any
other form, and *hrvoje* is among the names in *-e* that
`surname_reading()` leaves alone after another given name. The maintainer's word is
the source; no dictionary was asked. Test: `src/common/languages/sl/tests.rs`
`hrvoje_and_katic_on_the_first_syllable_2026_12_02`.

### Numbers, dates, symbols

The number converter has a Slovenian dialect (Pravopis § 11 and § 536):
*nič, ena, dve, tri, štiri ...* for the numbers themselves, *enaindvajset* and
*štiriinštirideset* written as one word
and read as three, *ena in dvajset*, with an accent on the ones and on the
tens and the *in* a clitic between them, without a pause (SP 2001:
*ênaindvájset*, *pétindvájset*; `split_compound_numeral()` of `sl/readings.rs`, called from
`process()` in `sl/frontend.rs`; read as one word with one accent, as until
2026-10-29, the ones were swallowed and *25* was heard as *dvajset* with a
mumble before it), *dvesto*, the invariable *tisoč* (*dva tisoč*, *tristo
en tisoč*), the dual
and plural of the scale words (*en milijon, dva milijona, trije milijoni,
štirje milijoni, pet milijonov, enaindvajset milijonov; ena milijarda, dve
milijardi, tri milijarde, pet milijard*), a decimal comma as *cela* agreeing
with the whole part (*tri cele štirinajst, ena cela pet, nič celih pet*: SSKJ),
a period between groups of three digits as the thousands separator (*132.457*
is *sto dvaintrideset tisoč štiristo sedeminpetdeset*: § 253; *3.14* stays
*tri pika štirinajst*), and a numeric date in the genitive (*7. 10. 2026* is
*sedmega desetega dva tisoč šestindvajset*, *7. oktobra* *sedmega oktobra*;
Jezikovna svetovalnica), except where the sentence names the day, which is
the nominative: *Danes je 16. 4. 2026* is *danes je šestnajsti četrti dva tisoč
šestindvajset* (a listener's report of 2026-11-17, who added that *Danes smo
16. 4. 2026* is right in the genitive). As in the other three languages only
after the words that name a day and the verb "is" (`names_the_day()` in
`sl/numerals.rs`: *danes, jutri, včeraj, pojutrišnjem, predvčerajšnjim, datum,
to, dan* before *je* or *bo*, and *je bil*), with a year or without, written
together or apart; *Rodil se je 16. 4.* says when and stays the genitive, and
the year is the same cardinal either way.
The numbers 1 to 4 agree with what they count, in gender, number and case
(`agree()` in `src/common/languages/sl/numerals.rs`). A listener's report of November 2026:
a 2 was always *dve* (*2 koša*, *2 načina*, the operator *T2*), and asked about
the rest he answered *en koš*, *trije koši*, *z dvema žličkama*. There is no
parser at this point of the pipeline, so the ending of the next word and the
preposition before the number decide, and a word that could be something else
leaves the plain form *ena, dve, tri, štiri*.

The first version of this made the plain 2 *dva*, which went beyond what he had
asked, and his next report was that a 2 written apart, with nothing before or after
it, must be *dve*. The sources agree: SP § 11 names the numbers *ena, dve, tri*, SSKJ²
has *ena in ena je dve*, and the Jezikovna svetovalnica ("Uporaba 'dva' in 'dve'",
in the collection of 2014, pp. 91-96) concludes that for the name of the number,
phone numbers included, the normative form is *dve*, while usage has both and *dva*
is fixed only in *dva tisoč*, *dvaintrideset*, *dvakrat*, *dvajset*.

- **Nothing is counted:** the plain form, *dve* for the 2 by itself: alone, in a
  list, one by one, with signs and function words (*2*, *1, 2, 3*, *0 1 2 3*, *2 plus
  2*, *2 je sodo*, a typed digit), after the verbs of choosing a number (*pritisni 2*)
  and after a feminine or a neuter noun (*stran 2, slika 2, točka 2, poglavje 2*).
  *dva* stays in a longer number (*sto dva, dva tisoč dva*) and in a name or after a
  masculine noun: glued to letters or after a hyphen or a slash (*T2, T-2, PS/2, A-2
  liga, 2kg, 2-krat*), after a capitalized word (*Pentium 2, Voyager 2*), after a word
  in a consonant (*člen 2, korak 2, monitor 2*), before a capital or a unit's sign
  (*2 Slovenca, 2 %*). The same places give *ena, tri, štiri* for the others. It stays *dve* for the hour and the minutes
  (*Ura je 2*, *2:30*, *12:02*; SSKJ² *ura je dve*) and in a decimal (*dve celi
  pet, tri cele dve*).
- **Cases, from the ending:** *-ama, -oma, -ema* the dual's instrumental and
  dative (*z dvema žličkama*); *-ami, -imi* the plural's (*s tremi žlicami*);
  *-ah, -eh, -ih, -ov, -ev* the locative and the genitive (*v dveh urah, v treh
  dneh, dveh mesecev*).
- **Cases, from the preposition:** a word with no ending after one with the
  genitive (*do treh let, od dveh ur*); *-i* after *z, s, pred, med* (*pred
  dvema leti, s tremi otroki*); *-am, -em* after *k, h, proti* (*k trem
  osebam*). For 1: *enega, ene* with the genitive (*do enega leta, od ene ure*),
  *enem, eni* with the locative (*v enem dnevu, v eni uri*), *enim* with the
  instrumental (*pred enim letom*), *enemu, eni* with the dative.
- **Otherwise the nominative and the accusative.** 1: *-a* *ena*; *-o, -e* *eno*
  (not *en evro, en avto*); a consonant or *-i* *en* (*en koš, en glavni
  element*), but *ena* for the feminine i-stems, about 100 of them from Sloleks
  and every *-ost, -tev* (*ena stvar, ena možnost, ena odločitev*). 2: *-i, -e*
  *dve* (*dve uri, dve veliki hiši*), else *dva*, also for *dni* and other
  masculines (*dva dni*). 3, 4: *-i* and masculines in *-je* *trije, štirje*
  (*trije koši, trije veliki koši, trije ljudje*), but *tri, štiri* for the same
  i-stems and *dni* (*tri stvari, tri dni*), and for any other ending (*tri
  koše, tri hiše, tri mesta*).
- **Inside larger numbers** the same (*sto en koš, sto dve leti, sto trije
  koši, tisoč dve knjigi*), not in the compounds, which do not change
  (*dvaindvajset*). Units are not expanded but agree with their noun's gender,
  the capitals of *MB, GB, kW* included: *en kg, en km, en MB, ena min, dve
  min, en tisoč, dva tisoč* (`MASCULINE_UNITS`, `FEMININE_UNITS` in `sl/numerals.rs`: minuta,
  ura, sekunda, tona are feminine, the rest masculine; SSKJ²).

**The numerals' grammar (the maintainer's request of 2026-11-03: "correct the
numerals to match the spelling and grammar").** A survey of about 400 inputs
found the bare numbers right and the following wrong; all of it is gated to
Slovenian (`number_at()` in `src/common/languages/sl/numerals.rs`, the hook the
shared loop of `NumberReader` calls first through the `Grammar` trait, and the
Slovenian `agree()` and `ordinal_before()` the shared code calls for a number
and for a silent period), and the Croatian, Serbian and Bosnian audio is
byte for byte what it was.

- **Ordinals before a noun** (`ordinal_before()`, `ordinal()`,
  `ordinal_ending()` in `sl/numerals.rs`): *1. mesto* was *ena mesto*. A number of up to four
  digits with a period before a lowercase word is now the ordinal in the
  gender, number and case the noun's ending and the preposition show, the way
  the agreement of 1 to 4 reads them: *prvo mesto, drugo mesto, tretje mesto,
  na prvem mestu, v drugem nadstropju, v enaindvajsetem stoletju, tretji člen,
  prva stran, prvi razred, sedmi oktober, sedmega oktobra, enaindvajseto
  stoletje, v devetdesetih letih, osemdeseta leta, stota obletnica, do tretjega
  razreda, k prvemu členu, pred prvim letom, ob peti uri, druga svetovna vojna,
  začetek druge svetovne vojne, odstavka tretjega člena* (after a word that is
  not a preposition, a copula, a conjunction or a particle the phrase in *-a*
  is a genitive attribute; at the head or after *je, so, in, pa* the feminine
  nominative, *prva nagrada, To je druga liga*), *konec osemdesetih let*. The
  stems are the dictionaries' (SP 2001 *pŕvi -a -o, drúgi, trétji -a -e,
  četŕti, pêti, šêsti, sêdmi* "~ september ‹7.›", *ôsmi, devêti, desêti,
  enájsti, dvájseti, ênaindvájseti, stôti* "~a obletnica ‹100.›", *tisóči -a
  -e, milijónti*), only the last word of a longer number changes (*sto prvi,
  tisoč devetsto enaindevetdeseti, dva tisoči*), the soft stems take *-e* in
  the neuter (*tretje mesto, tisoče*), and a compound keeps its two accents
  (*ena in dvajseto*). Nothing counted keeps the cardinal (*2. je*, *2.
  deluje*, *1.* alone, *stran 2.*). The Sloleks table has every form with its
  accent (*pŕvi, trétjem, stôti, ênaindvájsetega*). Since the listener's
  answers of the same day: before a noun in *-o* the ordinal is the feminine
  accusative or instrumental (*za 3. nagrado* *za tretjo nagrado*, *s 3.
  nagrado*, *3. svetovno vojno*, *3. zlato medaljo*) unless the noun is in
  the generated table of neuter nouns in *-o* (`NEUTER_O` in `sl/nouns.rs`, `tables/neuter_o.txt`, 1,843
  nominative and accusative singulars of Sloleks, `noun_gender_tables()` in
  the generator; *3. mesto* *tretje mesto*, *3. veliko mesto*), the word after
  an adjective in *-o* deciding, also a neuter noun in *-je, -šče* (*tretje
  politično zatočišče*); only *tretji* shows the difference, and the feminine
  *-o* is 3.6 times the commoner in Gigafida, so it is the default
  (`is_neuter_o()`, the ending `"O"` of `ordinal()`). Before a word
  in *-a* that is a masculine noun's genitive or animate accusative
  (`NOUN_A`, below) the ordinal is *-ega* wherever it stands (*videl
  sem 3. otroka* *tretjega otroka*), before a masculine nominative in *-a*
  *-i* (*prvi kolega*); *leta* is left to the old rule because it is the
  decades' plural too (*80. leta* *osemdeseta leta*), except after a year,
  where it is the genitive of time (*1958. leta debitiral* *tisoč devetsto
  oseminpetdesetega leta*). A date without a year
  (*7. 10.*, *7.10.*) is *sedmega desetega* (`short_date` in the hook; not
  before a year, not in an enumeration *1. 2. in 3. mesto*, not after another
  *N.*), and the final period stays a clause end unless a lowercase word
  follows. After *danes je* and the like it is the nominative, *šestnajsti
  četrti* (see above).
  Since 2026-12-29 (I-278) the ordinal knows more nouns by their gender: the
  nominatives that end like another case (*prvi naslov, prvi uspeh, prvi dom,
  prvi sistem*), the feminines without an ending in the accusative (*za prvo
  odločitev, na tretjo stran, izberite drugo možnost*), the feminine
  nominative behind a verb (*končuje se prva faza*), the plurals in *-je*
  (*prvi ljudje*), and the locative and instrumental before an adjective (*v
  prvem letošnjem četrtletju, z nekdanjim prvim možem*). The lists are the
  nouns of SUK 1.1 (hdl 11356/1959), whose 680 ordinals written in words are
  the measure: 608 are read as they are written there, 563 before.
- **5 and above in the oblique cases** (`agree()`, the `is_five_plus()`
  branch): *v petih urah, s petimi prsti, pred petimi leti, pred
  enaindvajsetimi leti, po petih letih, v dvanajstih urah, k petim osebam, do
  petih let, od petih ur, pri dvajsetih stopinjah, sedmih, osmimi* (SP 2001
  *pét pêtih* "v petih urah; priti s petimi sošolci"). Only a preposition or
  an ending no other case has (*-ah, -eh, -ami, -imi*) says the case: in the
  nominative and the accusative the noun phrase is in the genitive plural
  anyway (*pet novih hiš*), so *-ih* and *-ov* say nothing there. *sto* and
  *tisoč* stay (*v sto letih*; SP *stó stôtih tudi neskl.*, *tísoč -- tudi
  -ih*), and so do the milijon words and a unit's abbreviation (*v 5 min*).
  *starosti* governs the genitive like a preposition (*otroci starosti 2 do 3
  let* *dveh do treh let*, *v starosti 68 let* *oseminšestdesetih*).
  Since 2026-12-29 (I-280) the preposition reaches over an adjective before the
  number (*v zadnjih petih letih, pred zadnjimi tremi leti, s prejšnjih
  štirideset na dvajset*), *dni* is a genitive (*do treh dni*), and so is a
  plural that no other case is spelled like (*brisanje treh datotek*). Of the
  1,478 cardinals that SUK 1.1 has in words 1,263 are read as they are written
  there, 1,191 before. *Z dobrih 5 milijard* is now *petih*, where the corpus
  has *pet*; both are said.
- **1 before a word in *-a*** (`agree()`, the listener's *videl sem 1
  otroka*): *ena* is the feminine nominative (*ena miza*), but before a
  masculine noun's animate accusative or a masculine or neuter noun's genitive
  singular it is *enega* (*videl sem enega otroka*, *imam enega brata*,
  *poznam enega človeka*), and before a masculine nominative in *-a* *en*
  (*en kolega*, *en ha*). The words come from the generated `NOUN_A`
  (4,855: the animate accusatives of form frequency 10 or more, the genitives
  of 1,000 or more, the masculine nominatives of 10 or more, never a spelling
  that is also a noun's nominative singular or a feminine adjective's, so
  *fanta, gospoda, mlada, sveta* are left out; `noun_gender_tables()`), and
  only the number 1 alone looks it up: a year before a verb in *-a* (*2001
  pooblastila*) is not counting.
- **The nouns of the unit signs** (`UNITS`, `count()` in `sl/numerals.rs`): *%, €, $,
  °, °C, °F* were one fixed genitive plural (*ena evrov*). The converter now
  writes the noun in the form the number asks for and the number agreeing
  with it: *en odstotek, dva odstotka, trije odstotki, štirje evri, pet
  odstotkov, enaindvajset odstotkov, sto en evro, ena stopinja, dve stopinji,
  tri stopinje, pet stopinj Celzija, nič odstotkov*, after a decimal the
  genitive singular (*ena cela pet odstotka, dve celi petdeset evra, nič celih
  devet odstotka*), and *tri evre, štiri odstotke* where the number is an
  object (after *za, na, po, stane, znaša*, after a participle, also across an
  auxiliary: *plačal sem 4 €*; `is_accusative_context()`); *°C* is *stopinj
  Celzija* (SP 2001 *odstótek -tka m* "pet ~ov ‹5 %›", *évro -a m*, *dólar -ja
  m*, *stopínja -e ž* "pet stopinj Celzija ‹5 °C›", *Célzij -a* "37 stopinj
  ~a"; Pravopis 8.0 § 35). The front end's `SYMBOLS` names a sign that stands
  without a number. Since the listener's answers of the same day the noun
  and the number also take the case of the preposition before them
  (`unit_case()`, the `Case` of `count()`, the oblique forms in
  `UNITS`): the genitive after *od, do, brez, okoli ...* (*do enega
  odstotka, do dveh, treh, štirih, petih, enaindvajsetih odstotkov, do sto
  odstotkov, do sto enega odstotka*), the dative after *k, h, proti* (*k enemu
  evru, k dvema evroma, k trem, petim evrom*), the locative after *pri, ob, o,
  v* (*pri eni stopinji, pri dveh, dvajsetih stopinjah Celzija, v tridesetih
  odstotkih primerov, pri sto odstotkih*), the instrumental after *z, s, pred,
  med, nad, pod* (*z enim evrom, z dvema evroma, s tremi, petimi evri, nad
  petimi odstotki*), *za, na, po* and the verbs of an object the accusative as
  before, now for the feminine too (*za eno stopinjo Celzija*); *nič* keeps
  the genitive plural in every case (SP 2001 *nìč* "pri nič stopinj Celzija se
  led taja"). A decimal stays as it was (*do 2,5 %* *do dve celi pet
  odstotka*), and a unit's abbreviation too (*v 5 min*), but for 1 and 2 since
  2026-12-26 (*od 1 min* *od ene min*, *z 2 GB* *z dvema GB*).
- **A minus** glued to the number, after a space, a bracket or at the start
  (hyphen-minus, U+2212, the en dash): *minus pet, minus pet stopinj Celzija,
  od minus tri do ena* (Pravopis 8.0 § 26 "–10 °C"; SP 2001 *mínus*
  "temperatura ~ deset stopinj Celzija"); *T-2, A-2* and *5-3* keep their
  hyphen.
- **Thousands with spaces** (of any kind: "The spaces beside a number"
  below): *1 000* is *tisoč*, *1 000 000* *milijon*, *2 000 ljudi* *dva
  tisoč ljudi*, *1 000 €* *tisoč evrov*, when the first group has one to
  three digits without a leading zero and every other one exactly three, not
  after a digit, a plus, a bracket or a slash (*+386 41 123 456*, *(031) 731
  940*), not after *telefon, številka* and the like, and not after a name
  inside a sentence (*Pentium 2 266 MHz*). A telephone number written as *75
  458* still reads as one number.
- **Ranges**: *do* between the two numbers, both read alike: *1991–2000*
  and *1991-2000* (*tisoč devetsto enaindevetdeset do dva tisoč*), *2–3 dni*,
  *pred 2–3 leti* (*pred dvema do tremi leti*), *10–15 %* (*deset do petnajst
  odstotkov*), *15.–20. 3.* and *15. do 20. marca* (*petnajstega do dvajsetega
  tretjega / marca*), *3.–4. mesto* (*tretje do četrto mesto*), *v 7. in 8.
  razredu* (*v sedmem in osmem razredu*), *8.30–16.00* and *8:30–16:00*. A
  hyphen joins a range only between numbers of up to two digits or two years,
  with the right one larger (*716-844* is a telephone number, *5-3* a
  subtraction), and since 2026-12-26 between two of three digits before a unit or
  a counted noun (*200-250 ml*), the en dash always but for a result (*Zmagali so
  3–1* *tri ena*). Since the listener's answers of the same
  day a range written with words is one too, *do* between any two numbers
  and *in* after *med*, so that both numbers take the case of the preposition
  before the first: *od 5 do 10 %* *od petih do desetih odstotkov*, *od 1 do 2
  %* *od enega do dveh odstotkov*, *med 5 in 10 °C* *med petimi in desetimi
  stopinjami Celzija*, *od 2 do 3 ur* *od dveh do treh ur*, *od 5 do 10 let*,
  *od 1 do 5 ur* *od ene do petih ur*, *starosti 2 do 3 let* *dveh do treh*;
  the second number agrees with the noun and the first takes the second's
  case (`range_left()`), or the plain form when the second is in
  the nominative or the accusative, since the noun's ending then belongs to
  the second number (*2 do 3 ure* *dve do tri ure*, *1 do 2 litra* *ena do
  dva litra*, *ocene od 1 do 5* *od ena do pet*, *med 4 in 8 milijonov*
  *štiri in osem*, *za 2 do 5 kilogramov* *dva do pet*: *en, dva* before a
  masculine genitive plural in *-ov, -ev* or a masculine unit, else the
  names). In the corpus the old reading had cased the second number by its
  own *do* (*deset do petnajstih minut*); it is now *deset do petnajst minut*.
  A year before a date is no range (*od 2006 do 1. aprila 2007*).
- **Multiplicatives and compounds with a hyphen**, one word so the lexicon's
  accent applies: *2-krat* and *2x* *dvakrat*, *1-krat* *enkrat*, *21-krat*
  *enaindvajsetkrat*, *2-letni* *dvoletni*, *3-letna* *triletna*,
  *10-letnica* *desetletnica*, *20-letnik* *dvajsetletnik*, *57-letni*
  *sedeminpetdesetletni*, *5-dnevni* *petdnevni*, *1-sobno* *enosobno*,
  *2-sobno* *dvosobno*, *100-letnica* *stoletnica* (SP 2001 *ênkrat kratn.
  prisl.*, *dvákrat*, *dvóléten*, *desétlétnica*); the word after the hyphen
  must be lowercase and at least four letters (*3-D* stays).
- **Clock times**: the hour after *ob* in the locative plural when nothing
  counted follows, *ob 5, ob 5h, ob 8 h, ob 5.00, ob 17:00, ob 13* (*ob petih,
  ob osmih, ob sedemnajstih, ob trinajstih*; SP 2001 *pét* "priti ob petih |ob
  5. uri; ob 5h; ob 5.00; ob 17h; ob 17.00|", SSKJ² "vstajati ob petih"), while
  *ob 5 urah* is *ob petih urah* by the agreement and *ob 5. uri* *ob peti uri*
  by the ordinal; a time written with a period (SP: *ob 8.30*) in the context
  of a time, after *ob, od, do, med, okoli, okrog*, after *ura je*, before *h,
  ure, uri, ur, zjutraj, zvečer, dopoldne, popoldne* or in a range of times
  (*ob osmih trideset* since the listener's answers of 2026-11-24, below;
  *od osem trideset do šestnajst nič nič*), so that *3.14*
  and *3.2* stay what they were and *7.10.* with a possible month inside is
  the date; *24:00* (*štiriindvajset nič nič*). *Ura je 5* stays *ura je pet*.
- **A clock time before *ura*** (a listener's report of 2026-11-24: *Sestanek
  bo ob 10:00 uri* had *ob desetih uri*; "for every whole hour the H has to
  go, but without *uri* after it the H can stay"): a whole hour followed by
  a form of *ura* is the feminine ordinal in that form's case, the *ura*
  read as written (`hour_before_ura()` in `sl/numerals.rs`): *ob 10:00 uri,
  ob 10.00 uri* *ob deseti uri*, *ob 1:00 uri* *ob prvi uri*, *ob 24:00 uri*
  *ob štiriindvajseti uri*, *do 17:00 ure* *do sedemnajste ure*, *pred 10:00
  uro* *pred deseto uro*, *po 10:00 uri*, *okoli 10.00 ure*; two whole hours
  joined by a dash, *do, in, ali, oziroma, ter* before *ura* both (*od 8:00
  do 16:00 ure* *od osme do šestnajste ure*, *8:00–16:00 ure*, *ob 10:00 in
  11:00 uri* *ob deseti in enajsti uri*, *med 8:00 in 10:00 uro* *med osmo in
  deseto uro*); a bare hour after *ob* before *uri, minuti, sekundi* too
  (*ob 10 uri* *ob deseti uri*, *ob 10 minuti* *ob deseti minuti*: a
  singular locative after *ob* follows no cardinal, which would be *ob petih
  urah*; *v 1 uri* stays *v eni uri*, *za 3 ure* *za tri ure*). A time with
  minutes before *ura* is the ordinal, the *ura* and the minutes in the
  nominative (*ob 10:30 uri* *ob deseti uri in trideset minut*, *ob 11:02
  uri* *ob enajsti uri in dve minuti*, *ob 10:01 uri* *in ena minuta*, *ob
  10:21 uri* *in enaindvajset minut*, *za 23.35 uro* *za triindvajseto uro
  in petintrideset minut*; *ura* and *uro* joined *ure, uri* as words that
  make a time of *h.mm*). A colon time with a leading zero, as digital
  clocks write it, is read as without the zero (*ob 08:00 uri* *ob osmi
  uri*; *ob 08:00* *ob osmih*, until then *ob osem nič nič*; *08:30–16:00*
  had lost its *do*). Without *ura* nothing else changed: *ob 11:00* *ob
  enajstih*, *ob 8.30* *ob osem trideset*, *do 17:00* *do sedemnajst nič
  nič* (the last two were questions to the listener, answered in the next
  item). Sources: SSKJ² *úra*
  "sonce vzide ob peti uri [5. uri] in dvajset minut; začetek predstave ob
  dvajseti uri [20. uri] 20 h; vstajati pred šesto (uro); med tretjo in
  četrto (uro)", *desêti* "ob deseti (uri) 10 h"; SP 2001 *úra* "začetek
  predstave ob dvajseti ~i in dvajset minut ‹20.20›", *sedemnájsti* "oditi ob
  ~i uri |ob 17. uri; ob 17 h; ob 17.00|", *devetnájsti* "priti do ~e ure |do
  19. ure; do 19 h; do 19.00|"; the Jezikovna svetovalnica: "Pomen
  nadpisanega simbola h" (Dobrovoljc 2021: *Dobiva se ob osmi uri – ob 8.
  uri*), "Ujemanje: ure in minute v priredno zloženi besedni zvezi"
  (Černivec, Vranjek Ošlak 2021: *ob 11.02* "ob enajsti uri / enajstih in dve
  minuti", the minutes not in the case of *ob*: *ob 21. uri in 15 minut*),
  "Zapis nepolne oz. necele ure" (Lengar Verovnik 2016: *ob 8.45 uri* is no
  correct spelling, *ob 8.30* "ob osmi uri in trideset minut"), "Kako je
  prav: med enajsto in »prvo« ali »eno« uro?" (Dobrovoljc 2017: the cardinal
  in the locative only after *ob*, *ob enih … desetih*; the feminine ordinal
  after the other prepositions, *med deveto in deseto*). SUK 1.1, all 48,146
  sentences through both builds: the 3 with a clock time before *ura* moved
  (*okoli 14.30 ure*, *Okoli 6.30 ure*, *za 23.35 uro*), nothing else. Tests:
  `slovenian_listeners_report_of_2026_11_24_whole_hours_before_uri`
  (`src/common/text/numbers/tests.rs`),
  `slovenian_listeners_report_of_2026_11_24_ob_deseti_uri`
  (`src/common/languages/sl/tests.rs`, the accents *desêti*, *sédemnajsti*),
  the `NUMERALS` rows of `tests/formant.rs`.
- **The listener's answers to the seven questions of the second round**
  (2026-11-24, after the change below; questions in Croatian, answered in
  the maintainer's feedback folder). Confirmed as Laprdus read them: *od
  8:30* *od osme trideset* (1), *pred 10:30* *pred deseto trideset* and
  *po 10:15* *po deseti petnajst* (2), *od 8:00 do 16:30* *od osmih do
  šestnajstih trideset* (3), *med 8:30 in 10:00* *med osmo trideset in
  deseto* (5), *okoli 10:30* *okoli desetih trideset* and *ob 8:30–9:00*
  *ob osmih trideset do devetih* (7). Two changes, in `sl/numerals.rs`:
  - Question 4: two whole hours after *od* are the cardinal in -ih like a
    range with minutes, *od 8:00 do 16:00, od 8.00 do 16.00, od 8:00–16:00*
    *od osmih do šestnajstih* (until then *od osme do šestnajste*), *od 1:00
    do 2:00* *od enih do dveh*: the answer "od osmih do šestnajstih", which
    is also the dictionaries' form (SSKJ² *ósem* "dela od osmih do štirih",
    *do* "dela od šestih do dveh"). `hour_after_preposition()` takes the
    -ih branch for every range after *od*. Unchanged: *od 8:00* alone *od
    osme* (question 1), *od 8:00 do 16:00 ure* *od osme do šestnajste ure*,
    and *ob 8:00 do 9:00* *ob osmih do devete*, which the listener was not
    asked about and goes to the next round.
  - Question 6: minutes under ten after *do* are read as the clock reads
    them, after the short pause: *do 17:05* *do sedemnajste nič pet* (until
    then *do sedemnajste in pet minut*), *do 17:02* *do sedemnajste nič
    dve*, *do 9:09* *do devete nič devet*, *do 1:05* *do ene nič pet*. The
    answer is "do sedemnajste nič pet"; no dictionary has an example (SSKJ²
    has *nič pet* only in the nominative, above). `HourAfter::Until`, the
    reading of *do*, is the ordinal of `Ordinal("e")` with the minutes of
    `hour_with_minutes()`'s from-ten branch. Only *do* changes, the
    maintainer's decision: *od 8:05* *od osme in pet minut*, *pred 10:05*,
    *po 10:05*, *med 8:05 in 10:00*, *od 8:05 do 16:00* and *ob 8:05* *ob
    osmih in pet minut* (the first round) keep *in pet minut* until the
    listener is asked.

  What moved: the golden corpus's `formant` and `digits` sets, Zvonko in hr,
  sr, bs and sl (hashes of the old and the new library): none of 39,196,
  since the corpus has no such time. The 22 sentences of SUK 1.1 with a
  clock time after *do* or *od*, through both builds: none (*od 20.00*, *do
  18.00*, *do 15.30*: no two whole hours after *od* and no minutes under ten
  after *do*). GaMS, asked as a second opinion, decided nothing again: it
  read *Delam od 8.00 do 16.00.* "Delam od osmih do šestih" (the -ih, with
  the wrong hour) and *Pridi do 17.05.* "Pridi do petnajst čez pet", and
  asked which is right it chose *od osme do šestnajste* and *do sedemnajste
  in pet minut*, against the listener on both. Tests:
  `slovenian_listeners_second_answers_of_2026_11_24_od_osmih_and_nic_pet` in
  `src/common/text/numbers/tests.rs`, the rows of the two tests below in
  `src/common/languages/sl/tests.rs` (the accents of *od osmih do
  šestnajstih* and *do sedemnajste nič pet*), the `NUMERALS` rows of
  `tests/formant.rs`.
- **A clock time with minutes without *ura*** (the listener's answers of
  2026-11-24, second round, to four questions: *do 17:30* "do sedemnajste
  trideset"; *od 8:30 do 16:00* "točno je od osmih trideset do
  šestnajstih"; *okoli 10:00* *okoli desetih* is right; *ob 8:05* "ob osmih
  in pet minut"). `hour_with_minutes()`, `hour_words()` and
  `hour_after_preposition()` in `sl/numerals.rs`:
  - Minutes under ten are said with *in* and their noun, without the short
    pause: *ob 8:05* *ob osmih in pet minut*, *ob 8:01* *in ena minuta*, *ob
    12:02* *ob dvanajstih in dve minuti*, *ob 08:03* *in tri minute*, *do
    17:05* *do sedemnajste in pet minut* (*do sedemnajste nič pet* since the
    answers above). From ten on as before (*ob 8:10*
    *ob osmih deset*, *ob 8:30* *ob osmih trideset*). Lengar Verovnik 2016:
    "ob osmih in trideset minut"; Černivec and Vranjek Ošlak 2021 ("Ujemanje:
    ure in minute v priredno zloženi besedni zvezi"): *ob 11.02* "ob enajsti
    uri / enajstih in dve minuti". SSKJ² has *nič pet* only in the
    nominative (*nìč* "ura je sedem nič pet").
  - A time with minutes after *do, od, pred, med, po*: the feminine ordinal
    of the whole hour and the minutes: *do 17:30, do 17.30* *do sedemnajste
    trideset*, *od 8:30* *od osme trideset*, *pred 10:30* *pred deseto
    trideset*, *po 10:15* *po deseti petnajst*, *do 1:30* *do ene trideset*,
    *med 8:30 in 10:00* *med osmo trideset in deseto*. Only *do 17:30* is the
    listener's; the others follow its pattern. The dictionaries and the
    Jezikovna svetovalnica have no example of an ordinal with bare minutes
    after these prepositions (the nearest is Dobrovoljc 2017, "med eno in
    petnajst minut in drugo"), so this rests on the listener's word.
  - *okoli, okrog* with minutes as *ob*: *okoli 10:30* *okoli desetih
    trideset* (our extension; not asked).
  - A range joined by a dash or *do* in which either side has minutes, after
    *od* or *ob*: both hours are the cardinal in -ih: *od 8:30 do 16:00, od
    8.30 do 16.00, od 8:30–16:00* *od osmih trideset do šestnajstih*, *od
    8:00 do 16:30* *od osmih do šestnajstih trideset*, *od 8:05 do 16:00* *od
    osmih in pet minut do šestnajstih*, *ob 8:30–9:00* *ob osmih trideset do
    devetih*. Only the first is the listener's. The cardinal after *od ...
    do* is the dictionaries' form for whole hours: SSKJ² *ósem* "dela od
    osmih do štirih", *pét* "čakati od petih do šestih (popoldne)", *do*
    "dela od šestih do dveh"; Dobrovoljc 2024 ("Nestični pomišljaj med
    neistovrstnimi sestavinami pri imenih krajev"): "*Odprto 8–12* preberemo
    *odprto od osmih do dvanajstih*". A range of two whole hours stays *od
    osme do šestnajste*, the listener's earlier answer for *do 17:00*
    carried to the range; the dictionaries would have *od osmih do
    šestnajstih* there too, which was an open question to the listener:
    answered *od osmih do šestnajstih* (question 4 above).
  - A period, a possible month and another period after any of these words
   but *ob* stay the date: *do 5.11.*, *od 1.12. do 5.12.*.
  
  Unchanged: a time before a form of *ura*, a range with no preposition
  (*8:30–16:00* *osem trideset do šestnajst nič nič*), *proti* and *za*,
  seconds. GaMS, asked as a second opinion, was of no use: *do 17.30* "do
  sedemnajst trideset", *ob 8.05* "osem petnajst", *od osme do šestnajste*
  over *od osmih do šestnajstih* (against SSKJ²), and *do sedemnajstih
  trideset* over the listener's *do sedemnajste trideset*; it decided
  nothing. SUK 1.1, all sentences through both builds:
  6 differ, each a clock time with minutes after one of these prepositions
  (*do 15.30* *do petnajste trideset*, *okoli 16.15* *okoli šestnajstih
  petnajst*, *ob 23.05* *ob triindvajsetih in pet minut*, *med 12.00 in
  12.15* *med dvanajsto in dvanajsto petnajst*, until then *dvanajst pika
  petnajst*). Tests:
  `slovenian_listeners_answers_of_2026_11_24_hours_with_minutes_without_ura`
  in `src/common/text/numbers/tests.rs` and in
  `src/common/languages/sl/tests.rs`, the `NUMERALS` rows of
  `tests/formant.rs`.
- **A clock time without *ura*** (the same listener's answers of 2026-11-24
  to the three questions: *ob 10:30 uri* *ob deseti uri in trideset minut*
  is right; *ob 8:30* "bolje *ob osmih trideset*"; *do 17:00* and *pred
  10:00* "treba reći *do sedemnajste* i *pred deseto*"). Read by
  `hour_after_preposition()` in `sl/numerals.rs` (`HourAfter`) when no form
  of *ura* follows the time or a time joined to it (those stay
  `hour_before_ura()`'s), and only after these prepositions:
  - *ob*: the hour in the locative of the cardinal and the minutes as the
    clock reads them, after the same short pause: *ob 8:30, ob 8.30, ob
    08:30* *ob osmih trideset*, *ob 20.15* *ob dvajsetih petnajst*, *ob 1:30*
    *ob enih trideset*; minutes under ten were *ob 12:02* *ob dvanajstih
    nič dve*, *ob 8:05* *ob osmih nič pet* until the second round below
    (Lengar Verovnik 2016 above: *ob 8.30* "najbolj nevtralno
    'ob osmi uri in trideset minut' ali 'ob osmih in trideset minut', manj
    formalno pa 'ob osmih trideset' ali kratko in malo 'ob pol devetih'").
    A whole hour stays *ob enajstih*.
  - *do, od, pred, med, po* with a whole hour: the feminine ordinal of the
    left-out *ura* in the case of the preposition: *do 17:00* *do
    sedemnajste*, *od 8:00* *od osme*, *pred 10:00, pred 10.00* *pred
    deseto*, *med 8:00 in 10:00* *med osmo in deseto*, *po 10:00* *po
    deseti*, *po 2:00* *po drugi*, *do 24:00* *do štiriindvajsete*. One
    o'clock is the feminine *ena*: *do 1:00* *do ene*, *po 1:00* *po eni*,
    *pred 1:00* *pred eno*, *med 12:00 in 1:00* *med dvanajsto in eno*.
  - *okoli, okrog* with a whole hour: the cardinal in the genitive, whose
    forms are the locative's: *okoli 10:00* *okoli desetih*, *okrog 11.00*
    *okrog enajstih*. Here the dictionaries put the cardinal first, so this
    is not the ordinal the listener chose after *do* and *pred*.
  - Two times joined: by a dash or *do* both whole hours, the second read as
    after *do* (*od 8:00 do 16:00, od 8:00–16:00* *od osme do šestnajste*;
    after *od* *od osmih do šestnajstih* since the second answers above);
    by *in, ali, oziroma, ter* the second as the first (*ob 10:00 in 11:00*
    *ob desetih in enajstih*, until then *in enajst nič nič*; *ob 8:30 ali
    9:30* *ob osmih trideset ali devetih trideset*). A time after a clock
    time stays a clock time (*8:00 do 16:00*); a range with minutes on either
    side did too until the second round below.
  
  Unchanged: *proti* and *za* (*za 10:00* *za deset nič
  nič*: no dictionary gives the hour after them), seconds (*ob 8:30:15*),
  *ob 0:30*, a unit's sign after the time. Sources:
  - SSKJ² *úra* "vstajati pred šesto (uro) / popoldne bom doma med tretjo
    in četrto (uro) med petnajsto in šestnajsto (uro)", "čas od polnoči do
    ene"; *drúgi* "upam, da pride po drugi (uri)"; *trétji* "od doma je
    odšla že pred tretjo (uro)"; *okóli* "pride okoli desetih, desete
    (ure)"; *okróg* "pride okrog enajstih, enajste (ure)".
  - SP 2001 gives every hour a feminine noun of its own: *deséta* "poklicati
    po ~i |po 10. uri; po 22. uri|", *ôsma* "priti pred ~o |pred 8. uro|",
    *dvájseta* "čakati do ~e |do 20. ure|", *trinájsta* "delati do ~e |do
    13. ure|", *dvanájsta* "oglasiti se pred ~o |pred 12. uro|",
    *sedemnájsta -e [də]* "Kliči po ~i |po 17. uri|"; *okóli* "priti ~
    desetih".
  - The Jezikovna svetovalnica: Dobrovoljc 2017 ("deseta ura > deseta: med
    deveto in deseto"; one o'clock "med (pol) eno in drugo, med dvanajsto in
    (pol) eno", *prva* "neprimeren") and Dobrovoljc 2021 ("Kosili smo med
    petnajsto in šestnajsto, pred devetnajsto pa smo odšli v mesto").
  
  The words keep the adjective's accents (*desêto*, *ôsme*, *sédemnajste*,
  SSKJ²'s first-syllable teens as before). SP's nouns of the hours are
  marked otherwise in places (*deséta*, *sedemnájsta*), which the listener
  has not asked about.
  
  What moved, read through both builds line by line:
  - All 48,146 sentences of SUK 1.1: 27, every one an *ob* with minutes
    (*ob 19.20* *ob devetnajstih dvajset*, *Stanje ob 12:30*). SUK has no
    whole hour without *ura* after the other prepositions.
  - 124,691 lines of test strings, examples of this file, `CLAUDE.md`, the
    rules and the manuals, source comments, and the Slovenian texts of the
    Android app and the NVDA add-on, each also with a capital, inside *To je
    ...* and with a period: 251, every one a clock time after one of these
    prepositions.
  - The audio of the golden corpus's `formant` and `digits` sets, Zvonko in
    hr, sr, bs and sl (hashes of the old and the new library): 2 of 39,196
    differ, the Slovenian *ob 8.30* and *ob 20.15*.
  
  Tests: `slovenian_listeners_answers_of_2026_11_24_hours_without_ura` in
  `src/common/text/numbers/tests.rs` and in `src/common/languages/sl/tests.rs`
  (the accents), the `NUMERALS` rows of `tests/formant.rs`.
- **The front end** (`is_number_word()` in `sl/readings.rs`) counts the
  oblique forms, the ordinals, the *cela* forms and the multiplicatives as
  number words, so *Meni 21* stays the menu in any case, and the noun rule of
  *leti* counts only the words that are not a number in its window: *pred 21
  leti* (*pred ena in dvajsetimi leti*) read the verb *letí* because the split
  compound pushed *pred* out of the three words.

Checked: the survey file through the phones tool (only the readings above
changed, 100 of 408 inputs), `tests/formant.rs` ("Slovenian is spoken by every
voice", the table `NUMERALS`, 101 pairs of digits and words that must sound
the same) and `src/common/languages/sl/tests.rs`, the SUK 1.1 sentences with a digit (1,450 of
7,326 change, read by category: the ordinals of crossword clues *1. pisec
kronike* now *prvi pisec*, which is the one disputable class), and the
Croatian, Serbian and Bosnian audio of the survey and of 60 sentences of prose,
identical to the old library for four voices. Left as they were, for the
tester: *videl sem 1 otroka*, *1 od 3* (*ena od tri*, the scale), the feminine
accusative in *-o* (*za 3. nagrado* came out *tretje*), the case of a unit's
noun after a preposition, and the list of symbol and unit names, which is a
hand list. His answers the same day settled three of them (*tretjo nagrado*,
*enega otroka*, *do petih odstotkov*: the readings above), and *1 od 3* and
the abbreviations after a preposition (*v 5 min*) stay. The three changes
were checked on the SUK sentences with a digit again: 86 of 7,326 change, read
one by one; the ranges written with *do* are most of them (*od petih do
desetih*, *starosti dveh do treh let*, *dva do pet kilogramov*), then the
units after a preposition (*pri šestih odstotkih*, *okoli desetih odstotkov*),
the years (*tisoč devetsto oseminpetdesetega leta debitiral*) and the
crossword clues (*3. politično zatočišče* *tretje*, *3. turško dvorišče*);
*pri okoli 1 do 5 % primerov* reads *okoli* as the preposition (*enega do
petih odstotkov*), the one reading in the list to dispute.

Measured on SUK 1.1, with the form the noun's gender, number and case ask for as
the reference: of the 209 occurrences of 1 to 4 before a noun or an adjective
the rule gets 185 right, the plain forms 95 (by number: 1: 45 of 64 against 9;
2: 59 of 60 against 24; 3: 40 of 42 against 32; 4: 41 of 43 against 30). Most of
the 24 left are abbreviations and names, where the plain form is acceptable
(*1 KDP*, *Voyager 1*, *1 Johann*), or a case with no preposition to show it
(*4 delavcem*). Of the 906 occurrences before anything else 6 are changed, when
a number that ends a phrase stands before a verb in *-i* (*januarju 4 videli*).
A first version without the labels and the capitals changed 19. The first
capital of a sentence cannot be told from a name (*Pentium 2 procesorji* at the
head is read as counting). GaMS 9B, asked for 16 sentences with 2
(*dva* or *dve*), agrees with the rule in all of them. The dictionaries name the
number *dve* (SSKJ² "izraža število dve", SP § 11), and that is what the bare 2
reads; a first version of November 2026 had *dva* there, which the listener's
next report reversed (see above).

Symbols inside a clause without a number before them are *pika, dvopičje,
klicaj, odstotkov, evrov, afna* (after a number the converter writes the
noun's form, *dva odstotka*, see above); the spelled names of digits, punctuation and symbols (*ena, pika,
vejica, podpičje, vprašaj, oklepaj, zaklepaj, poševnica, afna, lojtra,
zvezdica, enačaj ...*) are a table of the module (`spelled_name()` in `sl/words.rs`), which
`Engine::spell_character()` uses instead of the Croatian spelling
dictionary when Slovenian is spoken.

Emoji are named in Slovenian from `data/dictionary/emoji_sl.json`, the
`tts` annotations of the Unicode CLDR for *sl* (*režeči obraz*, *mahajoča
dlan*, *rdeče srce*) for the same 1,121 emoji as the Croatian `emoji.json`
(which is CLDR *hr*, edited). The engine loads it by itself next to the
bundled dictionary (`Engine::load_emoji_dictionary()` looks for
`emoji_<short code>.json` beside the file it is given; Android loads the
asset through `Engine::load_language_emoji_dictionary()`) and consults
it before the bundled one while Slovenian is spoken; the user's emoji
entries win in every language. Serbian and Bosnian share the Croatian file.
Since 2026-12-01 every kind of dictionary works this way, the user's too
(`internal_sl.json`, `spelling_sl.json`, `user_sl.json`, `accents_sl.json`:
"Dictionary Updates" in `CLAUDE.md`), and `Engine::load_bundled_dictionaries()`
loads every bundled file of a directory at once.

### Checking

`src/common/languages/sl/tests.rs` (the unit tests of the module; `cargo test
--release --lib languages::sl`) checks the sounds of some
forty words against the Pravopis, the clitics and sandhi, the clause types,
the marks in the text and the user's entries, the words of the user
reports with their head-of-clause readings, the verb/noun spellings in
context, and the names (the surnames in -ović, the rules of names, the
tables of names with their head-of-clause limits, the places of SP in
their cases); `tests/formant.rs` checks the Slovenian emoji names and the
compound numerals. The generator is run with

```bash
python3 tools/formant/slovenian_words.py extract /path/to/Sloleks.3.1 forms.tsv 0
python3 tools/formant/slovenian_optilex.py extract /path/to/OptiLEX.pdf optilex.tsv
python3 tools/formant/slovenian_optilex.py merge optilex.tsv forms.tsv merged.tsv
python3 tools/formant/slovenian_words.py generate merged.tsv \
    --manual-min 0 --auto-min 100 --form-min 1 [--names-report names.tsv]
```

(the first step streams 13 GB of XML in about four minutes; the 275 MB zip
is `Sloleks.3.1.zip` at the handle above; the second reads the 16.9 MB PDF
of OptiLEX in half a minute and the third merges in another, see "OptiLEX"
above; `generate` takes two minutes and
writes the sixteen tables into `src/common/languages/sl/tables/`, reading
`HAND_ENTRIES` of `src/common/languages/sl/lexicon.rs`, the two SP files of
names in `tools/formant/` and `slovenian_names_common.tsv`; `--names-report` lists every entry of the
tables of names with the lexicon's reading and the frequencies of the name
and the common word, which is how the tables were reviewed). The SP files
were made from Fran.si: the search page
`https://fran.si/iskanje?View=1&Query=<name>` of every settlement,
municipality, region, river and mountain of the GeoNames dump `SI.zip`
(and of every name of Wikidata's Slovenian citizens that Sloleks lacks),
the Pravopis entry marked *zem. i.* (*oseb. i.*) whose headword spells the
name, its headword, genitive and gender; a word another entry accents
otherwise (Pravopis entries of places and persons, headwords only) is
listed in the last column and left out.

**Stress measured on a tagged corpus.** SUK 1.1, the training corpus of
Slovene (CLARIN.SI, http://hdl.handle.net/11356/1959, CC BY-SA 4.0; the
CoNLL-U files of ssj500k, SentiCoref, ambiga and elexiswsd, one million
tokens), gives every token its lemma and its JOS morphosyntactic tag, so
Sloleks gives the accent of that very form: a reference for running text,
homographs included. The check splits the corpus into clauses at the
punctuation, runs the front end over them, and compares the stressed
syllable of every content word (noun, verb other than *biti*, adjective,
adverb, numeral; lowercase; two or more syllables) with the reference.
Since Sloleks also built the table, the figure measures the table and the
choice among homographs more than the rules; it is still the one number
that shows a regression of the generator at once (the dropped two-spelling
forms cost 0.2 %).

| Lexicon | Stressed syllable right | Quality and length of the stressed vowel |
|---|---|---|
| 2026-10-29 (25,000 lemmas, hand entries from memory) | 98.17 % of 297,411 | 99.47 % |
| the same lemmas, checked form by form | 98.80 % | 99.62 % |
| 101,000 lemmas, corrections, cleaned hand entries | 99.39 % | 99.83 % |
| and the verb/noun readings in context | 99.42 % | 99.84 % |
| and *bilà biló bilí bilè*, *meni* by its clause | 99.43 % | 99.84 % |
| forms of hand-accented names, two accents, ć/đ, graded forms (2026-10-30) | 99.40 % | 99.84 % |

What is left is almost all homographs no local cue separates: the cases of
one noun (*straní* the genitive, *stráni* the locative; *póti*, *potí*: read
by the words before them since 2026-11-17, see *vasi* under Stress), an
adjective's neuter and its adverb (*têžko*, *težkó*), and rare words outside
the table. On a hundred hand-accented words of middling frequency drawn at
random from Sloleks (with *karambol*, *zobobol*, *leteti*, *veseliti*), the
lexicon of 2026-10-29 stressed 85 right and the present one 96. GaMS, the
Slovenian large language model of CJVT (GaMS-9B-Instruct-Nemotron, 4-bit,
asked with five examples to write each word with the accents of SSKJ), was
asked about the first 76 of them: it stressed 26 right (34 %; *karámbol*,
*léteti*, *mládika*), where the engine had 62 before and 71 now. It is no
reference for accents: it learned from text, which carries none. The helper `phones_of()` of the unit tests
(`src/common/languages/sl/tests.rs`) writes out the phones a
Slovenian text gets; a Whisper run on twenty everyday sentences (section 7)
is the rough intelligibility check used when the language was added.

**A rule measured by lemma and tag** (2026-11-17). `tools/formant/slovenian_suk.py`
does what the rounds before did with scripts that were not kept: `read SUK_DIR
FORMS OUT.tsv [EXE]` runs every sentence of SUK that has one of the spellings
through `examples/slovenian_stress.rs` (`cargo build --release --example
slovenian_stress`; the example prints the phones of a sentence as the engine
prepares it, numbers and clause marks included) and writes a row per token
with its lemma, tag and phones; `score ROWS EXPECTED` counts the tokens read
as the expected phones of their lemma and tag; `moved OLD NEW` lists every
token two runs read differently. A sentence with a number or a symbol is left
out (its words cannot be counted off), about a quarter of them. The old side
is the same example built from the commit before the change.

The ordinal *pêti* (the same report: *do petega enajstega* with both e open).
SSKJ² and SP 2001 have *pêti -a -o* and, apart, the participle *pét -a -o* of
*péti* "to sing" (SP: *péti -a -o, ~a maša*). Sloleks counts *petega* 8,496 times
for the participle and 2,682 times for the ordinal, which cannot be (*petega
maja*, *do petega leta*), so the lexicon read *pétega, pétemu, pétima* next to
*pêti, pêtem, pêtih*. `PREFERRED` of `slovenian_words.py` names the lemmas whose
forms win their spellings whatever the counts say; it has the ordinal *peti*.
The regenerated `forms.txt` differs in those three entries and nothing else
(the unchanged generator gave all twelve tables byte for byte from a fresh
Sloleks 3.1, checked first). The forms of the other ordinals up to *deseti*,
*stoti* and *tisoči* were read off the table: no other outlier.

**Listener follow-up, 2026-11-09: samo and numeral agreement.**
[SP 2001 / SSKJ² on Fran, sam](https://fran.si/iskanje?Query=sam&View=2)
distinguish *sám -a -o* (alone/itself) from
[*samó*](https://fran.si/iskanje?Query=samo&View=2) (only).
`clause_reading()` now uses *sámo* after *eno*, in reflexive phrases
(*samo sebe/sebi, samo od sebe, samo po sebi*, excluding *ne samo*), and
in a restricted solitude construction: immediately after *čisto, povsem,
popolnoma, pustil, pustila, pustili, pustiti* at the clause end or before
*doma/tam*. Thus *Pustil sem čisto sámo, čeprav samó za 10 minut*.
The pronoun gets a content-word accent; explicit written accents and user
lexicon entries retain their precedence. Capitalized personal-name handling
remains ahead of this rule. Other ambiguous contexts keep *samó*.

The name *Sámo* (2026-11-10, a report that *Samo, pridi sem.* addresses a
man and is stressed on the first syllable;
[SP 2001](https://fran.si/iskanje?Query=Samo&View=1&FilteredDictionaryIds=134):
*Sámo -a, °-ta m, oseb. i.*, *Sámov -a -o*) is in `NAMES_INSIDE`
from Sloleks, so it needed no new rule: an address (*Samo, pridi sem.*,
*Samo, kje si?*, *Hvala, Samo.*, `VOCATIVE_MARK`) and a capitalized *Samo*
inside a clause (*Dragi Samo*, *To je rekel Samo*) are the name, and the
other cases have the accent of *sám* anyway (*Sama, Samu, Samom*). Tests now
hold this.

At the head of a sentence the capital says nothing. The listener's rule
(2026-11-10): *Samo je prišel* names the man, *On je samo prišel* is "only".
`samo_is_subject()` reads a capitalized *Samo* that opens the clause as the
name when it is the subject of a man's perfect or future: right after it the
clitics with *je*, *ni* or *bo* among them (*Samo se je smejal*, *Samo ga ni
videl*, *Samo mi je povedal*, *Samo bo jutri prišel*), and within three words
a masculine participle, a word in -l that the engine reads with [u̯] (so not
*del*, *model*, *general*; not *žal*, *cel* and a few nouns; *Samo je cel dan
spal* by *spal*). The *mi* or *ti* after the name is the clitic, where after
"only" it is the pronoun (*samo mí*). Everything else stays *samó*: another
gender (*Samo je bilo prepozno*, *Samo je prišla*), a predicate without a
participle (*Samo je še čas*, *Samo je to res?*, *Samo je moj prijatelj*),
*bi*, *sem*, *si*, which other persons take (*Samo bi rad vedel*), a capital
before the participle (*Samo je Janez prišel*), a command (*Samo pridi sem*),
a capitalized word after it (*Samo Janez je prišel*, so also *Samo Novak je
prišel*), small letters and text in capitals. Limits: the rule gives up the
particle in the same shape (*Samo je prišel prepozno*, "but he came too
late") at the listener's word, and it was written on the Windows machine
without SUK 1.1, Sloleks or GaMS at hand, and GaMS was not asked; the accent
is SP's. Measured the same day on the Mac: 53 sentences of SUK 1.1 open with
*Samo*; the 49 particles all stay *samó*, so the rule has no false alarm
there, and the 4 names all stand before a surname (*Samo Uhan*, *Samo
Medved*), which it leaves as *samó* like *Samo Janez je prišel*. SUK has no
sentence of the shape *Samo je prišel*.

SUK 1.1's five JOS files contain 750 tokens spelled samo: 676 particles,
45 forms of sam and 29 names. The cues move 24 sam forms (tags Ppnzet,
Ppnzeo, Ppnset, Ppnsei) to the first syllable, with no particle or name
selected. Every moved sentence was inspected. An initial version also
changed *ne samo sebe, marveč tudi fante*; that false positive was removed.
The listener's *čisto samo* construction is covered by a regression test;
this corpus does not establish exhaustive coverage of solitude expressions.
GaMS-9B-Instruct-Nemotron Q4_K_M was also attempted locally as required:
full Metal offload failed with an out-of-memory error on this 8 GB Mac;
reduced offload was cancelled after severe slowdown without a usable response. No
GaMS linguistic claim was used; the accents above follow Fran.

Ordinals recognize neuter *dete*, *-šče*, *ime* and *dekle*, alongside the
existing *-je*: *prvo dete, prvo letališče, prvo ognjišče, tretje ime,
tretje dekle*. Sources: Fran's entries
[dete](https://fran.si/iskanje?Query=dete&View=1),
[ime](https://fran.si/iskanje?Query=ime&View=1),
[dekle](https://fran.si/iskanje?Query=dekle&View=1), and SP adjectival agreement.
Regular feminine noun stems now distinguish forms such as *do prve ure,
s tretjo hišo, k prvim hišam, s prvima hišama* instead of guessing gender
from the last letter alone. The same approach fixes common Croatian,
Serbian and Bosnian feminine paradigms (*u prvu godinu, u prvoj godini,
s prvom godinom, s trećom školom*); feminine *-om* must survive the soft-stem
rule that produces masculine *trećem*. Serbian masculine *minut* retains
*s prvim minutom*, versus Croatian/Bosnian *s prvom minutom*. The existing compound-year rules
produce *dvije tisuće dvadeset šeste godine / šesta godina*, with the Serbian
and Bosnian scale words. Reference for ordinal endings:
[IHJJ Hrvatska školska gramatika, Brojevi](https://gramatika.hr/pravilo/brojevi/32/).
The direct tests exercise all six Slovenian cases, seven hr/sr/bs cases
(including feminine vocative), plural and Slovenian dual forms, and Serbian
Cyrillic context. This is still bounded lexical/suffix agreement, not a full
parser: ambiguous case, intervening adjectives, irregular and unseen nouns
can require further rules. Cardinal oblique 2–4 in hr/sr/bs remain an existing
limitation; this change does not claim complete declension coverage.

Comparing old/new normalization on all 8,918 SUK sentences containing digits
changes seven sentences, nine ordinal tokens: eight before *ime* and one
before *zemljišče*. Each changes an erroneous feminine *-e* to neuter *-o*;
all were inspected. The corpus has little coverage of the newly tested
feminine ordinal phrases, so the explicit case matrices are necessary too.

**Telephone numbers (2026-11-09).** `convert()` in `src/common/text/numbers/phone.rs`
recognizes international `+` / `00` numbers, compact or separated by spaces,
slashes or dashes, before the ordinary grammatical rules in both number modes.
It emits comma pauses after the country code, after the area/network code,
and after the third subscriber digit: `+385911234567`, `+385 91/123-4567` →
`+385 | 91 | 123 | 4567`; a six-digit subscriber number becomes `123 | 456`
(since 2026-11-10, a listener's report; until then after the fourth digit,
`1234 | 567`, which is not how the numbers are written or said). A subscriber
number of up to four digits is one group and one of eight is 4+4.
These pauses use the existing comma-pause setting, for recorded and formant
voices alike. Digit mode speaks every digit with its standalone name
(Slovenian *ena, dve*, as sourced above); whole-number mode reads each group
as a cardinal. Neither mode applies agreement or declension from surrounding
words. Leading zeros are retained, including a written optional `(0)`.

The country-code table follows [ITU E.164](https://www.itu.int/rec/T-REC-E.164),
including the one-digit codes `1` and `7`, and counts at most 15 digits without
`00`. Regional formatting exceptions were checked against
[libphonenumber's metadata](https://github.com/google/libphonenumber/blob/master/resources/PhoneNumberMetadata.xml)
on 2026-11-09: Zagreb's one-digit destination code, Slovenian geographic,
mobile and service codes, Serbian three-digit codes, Italian significant
leading zeros, North American three-digit area codes, and London's eight-digit
subscriber numbers. Croatia's definitions also follow
[HAKOM's numbering plan](https://narodne-novine.nn.hr/clanci/sluzbeni/full/2023_04_45_783.html).
Domestic numbers beginning in `0` use the selected language's regional plan;
written area-code boundaries take precedence. Parenthesized area codes,
nonbreaking spaces, thin spaces and nonbreaking/en dashes are accepted too.

This is a pronunciation heuristic, not validation of an assigned number.
Unlisted compact destination formats use 2+6, 2+7 or 3+7 by length; a compact
nine-digit national number is ambiguous between 2+7 and 3+6 and defaults to
2+7. Writing the area code separately resolves that ambiguity, including
longer German area codes. Longer subscriber/service numbers continue in
groups of three, the last of two to four digits (five digits 3+2, nine
3+3+3, ten 3+3+4). Short codes such as `112` have no inserted group pause;
ordinary numbers, dates, decimals, identifiers and the comma grouping of
screen-reader-spelled digits keep their existing paths.

**Where the number ends (2026-12-24, I-109).** Blanks, dashes, slashes and
brackets stand inside a telephone number and behind it, so in *+385 91 234 5678
- 20 €* the price became the number's last group (*petsto šezdeset sedam,
osamsto dvadeset*), and *091 234 5678 - 20 €* and *01 2345 678 / 091 234 5678*
had too many digits for a number and lost their groups. A dash or a slash with a
blank beside it, an opening bracket, a tab or two blanks (a cell, a screen
reader's item) now end a number that is whole, and the pause of its groups
stands before what follows (`ends_before()`): *…, pet tisuća šesto sedamdeset
osam, - dvadeset eura*. Whole is a matter of length, by libphonenumber's
metadata of that day: ten digits behind the country code for the codes whose
numbers always have ten (1, 7, 30, 52, 58, 90, 91, 225, 229, 234), else eight;
seven for the free numbers of hr, sr and bs (*0800 1234*), six for Slovenia's
(*080 12 34*, but not *0800*). A shorter one goes on: *+385 91 - 234 - 5678*, *+7 495 123 - 45 -
67*. A single blank ends a number only before a price (`is_price()`), since it
is also what stands between groups: *+385 91 234 5678 24 sata* is still read as
one. What the rule costs: a longer number of another country whose last groups
are set off by dashes (*+49 151 123 45 - 67*) has the dash's pause in place of
its own grouping; no digit is lost.

A bracket around the whole number is not that of an area code (I-119): *Ivan
(091 234 5678)* has its groups, as *(091) 234 5678* and *(+385) 91 234 5678*
have. A code in brackets has five digits at most.

**The plus sign a screen reader takes (2026-11-10).** A listener's report
through NVDA: `+385 91 123 4567` had no pauses and `+385911234567` was one
long number, with the build that has the grouping above. NVDA's symbol table
has `+` at the level "some" without "preserve", so at the punctuation level
"none" the sign is replaced by a space before the synthesizer sees the text
(` 385 91 123 4567  `), and at "some" and above it is the word (`plus 385
...`); the same text reaches SAPI5 voices used through NVDA. Measured through
the add-on's driver: three comma pauses with the sign, none without.
The phone converter therefore has two more ways to be international:

- after the word *plus* (any case, Cyrillic *плус*; `plus_word_before()`), any
  country, with the rules of the sign; not after a number, where it is a sum
  (`2 plus 385 ...`);
- with nothing at all, only for the country codes of the four languages, 385,
  386, 387 and 381, and only when what follows is a national number of that
  country by its first digit and length, the trunk zero left out
  (`bare_international_ok()`: 385 1 + 7 digits, 2x-5x and 9x + 6 or 7; 386
  1-7 + 7; 387 3x-5x + 6, 6x + 6 or 7; 381 1x-3x and 6x + 6 or 7), written
  together or with the code as the first group. Not right after a number or a
  decimal separator, which is glued to the number (`3,385 91 123 4567`; until
  2026-12-24 a period or a comma with a blank behind it counted as one too, and
  *Tel. 385 91 234 5678* had no groups, I-120), and not when every group has
  three digits, which is one number with its thousands (`385 912 345 678`).

`385 kuna`, `385 911 234`, `3859112345` and a number of another country
without its sign (`44 20 7946 0018`) stay numbers. The cost: an eleven- or
twelve-digit cardinal that happens to be a valid number of one of the four
countries (`38641453375`, until now *trideset osam milijardi ...*) is read as
a telephone number. The ranges were written from the numbering plans cited
above and are deliberately narrower than them (no 6x, 7x, 8x service numbers
for 385); they were not checked line by line against libphonenumber's
metadata again. Tests: `src/common/text/numbers/tests.rs` "Telephone numbers whose plus sign a
screen reader took", the refusals in "Telephone recognition leaves other
numeric formats alone", the audio tests "Telephone grouping reaches the audio
and honors comma pauses" (`tests/formant.rs`) and "Recorded voices pause between
telephone groups" (`tests/recorded.rs`), and
`tests/nvda/test_driver.py` `test_items_and_phone_numbers()`.

**Quotation marks around a number (2026-12-24, I-118).** The number reader
looks at bytes and took every character that is not ASCII for a letter, which
is right for *č* and Cyrillic and wrong for „ “ ” » « ‚ ‘ ’ ‹ › and the
ellipsis. Behind an opening mark a number was the rest of a word and lost its
grammar (*„7. listopada“* was *sedam. listopada*, *„1. mjesto“* *jedan. mjesto*,
*„1 kuća“* *jedan kuća*), a telephone number its groups, and before a closing
one a price its currency (*„Kava 8 €“*). These marks are now what the straight
ones are (`is_quotation()` in `src/common/text/numbers/scan.rs`), in every
language and both number modes; the test reads sixty forms in eight pairs of
marks. Other characters that are not ASCII still count as letters: `€`, `°` and
the en dash have rules of their own, the glued em dash and symbols have none.

**The spaces beside a number (2026-12-25, I-121).** Web pages write a no-break
space (U+00A0) where a number belongs to its word, and formatted numbers have a
narrow no-break (U+202F) or a thin one (U+2009) between their thousands. Some
rules of the number reader knew these three, the others took them for letters:
with a no-break space *do 7. listopada* was *do sedam. listopada*, *u 1.
razredu* *u jedan. razredu*, *za 2 kuće* *za dva kuće*, *1 000 000* was read
digit by digit, and a telephone number behind one had no groups. Now
`ordinary_blanks()` (`src/common/text/numbers/mod.rs`) makes every Unicode space
an ordinary blank, one for one, before anything reads the numbers, in both
number modes; the ends of lines (U+0085, U+2028, U+2029) stay. Every rule needs
to know the blank and the tab alone. Two spaces stay two, the end of a screen
reader's item. Checked by reading the golden corpus, the sentences of SUK 1.1
with a digit and 1,449 telephone spellings with each of the three spaces in
place of every blank: each reading is that with blanks.

**Ranges, fractions and neuter nouns (2026-12-25, I-124 to I-127, I-131).** The
left number of a range took the gender that the noun's form behind the right
one seemed to show: *1-2 dana* was *jedna do dva dana*, *1-2 godine* *jedne do
dvije godine*. `one_of_range()` (three copies, `languages/{hr,sr,bs}/numerals.rs`)
goes by the right number and the noun: *jedan do dva dana, jedno do dva mjesta,
jedna do dvije godine, za jednu do dvije godine, dvije do pet godina*. In
Slovenian (`range_left()`): *en do dva meseca, eno do dve leti, eno do tri leta,
eno do pet let, ena do tri ure, za eno do dve uri* (SSKJ² *èn êna -o*, SP 2001
*dvá dvé dvé*). A range of ordinals may have a hyphen with blanks around it
(*10. - 15. svibnja, od 1. - 4. razreda*), in Slovenian also the en dash and the
glued hyphen, if the second number is greater and something is counted: *Cilj 3.
- 5. je novi* stays two sentences. The lower number of a fraction agrees with
nothing (`Text::is_denominator()`: *1/2 žličice* jedan dva žličice; in Slovenian
it is the name of the number, *ena dve*, as in *1/2* alone). *stoljeće,
poduzeće, vijeće, piće, prezime, poluvrijeme* and the like are neuter
(`is_neuter_e()`). *ob 1 šoli* is *ob eni šoli*: the first letter of a word in
*č, š, ž* had been taken for the end of the phrase, and the number for the hour
(*ob enih*, SSKJ² *ob eni(h)*). Old engine against new on the golden corpus and
on 8,867 sentences of SUK 1.1 with a digit: six of these moved, five to
the right reading; the sixth is *Lotus 1-2-3*, which is no range and was read as
one before too. Not covered: a fraction in words (*pola žličice*).

**A range as the object of a verb (2026-12-26, I-125, I-140).** The maintainer's
results of the listening test: *Traje 1-2 godine* has to be *traje jednu do dvije
godine*, *Popij 1-2 tablete* *jednu do dvije tablete*, *Igra ima 1-6 igrača* *jednog
do šest igrača*. The left number of a range knew only the preposition before it.
In Croatian, Serbian and Bosnian it now asks the verb too (`object_before()` in
`numerals.rs`): verbs with an object (*imati, kupiti, popiti, uzeti, trebati* in the
first and second person) and verbs of duration, the latter with a span of time
alone. A masculine person or animal has the genitive's form in the accusative
(`is_animate()`; its endings are those of which 95 of 100 words in hrLex and srLex
1.3 are animate, by frequency). The nominative stays where the noun is the subject:
behind *se* (*Dnevno se uzima jedna do dvije tablete*), *treba, dolazi, potrebna je*,
behind an *ima* that says what there is (*U sobi ima jedna do dvije osobe*), and at
the head of a sentence. *Traje 1 do 2 godine*, *Uzmi 1 ili 2 tablete* and *Košta 1
kn* (*jednu kn*) follow the same rule. Measured on hr500k and SETimes.SR, old engine
against new: no number of a subject was made an accusative.

**Decimals, thousands and ranges (2026-12-25, I-135, I-137 to I-140).** A zero
before a period begins no thousands: *0.005 mg* was *pet mg*, and *0.500 €*
*petsto eura* in every language. It is *nula točka nula nula pet mg*, in an amount
of money *nula zarez pet nula nula eura*. A unit's sign after a decimal with a
period is read as after one with a comma, in the genitive singular (*2.5 °C* dva
točka pet stupnja Celzija; Slovenian *dve pika pet stopinje Celzija, 21.3 %
odstotka*). Thousands may stand before a dash, a degree sign or a unit written on
(*10.000–15.000 kuna, 1.000°C, 1.500kg*), and a range of them says *do*: *deset
tisuća do petnaest tisuća, petsto do tisuću*, Slovenian *deset tisoč do petnajst
tisoč*. The period after the second of two ordinals is the first one's too (*5-7.
listopada* petog do sedmog listopada, *1–4. razred*). What the second number is
written on to belongs to both: *2-3x dnevno* dva do tri puta dnevno, *2-3-dnevni*
dvodnevni do trodnevni, Slovenian *dvakrat do trikrat, dvoletni do triletni*
(SSKJ² and SP 2001 *dvákrat, tríkrat*; neither has an example of such a range).

In a range from 1 to 5 or more the noun is in the genitive plural, which does not
show its gender (*igrača, pitanja, kuća*). `range_gender()` has the commonest nouns
in three lists and goes by the ending for the others; an unknown one is
masculine. On the genitive plurals in *-a* of hrLex 1.3 and srLex 1.3 (CLARIN.SI,
hdl 11356/1232 and 11356/1233), weighted by their frequency, 96 of 100 get the
right gender in Croatian and Serbian, 56 and 54 with the feminine for all that
no list had. Of the nouns themselves, the rare ones included, it is 81 of 100. Old engine against new:
nothing moved in the golden corpus, which has hardly any such number, and of the
8,867 sentences of SUK 1.1 one, to the right reading.

**What a number belongs to (2026-12-25, I-142 to I-154).** Thirteen faults of one
kind: the period behind a number, or the word behind it, was taken for something
it is not. Two numbers with a period are a day and a month unless the word before
them has such a number: a version (*iOS 18.2.* osamnaest točka dva), a section
(*u dijelu 6.1.*) or a mark (*Ocjena je 4.5.*). A file's extension is no counted
noun (*125.pdf*), nor is a command (*1. otvorite aplikaciju* jedan, and the period
ends the clause) or a verb (*igrač 1 pobjeđuje*).

A year with a period before a small letter was given the ending of the word
behind it (*1995. osnovan* devedeset peti). It is the ordinal of *godine*, in the
case of the word before it: *klub je 1995. osnovan* devedeset pete, *u 1995.*
petoj, *za 1995.* petu, *sezona 1995.* peta. In Slovenian it stays a cardinal.

Ordinals that share a noun have its ending together, across commas (*1., 2. i 3.
razred*), a slash (*24./25. prosinca*, with the short pause of a date), a
conjunction with words behind it (*krajem 19. i početkom 20. stoljeća*) and the
letter of a class (*3. b razreda*). A range with a decimal says *do* (*0,5-1 ml*),
a whole number in it agreeing with the noun, which the decimal has in the genitive
singular: *dvije do dva zarez pet godine*, *eno do ena cela pet leta*. So does one
with its currency in front (*€5–10* pet do deset eura). Four groups up to 255
are an address (*192.168.100.200*).

The commands in *-ite* and the verbs behind 1 and 2 were chosen on hrLex 1.3 and
srLex 1.3 by frequency; the Slovenian commands are those of the table of finite
verbs from Sloleks 3.1. Old engine against new on 324,000 sentences with a number
(OPUS: SETIMES, EMEA, hrenWaC, KDE4, GNOME, TED2020; UD Croatian and Serbian SET;
SUK 1.1): 4,202 Croatian, 1,638 Serbian, 3,149 Bosnian and 46 Slovenian sentences
moved. Every kind of change was read, the years in samples; what was wrong among
them was corrected. Of the 8,867 sentences of SUK 1.1 nine moved, all to the right
reading. Not covered: programs whose name is not in the list, a range of prices
with a scale behind it (*$5–10 milijuna*), rarer verbs behind 1 and 2.

**What a number agrees with (2026-12-25, I-155 to I-169).** The ordinal behind the
part of a law agrees with that part and not with the word after it: *Stavak 1.
primjenjuje se* stavak prvi, *u članku 5. mijenja se* petom, *iz točaka 1. i 2.*
prve i druge, *članci 8. i 9.* osmi i deveti; behind a preposition the plural has
its case, *u člancima 5. i 6.* petom i šestom, *propisano člancima 5. i 6.* petim i
šestim. A list names what is numbered itself behind such a word (*član 3.
bataljona* trećeg, *završni stavak 9. simfonije* devete). Without such a word a
verb leaves the cardinal (*7. naglašava* sedam), but for a rank and a ruler (*Klub
kao 3. ulazi, Karlo 5. bio je car*).

Nouns whose last letters are also an ending's (*problem, tim, razlog, broj, zima,
programa*) are named, from hrLex and srLex by frequency: *1. problem* is prvi, not
*prvem*.

A number of four digits with a period is still a year, but for anniversaries
(*1700. godišnjica* tisuću sedamstota), places (*na 1050. mjestu*) and what is
counted up to a round number (*1000. korisnik*). *Godina* behind it is the
nominative (*školska 2023./2024. godina* treća, četvrta), and the genitive plural
only for decades: *početkom 1990. godina* devedesetih, *1960-1970. godina*.

A range of clock times with a hyphen is read as with a dash (*8:30-16:00* osam
trideset do šesnaest nula nula, Slovenian *od 8:00-16:00* od osmih do
šestnajstih), one with periods where a word of time stands by it. A range with the
unit on both numbers says *do* (*10%-20%*). Classes and seasons joined by *i*
share their noun: *učenici 5. a i 5. b razreda* petog a i petog b, *u sezoni
2019./20. i 2020./21.*

The lists of verbs and nouns are from hrLex 1.3 and srLex 1.3 by frequency. Old
engine against new on 994,495 sentences with a number (the corpora named
above): 3,998 Croatian, 618 Serbian, 163 Bosnian and 106 Slovenian
sentences moved. Every kind of change was read, and three rounds of reviewers tried
to break the rules with sentences of their own.

**The number of an article at the end of a sentence (2026-12-25, I-170).** By the
maintainer's decision the number behind a label is the ordinal there too: *Vidi
članak 5.* članak peti, *Prema članku 12. Odluke se donose* dvanaestom. The period is
then the ordinal's and the sentence's at once, so it stays in the text and ends the
clause. It is the ordinal's alone, and is dropped, before a comma, a semicolon or a
colon, in a bracket that a small letter or another mark follows, and where a small
letter follows a dash, a bracket or a quotation mark: *Radnik (članak 5.) ima, članka
5. (u daljnjem tekstu), Članak 10. – stavak 2.* That holds for years and lists too
(*(2012. i 2013.) na području*). The cardinal stays where there is no period (*članak
5*, *članci 5 i 6.*), where the number says how many there are (*Broj članova 5.*), for
a year (*Objavio je članak 2019.*) and in a section (*točka 3.1.*).

An abbreviation (*čl., st., toč., tač., t.*) does not show its case, so it takes the
case of the label before it (*iz članka 5. st. 2.* drugog; the genitive where that is
the smaller part, *st. 2. čl. 5.*), else what the words before it ask for. Those were
measured on the words written out, which do show it (*članak, članka, članku,
člankom* and *član, stav, stavak* before a number in the corpora named above): *na*
governs the accusative 36 times (*poziva se na, s obzirom na, u odnosu na, amandman
na*) and the locative 10 times, all but a few of them behind *temeljiti* and
*zasnivati*; behind *predviđeno, propisano, utvrđeno, određeno, definirano,
obuhvaćeno* stands the instrumental, behind *se, je, da, posebno, njegov* the
nominative, behind a noun the genitive. In the middle of a sentence the abbreviation
had taken its ending from the word behind the number (*Prema čl. 5. radnik* peti).
In a list of citations each article has the case of the list, past the names of laws
and their brackets (*Na temelju čl. 35. Zakona o upravi (NN 33/01) i čl. 20. Statuta*
dvadesetog). In an amending act the last label is the subject (*U čl. 5. st. 2.
mijenja se i glasi* drugi).

The corpora have next to no abbreviated labels, so the rules were checked on the
labels written out in them: each was abbreviated, and its number compared with the
engine's reading of the whole word. In sentences that had not been used while the
rules were written, 6,538 of 6,847 numbers read the same, before the change 1,206
(5,343 better, 11 worse). What is left is mostly an abbreviation whose case nothing
near it shows, and verbs and adjectives missing from the lists.

*Stavka* is an item in Croatian too, and its nominative and accusative are spelled
like the genitive and dative of *stavak*. It is the paragraph behind another label or
a preposition of that case (*iz članka 5. stavka 2.*, *točki (b) stavku 1.*), the item
behind a comma, an adjective or a verb (*Račun, stavka 5.*, *Osporavam stavku 3.*).

On the 994,495 sentences with a number 3,429 moved, none of them Slovenian.

**Agreement across words, ranks and results (2026-12-26, I-173 to I-189).** A preposition
governs every counted phrase that *i, ili, te* or a comma joins to the first: *s 1 retkom
i 1 stupcem* s jednim retkom i jednim stupcem, Slovenian *z 2 vrsticama in 3 stolpci* in
tremi stolpci. A 1 before a genitive is *jednog* without a preposition too (*Instaliranje 1
dodatka, Imam 1 psa*, Slovenian *cena 1 ure* ene), by lists from hrLex 1.3 and srLex 1.3
and, for the Slovenian nouns in *-e*, by endings and exceptions measured on Sloleks 3.1;
a noun that is also a feminine nominative (*lista, snimka*) stays *jedna*. Before a unit the
1 has the case of the preposition (*od 1 €* jednog eura, *za 1 min* jednu min); in
Slovenian 1 and 2 have (*od 1 min* ene, *z 2 GB* dvema), and from 3 on the number before an
abbreviation is plain, as before.

An ordinal is one before what it ranks by (*3. po veličini grad* treći, *Ona je 2. po
redu* druga), before a second one (*s 24. na 25. prosinca* dvadeset četvrtog) and, as a day,
before a verb in the first person (*Od 1. radim* prvog). An ending written on to a number
makes one word with it: *90-ih* devedesetih, *10-ak* desetak, *5-ero* petero; Slovenian
*4-ih* is the cardinal *štirih*, *90-ih* devetdesetih.

A dash between two small numbers that do not rise is a result and silent (*3–1* tri
jedan), unless a unit or *od* makes it a range (*22–6 h*). Two numbers of three digits with a
hyphen are a range where they rise and a unit or a counted noun follows (*200-250 ml*);
*716-844* stays two numbers. A hexadecimal number is read digit by digit (*0x80070005* nula
iks osam nula nula sedam nula nula nula pet).

Old engine against new on 900,562 lines in the three languages (the corpora named above):
5,186 Croatian, 4,771 Serbian and 990 Bosnian ones moved, and 3,088 of 618,227 Slovenian
ones. The kinds of change were read, the frequent ones in samples.

**What a number counts (2026-12-28, I-203 to I-213).** Behind 21, 31 and every other
number that ends in 1 but 11, Croatian, Serbian and Bosnian have *jedna* only before a
feminine noun: *dvadeset jedna kuća*, but *dvadeset jedan učenika*. The form in *-a* is a
feminine nominative or a genitive, so the gender is told by lists and by the longest of 64
endings, found on the nouns and adjectives in *-a* of hrLex 1.3 and srLex 1.3. By their
frequency it is right for some 96 of 100. Behind such numbers in the transcripts of
ParlaSpeech 3.0 (Croatian and Serbian) 498 nouns in *-a* stand, 282 of them feminine,
and it is right for 491. The feminine nouns the endings had wrong (*21 torta, sala, licenca*; I-230)
are listed, 415 of them, chosen by hand from those in the two lexicons. The genitive plural in *-i* is feminine as well: *traje dvadeset
jedna sekundi, od dvadeset jedne sekundi*.

A number agrees also when its unit is written on to it (*2min* dvije min, Slovenian *dve
min*), before a half (*2 i pol godine* dvije i pol, *1 i pol godinu* jednu i pol; *2 i pol
sata* dva i pol), as the second one of a product (*3x1 tableta* tri puta jedna) and behind a
sign that is no letter (*•1. mjesto, ≥2 godine*). The first number of a range has the case of
its preposition before a sign and an abbreviation too (*od 1 do 2 €* od jednog do dva eura,
*od 1 do 2 kn* od jedne do dvije kn). Serbian *min* is masculine as *minut* is (*dva min*).

A number of up to two digits before *st.* is the ordinal of a century in the case the word
before it asks for (*iz 18. st.* iz osamnaestog, *u 20. st.* u dvadesetom, *početkom 19.
st.* devetnaestog; Slovenian *v 18. st.* v osemnajstem), but not before another number (*5.
st. 2.*, a law's). In Croatian, Serbian and Bosnian the abbreviation is read out (*iz
osamnaestog stoljeća*; I-215), and since 29 December 2026 in Slovenian too (*iz osemnajstega
stoletja*, *v enajstem stoletju*; the tester, I-330). In Croatian, Serbian and Bosnian *br.*
before a number and the academic titles are read out as well (*u broju pet*, *doktorica znanosti
Ana Horvat*; I-332, `written_out.rs`), *str.* with a number (*otvori stranicu sedam, na stranicama pet
do sedam, ima dvjesto četrdeset stranica*, in Serbian *otvori stranu sedam*; the maintainer, 30 December 2026,
I-348), and since 30 December every title or form of address before
a name (*s doktorom Horvatom, gospođa Kos, crkva svetog Marka*) and *npr., itd., itsl., tj., odn.,
cca, i sl., i dr.* (I-336). Slovenian has its own (I-340, `languages/sl/written_out.rs`; the forms from
Slovenski pravopis 2001 on Fran): *z doktorjem Novakom, z doktorico Novak, gospa Kos, cerkev svetega
Marka, na primer, in tako dalje, o tako imenovani slabi banki*. Of 249 titles before a name in SUK
1.1, whose tags give the gender and the case, 238 are read so. *št.* and *str.* are said in full with a
number (I-346): *Glej številko pet na strani sedem*, *hiša številka dvanajst*, *na straneh pet do sedem*
(SP 2001: *številka*, *stran strani, straneh, stranmi*), all 70 of SUK read; every other abbreviation is read as it is written. *65 m²* is *65 metara
kvadratnih* there (`metres.rs`). Slovenian *1 in pol* agrees as *2 in pol* does: *en in pol metra*,
*pred eno in pol ure* (I-338), as the tester confirmed. SSKJ explains *poldrugi* by
*en in pol*, and the parliament's records have *samo en in pol metra*.

A Roman numeral up to 39 is read as the ordinary number (28 December 2026, I-218, I-220):
*u XIX. stoljeću* u devetnaestom, *II. svjetski rat* drugi, *Glava III. Ustava* glava treća,
*Rocky II* dva. It is written in digits before the numbers are read, so it has the grammar of
*2. svjetski rat*. A single *I, V, X* is mostly a word or an initial (*I. Kant*, the Slovenian
*V Ljubljani*), and counts only with its period before the noun of an ordinal, behind a part
of a book, or behind a ruler. Rulers and popes have the ordinal in every case (*Ivana Pavla
drugog, Elizabeti drugoj, z Janezom Pavlom drugim*), by a list of names; a name that anybody has
(*Ivan V. uhićen je*) only where the sentence speaks of rulers. In 28 encyclopedia articles on
rulers, popes and wars in the four languages 1,189 numerals are read so and 17 stay letters,
5 of those rightly (*Panzer V*). In SUK 1.1 and the transcripts of two parliaments every single
letter that is a word or an initial stayed.

A numeral that is also a word or an initial is a number only where something beside it says so
(28 December 2026, I-224 to I-229): *VI* the pronoun (*Kako ste VI danas?*), *I* the conjunction in
a title (*Knjige I Filmovi*), *IV* the intravenous drip (*IV terapija*) and the letters of a number
plate (*ZG 1234 IV*) are read as written, *VI razred, Glava I Opće odredbe, IV kvartal, Rocky IV,
Galaxy S IV* as numbers. A first name with an initial is a ruler only where its own sentence
speaks of rulers, and never with an age behind it (*Ivan V. (34) iz Kraljevice*). In 15,804
sentences with a number or a numeral from hr500k 2.0, SETimes.SR 2.0 and SUK 1.1 no ruler was lost;
10 Croatian ones moved, each for the better (*Galaxy S III modela* was *trećeg modela*).

*Sv.* and *svj.* before *rat* are passed over by the ordinal (*u II. sv. ratu* u drugom sv. ratu,
Slovenian *po 2. sv. vojni* po drugi; I-232), a number behind a part of a law has the part's case
before *ovoj, ovom, ovog* (*u Prilogu II. ovoj Uredbi* drugom, *Dio 2. ovog zakona* drugi; I-231),
and *15-ogodišnjak* is *petnaestogodišnjak* (I-233).

Old engine against new on 60,000 pieces with a number from each parliament's transcripts
and the 8,867 sentences with a number of SUK 1.1: 51 Croatian, 5 Serbian and 2 Slovenian
ones moved, and every one was read.

**Currency amounts (2026-11-09).** The shared number normalizer now recognizes
monetary structure before the phone/identifier and grammatical fallback rules.
A capital label (*Stanje 2.150,00*) and the account-number guard (*Račun
2.150,00*) previously prevented thousands grouping, although a preceding minus
hid that context and let the amount read correctly. Clear grouped decimals now
read consistently: *dvije tisuće sto pedeset zarez nula nula*. The capital-name
and telephone guards apply to space grouping; dotted thousands also work after
labels without a fractional part.

Sources: [CLDR UTS #35, number format patterns](https://unicode.org/reports/tr35/tr35-numbers.html#Number_Format_Patterns)
distinguishes grouping from the decimal mark and defines positive/negative
prefixes and suffixes, including accounting parentheses. Its
[Croatian locale data](https://github.com/unicode-org/cldr/blob/main/common/main/hr.xml)
uses decimal comma, grouping dot, and a suffix currency; [Hrvatski pravopis,
Zarez](https://pravopis.hr/pravilo/zarez/60/) specifies the decimal comma.
The parser accepts the foreign display formats applications also supply:
`$2,150.00`, `2.150,00 €`, `EUR 2150.00`, `2 150,00`, NBSP/narrow NBSP/thin
spaces, and straight/curly apostrophe grouping (`2’150.00 EUR`). Group sizes
must be three, with one to three digits in the first group. This is a reader,
not an exhaustive implementation of all CLDR locales: Indian 3/2 grouping,
other currency signs/codes and ambiguous malformed amounts keep the ordinary
number path. A lone dot before three digits is grouping; a lone comma before
three digits remains decimal except for a marked dollar amount (`$2,150`).
Mixed `2,150.00` and `2.150,00` identify the decimal mark from their structure.

Both prefix/suffix `€`, `$`, `EUR`, `USD` are read as the currency noun after
the value. Existing hr/sr/bs/sl unit agreement and Slovenian decimal grammar
are reused. The parser keeps exact digit strings, including `.00` / `,00`
and leading fractional zeros, with no floating-point conversion or rounding.
Whole-number mode reads cardinal values; digit mode reads the digits without
speaking thousands separators. Hyphen-minus and Unicode minus become *minus*,
including `-$2,150.00`, `$-2,150.00`, `2.150,00- €` and `2.150,00 €−`;
`($2,150.00)` is negative, while `(2.150,00)` alone is ordinary parentheses.

A hyphen or a minus behind the currency is the amount's (`2.150,00 €-`,
`2.150,00 € -`) unless the text goes on behind it: with a word, a number or a
dollar sign, as from the beginning, and since 2026-12-24 (I-98) also with a
bracket or a quotation, *Karta 20 € - (novo)*, *20 EUR - "akcija"*, which were
read as *minus dvadeset eura*. Hrvatski pravopis writes the dash with a space
on both sides ([Crtica](https://pravopis.hr/pravilo/crtica/69/)), and a hyphen
is often typed for it. The end of a line ends the amount as the end of the
text does, so the rows of a statement keep their signs, and so do a cell of a
table and an amount before a closing bracket or a straight closing quotation
mark. A bracket set off by a space from a minus written on to the currency is
a remark about the balance: `2.150,00 €- (dug)` is negative. A typographic
quotation mark is what a straight one is (I-118, below): *„Stanje 20 €-“* is
negative, *Karta 20 € - „akcija“* is not.

A hyphen or an en dash **before** an amount is its sign only where it is
written on to it, or where nothing stands before it (2026-12-24, I-106; the
maintainer's report: *Karta €20 - €30* was read as *dvadeset eura minus
trideset eura*, which is a subtraction to the ear, where a range is meant).
The same source separates the two: the minus is written on to its number, the
dash has a space on both sides. Read without a *minus*, in every language and
in both number modes:

- a dash with a space on both sides and text before it: *€20 - €30*,
  *20 – 30 €*, *Pizza - 8 €*;
- a hyphen or an en dash written together with an amount before it and a
  currency beside it: *€20-€30*, *20 EUR-30 EUR*, *20-€30*;
- an amount in brackets with text before it: *Pizza (8 €)*, *100 $ (92 €)*,
  *Karte (€20 - €30)*. Accounts write a negative amount in brackets, on its own.

"Text before it" (`stands_behind_text()`) is a letter, a digit, a currency, a
percent or degree sign, a closing bracket or quotation mark, the end of a
sentence or an emoji (not the older signs that serve as bullets, ✓ or ➤), on
the same line and with one space at most between. After anything else the
amount is negative as before: at the start of a text or a line (*- 30 €*,
*(30 €)*), after a colon, a comma, a bullet or the bar of a table, after two
spaces or a tab, with which a screen reader ends an item and a table its cell,
and after its own currency (*$ - 2,150.00*, *$(2,150.00)*). So are *Konzum
-30,00 €* and *€20 -€30*, and the minus sign itself (U+2212) is always one. A
hyphen that is an item or a cell of its own (*Pizza*, *-*, *8 €*) is no sign,
the last one of a row included, nor is that of an arrow (*939 € -> 799 €*).
The price of the rule: *Konzum - 30,00 €* and *Konzum (30,00 €)* in one line
of a statement lose their minus (the maintainer's decision).

A price without cents is often written with a dash in their place, *8,- €*,
*1.250,- €*, *8,-- €*, *8,– €*, *8.- €*, *€ 8,-* (2026-12-24, I-108). The mark
is silent and the amount is the one without it, with the noun's case, the sign
and the dashes around it by the rules above (`no_cents_end()`); until then the
currency was left behind a pause, and *8,- € - 10,- €* took the first € for the
second amount's and read a *minus*. It counts as text before a dash or a
bracket, so in *8,- - 10,- €* the second is not negative. A number with the mark
and no currency the reader knows (*Kava 8,-*, *8,- KM*) stays as it was, with
the comma's pause.

Between a number without a currency and the amount stands the short pause of
clock times: *Soba 300 - 50 €* and *Soba 300 (50 €)* give *tristo* and *pedeset
eura*, which without it are the very samples of 350 euros. A range written
together with its currency behind it keeps its *do* (*20-30 €*).

Numbers without a currency follow the same rule where they are read digit by
digit, since only that mode reads their minus here (2026-12-24, I-111; until
then *8:00 - 16:00* was *osam nula nula minus jedan šest nula nula*): a hyphen
or an en dash with a space on both sides and text before it is a dash. Between
two numbers it leaves the short pause, since *20 - 30* would be the samples of
2030. *Temperatura -5*, *20 -30* and *- 5* on its own keep their *minus*.

The review of that change found neighbours of the rule, corrected with it. The
sign or currency an earlier amount was read with is not taken for the next one,
so in a row of a table *1.000 €* and *(500 €)* the second is negative (it was
positive in word mode). A minus between an amount and its currency (*30,00-
EUR 24.12.2026.*, *2.150,00- €* and a balance behind it) belongs to that
amount; only in *20 - EUR 30* and *20-$30* is the currency the next number's
(`is_next_prefix()`), unless that is a date, a time, a percentage or a
telephone number. A minus written on to the currency at the end of a cell
or an item is the amount's (*30,00 €-*, tab, *5 kom*). *-EUR 30* is minus
thirty euros, and *(+20 €)* is not negative.

A minus, currency noun and decimal word are emitted before punctuation
segmentation, so the engine's punctuation processing cannot silence them.
A host must still supply those characters; symbols removed before synthesis
cannot be reconstructed. Tests cover the supplied Croatian balances, all four
languages, both number modes and renderers, and preservation of dates, times,
IP addresses, ranges and the telephone grouping above.

**Short pauses inside a clause: clock times, dates, cell addresses
(2026-11-10).** A listener's report: a screen reader says a spreadsheet
cell's contents and then its address, and with no pause between them
"Marjan A17" sounds like "Marijana 17"; a clock time should have a little
pause after each colon, so that the hours, minutes and seconds are told
apart; dates should be read alike written together and with spaces.

What the engine did. `A17` became *A sedamnaest*, and the front end took the
A for the conjunction *a*: an unstressed proclitic leaning on the number
(phones `m'arjan a sed'amnaest`), with no boundary before it. The same
happened to every vowel letter (`I5`, `O2`, `U21` with the preposition *u*),
and at the head of a clause `S22` and `K5` began with the prepositions *s*
and *k*. A time was the plain words *dvanaest trideset*; *dvadeset tri
pedeset devet* is 23:59 or 20 3 50 9. A date written together and one written
with spaces were the same words already (the same samples: both forms go
through `parse_date()`), so the difference the listener heard is not in the
engine; what was wrong with dates is listed under "Dates" below.

The marks. The number converter cannot make a pause or a letter itself, so it
leaves two characters in the text (`src/common/text/marks.rs`). They are
Unicode noncharacters, set aside for a program's internal use, so no host's
text has them; a private use character can come from an icon font in a
button's label:

- `MINOR_BREAK_MARK`, U+FDD0, written as a word of its own (`part_break()` in `src/common/text/numbers/scan.rs`):
  a short pause before the next word. `time_to_words()` writes it between the
  hours, minutes and seconds (every path that reads a time: `12:30:45`,
  `24:00`, `u 8.30`, `od 8.30 do 16.00`, Slovenian `ob 8.30`; *ob 17:00* is the
  one word *ob sedemnajstih* and has none), `date_to_words()` and the dates of
  `number_at()` in each language's `numerals.rs` between the day, month and year
  (`10.11.2026.`, `10. 11. 2026.`, `5.3.`, the right side of `15.–20. 3.`), and
  `mark_cell_address()` before a cell's address.
- `LETTER_CODE_MARK`, U+FDD1, right after the letters of a designation: they
  are letters, not the words they spell.

A designation (`code_begin()`) is one or two capital letters of the English
alphabet glued to a number of up to seven digits without a leading zero, with
the start of the text, a space or a sign of a formula before the letters
(`A17`, `B2`, `AB120`, `F5`, `A4`, `S22`, `U21`, `PS5`, `H2O`, `A4-format`,
`=A1+B2`, `A1:B5`). Left alone: small letters (`u20:03` is the preposition
glued by a host, `5kg`), three letters (Excel's columns reach XFD, but in a
text such a word is far more often a name with its own reading: `TOP10`,
`WIN11`, `HRT1`), the continuation of a longer designation (`R2-D2`'s D2,
`PS/2`), a time or a decimal after the letters (`U20:03`, `V1.5`). The
address *stands alone* when the end of the text, a space, a period or a sign
of a formula follows the digits; only then can it have the pause.

The pause before an address (`follows_an_item()`): when a word or a number
stands before it in the clause (`Marjan A17`, `1250 C3`, `A1 B2`, `"Marjan"
A17`; NVDA ends every item with two spaces and the driver joins them with a
third, so its text is `Marjan   A17  `). None at the head of the text or of a
clause (`A17`, `Marjan, A17`, `10.11.2026. A17`), after a preposition or
conjunction of the four languages (`leans_on_next()`: *u A1, od A1 do B5, A1 i
B2, v A1*), in a range or formula. The address said first (`A17 Marjan`) has
no pause after it, except before a number: `A20 5` is the cell A20 with a 5
in it and not A25.

The front end. `tokenize()` turns the marks into `Word::break_before` (the
next word) and `Word::code` (the letters before the mark, two at most).
`expand_words()` reads a designation's letters before every other rule: one
letter follows the spelling mode like any lone letter (*bə* by sounds, *be*
by names; q, x, y by name; w as *duplo ve* / *dvojni ve*), a vowel letter is
its name, a full stressed word (`m'arjan 'a sed'amnaest`), two letters are
spelled by their names (`NA5` *en a pet*, `AB12` *a be dvanaest*, where `NA`
alone is the word *na*); `leaning_preposition()` never takes such a letter
(S22, K5, Slovenian V5, Z3). The pause moves to the first word made of the
token (a spelled designation, the *ena* of a Slovenian *enaindvajset*), and
`finish_utterance()` sets `Phone::break_before` on that word's first phone,
never on the first phone of the clause.

The rendering. A comma at these places would end the clause: its own melody
and, worse, its own context for the front end ("u dvanaest, trideset u
uredu" asks which thirty is in the office). So the front end still reads the
clause whole, and the synthesizers split the *utterance*:
`split_at_breaks()` returns the parts between the pauses, words and
syllables counted from each part's start, and both renderers
(`FormantSynthesizer::synthesize_clause()`, `ConcatSynthesizer::synthesize_clause()`)
render them one after another, so the sounds before a pause end as they do
before any pause (a released final stop, a fading vowel) and the sounds after
it start as at the head of a clause. Between the parts stands a silence of
**half the user's comma pause**, shorter by the square root of the rate when
speech is fast (`minor_break_pause_ms()`, `MINOR_BREAK_PAUSE_PERCENT` 50: 50
ms at the default 100 and rate 1, 35 ms at 2x, 29 ms at 3x, 25 ms at 4x;
`Engine::synthesize_clauses()` passes it). A clause pause is a length the
user sets and keeps at every rate, but this pause stands inside a phrase, and
at a screen reader's rate a fixed one was as long as a syllable; the square
root is how the formant transitions and the segments' floors shrink, so the
pause stays longer than a stop's closure at 3x and can still be heard. It
was the whole comma pause in the first build and 65 % of it in the second,
and the listener's answer both times was that the cases sounded better and
the pauses were still too long. The parts' prosody:

- a part before a pause is `ClauseKind::Continuation` with
  `Utterance::minor_break`: `MINOR_BREAK_MOVEMENT` 0.45 of a comma's boundary
  movement (a fall of 0.7 semitones after the last accent, a rise of 1.1 on
  the last syllable; a comma 1.5 and 2.5) and the last syllable lengthened by
  `MINOR_BREAK_STRETCH` 1.15 (a comma 1.30, the end of a sentence 1.40);
- a part after a pause has `Utterance::continued`: its first accent moves
  like one inside a clause (2.6 semitones, not the 3.4 of a clause after a
  comma or the 4.5 of a sentence), without the raised sentence onset and
  without the wh-question's peak on the first word;
- the last part keeps the clause's kind, and a yes/no question's focus word
  stays in the part it is in.

Singing presets ignore the pauses: their rests are the song's. Measured for
Zvonko at the default comma pause of 100 ms, the silence where the pause
stands (the pause and the fade around it): in "Marjan A17" 62 ms at rate 1,
44 ms at 2x and 39 ms at 3x (with the whole comma pause 112 ms at rate 1;
with 65 % of it, unscaled, 77 ms at rate 1 and 74 ms at 2x);
in "12:30", where the pause meets the closure of the next t, 98, 79 and 72
ms. The longest silence of the old engine's reading, as in "Marijana 17", is
the closure of a t, 56 ms at rate 1. "Imam novi stan" ends 6 semitones
under the middle of the voice as a sentence (90 Hz), 1 under it before the
short pause (117 Hz) and on it before a comma (121 Hz).

A recognizer as the listener (faster-whisper "small", Croatian, the phrase in
the carrier "U ćeliji piše ...", Zvonko at 1.0x; old engine → new engine):
*Marjan A17* "Marjana 17" → "Marjan, a sedam naest"; *Ivana A2* "Ivan a
dva" → "Ivana A2"; *Zagreb A4* "zagreba četili" → "Zagreb A4"; *Stjepan I5*
"stjepani pet" → "stjepan, i ped"; *ukupno B12* "u kupnobu 12" → "ukupno, ba
12"; *Vrijeme je 8:15:30 točno* "još sam 15-30 točno" → "je osam, pet naest,
30 točno". The first is the listener's own report word for word. At 1.7x and
for Josip the recognizer is too noisy to say anything either way.

Dates (hr, sr and bs unless noted; found while the date paths were read for
the pauses, each covered in `src/common/text/numbers/tests.rs`):

- The period after a date's year is the ordinal's, as the orthography writes
  it (*10. 11. 2026.*), and before a lowercase word it ends no sentence
  (`date_period_end()`, the line `silent_dot_end()` draws for *7. listopada*):
  `10.11.2026. godine`, `Rođen je 10.11.1985. u Zagrebu`, `od 1.12.2026. do
  5.12.2026.` fell to the bottom of the voice and paused after the year.
  Before a capital, a number or the end it is the sentence's as before.
  Slovenian writes no period after the year and is left as it was.
- Leading zeros: `05.03.` was *nula pet točka nula tri* (also in Slovenian,
  *nič pet pika nič tri*), `Danas je 07.10.2026.` had the genitive of the
  shared path instead of *sedmi deseti*, `u 08.30` was no time. A two-digit
  number with a leading zero before a period now reaches the date and time
  rules of `number_at()` in `{hr,sr,bs}/numerals.rs`; in Slovenian only a date without a year does.
  `007`, `05.03` without the final period and `05.000` are read as before.
- A day and a month before a conjunction: `od 1.12. do 5.12.` was *od jedan
  točka dvanaest. do petog dvanaestog*, because two ordinals before *do, i,
  ili* are an enumeration (*1. 2. i 3. mjesto*, which stays one). Written
  together they are a date, and written apart they are one when another date
  follows the conjunction (`od 1. 12. do 5. 12.`, `7. 10. i 8. 10.`;
  `parse_day_month()`, `date_at()`; also Slovenian).
- A hyphen after an ordinal's period stands for the dash: `10.-15.11.2026.`
  (*desetog do petnaestog jedanaestog ...*), `3.-4. mjesto`, `1991.-2000.`
  were read with the period and the hyphen left in the text.

**Every written form of a date (2026-11-18).** A listener asked that a date
be read as a date however it is written. The dotted forms were (`18.11.2026`,
`18. 11. 2026.`, with or without the final period and leading zeros); the
others were not: `18/11/2026` and `2026/11/18` were plain cardinals,
`18-11-2026` and `2026-11-18` half a range (*... jedanaest do dvije tisuće
...*), `05/03/1985` and `05-03-1985` telephone numbers, `18.XI.2026.` *osamnaest
točka ksi točka ...*, `18. XI. 2026.` three sentences, and a no-break or thin
space after the periods, as typeset text has it, broke the date. The forms are
those of the lists of national date formats (Wikipedia, "List of date formats
by country"; "Date and time notation in Croatia": *17. 3. 2018.*, *17. III.
2018.*) and of ISO 8601.

`dates::normalize()` (`src/common/text/numbers/dates.rs`) rewrites them into
the dotted form before the numbers are read, in both number modes, so every
form has the words, the cases, the pauses, the nominative after *Danas je* /
*Danes je* and the silent period after the year of the dotted one, in all four
languages, and is taken before the telephone numbers and the ranges:

| written | read as |
|---|---|
| `18/11/2026`, `18/11/26`, `18-11-2026` (also the non-breaking hyphen) | `18.11.2026`, `18.11.26` |
| `2026-11-18`, `2026/11/18`, `2026.11.18` | `18.11.2026` |
| `2026-11-18T10:30` | `18.11.2026 10:30` |
| `11/18/2026` (the second number is no month: the month is first) | `18.11.2026` |
| `18.XI.2026.`, `18. XI. 2026.`, `18/XI/2026`, `18-XI-2026` (I to XII, capitals) | `18.11.2026.` |

A no-break or thin space after the periods is an ordinary one by then ("The
spaces beside a number" above).

Left alone: a day and month without a year written with slashes or hyphens
(`1/2`, `24/7`, `50/50`, `10-15`, `2-3 dana`), a two-digit year with hyphens
(`10-12-14`), a Roman month without a year (`1. I. Kant`, `5. V.`), a year
first written with spaces, numbers glued to more groups or to a letter
(`1/2/2026/3`, `2026-11-18-4`, `A18/11/2026`), a day over 31 or a month over
12, and a number after *telefon, tel, mob, faks*. `parse_date()` no longer
takes the first three groups of a longer dotted number: `10.10.10.10` was
*desetog desetog desete točka deset*.

In Croatian, Serbian and Bosnian the year after a month's name is the ordinal
of *godine*, as in a numeric date: `7. listopada 2026.` is *sedmog listopada
dvije tisuće dvadeset šeste* with or without the period (the cardinal until
now unless *godine* followed; `number_at()` of `{hr,sr,bs}/numerals.rs`, after
a month in the genitive). Slovenian reads the cardinal year, as before, and
`Danes je 07.10.2026` now has the nominative like the date without the zero.

**NVDA.** The report came from NVDA: `18.11.2026` was heard as plain numbers
while `18. 11. 2026.` was a date. NVDA processes the symbols of a text by the
table of the language being spoken before the synthesizer gets it, and at the
punctuation level "none" a symbol that is not preserved becomes a space.
NVDA's Slovenian table redefines the "decimal point" pattern as the comma, so
a period between digits is the plain symbol `.`: Laprdus received `18 11
2026`. The Croatian, Serbian, Bosnian and English tables preserve it, but
every table drops the slashes of `18/11/2026`, and the Slovenian one the
hyphens too. An add-on's symbol dictionary cannot define a pattern
(`allowComplexSymbols=False` in NVDA's `characterProcessing.py`), so the
add-on registered a filter of the speech sequence
(`speech.extensions.filter_speechSequence`, NVDA 2024.2 and later, applied
before the symbol processing). An older NVDA has no such filter; there the
add-on put the same rules in front of NVDA's `processText()` (below, "NVDA
before 2024.2"). Since 2026-12-29 the rules stand behind the user's speech
dictionaries in every NVDA, in front of `characterProcessing.processSpeechSymbols()`
(ISSUES.md I-283), and only the soft hyphens go before the dictionaries.

The filter was the synth driver's until 2026-11-23, when a tester reported
that through the SAPI5 voices dates were read in Croatian and not in
Slovenian: NVDA's SAPI5 driver processes the symbols by the token's language
too, and the driver's filter was not there. The installed SAPI5 engine read
`18.11.2026` and `18. 11. 2026` to the same samples through "Laprdus
Slovenian"; only `18 11 2026` was not a date. The **global plugin** now
registers it (`globalPlugins/laprdus/__init__.py`), and it works whenever
Laprdus speaks: through its own NVDA driver, and through NVDA's SAPI5 driver
(`sapi5`, `sapi5_32` in a 64-bit NVDA) with a Laprdus voice. For each text
Laprdus speaks it

1. writes a date with slashes, hyphens or a Roman month as `18. 11. 2026`,
   the form NVDA leaves alone (`spaced_dates()` in
   `globalPlugins/laprdus/_dates.py`, the shapes of `dates.rs`: change the two
   together), only where NVDA does not speak the separator at the user's
   level (slashes and the periods of a Roman month below "some", hyphens below
   "most": where the user asked to hear *kosa crta*, NVDA says it as before);
2. writes every period between two digits as a one dot leader (U+2024),
   which no table of NVDA names, wherever NVDA's table would not keep the
   period, at every level: from "some" up the Slovenian table says *18 pika 11
   pika 2026*, while the Croatian table keeps the period at every level, so
   Croatian never heard the name there either. Whether a table keeps it is
   asked of NVDA (`processSpeechSymbols(locale, "0.0", level)` must give
   `0.0`): in practice Slovenian alone. The engine reads a one dot leader
   between two ASCII digits as the period again, first thing in
   `Engine::preprocess()` (`restore_carried_signs()` in
   `src/common/text/numbers/mod.rs`), so dates, `ob 8.30`, `od 8.30 do
   16.00`, `3.14`, `132.457` and addresses reach every number rule as written:
   Slovenian gets the text Croatian gets. The decimal comma, of which the
   Slovenian table makes the word *celih*, goes the same way (U+066B).

Since 2026-12-26 the filter carries the other signs a number is read by as well
(`_signs.py`): with the punctuation off NVDA drops the periods of *1., 2. i 3.
razred* and *2023./2024.*, the slash of *1/2* and the sign of *20 °C*, and at
every level it says *minus* for the hyphen of *10.-15. svibnja* and *10%-20%*.
Each is written as a character no table of NVDA names, and the engine reads it
as the sign again. Which signs are named is still the user's punctuation level:
a lone *20 %* is NVDA's. The table of signs and levels is in
`.claude/rules/numbers-dates.md`.

The filter follows NVDA's automatic language switching (`LangChangeCommand`,
as `speech.speak()` works out each stretch's language), and through SAPI5 it
leaves alone a stretch that SAPI gives another vendor's voice of a language
Laprdus does not speak. NVDA's Slovenian table also drops the hyphen and the
em dash below "most", which the Croatian, Serbian, Bosnian and English
tables preserve: the add-on's mandatory Slovenian symbol dictionary
(`locale/sl/symbols-laprdus.dic`) preserves them too, so `2-krat`,
`10-letnica`, `2-3 dni` and `1991-2000` keep their hyphen (with every
synthesizer that speaks Slovenian in NVDA). Tests:
`a_date_is_read_in_every_written_form` (all fifteen forms in all four
languages) and `a_one_dot_leader_between_digits_is_a_period` in
`src/common/text/numbers/tests.rs`, the date rows of `tests/formant.rs` and
`a_period_nvda_carries_as_a_one_dot_leader_is_a_period`,
`tests/nvda/test_global_plugin.py`, `test_carried_periods_and_the_settings_file`
in `tests/nvda/test_driver.py`.

**NVDA before 2024.2.** A tester's report of 2026-11-24 from Windows 7: dates
were read in Croatian, Serbian and Bosnian, but not in Slovenian, through the
add-on's driver and the SAPI5 voices alike, while on Windows 11 all four
were. The last NVDA for Windows 7 is 2023.3.4, and `filter_speechSequence`
came with 2024.2 (`source/speech/extensions.py` of `release-2024.2`; not in
`release-2024.1` nor `release-2023.3.4`), so the filter never ran there.
NVDA 2023.3.4's own `characterProcessing.py` with its Slovenian and English
`symbols.dic`, run outside NVDA, turns `Rojen je 16.4.1986.` into `Rojen je
16 4 1986.` at the level "none" and into `16 pika 4 pika 1986` from "some"
up, and leaves `16․4․1986` alone; its Croatian table keeps the period.
Slashed dates lost their slashes there in every language.

In every NVDA without the filter (the speech modules of 2019.3, 2020.4,
2021.1, 2023.3.4 and 2024.1 were read) `speak()` works out the language of
each stretch and then hands each text to `processText(locale, text,
symbolLevel)`, a global of its own module (`speech.speech` from 2021.1 on, the
`speech` package before), which applies the user's speech dictionaries and
then the symbols; `speak()` is its only caller, so every path, say all
included, passes there. `_speechFilter.ProcessTextHook` puts the filter's
rules for one text (`filter_text()`, which `filter_sequence()` also uses) in
front of it, with the stretch's language and the level `speak()` was given:
the text reaches the symbol processing as it would through the filter (the
test compares the two in 672 cases of level, language, language switching,
synthesizer and sequence). The hook gives way when the filter exists, and
`terminate()` puts NVDA's function back (or, if another add-on has wrapped it
since, only stops filtering).

NVDA also reads the symbol dictionaries an add-on's manifest names only from
2024.4 on (`listAvailableSymbolDictionaryDefinitions`); before that the
add-on's Slovenian dictionary was not loaded, and » « were spoken at every
level as *double dvojni zaključni narekovaj*, as in the report of
2026-11-03. In 2019.3 to 2024.3 a locale's symbol data comes from one
factory, `SpeechSymbolProcessor.localeSymbols._localeDataFactory`, which
returns `(builtin, user)`, NVDA's CLDR data and `symbols.dic` loaded one after
the other into `builtin`; `_symbols.SymbolDictionaryHook` loads the add-on's
file into `builtin` after them and clears NVDA's caches. The user's own
symbols still come first, as in 2024.4. With both hooks the real
`characterProcessing.py` and tables of 2023.3.4 and of 2019.3 hand Laprdus
`16․4․1986`, `ob 8․30`, `18. 11. 2026`, `»Dober dan«` without the names
of the marks below "most", and `2-krat` (2019.3's table, unlike 2023.3.4's,
drops that hyphen; from 2023.3.4 on a Slovenian row without a preserve field
takes the English one), and NVDA's own text again after `terminate()`. Not
yet heard on Windows 7 itself.

The digit mode reads times and dates as the whole-number mode does and now
also sets a number off from the letters it is glued to
(`set_off_from_letters()`): `A17` was *Ajedan sedam*, `mp3` *mptri*, `T2`
*Tdva*.

Checked: the 3,300 numeric examples of the tests and of this documentation
through the old and the new converter, whole-number mode: the words are the
same in every language except the date fixes above (17 examples in hr, sr and
bs each, 5 in Slovenian, all added for them), about 190 examples gained
marks; in the digit mode the differences are the spaces after letters and
the same dates. Old and new audio of 29 everyday sentences without a time, a
date or a designation, ten voices, rates 1.0 and 2.0 and the digit mode (870
comparisons): identical samples, except the digit-mode sentences with a digit
glued to a letter or with a time. Through the installed Apple extension
(`AVSpeechSynthesizer.write`, plain text and VoiceOver's markup): "Marjan
A17" has its silence, "12:30:45" two pauses, and `10.11.2026.` and
`10. 11. 2026.` are the same samples. The `say` command is no check for
numbers: on a Mac whose system language is English its older speech path
expands the digits into English words before the voice gets the text
(`12:30` and `twelve thirty` are the same audio, and `10.11.2026.` is
rewritten where `10. 11. 2026.` is not), which the engine cannot see.

Limits. A cell's address is recognized by its shape alone, so a designation
of the same shape in running text gets the pause as well (*Samsung S22,
autocesta A1, tipka F5, format A4*): a short one inside the phrase, with the
melody going on. Three-letter columns (from AAA, the 703rd) have no pause
and no letter reading. A range written with a dash (`A1–B5`) and a
designation after a hyphen or slash are read as before. A host that says the
address first gets no pause between it and a word that follows (`A17 Marjan`).
The pause has no setting of its own: it follows the comma pause and the rate. Tests: `src/common/text/numbers/tests.rs`
(three cases: the clock times and dates, the dates inside a sentence, the
cell's address), `src/common/languages/tests.rs` and `languages/sl/tests.rs`
("The letters of a designation are letters whatever word they spell", "A short
pause inside a clause splits it into parts"), `tests/formant.rs` "Clock times, dates and cell addresses
have short pauses" (the samples, the comma pause, the melody, every language,
both number modes, a singing preset), `tests/recorded.rs` "Recorded voices
pause inside a time and before a cell's address".

**The pause before a cell's address is the whole comma pause (2026-11-10).**
The listener heard no pause in Excel with the build above. The builds were the
current ones; NVDA sends a cell as two strings of one sequence, each followed
by two spaces (`speech.getPropertiesSpeech()` appends the name and
`cellCoordsText` separately, `speech.speak()` adds `CHUNK_SEPARATOR`), the
driver joins them with a third (`Marjan   A17  `), and the engine did write
the pause: 54 ms at NVDA's rate 60 and the comma pause of 100, the length of a
stop's closure (56 ms in *Marijana 17*), which is not heard as a pause between
two items. The place before an address, and before a number after one, now
has a mark of its own, `ITEM_BREAK_MARK` (U+FDD2, `src/common/text/marks.rs`), carried
as `Word::item_break`, `Phone::item_break` and `Utterance::item_break` next to
the short pause's flags; `split_at_breaks()` splits at both, and the
synthesizers put `item_break_pause_ms()` there, the user's comma pause as it
is, at every rate (110 ms of silence measured in `Marjan   A17  `, 147 ms in
`1250   C3  ` with the closure of the c). The melody is that of the short
pause: the part before it is still a continuation with
`MINOR_BREAK_MOVEMENT`, not a comma's clause end. Clock times and dates keep
half the comma pause. Old and new audio of six sentences with times, dates,
telephone numbers with their sign, sums and ordinals, Zvonko and Josip in the
four languages (48 comparisons): identical samples.

**The address as two words (2026-11-10).** The listener still heard no
difference in Excel, with the telephone fix of the same build working. The
driver's debug log (`%TEMP%\laprdus_debug` present when NVDA starts; the
sequences go to `%TEMP%\laprdus_debug.log`) showed why: NVDA 2026.3 in Excel
does not send `A3` but `A 3`,

```
speak() called with 3 items
  [0] Text: 'Marijan  '
  [1] Text: 'A 3  '
  [2] IndexCommand(index=126)
```

so the letter was never glued to the number, no mark was written, and the A
stayed the conjunction *a*. The replay above had been built from NVDA's source
and from the glued form the first report named, not from a capture; the
capture is the first thing to take next time. `spaced_code_begin()`
(`src/common/text/numbers/cells.rs`) reads this form as the same address, with the same
mark and pause, under narrower conditions than the glued form, because
letters written apart from a number are usually a word (*U 5 sati*, *A 3 su
došla*, *NA 5 mjesta*): exactly one space between one or two capital letters
and a number of up to seven digits without a leading zero, the letters a word
of their own, and after the number the end of the text, the end of a line or
two spaces, which is how NVDA ends every item of a sequence; not after a word
of three or more capitals (*DOLAZIM U 5*). `Marijan   A 3  ` gives the samples
of `Marijan A3` (108 ms of silence through the driver at rate 60), and
`A 5  `, the address of an empty cell, those of `A5`. Limits: a designation
NVDA splits inside a sentence (*Samsung S 22 je nov*) is still read as the
words, a whole utterance that is only *U 5* or *A 3* is read as an address,
and a host that puts a single space after the item gets the address only at
the end of the text. The two spaces have to reach the number converter: until
2026-12-23 the emoji step before it (`replace_emojis()`,
`src/common/dictionary/emoji.rs`) gave every run of spaces back as one and
trimmed the text, also where there was no emoji, so with the emoji switch on
`Marijan  A 3  B 4  ` was read as the words; it now leaves the text's own
spaces alone and sets a name off by one space only where the emoji was glued
to something. Tests: `src/common/text/numbers/tests.rs` "A cell's address is set off
from the cell's contents" (the forms and thirteen that must stay words),
`tests/formant.rs` and `tests/recorded.rs` (the samples),
`tests/nvda/test_driver.py` `test_items_and_phone_numbers()` (the logged
sequence).

Regression tests: `src/common/languages/tests.rs`, `src/common/languages/sl/tests.rs`
and `src/common/text/numbers/tests.rs`. Run the latter:

```bash
cargo test --release --lib text::numbers
```

## 4b. Polish (`src/common/languages/pl/`)

Polish was added on the branch `lang-pl` from 2026-11-30 as the fifth
language of every voice (`Language::Polish`, "pl-PL", "pl", "pol", LCID
0x0415, Polski), for a first build that goes to a Polish tester. It shares
the tokenizer, the clause structure and the flattening into one phone string
with the other languages (the shared `src/common/text/frontend/`, called from
`process()` in `src/common/languages/pl/frontend.rs`); its letters, its
letter-to-sound rules, its stress, its numerals and its abbreviations live in
its own folder, which uses no other language's folder. The target is the
exemplary norm (norma wzorcowa) of the standard language. Where the sources
give two variants as equally correct, the comment at the rule says which one
is coded and why, and the other goes on the tester's list in `TODO.md`. A
variant WSJP or WSPP marks as colloquial (pot.) is never the one coded.

The sources, each named in the code where it is used:

- **WSJP**: *Wielki słownik języka polskiego PAN* (wsjp.pl), its entries
  with their numbers, and its rules of compilation (*Zasady opracowania
  WSJP PAN*, 2.5 on the pronunciation, with `-` between letters that are two
  sounds). `tools/formant/polish_wsjp.py` looks entries up slowly, one at a
  time, and keeps every page in a cache
  (`C:\Users\hrvoj\laprdus-sources\polish\wsjp\cache`); only the
  pronunciation and the stress are taken from it.
- **Dunaj 2006**: B. Dunaj, "Zasady poprawnej wymowy polskiej", *Język
  Polski* 86/3 (2006), 161-172, the careful standard pronunciation (wymowa
  staranna) after the discussion of the Polish Academy's Commission for
  Language Culture; cited by its sections ("Dunaj § 19").
- **RJP**: the Rada Języka Polskiego's *Zasady pisowni i interpunkcji
  polskiej* (2026): the abbreviations (6.1-6.3), the acronyms and their
  endings (7), the ordinals with a period, dates and hours (11), the letter
  names (7.1).
- **ZPE**: the lesson "Zasady akcentowania wyrazów w języku polskim" of the
  Zintegrowana Platforma Edukacyjna; the pronunciation advice of the
  University of Gdańsk; the language advice of PWN (Czesak 2004 after Jadacka
  1999, Kłosińska 2018, Bańko 2007, the advice of 24.05.2012 on the letter
  names).
- **SGJP**: *Słownik gramatyczny języka polskiego* through its Morfeusz 2
  dump (BSD), for every word form, class and case; **wordfreq** for the
  frequencies; the **Unicode CLDR** 49 Polish annotations for the emoji
  names and its number formats; **WikiPron**'s broad Polish transcriptions
  as a cross-check only; the PolFon bibliography for the measurements.
- **Measurements of y**: W. Jassem, *Archives of Acoustics* 17/2 (1992),
  table 1 (isolated vowels); P. Nowak, *Vowel reduction in Polish* (2006),
  tables 5.1.1 and 6.1.1 (connected speech).

### Sounds

Seven phones were appended to `Ph` for Polish (`src/common/formant/phones.rs`),
so the other languages, which never produce them, sound as they did (`LPl`,
the clear l, is under "The clear l and the softened consonants" below):

- `Y` [ɨ]: F1 365, F2 1750 Hz, from the `I` of the table by the differences
  between i and ɨ in both studies (Jassem: i 190-270 / 2100-2200, ɨ 260-370 /
  1700-2300; Nowak: i 344 / 2041, ɨ 417 / 1603), inside Jassem's ranges; F3
  and F4 those of `E`, which neither study measures.
- `Wn`, `Jn`: the nasal glides [w̃] and [j̃] of ą and ę at the end and before
  a fricative ([j̃] before ś, ź) and of ń before a fricative: `W` and `J` with
  the nose open (the builder's glide branch takes the nasal coupling).
- `SoftS`, `SoftZ`, `DzPl`: ś, ź and dz, copies of the ś, ź (with ž's
  friction) and dz of the other languages, so that they can change for Polish
  alone.

The recorded voices have no recordings of these sounds, so
`concatenative/unit_bank.rs` makes units for them the first time a voice
speaks them (`UnitId`, `Derived`, `UnitBank::unit_of`): y from the e with
its spectrum scaled by 0.85 (Josip's e 440/2033 Hz and Vlado's 413/2066 come
to about the published y; the recordings named Y are i's), ś and ź from the
friction of ć and đ after an 8 ms burst, dz from the closure of d and the
strong friction of z. A unit shorter than 20 ms falls back to i, š, ž, c.
`examples/recorded_units.rs` prints them. Josip's ź has only 25 ms of
friction, and dż and dź share the đ recording: both are on the tester's list.
Since the merge of "voices by language" (2026-12-01) the recorded voices do
not speak Polish (the maintainer's decision): Zvonko, named Janusz in Polish,
speaks for them, and these units are heard only from recordings loaded
without a voice id (`Engine::load_recordings*`), which speak every language
(`recorded_voices_have_the_polish_sounds` in `tests/recorded.rs`). They stay
in the code for the day the recorded voices speak Polish.

### The clear l and the softened consonants (I-25)

The Polish tester's second report (2026-12-02): "in words with li, ni, ti,
di, si, zi the softening is sometimes not quite pronounced; it happens at
random. klient is stressed wrong and its li is not softened at all: not
kljent but something like kljient, with a soft l that is not quite the
Croatian lj." Until then Polish had the dark l of Croatian (`Ph::L`, F2
1100 Hz) and no softened consonant: li, ti, di and the hard si, zi of
`apart.rs` were the plain l, t, d, s, z before an i.

**Sources.** Stolarski 2010, "Palatalization of consonants in Polish before
/i/ and /j/" (20 speakers, both sexes): every consonant is softened before i;
F2 of the l 1584 Hz before a, o, e, u, 1820 before j, 1980 before i. Jassem
1973: [lʲ] about 2200 Hz, [ʎ] about 2400 (a man's voice); Kosiel 1970: the l
at 1550-1750 Hz. WSJP, *Zasady opracowania* 2.5: its hyphen marks a softened
(zmiękczona) consonant, not a soft one: sinus [s-inus], zirytowany
[z-irytowany] are [sʲ], [zʲ], not ś, ź. PolFon (after Maciołek and Tambor
2012): [lʲ] lis, [tʲ] tir, gratis, and [pʲ bʲ mʲ fʲ vʲ kʲ gʲ xʲ rʲ]. Nowak
2006: F2 at the onset of a vowel about 270 Hz higher after a palatalized
consonant (front vowels), up to 407 Hz after the palatals (back vowels).

**Measured** (`tools/formant/laterals.py`, Praat's Burg tracker every 10 ms;
F2 at the voice onset and every 10 ms after it with a scratch script of the
same kind). The reference is Apple's Polish voice Zosia (`say -v Zosia`), a
woman's, put on Zvonko's scale by 1.17 (her i 2450-2650 Hz, Janusz's 2140)
and checked against the men's values above. The male speakers of Lingua
Libre (Wikimedia Commons, `LL-Q809 (pol)-<speaker>-<word>.wav`, CC BY-SA 4.0;
kept outside the repository with the list of the files), fetched slowly on
the second try because Wikimedia refused the first, confirm it on a man's
voice; their recordings are noisier and the tracker fails on some vowels,
which are left out:

- Olaf's l: 1070-1220 Hz before a and u (laba, lud), just above his a
  (about 1000 Hz); 1750-1880 before i (lisa, lid, lik; lip 1570-1600, linia
  up to 2190), about half way from his a to his i (2330-2610). Janusz's
  plain l is just above his a too, and his softened l at 49 % of the way
  from his a (1230) to his i (2140).
- The i after t (tip, tipi, tibia; Poemat's tir) and after s (sigma,
  sitcom) is high from the voice onset; after ć the vowel starts high and
  falls over 50-60 ms (ciek: e from 2520 to 1630 Hz; ciach: a 300-400 Hz
  above his a).
- Friction: Olaf's s 5820-6890 Hz, ś 4060-5030, š 3030-4325 (centroids);
  Zvonko's 5800, 4300, 3550.

| | Zosia | ÷ 1.17 | Janusz before | Janusz now |
|---|---|---|---|---|
| l before a, o, u, e (ala, las, lato, lody, lufa, lekarz) | 1450-1550 | 1240-1325 | 1040-1210 | 1270-1470 |
| l before i (lis, linia, klient) | 1750-1930 | 1500-1650 | 1260-1330 | 1640-1720 |
| i after t, s (tir, sinus), at the voice onset | 2550-2600, flat | 2180-2220 | 1960-1980, rising over 30 ms | 2140-2215, flat |
| a after ś, ć (siano, ciało), the first 30-40 ms | 2050-2160, then her a 1650 | 1750-1850, a 1410 | 1900 falling to 1530 within 20 ms, a 1230 | 2010 falling to 1630 over 30 ms |
| e, a after ń, ź, dź (nie, ziemia, dziadek) | 2370-2470 to the vowel over 60-90 ms | | over 50 ms | over 60-70 ms |

**What changed.**

- `Ph::LPl`, the l of Polish (`consonant('l')`): a clear l with F2 1380 Hz,
  coloured by the next vowel as little as the dark l (`tgt_coart` 0.15),
  with the dark l's quick contact and its F1 at the end of a clause.
- `Phone::palatalized`, set by `soften()` in `pl/phonemize.rs` alone: on l,
  t, d, s, z before i or the j an i makes (radio [radʲjo], Julia), not before
  a j written as j (zjazd, odjechać); on ń, ś, ź, ć, dź before a vowel other
  than i. No other front end sets it, so their output cannot move.
- The builder (`compute_formants()`, `PALATALIZED_L_F2`, `PALATAL_LOCUS_F2`,
  `PALATAL_ONSET_SHARE`, `PALATAL_ONSET_MS`): a softened l takes F2 1560 Hz
  before the i colours it, which comes to 1640-1720 in the word, 29 % of the
  way from the plain l to the i as in Zosia, under the lj [ʎ] (1800) that the
  tester said this is not. The vowel after a marked consonant starts half way
  from its own F2 to 2150 Hz, or higher where the consonant's locus already
  is, and leaves it over 60 ms (at most 60 % of the vowel) with nj's slow
  onset. At rate 2 the glide is 30 ms, at rate 3 20 ms: it shrinks with the
  vowel and is not lost. (This left the i itself flat; the second round,
  "The soft consonants as eSpeak NG builds them" below, replaced it with
  eSpeak's rule.)
- `polish_phones --ipa` prints lʲ, tʲ, dʲ, sʲ, zʲ.

**klient.** Read kli-jent with the stress on kli since 343c262 (WSJP 19328
[klijent]); Zosia's pitch has its peak on kli and falls through -jent, and so
does Janusz's now (145 Hz on the i, 85 at the n), and Olaf's (cienki klient:
loudest and highest at kli). KaMan's klient has its highest pitch at kli
too, with a short i (about 40 ms) and a longer, slightly louder -ent. The first Polish build made
the i a j and said kljent in one syllable, which is probably what the tester
heard (their build is not known). klienta keeps WSJP's stress on -jen-:
Zosia's pitch falls from the i there, and so does KaMan's (opiekun
klienta), but KaMan's loudest and longest stretch is the e of -jen- (81-83
dB, about 200 ms). The pitch of these words read alone is no stress cue by
itself: Olaf's klientowski also falls from the start, with no peak on -tow-.

**Measured and left as they are** (the maintainer's scope: reported, and a
question for the tester). p and f before i: the i starts about 300 Hz low
and takes 30 ms to reach its height (pisać 1830 Hz, film 1950), where Zosia's
is at full height within 10-20 ms, and Olaf's from the voice onset (pik
2220, pij 2420, fin 2290 Hz); after k and ch it is high from the start in
all of them. ś against š: friction centroid 4280-4500 Hz against 3120-3560 in
the three voices, a ratio of 1.21-1.37 (Zosia 4945 against 4070, 1.21), so
`soft_palatal_shift` stays. p, b, m, f and w were softened afterwards, at
the maintainer's decision: "The softened labials (I-26)" below.

**Tests.** `l_t_d_s_z_before_i_are_softened_2026_12_02` in `pl/tests.rs`;
`polish_soft_consonants_are_heard` in `tests/formant.rs` (F2 at the head of
lis 1580-1660 Hz against las 1290-1360 and Croatian lis 1200-1260; F2 at
the onset of the a of siano 1980 against sano 1410-1500, for the three
voices). The old/new comparison of `golden.py render` and `diff`: all 68,207 renderings of hr, sr, bs and sl and the 656 of the hooks corpus the same; the same corpus read in Polish (the formant, digits, names and spelled sets with Polish in place of the four languages, 13,005 renderings, a scratch run) moved in 6,026.

### Compared with eSpeak NG

At the maintainer's request of 2026-12-02 ("eSpeak is of formant type, so
maybe we'll have more luck with it"), the Polish of eSpeak NG 1.52.0
(`espeak-ng -v pl`, Homebrew; GPL-3.0: its phoneme tables `phsource/ph_polish`
and `phonemes` and its rules `dictsource/pl_rules` were read as a reference,
nothing is copied; the sources in `~/git/laprdus-sources/polish/espeak-ng/`)
was measured as Zosia and Olaf were.

**How it builds the soft consonants.** Its palatal ś, ź, ć, dź and the t;,
d; of Polish (t, d before i) all give the vowel next to them an F2 locus of
2700 Hz, clamped to 400-600 Hz above the vowel's own F2, F3 200-300 Hz up,
over 70-80 ms: a fixed rise whatever the vowel, where ours (until the second
round of I-25 below) is half the way
from the vowel to 2150 Hz (`PALATAL_ONSET_SHARE`), or the consonant's own
locus where that is higher.

**Its front end is no model.** It reads klient as one syllable, *kljent*
(the reading the tester rejected), zip with a soft ź (the tester: hard),
never softens l, reads sinus with a plain s against WSJP's [s-inus], and
softens b and m before i (bilet, miasto) but not p, f, k, w (pisać, film,
kino, wino), radio with a plain d.

**Measured** (F2 in Hz; Olaf from Lingua Libre):

| | eSpeak NG | Janusz | Olaf |
|---|---|---|---|
| a / i | 1275 / 2320 | 1230 / 2140 | 1000-1100 / 2330-2610 |
| l before a (ala) | 1380 | 1340 | 1070-1220 |
| l before i (lis, linia) | 1430-1750, rising into the i | 1640-1720, held | 1750-1880, held |
| i after t (tir) | 2690 falling to 2320 over 60 ms | flat at 2140 | about flat (tibia +120, falling) |
| a after ś, ć (siano, ciało) | 1920-1945, back over 50 ms | 2010-2080, back over 60 ms | +300-400, back over 50 ms |
| e after ń (nie) | +270, over 30 ms | +440, over 50 ms | |
| e after ź (ziemia) | +500-780, over 80 ms | +230, over 60 ms | |
| i after p, f (pisać, pik; film, fin) | 100 Hz low, up within 30 ms; flat | 300 and 190 Hz low, up over 30 ms (since I-26: at its height from the start) | flat |
| friction s, ś, š (centroid) | 5760, 4560, 4000 | 5800, 4300, 3550 | 5820-6890, 4060-5030, 3030-4325 |

The plain l, the frictions and the vowel after ś, ć are where eSpeak's are.
The softened l is held as in Olaf's speech, which eSpeak does not do. The
one difference that all three references share against ours is the i after
p and f, which they start at or near its full height; the maintainer then
asked for p, b, m, f, w to be softened, after a check of other trusted
sources (next section). eSpeak and the listening files of both are in the
scratchpad of the session, not in the repository.

### The softened labials (I-26)

At the maintainer's decision of 2026-12-02, after the comparison above
("Yep, but also check other trusted Polish sources to confirm
correctness"), p, b, m, f and w are softened before i and before the j an i
makes, as l, t, d, s and z are.

**Sources.**

- Stolarski 2010, pp. 164-165: the palatalization of a consonant before /i/
  "is obligatory in Polish"; the labials "are always palatalized when
  followed by /i/ and always non-palatal when followed by /ɨ/", and in
  biały, wieś, fioletowy, pióro a palatalized labial is followed by a /j/
  ("consonants are also palatalized if they are followed by /j/"), more
  weakly and less regularly than before /i/ (Dłuska 1983, Sawicka 1995; his
  l: 1820 Hz before j against 1980 before i).
- *Encyklopedia języka polskiego* (Ossolineum 1991), p. 332, as the
  University of Warsaw's dictionary of the history of grammatical terms
  quotes it (shtg.uw.edu.pl, entry 2322, *spółgłoska zmiękczona*):
  "Zmiękczone są s. wargowe: p' b' f' v' m'".
- Jassem 2003 (the IPA's illustration of Polish, JIPA 33) writes such words
  with the labial and a /j/ (/ˈvjetʃnɨ/ wieczny, /pʂɛtɕɛmˈbjorstfɔ/
  przedsiębiorstwo), as the front end reads them; being phonemic, it says
  nothing of the labial's own colour.
- PolFon (after Maciołek and Tambor 2012): pʲ bʲ mʲ fʲ vʲ.
- Not read: Maciołek and Tambor's guide itself (the University of Silesia's
  repository did not answer on 2026-12-02) and Dunaj 2006's passage on the
  labials (no copy on the Mac). eSpeak NG softens b and m before i but not
  p, f, w: no model, as above.

**What changed.** `soften()` marks p, b, m, f and w (a w devoiced to f too:
kwiat) before i and before the j an i makes; a y and a j written as j soften
nothing (być, objazd). The builder starts the i after them at the palatal
locus, as after t, and a j after any softened consonant at its own F2
(2150 Hz, the palatal locus), with its F1 and F3 as they were: pies, biały,
and also radio and Julia, whose d and l were marked already. k, g, ch and r
before i stay as they are (the maintainer's scope).

**Measured** (Janusz, F2 in Hz from the voice onset, every 10 ms):

| | Before | After | References |
|---|---|---|---|
| the i of pić, film, piwo | 1808-1950, at its height after 30-40 ms | 2071-2157 from the start | Olaf's pij 2424, flat; eSpeak flat; Zosia at her i's height within 10-20 ms |
| the j of pies, fiołek | 1768-1781, rising to 1927-2086 over 40 ms | 2012-2063 from the start | Zosia at the top within 10-20 ms; eSpeak falling from 2183-2193 |
| the i of bić, miły, wino at its height | 100-110 ms after the murmur starts | 60-80 ms | |
| the j of biały, miasto, wiara | 1680-1830 | 1930-2040 | |

**Tests.** `labials_before_i_are_softened_2026_12_02` in `pl/tests.rs`;
`polish_soft_consonants_are_heard` in `tests/formant.rs` measures the F2 at
the onset after p: Polish pik 2219-2327 Hz against Croatian 2067-2133, pies
2143-2237 against Croatian pjes 1894-1974, in the three voices. The old/new comparison of `golden.py render` and `diff`: all 68,207 renderings of hr,
sr, bs and sl and the 656 of the hooks corpus the same; the same corpus read
in Polish (13,005 renderings, a scratch run) moved in 2,355.

### The soft consonants as eSpeak NG builds them (I-25, second round)

The maintainer's report of 2026-12-02, after build 51: "I don't see any
difference in the word klient. Re-read the tester's message and compare with
eSpeak's phoneme pronunciations as I told you." Every syllable of the
tester's report (li, ni, ti, di, si, zi, klient) and the soft consonants
before the other vowels were measured in eSpeak NG, in build 51 and in
Olaf's speech, with `tools/formant/softness.py` (F2 at the vowel onset and
every 10 ms after it, the vowel's own F2 and F3, the F3 rise, the consonant
before it; `--steady-i` for where an i lies; the onsets of our voices from
`LAPRDUS_TRACE_SEGMENTS`).

**How eSpeak builds them** (its sources: `AdjustFormants()` in
`src/libespeak-ng/synthesize.c`, `phsource/ph_polish`, `phonemes`):

- The vowel after its t;, d; (t, d before i), ś, ź, ć, dź: F2 moved half the
  way to 2700 Hz, by at least 400 Hz and at most 600 (`Vowelin f2=2700 400
  600`), F3 up 200-300 Hz, over 70-80 ms scaled with the rate, with the
  formants moving linearly between its frames. In its speech the i starts
  300-350 Hz over its own and is back within 30-45 ms; the a, e, o, u start
  320-560 Hz over theirs.
- Its ń (`n^`) has its murmur at its i's F2 (2250-2340 Hz, its n 1530-1570)
  and its F3 over the i's (3100-3160 Hz, the i 2850), and the i after it is
  level.
- Its i lies at 2320 Hz, F3 2850 (`vowel/i_7`). It has no soft l.

**Build 51 against it.** The i after t, d, dź was flat (-30 to +60 Hz at the
onset) and after s, z, ć 95-255 Hz high for one frame: half the way from an i
at 2140 Hz to a locus of 2150 is no rise. The ń was the Croatian nj, its
murmur at 1720 Hz, so the i after it came from below (up to 275 Hz). The i
lay at 2090-2170 Hz, the Croatian one. The a, o, u after a soft consonant
started 700-1250 Hz high, at the consonant's own locus. Our hard t, d, s, n
raise F2 at the start of an o or u more than eSpeak's do (dom +410 Hz, nos
+490; eSpeak +170, +280), so a soft onset that is eSpeak's size only by its
lower bound would lie near them.

**Real speech** (Olaf of Lingua Libre, as above; KaMan's two words and
Poemat's, whose vocal tract is not a man's, are too few or too far):

- His i: F2 2349 Hz, F3 2928, F1 274 (55 words; F2 quartiles 2211-2449).
- His soft l before i: 1690-1850 Hz (lisa, klientowski), and the i after it
  reached within 20 ms with no peak above it.
- The i after dź starts 350-540 Hz over its own (dzida, dzidzia), after ś
  100-250 Hz and falls (sidło, sito), after t and ć nearly level (tibia,
  cichcem): eSpeak's one rule is about their middle. His ś, ź, dź before a
  and o hold 2100-2470 Hz through the release and reach the vowel within
  15-25 ms (ziom, ziać, dziady).
- Levels against the next vowel: the l 1-8 dB under it (lila, lisa,
  klientowski), n and ń 0-5 dB (nas, nam, nic, nim, nie, bania, linia),
  where eSpeak's l is 9 dB under, its ń 8 and its n 12: here Olaf decides.
- Jassem 2003 (the IPA's illustration of Polish) gives the vowels of a man
  only as a figure whose axis puts his i at about 1620 Hz, and Nowak 2006's
  means are figures that could not be read; neither is used for the i.

**What changed.**

- The builder (`PALATAL_LOCUS_F2` 2700 Hz, `PALATAL_RISE_MIN` 400,
  `PALATAL_RISE_MAX` 600, `PALATAL_F3_RISE` 200, `PALATAL_ONSET_MS` 50):
  eSpeak's rule. The vowel after a softened t, d, s, z or a soft ś, ź, ć,
  dź, ń starts half the way to 2700 Hz (on the voice's scale), at least 400
  and at most 600 Hz over its own F2, with F3 200 Hz up (eSpeak's 300 gave
  ours 350-460), and goes to its own linearly over 50 ms (at most 60 % of
  the vowel). The i after ń starts at its own F2 with only the F3 up, as
  eSpeak's; the i after a softened labial and the j after any softened
  consonant at their own F2 (I-26); the i after the soft l is not touched
  (Olaf). `PALATAL_ONSET_SHARE` and nj's slow onset for Polish are gone.
- `soften()` marks ń, ś, ź, ć, dź before i too (nic, siła, zima, cisza,
  dziki), not at the end of a word or before a consonant (koń, dzień, gęś).
- `Ph::NjPl`, the ń of Polish: the murmur at 2350 and 3200 Hz, at the
  Polish i's F2 and 250 Hz over its F3, its level Olaf's (`av` 0.7).
  Croatian keeps nj, where a murmur this high was heard as j.
- `Ph::IPl`, the i of Polish: F1 280, F2 2350, F3 2950, F4 3500 Hz (Olaf's
  2349 and 2928, eSpeak's 2320 and 2850). Its partner y stays `Y`.
- `Ph::LPl` a little quieter (`av` 0.85 to 0.70): Olaf's l is 1-8 dB under
  the vowel.

**Measured** (Janusz, F2 rise over the vowel's own at the onset and 10 ms
later, Hz):

| | eSpeak NG | Build 51 | Now |
|---|---|---|---|
| i after t, d (tir, tik, tipi, dinar, dip, Dino) | +300-340, +230-270 | -30 to +60 | +260-410, +310-420 |
| i after ś, ź, ć, dź (sito, siła, sik, zima, cisza, cicho, dziki, dzida, dziś) | +300-350, +220-290 | 0-255, one frame | +370-570, +300-500 |
| i after the hard s, z of loans (sinus, zip; WSJP [s-inus]) | none (a plain s) | +80 | +420 |
| i after ń (nic, nim, nimi, nigdy) | level, F3 +240-280 | from below (murmur 1720) | level, F3 +310-370 |
| i after the soft l (lis, lipa, linia, klient) | plain l 1410, the i rising from it | lʲ 1670-1720, the i level at 2100 | lʲ 1670-1740, the i rising from it to 2250-2360 |
| e, a after ń, ś, ź, ć, dź (nie, siano, ziemia, ciało, dziadek) | +340-510 | +170-720 | +440-610 |
| o, u after them (siostra, ciocia, dziura, niósł, ciut, siódmy) | +320-560 | +800-1250 | +490-700 |
| the i itself, F2 / F3 | 2320 / 2850 | 2090-2170 / 2700 | 2250-2360 / 2900-2950 |

The soft o against the hard o: siok starts 240-310 Hz over sok in the three
voices (eSpeak 100-140), the u of ciuk 130-230 over tuk, the a of ciak 260
over tak (eSpeak 270). In one clause (Ten klient zna tir sito dziki las i nic
nie mówi cioci ani ziemi), in the three voices: ti, si, dzi start 300-380 Hz
high at rates 0.5 and 1, ź before e 360-410, ć before o 510-530; at rate 2
200-270; at rate 2 with acceleration 2, where the i lasts about 20 ms,
30-200, about what a 25 ms analysis window can see. ni stays level and li
rises from the l in every voice and at every rate.

**Tests.** `soft_consonants_are_marked_before_i_too_2026_12_02` in
`pl/tests.rs` (and the Polish i and ń against the Croatian ones);
`polish_soft_syllables_are_built_as_espeak_builds_them` in `tests/formant.rs`,
in the three voices: the band 1700-3400 Hz of the i after t, ś, ć lies
190-260 Hz higher in its first 23 ms than 50 ms later (Croatian -40 to 160),
the i after the soft l rises, the Polish i lies 320-400 Hz over the Croatian
in that band, the murmur of nic 435-590 Hz over Croatian nj's, the o of siok
starts 230-350 Hz over the o of sok. The old/new comparison of `golden.py
render` and `diff` against build 51 (0c19c0a): all 68,207 renderings of hr,
sr, bs and sl and the 656 of the hooks corpus the same; the same corpus read
in Polish (13,005 renderings, a scratch run) moved in 9,424.

### The melody of a word said alone, the final n and the j of klient (I-25, third round)

The maintainer's report of 2026-12-02, after build 52: "there's still wrong
pronunciation of klient comparing to other Polish synths." The word was
compared, segment by segment, in every Polish synthesizer at hand and in real
speech:

- **RHVoice**, the tester's own synthesizer: its Polish voices from Debian's
  non-free `rhvoice-polish` (1.14) in a container, Natan, Michał and Cezary
  (men) and Magda and Alicja; the recipe is in `tools/formant/lone_words.py`.
  The renderings are kept outside the repository, in
  `~/git/laprdus-sources/polish/rhvoice-renders/`.
- eSpeak NG (klj'Ent, one syllable: no model for this word), Apple's Zosia.
- Olaf and KaMan of Lingua Libre ("cienki klient", "klientowski").

Four things set ours apart, and only the last is klient's own:

| | RHVoice (3 men), Olaf, Zosia | Build 52 |
|---|---|---|
| Pitch | highest at the l, falling through the i | rising in the i (120 to 145 Hz), highest at the j, falling on -jent |
| i, j, e | one passage: F2 eases from the i, F3 falls, F1 rises | i at 2350 Hz, then a j that F2 falls to (2120) and F3 rises to (3040), then e |
| Lengths | i and j 130-160 ms, e 50-80, n 90-130 | i 96, j 53, e 96, n 52 |

With its peak late in the i and the long e under the fall, "jent" sounded
stressed, although the stress is on kli (WSJP; Zosia; RHVoice).

**The melody of a word said alone.** Our accent model (the "pointed hats"
of read Croatian, section 5 below) rises to the middle of the stressed
vowel and lets the clause's fall start after it, so in a word said alone the
fall lands on the syllable after the stress: the pattern of a Croatian
rising accent. Every Polish reference falls inside the stressed syllable.
Means over 14 words with a voiceless consonant between their two vowels
(`lone_words.py --melody`; semitones over the word's last voiced frames):

| | stressed vowel: start, middle, end | next vowel: start, middle, end |
|---|---|---|
| Olaf (real speech) | +2.1, +0.8, +0.2 | +0.5, +0.1, 0 |
| RHVoice Natan | +6.3, +5.9, +1.4 | +2.6, -0.2, 0 |
| RHVoice Michał | +5.8, +4.7, +2.3 | +2.3, -0.4, 0 |
| RHVoice Cezary | +6.1, +5.7, +0.1 | -0.1, -2.6, 0 |
| Build 52 | +6.4, +8.0, +7.9 | +4.0, +1.6, 0 |
| Now | +8.4, +5.4, +2.1 | +1.1, +0.2, 0 |

In longer words RHVoice is high before the stress too (ulica, Okocim,
cichutko, klientowski: the first syllables at the peak's height, the fall on
the stressed one); ours was low there and rose into it. Demenko, Wagner,
Jilka and Möbius 2007 ("Comparative investigation of peak alignment in
Polish and German unit selection corpora", 6th ISCA Speech Synthesis
Workshop, 4.2.2; 3,031 falling accents of the Polish BOSS corpus): before
the end of a phrase the peak of a falling accent lies "in the first third
of the accented syllable (mean: 29.94%, median: 16.49%)", 20.85 % for the
accent whose fall is in the accented syllable itself, measured from the
syllable's start; in phrase-initial feet at 76-79 %, where our accents
before the last one have it. In a sentence our last accent already fell
(okno in "Mama kupiła nowe okno.", as RHVoice's), and the accents before it
rise as RHVoice's do: only a word said alone, which is most of what a
screen reader says, had the wrong shape.

Now (`Utterance::falling_nucleus`, set by the Polish front end; the
intonation model, `FALLING_NUCLEUS_PEAK` 0.2, `FALLING_NUCLEUS_ONSET` 0.85):
the last accent of a statement or exclamation peaks a fifth of the way
through its syllable, counted from its onset (`Syllable::s0`, which the
builder now fills), is down by the end of the stressed vowel, and the
clause's fall starts at the same peak; a word said alone starts high. The
pitch peak of lato, ulica, klient and pianino moved from 30-60 % of the word
to 4-15 % in the three voices, at rates 0.5 to 2. Questions, commas and the
accents before the last one are as they were.

**The final n.** RHVoice's three men hold the n of klient, student, moment
and seven more words in -nt for 115-130 ms, and a final n or m (ten, sen,
pan, dom, tam) for 120-215 (`lone_words.py --final-nasal`); Olaf's n of
klient lasts 90 ms, KaMan's and Zosia's 70. Ours lasted 52-65 ms, while the
clause's end lengthened the vowel before it. Now a nasal after the last
vowel of a statement is twice as long (`Utterance::long_final_nasal`,
`FINAL_NASAL_STRETCH`): klient's n 105 ms, ten, pan and dom 57-70 ms longer
than in Croatian.

**The j between the Polish i and a vowel.** WSJP writes klient [klijent],
and RHVoice's rule inserts the j as well, but in no reference is it a
constriction: RHVoice's F2 goes 0.19-0.44 of the way from the i to the e at
the j, F3 0.45-0.75, F1 0.20-0.35; Olaf's F3 stays level at 2750 while F2
eases from 2260 to 2050. Ours had the Croatian j's own targets (F2 2150, F3
3050, the high F3 that tells a j from an i in "ija"), which after the Polish
i made F2 fall and F3 rise. Now a j right after the Polish i aims a share of
the way from the i to the vowel after it (`GLIDE_AFTER_I`: 0.25, 0.3, 0.5):
klient's j F1 323, F2 2190, F3 2800 Hz, between the i (250, 2350, 2950) and
the e (505, 1780, 2620); between two i's it stays at the i. Any other j
keeps its targets: Olaf's word-initial and final j (Jezusik, kij) has F3 at
3000-3400 Hz, above his i.

Left as it is: the e of klient (96 ms; RHVoice 50-80, Olaf 35, KaMan 90,
Zosia 100) and its F1 (500 Hz; RHVoice's 430 after the j), which vary as
much between the references as ours differs from them.

**Tests.** `a_falling_nucleus_peaks_early_in_its_syllable_and_falls_in_its_vowel_2026_12_03`
(the intonation model, with questions and commas unchanged),
`the_j_between_the_polish_i_and_a_vowel_is_a_glide_2026_12_03` and
`the_final_nasal_of_a_polish_statement_is_long_2026_12_03` (the builder),
`polish_words_said_alone_fall_in_their_stressed_syllable_2026_12_03` in
`tests/formant.rs` (the three voices). An old/new run of `golden.py`
against build 52: Croatian, Serbian, Bosnian and Slovenian identical (68,207
renderings), the hooks too (656); Polish moved in 731 of 733 numbers, 8,900
of 9,066 texts, 886 of 907 names and 1,857 of 2,299 spelled texts, since the
melody of every statement's last accent changed. Spelling by name: em, en
and eń are said alone, so their nasal grew from 65-80 to 120-150 ms
(RHVoice's men: 160-230) and the alphabet takes 1.5 % longer.

### The end of a Polish statement and the wh-question (I-33)

The maintainer's report of 2026-12-07: the Polish voice's intonation is
slightly low and less natural than in the other languages. Measured before
anything was changed (build 53, `lang-pl` at 74f3421, Janusz, every setting
at its default, a fresh configuration):

- **The voice as a whole is not low.** Over the 129 sentences of the Polish
  dev set of Google's FLEURS (CC BY 4.0) that men read, Janusz's median pitch
  is 115 Hz, the 243 men's recordings 121.5 Hz (the middle half 99-142);
  his 10th and 90th percentiles lie 1.4 semitones under and 1.7 over his
  median, theirs 1.8 and 2.4; the sentence starts alike (the highest point
  of the first 150 ms 3.4 semitones over the median in both); he reads 5.6
  syllables a second of speech at rate 1.0, they 5.9. Croatian and Slovenian
  sentences of the same kinds have the same median (114-126 Hz). A higher
  base pitch would have been the wrong cure.
- **The end of every statement is.** The same sentences end 5.9 semitones
  under Janusz's median (the middle half -6.2 to -5.6), and the last 145 ms
  lie level within a semitone of the end; the men end 2.0 semitones under
  theirs (-2.9 to -0.9; -2.2 with the pitch tracked down to 40 Hz, so creak
  hides no deeper end), level for 45 ms. Their pitch comes down gradually,
  1.0 semitone under the median half a second before the end, 2.0 at it;
  Janusz's stayed level until 300 ms before the end, then fell 5.5 semitones
  in 200 ms. The fall of read Croatian (4.5 semitones under the level, the
  model's `fall_after_nucleus`), which the Polish stressed syllable before
  the last completes inside its own vowel (`falling_nucleus`, I-25), left
  the last syllable, and the long final n, at the bottom of the range.
- **A word said alone** fell 9-10 semitones, from 136-147 Hz to 81-85 Hz:
  klient's median pitch was 87 Hz (Croatian klijent 120, Slovenian stranka
  123). Olaf of Lingua Libre falls 4.3 semitones over lato, 6.2 over rzeka,
  6.6 over ulica and ends at 98-118 Hz, near his median; monosyllables
  (chleb, kot, pies, trzy) fell as far as his already.
- **Every wh-question ended going up** (Kiedy wracasz? +0.4 semitones over
  its median at the end). Grabe and Karpiński 2003 ("Universal and
  language-specific aspects of intonation in English and Polish", 15th
  ICPhS, Table 1; six speakers of standard Polish): Polish wh-questions end
  in ML in 50 % and LH in 38.9 % (two of the six always rose, two always
  fell); declaratives in ML in 79.2 % (the nuclear syllable lower than a
  high before it, then low), HL 10.4 %; yes/no questions with czy LH
  66.7 %, MH 27.8 %; without czy LH 94.4 %, MH 5.6 %. Żygis, Pape, Jesus and
  Jaskuła 2014 (Speech Prosody 7, 16 speakers of standard Polish, Widzi ten
  bluszcz? and Widzi ten bluszcz.): the last vowel of the question rises by
  81 Hz in men, the statement's falls by 17 Hz, with no difference in
  length. Our yes/no questions, with czy and without, rose 7.5 semitones over
  the last two syllables, as they should, and are unchanged.

Now (`languages/pl/melody.rs`, the hook `Utterance::melody` of type
`prosody::Melody`, whose default `Melody::SHARED` holds the model's own
values for Croatian, Serbian, Bosnian and Slovenian):

- A Polish statement ends with a fall of 1.0 semitone under the level
  (`statement_fall`; Croatian 4.5), from the peak of its last accent, which
  stays where I-25 put it. Over the FLEURS sentences Janusz now ends 2.4
  semitones under his median (the middle half -2.7 to -2.2; the men -2.9 to
  -0.9) after a last movement of 3-4 semitones. The value was chosen from
  0.5, 1.0, 1.5 and 2.0 (ends -1.9, -2.4, -2.9 and -3.4): 0.5 matches the
  men's median end best, 1.0 keeps more of the fall a statement needs to
  sound finished; the listening set has all four for a native listener.
- An exclamation falls by the same share of the Croatian value (1.22
  semitones; it fell to 69-70 Hz, now 97). No Polish measurement of
  exclamations was at hand: the value is provisional.
- A wh-question falls at its end as a statement does
  (`wh_question_rises: false`): its question word keeps the high start the
  model gives it (Grabe and Karpiński: "a very strong prominence occurred
  early in the phrase ... especially strong in wh-questions"), its last
  accent falls in its syllable, and it ends where a statement ends. A
  question word said alone (*Co?*, *Gdzie?*) keeps the model's rise: one
  word is all the question there is, and Grabe and Karpiński's
  wh-questions were sentences. The rise (LH) of the other 38.9 % is a
  question for the Polish tester.
- Words said alone fall 5.4-6.6 semitones (lato, rzeka, ulica, samochód,
  klient) and end at 100-104 Hz; klient's median is 105 Hz.

Measured and left as it is: the men are lower than Janusz in the half second
before the end (the mean of -500 to -250 ms 1.34 semitones under the median
against his 0.41; the ML of Grabe and Karpiński: a nucleus lower than the
high before it). Lowering the peak of the last accent of a statement after
another accent brought that window to -0.81 (60 % of the peak) and -1.08
(30 %), but took the highest point of the last 600 ms from +0.70 to +0.24
and +0.02 semitones over the median, where the men's is +1.38, and weakens
the pitch of the last word's stress that I-25 had to restore for klient:
not done. Durations, segments and levels are untouched (a pitch change only:
every rendering has the same length as before, at every rate).

Not changed, and checked: the stress of matematyka (ma-te-MA-ty-ka) and
zrobiliśmy (zro-BI-li-śmy; Dunaj 2006, § 19.1 and 19.3), the phones of
kasa, kasza, Kasia, cena, czeka, cień, dzwon, dżem, dzień, trzy, szczotka,
źdźbło [ʑdʑbwɔ], wstrząs [fstʂɔw̃s], ręka [rɛŋka], ząb [zɔmp], wąż [vɔw̃ʂ],
idę [idɛ], chleb [xlɛp], chleba, prośba [prɔʑba]. Found on the way and not
part of this change: `godz.` after a number is read *godzina* whatever the
number and case (3 godz. *trzy godzina*, po 3 godz. *po trzy godzina*,
5 godz. *pięć godzina*), where `min.` and `km` agree (I-34).

**Tests.** `a_melody_of_its_own_sets_the_boundary_movements_2026_12_07`
(the model: the default is the old values; a smaller fall ends a statement
3.5 semitones higher with its peak where it was; a wh-question that does
not rise ends where its statement ends, a question word alone keeps its
rise; yes/no questions and commas are the model's whatever the melody), `polish_clauses_carry_the_polish_melody_2026_12_07`
(every Polish clause carries it, the other four languages the model's),
`polish_statements_end_as_polish_speakers_end_them_2026_12_07` in
`tests/formant.rs` (the three voices: words said alone fall 3-8 semitones,
a statement 2-7 from its peak, a wh-question falls to where the statement
ends, a yes/no question ends over 5 semitones above it).
`polish_soft_syllables_are_built_as_espeak_builds_them` measures its i on a
level pitch now: the centroid of one frame of a voiced vowel moves with its
harmonics, and a pitch 2 Hz higher there moved it by 28 Hz.

### Letters to sounds (`phonemize.rs`)

Dunaj 2006, section by section (the test table `the_polish_phones` in
`pl/tests.rs` holds his examples with their sections):

- ą and ę by the sound after them (1.1, 1.2): at the end ą with the nasal
  glide and ę oral (idą, idę); before a fricative the nasal glide, [j̃]
  before ś and ź (kęs, wąchać, gęś); before a stop or an affricate the oral
  vowel and the nasal consonant of its place (zęby, kąpać, mądry, ręczny,
  chęć, sędzia, ręka [rEŋka]); before l and ł the oral vowel (wzięli,
  wziął); a plain e in piętnaście, dziewiętnaście.
- i at the head of a word without j; i after a vowel with j (moi, kraina),
  not after a prefix (zainteresować) (3, 4); pi, bi, mi, wi, fi and kie, gie
  before a vowel as the consonant and a j (piasek, miasto, biologia, dieta,
  kiedy) (8-10); -ii, -ji with a j (arii, Azji) (6).
- au and eu (5): diphthongs in loans (auto, euro), two vowels after a prefix
  and in laurka, -eusz, -eum (nauka, zaufanie, jubileusz, liceum); the loans
  in -izm, -ista, -oid with no j between the vowels (ateista, egoizm,
  android: 4.3 and WSJP, found by the cross-check); a final double consonant
  of a loan is one (boss, grill: 18.2 and WSJP).
- ń (16): ń at the end, [j̃] before a fricative (koński), j and the nasal of
  the next stop's place before a stop (końcowy, hańba); the velar n before k
  and g (bank, panienka) (13); ł is [u̯] and h is ch (14, 15).
- Voicing (17, 18): the end of a word before a pause is voiceless (bób,
  napad, staw, gwiazd); a cluster takes the voicing of its last obstruent
  (kredka, liczba, prośba, Afganistan), across words too (jak dobrze); rz and
  w after a voiceless consonant are voiceless (przykro, trzeba, kwas,
  świat); a final -zm, -źń and -dł keep the sonorant and devoice the
  obstruent (romantyzm [rOmantysm], bojaźń, jadł [jatw]); warszawski with
  fsk, radca with tc, rozcinać with sć; a preposition keeps its voicing
  before a vowel and takes that of an obstruent (w oknie, w szkole).

**Two letters that are two sounds** (`apart.rs`, the Polish tester's report
of 2026-12-02, I-20 and I-21). The tester gave RHVoice's Polish rules,
which they wrote with a colleague, as the specification
(github.com/RHVoice/polish-src: `g2p.foma`, `checktrans-tests.ini`;
github.com/RHVoice/Polish: `userdict/src/dict.txt`; LGPL 2.1 or later). Their
classes are re-implemented in `apart.rs`, which marks a letter that is a
sound apart from the one before. `units()` in `phonemize.rs` makes no
digraph across that letter and takes no softness from its i. The contexts
are RHVoice's as written: the first port narrowed them where SGJP's forms
showed them catching other words, and the maintainer's answer of 2026-12-02
to the tester's questions ("for now, apply the rules from RHVoice;
afterwards, we'll see") took that back.

- si hard: before g and l, m or n (sigma, pleksiglas, designer); before li
  and c or k (silikon, nasilicie, Silicki); before n and g, olo or us
  (sinus, cosinus, singiel, sinolog); before an s that is no part of sz,
  unless t or k follows (aksis, synopsis, Krzesisław; not basista, nosiska);
  after k before r (eliksir; not the locative eliksirze, whose rz RHVoice
  reads first), after p before l (epsilon), after s before any letter but e
  (fortissimo, wyssij; not ssie); pepsi; sim at the head of a word (sim,
  Simon, Simiński); before z, unless ą, m or o follows (sizal, marksizuj; not
  psiząb, marksizm). An i that leaves s or z hard is a vowel before a vowel
  (Bezia).
- zi hard: at the head of a word before a consonant, z- before a word in i-
  (zidentyfikować, zignorować, zintegrować, ziścić, Zimbabwe, zin, Zinkiewicz,
  Zimecki). The exceptions keep ź: zim at the end and before a vowel or n
  (zima, zimny, zimie, Zimiński, and zimitować, which WSJP reads
  [z-imitować]), and the verb zipać. After nie- before d, l, n
  (niezidentyfikowany, niezintegrowany). Also hard: bez- before i, not in
  bezik (bezimienny, bezideowy, ubezimiennić), dez- before i, not before e
  (dezintegracja; not artrodezie), roz- before i at the head of a word
  (rozigrany, Roziński), a-zi-r after any letter but k (nazir; not
  kazirodztwo), zill (mozilla; not godzilla, whose dz is one sound), muezin,
  Zanzibar. The noun zip is hard by the tester's word ("zip stays zip, it
  does not become źip"), against RHVoice, which softens it with the verb
  zipać, whose zipie stays soft (also the noun's locative).
- dz, dź, dż across a prefix:
  - od-z at the head of a word (after nie-), not before i (odznaka, odzew,
    odzyskać, odzwonić, nieodzowny; not odzież, odzienie);
  - nad-z before any letter but e, i, y, and before ero (nadzór,
    nadzwyczajny, ponadzakładowy, nadzerowy; not nadzieja, nadzy,
    Szewardnadze);
  - pod-z before ak, am, wr, e (podzakres, podzamcze, podzwrotnikowy,
    podzespół; not podzielić, podzwonić), and before b (podzbiór, WSJP 56513,
    beyond RHVoice's rules);
  - przed-zawał- and śród-z from RHVoice's list (przedzawałowy, śródziemny);
  - d-ź: odziom-, odzip- at the head of a word, (nie)podziem-, nadziem-,
    (nie)podzięb- (odziomek, odzipnąć, podziemny, nadziemny); od-ziębić and
    pod-ziomek by WSJP (122618, 126300), beyond RHVoice's rules;
  - d-ż: bud-że (budżet), nad-ż and pod-ż before ar, er (nadżerka,
    podżartować; not menadżer), pod-ż before a vowel (podżegać, podżółkły),
    od-ż at the head of a word (after nie-, współ-) before a vowel (odżywka,
    odżałować), nad-ż at the head of a word and skądże from RHVoice's list.
- rz as r and z: ma-rz before l, ł, n, ń (marzli, marzł, marznie, zmarzły)
  and before a (zamarzać, rozmarzać, Kaczmarza), not in kałamarza,
  karczmarza, kramarza, rymarza, dymarza, przekomarzać, umarzać, marzanna,
  marzanowaty; mier-zi, mier-zł (mierzić, obmierzły); erzac, erzatz; super-,
  hiper-, cyber- before z (superzdrowy, Superze).
- q is ku (`g2p.foma`): quiz kuuis, quad kuuat, Quebec kuuebec, tequila,
  Iraq iraku. The words of RHVoice's list read kf: quasi, qui, quo, quorum
  and aqu- (aqua, aquapark, WSJP 2172 [akfapark]).
- x before ie is k and ś (fixie, Xiegi); the i of klie is a vowel with a j
  after it (klient klijent, WSJP 19328; Kliem); przy- is a prefix before i
  (przyimek without j); u before a or y at the end of a word has a w after
  it (statua statuwa, statuy, Belgraua), so statua is stressed on the second
  syllable from the end (WSJP 39300 has [stAtua]).

WSJP agrees with these where it gives a reading: [s-inus], [kos-inus],
[s-ilikon], [s-ilos], [s-im], s-ingiel, [s-inolog], [z-iścić],
[z-integrować], [z-ignorować], [bez-imjenny], [dez-integracja],
[mu-E-z-in], [od-znaka], [nad-zór], [pod-zbiór], [pod-zespuł],
[pod-zamcze], [pod-ziemie], [śród-ziemny], [od-ziębić], [od-ziomek],
[bud-żet], [od-żyfka], [pod-żegać], [zamar-zać], [rozmar-zać],
[przymar-zać], [odmar-zać], [mier-zić], [obmier-zły], [kforum], [klijent],
[menadżer]. Where it does not, RHVoice is followed: [z-imitować], [stAtua],
[kfis] (quiz), [kład] (quad), and the other q words; `polish_words.py wsjp`
leaves those readings out of `wsjp.txt` (`RHVOICE_DECIDES`,
`RHVOICE_DECIDES_ENTRIES`).

The lexicon has the words of RHVoice's list: siesta, sitar (sitarze too),
sirtaki, silos, maksimum, quasi [kfazi], qui, quo, quorum, Sidney, Kasim,
Murzasichle; and designer [dizajner], franchising [franczajz-iŋk] by WSJP.
The test table `the_rules_of_rhvoice` in `pl/tests.rs` holds a word or more
of each class, with its source.

Checked against RHVoice itself: its `g2p.foma` compiled with foma and
applied to the 937,230 SGJP forms with a letter its classes decide, against
the phones of `polish_phones --ipa`, voicing and the place of a nasal left
aside (RHVoice's transducer leaves them to its voice). Before the
maintainer's answer 7,513 forms read otherwise; after it 4,096, and 3,469
forms moved, each to RHVoice's reading. Of the 4,096: 2,205 have a nasal
vowel before l or ł, read as Dunaj has it (brząknęli), and 1,070 the
diphthongs au, eu (pauza [pawza]); 309 are words of RHVoice's own list,
which its transducer alone lacks (nadżółkły, maksima, aquapark, silos,
śródziemny); 318 forms are of the WSJP splits beyond its rules (odziębić,
podzbiór, podziomek) and the locative eliksirze; 34 are zip and the names
Zipf, Zipper, Zipser, hard; and about 160 are WSJP's loans (design,
franchising, leasing, musical), Dunaj's trzcina, and acronyms read by their
letters.

The lexicon notation (`lexicon.rs`; the same for the user's entries with
`"language": "pl"`): `'` before the stressed vowel (`matem'atyka`,
`men'u`), `-` between two letters that are two sounds (`mar-znąć`,
`pod-ziemny`, `s-inus`, `ne-utralny`), `spelling=reading` where the letters
read differ from those written (`jury=ż'iri`), and a final `*` for a stem
(`mar-zn*`: marznąć, marzniesz). Polish has word entries only; an entry
without a language is used for Polish too when it reads in its notation.
`examples/polish_phones.rs` prints the phones of sentences (`--ipa` for the
cross-check).

### Stress (`stress.rs`)

The second syllable from the end (Dunaj § 19, ZPE), with the classes of
exceptions a rule can find:

- the loans in -ika/-yka and the nouns of persons in -ik/-yk, on the third
  syllable from the end in the forms as long as the nominative (matematyka,
  matematyki, muzyką) or, of a person, as the genitive (matematyków,
  katolików), on the second in the others (matematykami) (Dunaj § 19.1-2,
  ZPE, Gdańsk); not narkotyki, kanonika, Fryderyka;
- the host of a mobile ending stressed as a word of its own: pisaliśmy,
  czytałbym, napisalibyśmy, and the conjunctions żebyśmy, jeśliby (Dunaj
  § 19.3-4, ZPE); the nouns and adverbs that only end so (żałoby,
  specjaliście) are kept apart by `tables/mobile_guard.txt`, generated from
  SGJP;
- the numerals in -kroć (częstokroć, tysiąckroć) and of 400 to 900
  (czterysta, siedemset);
- the words of Dunaj's § 19 one by one as WSJP gives them first (prezydent,
  uniwersytet, rzeczpospolita, ryzyko, minimum on the third syllable from
  the end; komitet and nauka on the second, WSJP's first reading), the final
  stress of the French loans (menu, jury, foyer, atelier), the
  interjections (ahoj, ojej) and the one-syllable words after eks-, wice-
  (eksmąż, wicekról) (`HAND_ENTRIES` in `lexicon.rs`, each with its source).

**The words WSJP reads otherwise.** `polish_wsjp.py lookup` asked WSJP for
the 2,391 words of SGJP and wordfreq where the rules were most likely to go
wrong (frequent loans, -ika/-yka and -ik/-yk, an i after a consonant that
may be hard, rz and dz that may be two letters, au and eu, the numerals),
one entry every two seconds, kept in the cache. `polish_words.py wsjp` takes
WSJP's first reading of each (never a colloquial one), reads the word with
and without it, and keeps the readings that change it: the -ika/-yka and
-ik/-yk stems WSJP stresses on the third syllable from the end go to
`tables/ika_stems.txt`, where the class rule takes every form as long as the
nominative (krytyka, krytyki, krytyką; not krytykami), and the other words go
to `tables/wsjp.txt` in every SGJP form: a loan's respelling (weekend
[łikend], weekendu, weekendy; keyboard [kibort] with the final d kept for
keyboardu), a hyphen between letters that are two sounds (zignorować,
zignoruję; podziemie; city), a stress where the forms are as long as the
word (autorytet, technikum). A diphthong WSJP marks by the syllable
boundary after it (neutron [nEu-tron], against the two vowels of the
rules' neutr-, which WSJP gives as colloquial) is written with ł. The
numerals WSJP respells (dziesięć [dziesieńć]) say what the rules make
already and are left to them, but pięćdziesiąt, sześćdziesiąt and
dziewięćdziesiąt are hand entries without the ć (WSJP 37542, 37649, 37564:
the rules made a long dź); one reading that is no single word is left out,
and audiometria, whose WSJP reading lacks the t. The hand entries win. A
reading without a stress mark keeps the stress rules, applied to the
letters it reads (marznęliśmy on the host of its mobile ending).
Of the 2,391 words looked up, 455 have a pronunciation in WSJP: 105 stems
and 104 words (1,341 forms) read otherwise than the rules and went into the
tables.

Accentual groups (the PWN advice: Czesak 2004, Kłosińska 2018): a
one-syllable word after nie is stressed with it (nie wiem), a one-syllable
pronoun or noun after a preposition takes the stress on the preposition
(do nas, koło nas, na wieś, za mąż; not bez burz, za wsią), and the set
phrases are stressed on their first word (w ogóle, Dunaj § 19.6).

### Capitals and acronyms

A word in capitals of up to five letters is a word or an acronym by the
shapes of Polish words (`tables/onsets.txt`, `codas.txt` and `short.txt`,
written by `polish_words.py capitals` from SGJP and wordfreq): ZUS, PIT,
VAT, PAN are words, PKO, PZU, NVDA, HDMI letters; WSJP's own readings win
(OSP by its letters, GOPR, TOPR, EFTA as words, AIDS [ajts]). A letter alone
is a word only where it is one (a, i, o, u; w and z lean on the next word).
Letters written with combining marks are composed first (`Rules::normalize`).

The Polish tester's report of 2026-12-02 (I-22: "abbreviations are read with
these letter names too"):
- DNA (WSJP 1920 deenA), CIA, NGO, SSO, DOC and DOTM are read by their
  letters in capitals. The shapes would make them words.
- PFRON is read as a word, [pEfron] (WSJP 97561).
- The initialisms of RHVoice's Polish list (`userdict/src/dict.txt`, the
  entries marked `/i`) are read by their letters in small letters too: usb,
  nvda, pzu, hdmi, onz, cpu, lte, usd.
- Not dna, a form of dno. doc, etc, itd, itp and odp are read by their
  letters as RHVoice's list has them, also with their period (doc.
  Kowalski de-o-ce, itd. i-te-de): the maintainer's answer of 2026-12-02,
  where the RJP reads them docent, et cetera, i tak dalej, i tym podobne,
  odpowiedź.
- mBank, mToken, mObywatel and mPacjent are read with em (RHVoice's
  `(m=em)bank`).
- Every name is the tester's list (be, gie, zet, fał for v). An acronym has
  one stress, on its last letter, and its names keep their own sounds: no
  voicing passes from one to the next (USB u-es-be, not u-ez-be), as
  RHVoice's `lseq.foma` joins them (`own_end` of `assimilate()`).
- WSJP reads CIA by its English names [s-i-aj-Ej]; Laprdus reads it by the
  Polish names, as RHVoice does (the maintainer's answer of 2026-12-02).

### Numbers, dates, abbreviations

- **Numerals** (`numerals.rs`, `nouns.rs`; tables written by
  `polish_words.py numbers` from SGJP: every numeral by case, gender,
  collective or not; 59,043 noun forms with their class, number and cases;
  the cases of each preposition; the nouns of the units): a number takes the
  gender and case of the noun after it and the case of the preposition
  before it (jedną osobę, dwie osoby, dwaj studenci and dwóch studentów,
  dwoje dzieci, do pięciu lat, z dwiema osobami, dwudziestu dwóch
  studentów); jeden inside a compound unchanged; the long scale (milion,
  miliard, bilion, biliard, trylion ... WSJP, SGJP), and a number that ends
  in jeden takes the genitive plural (dwadzieścia jeden milionów). Groups of
  three digits with spaces are one number. The units and currencies the RJP
  writes (zł, gr, PLN, €, $, £, %, °C, km, kg ...) and tys., mln, mld are
  read with their nouns; an amount in złote has its grosze.
- **Ordinals, dates, hours** (RJP 11): an ordinal with a period before a
  noun takes the noun's gender, number and case (trzecie miejsce, w
  dwudziestym pierwszym wieku); an hour is the feminine ordinal of godzina in
  the preposition's case (o siódmej trzydzieści, od ósmej do szesnastej
  trzydzieści); a date has its day and year in the genitive and its month by
  name, the day in the nominative where the sentence names it; a year before
  r. or rok, or after a month, takes its case (w dwa tysiące dwudziestym
  szóstym roku); lata 90. are lata dziewięćdziesiąte. Nine-digit numbers and
  landline numbers are read in their groups with the comma pause.
- **Abbreviations** (`abbreviations.rs`, `Rules::rewrite_text`, run after
  the dictionaries and before the numbers): 44, each with its source in RJP
  6.1-6.3 or a WSJP entry: np., tzn., m.in. as na przykład, to znaczy,
  między innymi; itd., itp., etc., odp., doc. by their letters (RHVoice's
  list, above; the RJP reads itd. and itp. as i tak dalej, i tym podobne);
  ul., prof.,
  dr, ks., nr, godz. in the case of the preposition before them (na ulicy, z
  profesorem); dr before a woman's name as doktor; tzw. and św. agreeing with
  the next word; ok. as około before a number. Roman numerals are ordinals
  before and after the nouns they count and after a name (w dwudziestym
  wieku, rozdział trzeci, Jana Pawła drugiego).
- The 34 bundled pronunciation entries (`data/hr/dictionary.json`) are for
  hr, sr, bs and sl only (`"languages"`), so Polish does not read ok. as
  Okej.

### Spelling, symbols, emoji

The letter names (`words.rs`) are SGJP's nouns, the RJP's jot, zet, żet and
ó *u kreska*, RHVoice's name (`spell.foma`; SGJP and the PWN advice have
*o kreskowane*: the maintainer's answer of 2026-12-02 takes RHVoice's), v
*fau* as in SGJP; the marks are spelled
by the RJP's names (kropka, przecinek, łącznik, ukośnik) and NVDA's Polish
symbol table for the rest. The names of letters are letter names only while
Polish is spoken (`LanguageWords::shares_letter_names`). The screen readers'
announcements are NVDA's "duże" and TalkBack's "wielka litera" and
"Usunięto" (`Rules::announcements`). `data/pl/emoji.json` names the 1,121
emoji of the bundled set by the CLDR's Polish annotations for speech
(`polish_words.py emoji`), staged as `emoji_pl.json`.

**By names in both spelling modes** (I-19, the tester's first report of
2026-12-02: "we do not use our schwa: be, gie, ka, fał, wu ... z is zet").
A Polish letter does not stand for one sound (*cz, sz, rz, ch*, *ó* and *u*,
the softening before i), so the letters-as-sounds mode of the four phonemic
languages ("bə", "zə") has nothing to stand on: `Rules::letter_sounds()` is
false for Polish, `languages::Frontend::process()` and
`Engine::spell_character()` read a letter by its name while Polish is spoken
(spelling, typing, the screen readers' capital and deletion announcements, a
letter alone in running text), and the user's mode stays as it was for the
other languages. The settings screens ask `laprdus_language_spells_by_sound()`
and do not show the switch while Polish is chosen. The maintainer's standing
rule: every new language decides this at the start (CLAUDE.md, "Adding a
language"; `.claude/rules/spelling.md`).

### Checking

- `cargo test --release -p laprdus --lib languages::pl` (the rules with their
  sources), `cargo test --release --test formant polish` and `--test recorded
  polish` (every voice, the spelled letters, y not i, emoji and marks, the
  recorded units).
- `python tools/formant/polish_words.py crosscheck`: the words of WikiPron's
  Polish transcriptions through the front end; 22,007 of the 22,842 words of
  Zipf 3 or more were the same on 2026-11-30, most of the rest variants the
  norm gives as equal.
- Every change to shared code is checked with the old/new comparison of the
  frozen corpus and `tests/golden/hooks.jsonl` (`golden.py render` and
  `diff`): no rendering of hr, sr, bs or sl may move.

Not in the first build, on the tester's list: the clear and dark l, devoiced
sonorants, secondary stress, the speaker's own preferences among the
variants Dunaj allows.

## 5. Timing and melody (`src/common/formant/builder.rs`, `src/common/prosody/intonation.rs`)

**Durations** start from the inherent value and are scaled by context:
stressed and long vowels are longer, vowels before voiceless consonants and
in closed syllables shorter, consonants in clusters shorter, the last
syllable of a clause longer. In a statement or exclamation a short stressed
vowel of a full word takes only half of that final lengthening (since
October 2026), and so it does before a comma: with
the full stretch a clause-final *sȁd* came out at 70% of *sȃd* and was heard
as long; now it is about 55%, near the ratio of the measured short and long
accented vowels. A word of one syllable is 12% longer only if its vowel is
long: with the same 12% the short vowel of *sȁd, brȁt* was heard as long
(*sad* is now 120 ms at the end of a statement, 116 before a comma, 93 at
the head of a clause, against 222 for *Novi Sȃd*). The long vowel of a
function word (*tȋ, mȋ, vȋ, jȃ, svȋ, vȇć*) keeps most of its length (1.70
of the inherent duration against 1.90 in a content word; it was 1.50, and
the *tȋ* of *Ti si dobar* at 99 ms was shorter than the short *o* of
*dobar* and heard as short; now 126 ms). Questions keep the full stretch, because the final rise of a
short question ("Tko je to?") needs the time, above all at high rates, and
so do final function words (*tȍ, tȉ*), whose fall needs it in the statement. The
same factor is in the recorded voices' planner. The rate setting scales durations directly, with
a floor per sound so that consonant cues survive at very high rates;
transitions shrink less than steady states.

The rate the builder uses is `VoiceParams::effective_speed()`: the speed (0.25
to 4.0, wider than the 0.5 to 2.0 of the recorded voices) times the
**acceleration** setting (0.5 to 3.0), capped at 8.0. Acceleration is a plain
multiplier, as synthesizer B's rate boost is, so the centre of a host's rate slider
moves with its top; it exists so that a screen reader's slider, which stops
at 2.0, can reach the rates the formant voices are still intelligible at. The
recorded voices use the same product, narrowed to their own 0.5 to 4.0.
User interfaces print the rate the top of the slider reaches in words per
minute: Zvonko speaks 175 words per minute at speed 1.0 on running text
(measured on a 79-word paragraph: 27.1 s), Stojan and Mirsad that times
their tempo (`Voice::nominal_wpm()`), so the top of a 2.0 slider is
350 words per minute at acceleration 1.0 and 700 at 2.0.

**Pitch** is the sum of:

- a level that drifts down only a little along the clause (declination),
  0.6 semitones per second, 1.3 to 2 semitones in all,
- at the head of a sentence, a raised start: the stretch before the first
  accent is 1.5 semitones up and comes down into that accent's peak,
- one movement per accented component (two in a joined *tiflo-* compound): falling accents peak early in the stressed
  vowel and fall within it; rising accents are high and nearly level through
  the stressed vowel up to a peak at its end, and the following syllable
  starts as high and comes down
  (until October 2026 the peak lay inside the following syllable, which was
  then heard as the stressed one: *inteligenCIja*, *istoVREmeno*,
  *uključENo*; the stressed *o* of *istòvremeno* now averages +3.3 semitones
  and the *e* after it -0.6, against +1.5 and +0.3 before). The first is the
  largest (4.5 semitones; 3.4 in a clause that goes on a sentence after a
  comma), later ones are 2.6 and shrink slowly (to 80%), words of lower
  prominence 1.4, except a Slovenian word stressed after its first
  syllable (*potém*, *sevéda*, *zeló*, *lahkó*; `Utterance::slovenian`, so
  Croatian, Serbian and Bosnian are unchanged): those get 2.4, plus the 1.3 of the raised start when they carry the first accent
  of a sentence. With 1.4 the syllable before the stress, raised by the
  start of the sentence, was as high as the stressed one or higher and was
  heard as stressed (2026-10-30, "Potem smo šli domov.": *po* +2, *tem* +1
  semitones; now *tem* is 1.5 to 2 semitones above *po*),
- a boundary movement chosen by the punctuation that ended the clause:
  - statement: a drop of 4.5 semitones completed within 180 ms of the last
    accent, after which the voice stays low (Polish 1.0, inside the stressed
    vowel: `Utterance::melody`, "The end of a Polish statement and the
    wh-question" in 4b),
  - exclamation: wider movements throughout, a raised first and last accent
    and a drop of 5.5 semitones (Polish 1.22),
  - comma, semicolon, colon: a fall of 1.5 semitones after the last accent
    and a rise of 2.5 on the last syllable (from the middle of the last
    accent when that is the last syllable), so the clause ends about at the
    level: 4-5 semitones above the statement and 3 or more below the
    question,
  - yes/no question: low on the stressed syllable of the focused word, 7
    semitones up right after it (the "inverse" pattern of Croatian and
    Serbian questions); the focused word is the one before *li* if there is
    one, otherwise the last one,
  - wh-question: the highest peak on the question word, the statement's drop
    after the last accent, and then a rise on the last syllable (Polish: no
    rise, it ends as a statement does, unless the question word is all
    there is),
  - every question ends going up (see below),
- small segmental effects (high vowels slightly higher, a dip in voiced
  obstruents, a raised onset after voiceless ones).

The contour is smoothed in both directions.

The **inflection level** setting (0 to 1, default 0.5) scales the finished
contour, in semitones, by `level / 0.5` just before it is turned into hertz:
0 is a monotone at the voice's mid pitch (the segmental effects go too), 0.5
the movements described above, 1 twice every movement (a first accent of 9
semitones, a question rise of 14). The user pitch setting multiplies the mid
pitch and takes 0.25 to 4.0 for these voices, with the result held between 45
and 480 Hz, so Zvonko bottoms out at about 0.4.

A clause of a single syllable (a letter name while spelling, *da*, *ne*) gets
less than half of these movements. A full sentence melody squeezed into one
syllable was a 6-semitone glide, steep enough to hide the pitch step a screen
reader uses to mark a capital letter. That holds for statements only: a
one-syllable question keeps its whole rise and a one-syllable exclamation
(*Ne!*, *Stoj!*) 70% of its movements, or it could not be told from *Ne.*

**The melody of read Croatian (October 2026).** The contour above replaced
one with a baseline falling two semitones per second (up to six), first
accents of 4.5 and later ones of 3.6 semitones, and a 4-semitone rise at
every comma. Asked for "the intonation of a Croatian radio announcer", it was
compared with two commercial natural Croatian voices (D and F), with
Synthesizer A (Italian, the same news sentences translated) and with
Synthesizer B, on
ten news sentences (`tools/formant/pitch.py`, plus plots of the engine's own
contour with the words marked):

- The natural voices and synthesizer A keep the middle of a sentence on a level:
  averaged over eight statements and twelve slices of their length, voice D's
  pitch lies between -0.2 and +0.7 semitones of her median from the second
  slice to the tenth, synthesizer A's between -0.7 and +0.5, and the slope of
  that stretch is -0.1 and 0.0 semitones. Zvonko fell steadily, 0.6 semitones
  over the same stretch and -1.9 in the eleventh slice already, so the
  second half of a long sentence sounded like its end.
- All of them fall on the last word: voice D from about 0 to -5, synthesizer A and
  voice F to -4.5, the old Zvonko to -7.5 below the start of the plateau.
- The local movements were larger in Zvonko (standard deviation around the
  trend 1.73 semitones) than in voice D (1.42), synthesizer A (1.22) and voice F
  (1.15); voice D and synthesizer A open a sentence 3 to 5 semitones up and then
  move by about two.
- At a comma voices D and F fall to 2 to 3.5 semitones below the level
  (*statistiku,*, *stupnjeva,*, *financija,*) and start the next part of
  the sentence 2.5 to 4.5 up; synthesizer A's Italian does the same. Zvonko
  rose 4 semitones from the level there, ending as high as the question.

The published measurements were checked as well. No study gives a
declination slope for Croatian or Serbian; Godjevac (2005) describes each
following word of a phrase as downstepped, with one peak raised again in a
long phrase. Readers of Croatian Radio (Langston 2018, *Govorimo hrvatski*
on HR1) raise the last word before a pause inside a sentence by 1.5 to 4.6
semitones, typically 2.4 to 3.2, from its accented to its next syllable,
and synthesizer C's rules give a comma "a weaker fall followed by a slight
continuation rise" (12 Hz below the baseline, then two small impulses at
the end of the last vowel). The natural voices' fall at the comma is
therefore not followed: the comma has a small fall and a slight rise.
Synthesizer A ends a statement 6.1 semitones below its last peak (Hertz et al.
1999) and synthesizer C 6.6; Zvonko's fall of 4.5 on top of the declination ends
5 to 6 below the level. Standard speakers realize a rising accent as a high,
nearly level stressed syllable with the next one starting as high and
falling (Pletikos Olof and Bradfield 2019), which is the new shape of the
rising accent below.

With the new values the plateau and the fall match the natural voices in
the plots; questions and clauses of a single syllable were left as they
were (see below), and the declination keeps its old floor of 1.3 semitones
so that a short statement still ends clearly lower than its question at 2x
speed. The values apply to the recorded voices too.

**Short questions.** In a clause of a few words the end is all there is to
hear the question mark by, and three things used to hide it:

- A wh-question fell like a statement. *Kako si ti?* and *Kako si ti.* had
  the same contour to within a semitone, as had *Zašto?* and *Zašto.*
  Natural Croatian often does fall there, but synthesizer A ends every question
  with a rise, question word or not (*Come stai tu?* goes from 3 semitones
  below the median to 3 above on the last syllable, *Perché?* rises 7), and
  a listener who cannot see the punctuation needs it.
- A rise that had to fit into the last vowel (*Ti?*, *A ti?*) stayed flat
  for half of the vowel and reached its top in the final 20 ms, where the
  voice has already faded: 3 to 4 audible semitones out of 7. It now starts
  2 semitones low at the beginning of the vowel, is at the top after three
  quarters of it and stays there. Synthesizer A's *Tu?*, in steps of 30 ms:
  -3 -3 -1 +1 +3 +3. Zvonko's *Ti?*, in steps of 20 ms: 0 0 0 0 +1 +3 +4 +5
  before, -1 -1 0 +1 +3 +5 +5 +5 now.
- A yes/no question with its peak early (*Jesi li dobro?*) drifted down to 2
  semitones below the median by the end. Its last syllable now rises too.

So the last syllable of every question goes up: by the question's own rise
when the last accent is at the end (*Ti?*, *Dobro?*, *Što?*, *Tko je to?*),
otherwise by a separate rise of 3 semitones (6.5 in a wh-question, which
comes up from its low). Clauses of up to five words get all of it; from six
words on it shrinks, to 40% at nine or more, where the question word and the
sentence itself carry more of the load and a strong final rise would sound
unnatural. *Kako si ti?* now ends 6 semitones above *Kako si ti.* (5 at 2x
speed). The last syllable of a wh-question is no longer made quieter
the way a statement's is.

The sizes were set against contours of synthesizer A measured with
`tools/formant/pitch.py` (same sentence as statement, question and
exclamation: accent peaks of 3-5 semitones, a final low 4-8 semitones below
the median, a question rise of 6-7 semitones) and against the published rules
of synthesizer C (a rise-fall on every stressed syllable, baseline falling 16 Hz
per second) and of the Dutch IPO model (declination, standard rises and
falls). L&H TruVoice, often praised for its intonation, was a diphone
synthesizer whose intonation rules were never published, so it could not be
followed directly.

**Words of one vowel.** The conjunctions *i* and *a* and the prepositions *u*
and *o* are clitics like any other, but they have nothing besides their
vowel, and the clitic rules took that away: shortened as an unstressed
clitic (×0.9) and once more next to a vowel (×0.9), weakened to 80% of a
full vowel, centralized by 15%, and with 45% of their length given to the
formant transition on each side, they came out at 30-40 ms, 6-9 dB below
their neighbours, and never reached their own formants (Zvonko's *i* in *ja i
ona* peaked at F2 2010 Hz instead of 2150). Between two vowels such a word
was only a glide: *ja i ona* was heard as *jajona*, *mislim o tome* as
*mislimo tome*, *ona u vlaku* as *ona vlaku*. Synthesizer A gives the same words
of Spanish and Italian (*y, o, u, a; e, o, a*) 50-70 ms at the level of the
vowels around them with the target held (*siete u ocho*: F2 at 870 Hz for
60 ms); the natural Croatian voice voice D gives the *i* of *ja i ona* about
100 ms and sets it off from both vowels with a break in the voice.

Since October 2026 the front end marks such a word (`Phone::vowel_word`: the
whole word is one unstressed vowel; a lone *u*, a clause-final one and
spelled letters are stressed words and are not marked) and both kinds of
voices give it a syllable of its own:

- 1.30 times the inherent duration, a little more than the stressed vowel
  of a function word, with no shortening for a neighbouring vowel or for the
  consonants after it, which belong to the next word. In Zvonko's voice at
  rate 1 *i* in *ja i ona* now adds 86 ms to the clause and *u* in *idemo u
  Vukovar* 78 ms, against 54 and 46 before;
- the level and colour of a stressed vowel (no centralization, no extra
  tilt);
- next to a vowel of another word, a quarter of its length for the formant
  transition on its side instead of 45%, so it holds its target in the
  middle;
- next to a vowel or *j* of another word, the voicing dips to 15% for 18 ms
  at the join (shrinking with the rate, at least 8 ms), as at a soft glottal
  onset: *ja | i | ona*, *njoj | i njenom*, *ona | u vlaku*. In the recorded
  voices the 22 ms word gap does the same (`docs/concatenative.md`).

The values were chosen with a speech recognizer (Whisper small) on 40
sentences with 88 of these words, scoring each one by word alignment:

| Zvonko | words of one vowel, 1.0x | other words, 1.0x | CER 1.0x | words of one vowel, 1.7x | CER 1.7x |
|---|---|---|---|---|---|
| before | 31 | 98 of 177 | 16.8% | 12 | 30.8% |
| level and colour only | 30 | 92 | 17.5% | | |
| ×1.15, dip to 30% for 12 ms | 47 | 92 | 14.0% | 26 | 27.8% |
| the same without the dip | 40 | 94 | 15.0% | | |
| ×1.15, voice 15% louder | 44 | 95 | 14.1% | | |
| ×1.30, dip to 30% for 12 ms | 51 | 92 | 13.7% | 25 | 26.5% |
| ×1.30, dip to 15% for 18 ms | 56 | 101 | 12.3% | 25 | 27.6% |
| ×1.45, dip to 15% for 18 ms | 52 | 100 | 12.9% | 27 | 27.4% |

Level and colour alone did nothing; the length, the held target and the
dip did. A deeper dip that shrank only like the transitions (with the square
root of the rate) was relatively longer at 1.7x and lost two words and
three points of CER there; shrinking it with the rate itself took that back
without changing anything at 1.0x. With the final values at 1.0x Stojan
went from 27 to 46 of the 88 words (CER 18.3% to 14.3%) and Josip, with the
word gap, from 26 to 40 (29.3% to 26.8%).

**Vowel-to-vowel word boundaries (12 October 2026).** The same brief dip
now applies between full vowels of any two separate words, including
*video | uradak*, *moju | ulicu* and *vidio | ih*. This extends the existing
18 ms, 15% voicing cue at the user's request; it is not a new acoustic
measurement. It uses the existing rate scaling and smoothing and adds no
time to the utterance. Vowels within a word (the *eo* in *video*), joined
compound components and sung legato keep their continuous voicing. The
shared `needs_vowel_separation()` predicate also lets the recorded voices
keep their word gap before vowel-initial clitics. Frontend tests cover all
25 vowel pairs and the supplied examples; a PCM regression checks for the
brief dip between identical vowels in all three speaking formant voices
at 1.0x, 1.7x and 4.0x, with an uninterrupted single-word control.

## 6. The three speakers

Zvonko, Stojan and Mirsad are voices, not languages. Each has a native
language (the "Language" row below), spoken when the host asks for nothing
else, but every one of them speaks all three: `Engine::set_language()`
rebuilds the front end of any of them (letter-to-sound rules, lexicon,
letter names, number dialect) and leaves the voice's sound (pitch, vocal
tract, phonation, tempo) alone. Zvonko is the default voice for every
language on every platform. The rows marked with a language name (numbers,
*ne* + verb, accent on prepositions, post-accentual length) are properties
of the language the voice is speaking at the moment; they were measured
with each voice in its native language.

| | Zvonko | Stojan | Mirsad |
|---|---|---|---|
| Native language | Croatian | Serbian | Bosnian |
| Mid pitch | 112 Hz | 98 Hz | 124 Hz |
| Vocal tract (formant scale) | 1.00 | 0.965 (longer) | 1.02 (shorter) |
| Phonation | neutral | firmer, darker | softer, breathier |
| Pitch movements | reference | slightly flatter | wider |
| Tempo | reference | a little faster | a little slower |
| Post-accentual length | mostly neutralized | kept | kept most clearly |
| č / ć (friction centroids apart) | 670 Hz | 920 Hz | 810 Hz |
| /h/ | weak | weak | strong |
| Numbers | tisuća, milijun, dvije tisuće | hiljada, milion, dvesta, dve hiljade | hiljada, milion, dvije hiljade |
| *ne* + verb | *nè znām* only | also *nè mogu* | also *nè mogu* |
| Accent on prepositions | no | no | yes (*ù grād*) |

## 6a. Singing presets

Each speaking voice has two singing presets, after the singing voices of
classic synthesizers (a phoneme, a duration and a note code) and of classic
desktop computers (organ, cellos and other singing voices), which sing any
text to a fixed tune, one syllable per note, and start the tune over with
every utterance. Ours do the same with a public-domain folk song of the
base voice's country. The presets are voices like any other: their display
names no longer carry the base voice's name (the ids `klapa`, `pjevac`,
`pevac` and `solist` of earlier versions still resolve to the renamed
presets), their native language is that of their song, and they sing in
whichever of the three languages is chosen:

| Preset | ID | Base | Source | Song |
|---|---|---|---|---|
| Orguljaš - Vila Velebita | `orguljas` | Zvonko | pipe organ (stack of partials over a 16' sub-octave, church reverb, no vibrato) | *Vila Velebita* (anonymous, 1882; from a public-domain MIDI transcription) |
| Dalmacija Klapa | `dalmacija_klapa` (was `klapa`) | Zvonko | three glottal voices ±10 cents and a bass an octave down, light reverb, vibrato 5.5 Hz ±30 cents | the same |
| Trubač - Kreće se lađa francuska | `trubac` | Stojan | sawtooth through a tanh that saturates with level (the lips), slow attack, vibrato 6 Hz ±25 cents setting in late | *Kreće se lađa francuska* (Milosavljević d. 1944) |
| Harmonikaš - Kreće se lađa francuska | `harmonikas` | Stojan | two sawtooth reeds, the second 14 cents sharp (musette beating), no vibrato | the same |
| Sevdalija - Kad ja pođoh na Bembašu | `sevdalija` | Mirsad | the glottal voice, breathier, F5 pulled down to 3.1 kHz and narrowed (singer's formant, synthesizer C's f5/b5 trick), vibrato 5.5 Hz ±60 cents, 90 ms portamento | *Kad ja pođoh na Bembašu* (traditional, printed 1906) |
| Sazlija - Kad ja pođoh na Bembašu | `sazlija` | Mirsad | sawtooth with a chorus and a sub-octave, plucked: 350 ms decay, re-picked every eighth note (tremolo), brightness falling as it decays | the same |
| Bećarac | `becarac` | Zvonko | dry voice, vibrato 6 Hz ±20 cents, 30 ms portamento | the bećarac tune of Slavonia (traditional; 2/4, quarter = 75), as transcribed for "U mog strica osam kobasica, sedam prži, osmu strina drži": two ten-syllable lines, so any bećarac couplet fits |
| Lika Velebit, Solunac, Sarajevo Bembaša | `lika_velebit` (was `pjevac`), `solunac` (was `pevac`), `sarajevo_bembasa` (was `solist`) | Zvonko, Stojan, Mirsad | the voice itself ("dry": its own source and phonation, no chorus or hall), vibrato 5.5 Hz ±40 cents, 60 ms portamento; the song transposed in whole semitones so the middle of its range lies five semitones above the voice's speaking pitch (Zvonko then sings *Vila Velebita* between G2 and G3, 98-196 Hz) | the song of the base voice |

The songs were chosen as the best-known songs of each country whose words
and tune are both out of copyright (an agent checked the authors' dates
and the statutes on 2026-10-07; *Tamo daleko* was rejected because its
recognised author, Đorđe Marinković, died in 1977). The first Croatian
choice was the anthem *Lijepa naša domovino* (Mihanović d. 1861, Runjanin
d. 1878; the anthem law permits musical and educational use when it is
sung as written). The user found it full of pauses: at 80 bpm its half
notes and the rests I had written at the line ends, together with a
per-syllable attack envelope that dipped the voice to nothing between
every two notes (fixed: the attack now applies only after a rest), made it
crawl. *Vila Velebita* (2/4, 113 bpm, no rests) replaced it; the anthem's
notation, should it be wanted again, is `D5/4 D5/4 D5/4. C5/8 C5/8 Bb4/8
Bb4/4 F4/2 | Eb4/8 D4/8 Eb4/8 ~F4/8 G4/2 | F4/8 Eb4/8 D4/8 ~Eb4/8 F4/2 |
(bars 1-2) | Eb4/8 D4/8 Eb4/8 ~F4/8 G4/2 | A4/8 A4/8 C5/4 Bb4/2 | A4/4
A4/4 A4/4. G4/8 | A4/4 A4/8 ~Bb4/8 C5/4. A4/8 | C5/8 C5/8 C5/8 C5/8 C5/4
Bb4/4 | A4/4 G4/4 ~F4/2 | (bars 5-8)`, one note per syllable of the first
two stanzas. The rests between the lines of the other two songs were
dropped for the same reason; the punctuation supplies the breaths. The
first line of *Kreće se lađa* comes from a printed score, the other three
follow the harmony and still want checking against a recording; the
rhythm of *Bembaša* is that of a performance, the song is sung rubato.

How it works (`ClauseBuilder` with `singing` set):

- **Notes.** `plan_notes()` takes the next notes of the song for every
  syllable of the clause: one note, any notes tied to it (`~`, a melisma)
  and the rests after it. The cursor lives in `FormantSynthesizer` so the
  clauses of one utterance continue the song; `Engine::begin_utterance()`
  rewinds it, so every synthesis call (every line a screen reader sends)
  starts the song from its first note, as those desktop voices do at a
  period. The notation is `pitch/value` (`G4/4`, `Bb3/8.`, `R/2`), parsed
  once by `Song::notes()` (`src/common/formant/singing.rs`).
- **Durations.** The consonants keep their spoken durations (at the tempo
  clamped to 0.6-2.0x: they are spoken, not sung). The syllable's vowel
  starts on the beat: the consonants that open the next syllable are taken
  off the end of this vowel, or off the rest after it, as singers do
  (Sundberg's rule). The vowel gets what is left, never less than a third
  of the note. Unstressed vowels are sung in full (no centralization, no
  level drop), and the speech loudness contour (declination, final drop,
  prepausal fade) is replaced by a note envelope: an attack on the first
  note after a rest or pause (notes that follow each other are legato),
  a release into a rest and a short one at the end of the clause, and for
  the saz an exponential decay re-triggered every eighth.
- **Pitch.** The note frequency is `440 * 2^((midi + transpose - 69)/12)`
  times the pitch and user pitch settings (so the pitch slider transposes),
  held through the note. A consonant takes the note of the vowel after it
  (KTH), the step between notes is smoothed with the style's portamento
  time constant (8 ms for the organ and accordion, 25-40 ms for trumpet and
  klapa, 90 ms for the sevdah voice: Sundberg measured 70-100 ms for the
  central three quarters of a sung pitch change). Vibrato is a sinusoid
  in cents whose depth is the style's value at inflection level 0.5, grows
  over `vibrato_delay_ms` after each syllable start, and whose rate wanders
  by 3% (a perfectly even vibrato sounds mechanical). Inflection 0 switches
  it off. Rate sets the tempo; the voice's own `tempo` is ignored.
- **Sources** (`KlattSynth::source_sample()`): the glottal pulse, a
  PolyBLEP sawtooth (strings, reed, brass with a drive of 1 + 4·AV into
  tanh) and an additive organ (partials 1, 2, 4, 6, 8, 10, 12, 16 of the
  16' pitch; the fundamental weak and the energy on the 4th-8th harmonics,
  which is what a classic desktop organ voice measures as). `chorus` adds two copies
  ±`chorus_cents` (the accordion only the sharp one), `sub_octave` one an
  octave down, `reverb` a Schroeder reverberator (four combs, two
  allpasses, Freeverb's lengths halved for 22 kHz). All of it goes through
  the cascade vocal tract, so the vowels and consonants are those of the
  voice: a talking organ, not an organ.
- **Levels.** `gain` per style brings the presets to about -14 dBFS RMS
  on running text (the speaking voices are at -18; sung vowels dominate).

Checking: `scratchpad/sing_check.py` of the 2026-10-07 session printed
the pitch track in 100 ms blocks; for each preset the blocks fall on the
written notes (C4+06, D4+02, E4-03 ... with the tracker's quantization),
the klapa and organ show the octave below as well, and the sevdah voice
±30-45 cents of vibrato. The speaking voices' output is byte-identical
before and after the change (A/B against a worktree build of HEAD).

## 7. Checking a change

```bash
cargo xtask data                          # data/voices/*.bin, data/dictionary/*.json
cargo test --release --test formant       # tests/formant.rs
cargo test --release --workspace          # every suite

# Inspect frontend accents and joined word boundaries directly.
cargo test --release --lib languages::    # src/common/languages/tests.rs, sl/tests.rs

# The command-line program the measuring tools drive: target/release/laprdus
cargo build --release -p laprdus-cli
```

The tests are run optimized because they render a lot of audio. The test
functions carry the titles this document quotes, in snake case: "Voice
quality settings shape the voice and 50 leaves it alone" is
`voice_quality_settings_shape_the_voice_and_50_leaves_it_alone` in
`tests/formant.rs`; there are no test tags, a part of a name selects the
tests (`cargo test --release --test formant breathiness`).
`LAPRDUS_TEST_INFO=1` (with `-- --nocapture`) prints the measured values
behind the thresholds, and `LAPRDUS_DATA` names another directory of packed
voices than `data/voices`. The formant voices need no voice data; the few
cases of `tests/formant.rs` that also speak with a recorded voice, and the
bundled dictionaries in `data/dictionary`, need `cargo xtask data` first.
A CLI run from `target/release` with `-D data/voices` finds the recordings
but not the bundled dictionaries, which it looks for in the data directory
or in `dictionaries` next to the program.

The unit tests of the front ends (`src/common/languages/tests.rs` for
Croatian, `src/common/languages/sl/tests.rs` for Slovenian) check the number
and position of accents, component boundaries and override precedence
without synthesizing audio. They are inside the crate because these internal
types are not part of the C API; they need no voice data. The tests
`tests/frontend_against_cpp.rs`, `tests/numbers_against_cpp.rs` and
`tests/dsp_against_cpp.rs` compare the engine with dumps of the last C++
engine's output and pass without those local files; `tools/golden/golden.py`
checks the audio through the C API against the hashes in `tests/golden/`,
recorded from the C++ engine before the port.

The tests cover behaviour (registry, parameters, intonation direction,
determinism, edge cases), not sound quality. For sound quality:

1. Measure, and compare with a recording of the same item (section 3).
2. Listen. Minimal pairs are the quickest check: *čaša / ćaća*, *sir / šir*,
   *kap / tap / pap*, *rad / lad / jad / vad*, *grad / glad*, *more / mole*.
3. Listen at a high rate. Screen reader users run these voices fast; a change
   that sounds better at normal speed can cost intelligibility there.

During development an automatic speech recognizer was also used as a rough,
objective intelligibility check (same sentences, several voices, character
error rate). It is useful for catching regressions and gross errors, but it
is noisy for Croatian and it also mis-hears recorded speech, so it cannot
settle fine phonetic questions. It does not replace listening. For single
consonants and spelled letters a phoneme recognizer is more telling, since
it writes out the phones it hears instead of guessing words:
`tools/formant/phones.py` (see "v, l, nj and d").

**The reference synthesizer.** The classic commercial formant synthesizer
the voices are compared with (synthesizer A of section 3) runs as a 32-bit
engine on the development machine. The small tool that drives it to WAV files
and the script that synthesizes the reference set of "The reference balance"
(an English and an Italian paragraph, the vowel-consonant-vowel items and the
sustained vowels) are kept outside the repository, in
`build/measure/reference-tool/`, since they are that engine's interface and
not Laprdus's. Its output (11025 Hz) is resampled to 22050 Hz
(`scipy.signal.resample_poly`) before `spectrum.py`, `sibilants.py`,
`stops.py` and `analyze.py` read it.

For the record, when the voices were introduced a small general-purpose
recognizer (Whisper "small", Croatian/Serbian/Bosnian) made these character
errors on 20 everyday sentences that had not been used for tuning: Zvonko
10.5%, Stojan 10.8%, Mirsad 11.8%; a diphone voice built from recordings of a
Croatian speaker 11.1%; synthesizer B (Croatian) 23.2%; Josip 33.1%.

## 8. Known limits

- Stress and vowel length are guessed for words outside the lexicon and the
  suffix rules. The four-accent system is fully realized only where the
  lexicon or the text marks it.
- Foreign words are read by Croatian letter-to-sound rules (*croatian* is
  *kro-a-ti-an*); English words get only their English stress (see
  "English words"). Other languages' words get the native rules.
- Slovenian stress outside the lexicon is guessed (the second-last syllable
  and the suffix rules of section 4a); the quality of a stressed *e* or *o*
  placed by rule is always close, and the open, mid and close shades of the
  unstressed *e* and *o* that Jurgec measured are one open target. The [w]
  of *l* follows the Pravopis lists, not the freer usage. No Slovenian
  voice of its own exists: Zvonko, Stojan and Mirsad speak it with their
  Croatian, Serbian and Bosnian colour.
- The spelling dictionary (`data/dictionary/spelling.json`) names digits,
  punctuation and symbols in Croatian for all voices (*točka*, not *tačka*);
  Slovenian has its own names (*pika*, *vejica*; section 4a).
  Letters are named by the front end in the language being spoken, which
  any voice can switch (`letter_name()`), or spelled by their sounds
  (`Frontend::letter_sound()`: an `Utterance` with `isolated_sound` set, whose
  durations the builder fixes: the consonant and a neutral release vowel
  after it, "bə", "sə", as synthesizer B's Croatian voice sounds letters out). The
  foreign letters q, x and y (`is_foreign_letter()`, which also has w)
  have no sound of their own in the language and keep their names (ku, iks,
  ipsilon) in that mode too; w is duplo v, with the sound of the v (`expand_words()`).

## Sources

- D. H. Klatt, "Software for a cascade/parallel formant synthesizer",
  J. Acoust. Soc. Am. 67 (1980).
- D. H. Klatt, L. C. Klatt, "Analysis, synthesis, and perception of voice
  quality variations among female and male talkers", J. Acoust. Soc. Am. 87
  (1990) - the KLGLOTT88 source.
- S. R. Hertz, R. J. Younes, N. Zinovieva, ICPhS 1999 (the language-universal
  and language-specific components of synthesizer A); S. R. Hertz,
  "Integration of rule-based formant synthesis and waveform concatenation",
  IEEE Workshop on Speech Synthesis 2002 - how synthesizer A is built (phones
  and transitions, a KLSYN88-like synthesizer at 11025 Hz).
- D. H. Klatt, "Review of text-to-speech conversion for English",
  J. Acoust. Soc. Am. 82 (1987).
- A. Cohen, R. Collier, J. 't Hart, "Declination: construct or intrinsic
  feature of speech pitch?", Phonetica 39 (1982) - the IPO model.
- S. Godjevac, "Intonation, word order, and focus projection in
  Serbo-Croatian", Ohio State University 2000.
- J. Bakran, N. Stamenković, "Formanti prirodnih i sintetiziranih vokala
  hrvatskoga standardnoga govora", Govor VII (1990).
- J. Bakran, *Zvučna slika hrvatskoga govora*, Zagreb 1996.
- J. Bakran, studies of segment durations and speech tempo in Croatian
  (1984-1989), as cited in later work of the Zagreb Department of Phonetics.
- Descriptions of Serbo-Croatian phonology and accentuation (assimilation,
  allophones, clitics, distribution of the four accents).
- Wiktionary, Serbo-Croatian entries (accented headwords of names, surnames,
  towns and nouns in -ina), consulted October 2026; N. Anđić, *Naglasne
  osobitosti imena i prezimena*, Osijek 2021 (on the variation in personal
  names).
- Polish: *Wielki słownik języka polskiego PAN* (wsjp.pl) and *Zasady
  opracowania WSJP PAN*; B. Dunaj, "Zasady poprawnej wymowy polskiej",
  *Język Polski* 86/3 (2006); Rada Języka Polskiego, *Zasady pisowni i
  interpunkcji polskiej* (2026); the lesson "Zasady akcentowania wyrazów w
  języku polskim" (Zintegrowana Platforma Edukacyjna); the language advice of
  PWN and of the University of Gdańsk; *Słownik gramatyczny języka polskiego*
  (SGJP, Morfeusz 2); W. Jassem, *Archives of Acoustics* 17/2 (1992); P.
  Nowak, *Vowel reduction in Polish* (2006); the Unicode CLDR 49 Polish
  annotations; WikiPron (a cross-check); for the melody E. Grabe, M.
  Karpiński, "Universal and language-specific aspects of intonation in
  English and Polish", 15th ICPhS, Barcelona 2003; M. Żygis, D. Pape, L. M.
  T. Jesus, M. Jaskuła, "Intended intonation of statements and polar
  questions in Polish in whispered, semi-whispered and normal speech modes",
  Speech Prosody 7, 2014, pp. 678-682; G. Demenko, A. Wagner, M. Jilka, B.
  Möbius, SSW6 2007; the Polish dev set of A. Conneau et al., FLEURS (Google,
  2022, CC BY 4.0) and the Lingua Libre recordings of Olaf (CC BY-SA) as
  measured native speech. See "4b. Polish".
- Slovenian: *Slovenski pravopis 2001, Pravila* (SAZU and ZRC SAZU; the
  PDF on Fran.si), §§ 7-11 (letter names, number names), 253 and 536
  (numbers), 615-744 (vowels, l, v, the schwa, assimilation), 896-911 and
  1026-1046 (stress), 1016-1025 (abbreviations); J. Toporišič, *Slovenska
  slovnica*, 4th ed., Maribor 2000 (clitics, stress types); *Slovar
  slovenskega knjižnega jezika* and the Pravopis dictionary on
  https://fran.si (accents of individual words, the readings of numbers);
  Jezikovna svetovalnica, ZRC SAZU (dates, decimals, telephone numbers,
  *predvsem*); J. Čibej et al., *Sloleks 3.1*, CJVT and CLARIN.SI 2024,
  http://hdl.handle.net/11356/2080, CC BY-SA 4.0 (the generated lexicon);
  L. Krsnik, *Napovedovanje naglasa slovenskih besed z metodami strojnega
  učenja*, Ljubljana 2017 (its automatic accents); H. Tivadar,
  "Fonetično-fonološke lastnosti samoglasnikov v sodobnem knjižnem jeziku",
  Slavistična revija 52/1 (2004); J. Toporišič, *Glasovna in naglasna podoba
  slovenskega jezika*, Maribor 1978 (formants); B. Petek, R. Šuštaršič, S.
  Komar, "An acoustic analysis of contemporary vowels of the Standard
  Slovenian language", ICSLP 1996; R. Šuštaršič, S. Komar, B. Petek,
  "Slovene", Journal of the IPA 25 (1995); P. Jurgec, "O nenaglašenih /e/ in
  /o/ v standardni slovenščini", Slavistična revija 54/2 (2006); J. Žganec
  Gros, *Samodejno tvorjenje govora iz besedil*, ZRC SAZU 2000 (stress
  statistics); T. Šef, M. Škrjanc, M. Gams, "Automatic lexical stress
  assignment of unknown words for highly inflected Slovenian language", TSD
  2002; J. Čibej, "Statistična analiza izgovora črke l v slovenskem
  oblikoslovnem leksikonu", Jezikoslovni zapiski 2023.

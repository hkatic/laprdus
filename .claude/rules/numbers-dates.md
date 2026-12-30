---
paths:
  - "src/common/text/numbers/**"
  - "src/common/text/marks.rs"
  - "src/common/text/clauses.rs"
  - "src/common/languages/*/numerals.rs"
  - "src/common/languages/*/rulers.rs"
  - "src/common/text/addresses.rs"
  - "src/common/languages/sl/nouns.rs"
  - "src/platform/windows/nvda/addon/globalPlugins/laprdus/*.py"
  - "tests/nvda/test_global_plugin.py"
  - "tests/numbers_against_cpp.rs"
---
# Numbers, telephone numbers, currency, dates

Moved from `CLAUDE.md` on 2026-11-23, unchanged. Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

## The number words of each language

- **Number words follow the language**, for every voice: `Engine::set_language()` makes a `NumberReader` (`src/common/text/numbers/`) for the language, whose number words and grammar are the language's own `Grammar` (`src/common/languages/<code>/numerals.rs`: tisuća/milijun/dvjesto for hr, hiljada/milion/dvesta for sr, hiljada/milion/dvjesto for bs, the Slovenian system for sl), starting from the voice's native language in `Engine::set_voice()`; Josip speaking Serbian says *hiljada*, Stojan speaking Croatian *tisuća*. One and two agree with the feminine scale words in every dialect (dvije tisuće, dve hiljade, dvadeset jedna tisuća, dvije milijarde). Slovenian (Slovenski pravopis 2001 § 11, § 536, § 253): nič, ena, dve, tri, štiri, and 1 to 4 agree with what they count, by the next word's ending and the preposition before the number (`agree()` in `src/common/languages/sl/numerals.rs`, a listener's report of November 2026: en koš, ena knjiga, eno leto, ena stvar; dva koša, dve uri, sto dve leti; trije koši, tri hiše, tri stvari; z dvema žličkama, s tremi žlicami, v dveh urah, do enega leta, v eni uri, pred enim letom; en kg, dve min), the plain form where they count nothing or the next word could be something else: ena, tri, štiri, and dve, the name of the number (a listener's second report asked for it where the 2 stands alone; SP § 11, SSKJ² ena in ena je dve and Jezikovna svetovalnica "Uporaba dva in dve" give the rest: 2, 1, 2, 3, 0 1 2 3, 2 plus 2, 2 je sodo, pritisni 2, stran 2, slika 2, poglavje 2, the typed digit, digits read one by one); dva only in a longer number (sto dva, dva tisoč dva) or a name or after a masculine noun (T2, T-2, PS/2, A-2 liga, 2kg, 2-krat, Pentium 2, člen 2, monitor 2, 2 %); dve also on the clock and in a decimal (Ura je 2, 2:30, 12:02, dve celi pet); enaindvajset as one word; the invariable tisoč (dva tisoč, tristo en tisoč); en milijon, dva milijona, trije milijoni, štirje milijoni, pet milijonov, enaindvajset milijonov; ena milijarda, dve milijardi, tri milijarde, pet milijard; the decimal comma as cela (tri cele štirinajst, ena cela pet, nič celih pet), a period between groups of three digits as the thousands separator (132.457 sto dvaintrideset tisoč štiristo sedeminpetdeset; 3.14 stays tri pika štirinajst), a numeric date in the genitive (7. 10. 2026 sedmega desetega dva tisoč šestindvajset, 7. oktobra sedmega oktobra), but in the nominative where the sentence names the day (a listener's report of 2026-11-17: Danes je 16.4.2026 danes je šestnajsti četrti dva tisoč šestindvajset, with or without spaces, Danes je 16. 4.; `names_the_day()` in `sl/numerals.rs`: after danes, jutri, včeraj, pojutrišnjem, predvčerajšnjim, datum, to, dan and je or bo, and je bil; Danes smo 16.4.2026 and Rodil se je 16. 4. stay the genitive). Since 2026-11-03 (the maintainer's request that the numerals match the spelling and grammar; `number_at()` of `src/common/languages/sl/numerals.rs`, the language's hook (`Grammar::number_at()`) that the shared loop of `NumberReader` calls first, plus `agree()` and `ordinal_before()` there, the Slovenian side of the agreement and of the silent-period block; all in the Slovenian folder, hr/sr/bs audio unchanged): a number with a period before a lowercase word is the ordinal in the case the noun's ending and the preposition show (`1. mesto` prvo mesto, `na 1. mestu` na prvem mestu, `v 21. stoletju` v enaindvajsetem stoletju, `3. člen` tretji člen, `1. stran` prva stran, `7. oktober` sedmi oktober, `v 90. letih` v devetdesetih letih, `odstavka 3. člena` tretjega, `7. 10.` sedmega desetega, `za 3. nagrado` za tretjo nagrado but `3. mesto` tretje mesto by the generated table of neuter nouns in -o `NEUTER_O` (`sl/tables/neuter_o.txt`, read by `sl/nouns.rs`), `videl sem 3. otroka` tretjega; the cardinal where nothing is counted, `2. je`, `1.` alone); `videl sem 1 otroka` videl sem enega otroka and `1 kolega` en kolega by the generated `NOUN_A` (`sl/tables/noun_a.txt`; masculine genitives, animate accusatives and nominatives in -a; `ena miza` stays); 5 and above decline where a preposition or an unambiguous ending asks (`v 5 urah` v petih urah, `s 5 prsti` s petimi prsti, `pred 21 leti` pred enaindvajsetimi leti, `do 5 let` do petih let; sto and tisoč stay); the unit signs `%`, `€`, `$`, `°`, `°C` are nouns agreeing with the number (`1 %` en odstotek, `2 €` dva evra, `3 %` trije odstotki, `za 3 €` za tri evre, `5 °C` pet stopinj Celzija, `1,5 %` ena cela pet odstotka) and in the case of the preposition before them (`do 5 %` do petih odstotkov, `do 1 %` do enega odstotka, `pri 20 °C` pri dvajsetih stopinjah Celzija, `z 2 €` z dvema evroma, `k 5 €` k petim evrom, `za 1 °C` za eno stopinjo Celzija; `0 °C` nič stopinj in every case; `unit_case()`, `Case`); unit abbreviations by gender (`1 min` ena min, `1 MB` en MB, `2 tisoč` dva tisoč); a glued minus is minus (`-5 °C`); thousands with spaces are one number (`1 000 000` milijon; not after a digit, a bracket, telefon or a name); a range reads do (`1991–2000`, `2–3 dni`, `15.–20. 3.` petnajstega do dvajsetega tretjega, `3.–4. mesto`, `v 7. in 8. razredu`; a hyphen only between small numbers or two years), also written with words, both numbers in the preposition's case (`od 5 do 10 %` od petih do desetih odstotkov, `med 5 in 10 °C` med petimi in desetimi stopinjami Celzija, `od 2 do 3 ur` od dveh do treh ur, `starosti 2 do 3 let` dveh do treh; the first number plain when the second is, `2 do 3 ure` dve do tri ure, `za 2 do 5 kilogramov` dva do pet; `range_left()`); `2-krat`, `2x`, `2-letni`, `10-letnica` are the one word dvakrat, dvoletni, desetletnica; the hour after ob is the locative (`ob 5`, `ob 5h`, `ob 17:00` ob petih, ob sedemnajstih), but before a form of ura the feminine ordinal in its case, the ura read as written (a listener's report of 2026-11-24; `hour_before_ura()`: `ob 10:00 uri`, `ob 10.00 uri`, `ob 10 uri` ob deseti uri, `ob 10 minuti` ob deseti minuti, `do 17:00 ure` do sedemnajste ure, `pred 10:00 uro` pred deseto uro, `od 8:00 do 16:00 ure` od osme do šestnajste ure, `ob 10:00 in 11:00 uri` ob deseti in enajsti uri; with minutes the ura before them and the minutes in the nominative, `ob 10:30 uri` ob deseti uri in trideset minut, `ob 11:02 uri` in dve minuti, `za 23.35 uro`; a colon time with a leading zero as without it, `ob 08:00 uri` ob osmi uri, `ob 08:00` ob osmih; SSKJ² úra ob peti uri [5. uri] in dvajset minut, SP 2001 úra, sedemnájsti, devetnájsti, the Jezikovna svetovalnica; `v 1 uri` stays v eni uri; test `slovenian_listeners_report_of_2026_11_24_whole_hours_before_uri`), `ob 8.30` and `od 8.30 do 16.00` are times, `24:00` too. Without ura (the listener's answers of 2026-11-24; `hour_after_preposition()`, `HourAfter`): after ob the hour's locative and the minutes, `ob 8:30` ob osmih trideset, `ob 10:00 in 11:00` ob desetih in enajstih; after do, od, pred, med, po a whole hour is the feminine ordinal of the left-out ura, `do 17:00` do sedemnajste, `pred 10:00` pred deseto, `po 10:00` po deseti, `med 8:00 in 10:00` med osmo in deseto, one o'clock the feminine ena (`do 1:00` do ene, `med 12:00 in 1:00` med dvanajsto in eno); after okoli, okrog the cardinal (`okoli 10:00` okoli desetih); proti and za stay clock times (SSKJ² úra, SP 2001 deséta, ôsma, dvájseta, okóli, Dobrovoljc 2017 and 2021; test `slovenian_listeners_answers_of_2026_11_24_hours_without_ura`). With minutes (the listener's second answers of 2026-11-24; `hour_with_minutes()`): minutes under ten with in and their noun (`ob 8:05` ob osmih in pet minut, `ob 12:02` ob dvanajstih in dve minuti), from ten on as the clock reads them, and after do under ten too (the listener's answers to the seven questions of 2026-11-24, question 6: `do 17:05` do sedemnajste nič pet, `do 17:02` nič dve; `HourAfter::Until`; od, pred, po, med keep in pet minut, the maintainer's decision); after do, od, pred, med, po the ordinal and the minutes (`do 17:30` do sedemnajste trideset, `pred 10:30` pred deseto trideset, `med 8:30 in 10:00` med osmo trideset in deseto), after okoli, okrog as after ob; a range by a dash or do with minutes on either side, after od or ob, has both hours in -ih (`od 8:30 do 16:00` od osmih trideset do šestnajstih, `od 8:00 do 16:30` od osmih do šestnajstih trideset, `ob 8:30–9:00` ob osmih trideset do devetih; SSKJ² ósem "dela od osmih do štirih"), and after od two whole hours too (question 4: `od 8:00 do 16:00`, `od 8:00–16:00` od osmih do šestnajstih; `od 8:00` alone stays od osme, `ob 8:00 do 9:00` ob osmih do devete, a question for the next round; test `slovenian_listeners_second_answers_of_2026_11_24_od_osmih_and_nic_pet`); `do 5.11.` stays the date. Only `do 17:30`, `od 8:30 do 16:00` and `ob 8:05` are the listener's own, the rest follow their patterns (test `slovenian_listeners_answers_of_2026_11_24_hours_with_minutes_without_ura`). Sources: SP 2001 pét pêtih, stó stôtih tudi neskl., tísoč -- tudi -ih, pŕvi, trétji -a -e, sêdmi, stôti, tisóči, dvákrat, dvóléten, odstótek, évro, stopínja, Célzij, mínus; Pravopis 8.0 § 26. Tests: `tests/formant.rs` table `NUMERALS` (in `slovenian_is_spoken_by_every_voice`) and `src/common/text/numbers/tests.rs` `slovenian_ordinal_noun_agreement`; details and limits in `docs/formant.md` 4a "The numerals' grammar". **Croatian, Serbian and Bosnian (2026-11-03, the same request for the other three languages; `number_at()`, `agree()`, `ordinal()`, `ordinal_before()`, `count()` of `src/common/languages/hr/numerals.rs`, with a full copy in `sr/` and in `bs/`; Serbian Cyrillic transliterated for the word checks by `latin()` of `src/common/text/numbers/scan.rs`):** *jedan, jedna, jedno* and *dva, dvije* (sr *dve*) agree with the noun after them (`1 kuća` jedna kuća, `2 kuće` dvije kuće, `1 selo` jedno selo, `1 dijete` jedno dijete, `1 stvar` jedna stvar, `2 noći` dvije noći, `21 kuća` dvadeset jedna kuća, `1 auto` jedan auto; the gender from the ending, with lists: the feminine a-stems `FEMININE_A` by their stem in every case, `1 minute` jedne minute, `1 minutom` jednom minutom, `1 minuti` jednoj minuti, Serbian *minut* masculine but for *minute* and *minuti*; a word in -e is neuter only in -je, -lje, -nje (not -ije, not the feminine genitives of `FEMININE_JE`), -ište, or listed in `NEUTER_E` (with the neuters in -đe, -će, -ce, `1 oruđe` jedno oruđe, `1 drvce`, `1 smeće`), `1 dijete` jedno dijete, `1 ime` jedno ime, so `1 ure`, `1 karte`, `1 svađe`, `1 ulice` jedne; masculine `MASCULINE_E`, `1 rezime` jedan rezime (but `1 finale` *jedno finale*, I-248); the maintainer's report of 2026-12-11, I-50, had *jedno minute*), 1 declines after a preposition, also past a word of degree (`APPROXIMATELY`: `prije otprilike 1 minute`) (`s 1 prijateljem` s jednim prijateljem, `u 1 satu` u jednom satu, `u 1 godini` u jednoj godini, `do 1 godine` do jedne godine, `od 1 sata` od jednog sata, `za 1 kunu` za jednu kunu), 3 and 4 and the oblique forms of 2 are left alone; nothing counted keeps *jedan, dva* (`1 i 2`, `stranica 2`, `T2`, `Pentium 2`, `u 1 ujutro`). Ordinals with a period before a noun take the case the noun's ending and the preposition show (`1. mjesto` prvo mjesto, `na 1. mjestu` na prvom mjestu, `u 2. razredu` u drugom razredu, `u 21. stoljeću` u dvadeset prvom stoljeću, `3. članak` treći članak, `1. stranica` prva stranica, `7. listopad` sedmi listopad, `7. listopada` sedmog listopada, `1990. godine` tisuću devetsto devedesete godine, `u 1990. godini` devedesetoj, `u 90. godinama` devedesetim, `konac 80. godina` osamdesetih, `do 3. razreda` trećeg, `početak 2. svjetskog rata` drugog, `osvojio je 1. nagradu` prvu, `To je 1. liga` prva; the cardinal where nothing is counted, `1. je`, `1.` alone, `2026.` before a capital); a full date is read in the genitive with the year as the feminine ordinal of *godine* (`7. 10. 2026.` sedmog desetog dvije tisuće dvadeset šeste, sr dve hiljade), in the nominative after *danas je / datum je* (`Danas je 7. 10.` sedmi deseti), and `7. 10.` without a year sedmog desetog; the unit signs are nouns (`1 €` jedan euro, `2 €` dva eura, `5 €` pet eura, `21 €` dvadeset jedan euro, `1,5 €` jedan zarez pet eura, `1 $` jedan dolar, `1 %` jedan posto, `1 °C` jedan stupanj Celzija, `2 °C` dva stupnja, `5 °C` pet stupnjeva Celzija; sr `1 €` jedan evro, sr/bs `5 °C` pet stepeni Celzijusa); unit abbreviations by gender (`1 min` jedna min, `2 min` dvije min, `1 kg` jedan kg); a glued minus is *minus* (`-5 °C` minus pet stupnjeva Celzija); thousands with a period or a space are one number (`1.000` tisuću, `1 000 000` milijun, `1.000,50` tisuću zarez pedeset, `1.000 €` tisuću eura; not after a digit, a bracket, *telefon*, *broj* or a name); a range reads *do* (`1991.–2000.` and `od 1991. do 2000.` tisuću devetsto devedeset prve do dvije tisućite, `2-3 dana` dva do tri dana, `10-15 %` deset do petnaest posto, `15.–20. ožujka` petnaestog do dvadesetog ožujka, `3.–4. mjesto` treće do četvrto mjesto, `u 7. i 8. razredu` u sedmom i osmom razredu; a hyphen only between small numbers or two years, `716-844` stays); `2x` dva puta, `1x` jedanput, `2-godišnji` dvogodišnji, `3-godišnja` trogodišnja, `10-godišnjica` desetogodišnjica, `4-sobni` četverosobni (sr/bs četvorosobni), `57-godišnji` pedesetsedmogodišnji; `u 8.30`, `od 8.30 do 16.00`, `Sada je 8.30` are times, `24:00` too; `u 5` stays *u pet*. Tests: `tests/formant.rs` `croatian_serbian_and_bosnian_numerals_agree_with_their_nouns`, `src/common/text/numbers/tests.rs` `croatian_serbian_bosnian_ordinal_cases`.

### What a letter is to the number reader

`Text::is_word()` and `is_letter()` of `src/common/text/numbers/scan.rs`, for the
shared code and every language's `numerals.rs`: any character that is not ASCII,
but for the typographic quotation marks and the ellipsis (`is_quotation()`,
2026-12-24, I-118), which are what the straight marks are. Ask these for the
character at a position, never the byte (`t.at(i) >= 0x80`): until then *„7.
listopada“* was *sedam. listopada* and *„Kava 8 €“* had no *eura*. Test:
`typographic_quotation_marks_are_what_the_straight_ones_are`.

**For a real letter ask `letters_at()`, `after_letter()`** (2026-12-25, I-137): to
`is_letter()` a dash, an arrow, × and ° are letters too, so *10.000–15.000* was no
thousands. What may follow a number in groups of thousands is
`may_follow_thousands()`: anything but a letter, a word after periods (*1.500kg*),
a unit after blanks (*1 500kg*, not *12 345a*).

The only blanks a rule needs to know are the space and the tab. A no-break,
narrow no-break, thin or any other Unicode space is made an ordinary blank, one
for one, at the top of `convert_numbers()` and `convert_digits()`
(`ordinary_blanks()` in `src/common/text/numbers/mod.rs`, 2026-12-25, I-121), so
never add one of them to a rule: until then some rules knew three of them, and
with a no-break space *do 7. listopada* was *do sedam. listopada*. Test:
`a_no_break_space_is_an_ordinary_blank`.

### Ranges, fractions, neuter nouns in -e (2026-12-25, I-124 to I-127, I-131, I-135, I-137 to I-140)

- **A range that begins with 1 or 2** has the noun's gender: `one_of_range()` of
  `hr`, `sr`, `bs` (*jedan do dva dana, jedno do dva mjesta, jedna do dvije
  godine, za jednu do dvije godine, jedan do pet gostiju, nakon jedne do pet
  minuta*), `range_left()` of `sl` (*en do dva meseca, eno do dve leti, eno do tri
  leta, eno do pet let*). The gender is `range_gender()` (I-140): the lists
  `MASCULINE_GENITIVE`, `FEMININE_GENITIVE_PLURAL` and `NEUTER_GENITIVE`, then
  endings, then masculine. A word goes into a list only where the endings are
  wrong. Serbian *minuta* is masculine.
- **A range behind a verb** is its object (`hr`, `sr`, `bs`; 2026-12-26, I-125,
  I-140): `object_before()` finds the verb before the number, past *sam, je, obično*
  and the like. `WITH_OBJECT` (*imati, kupiti, popiti, uzeti*) gives *Popij jednu do
  dvije tablete*, `WITH_DURATION` (*trajati, čekati*) only for a span of time
  (`is_span_of_time()`: *Traje jednu do dvije godine*). People and animals have the
  accusative of the genitive (`is_animate()`: *Igra ima jednog do šest igrača*, *za
  jednog do šest igrača*), things not (*ima jedan do pet stupaca*). The nominative
  stays behind *se* (*Uzima se jedna do dvije tablete*), *treba, dolazi*, an *ima*
  that says what there is (*U sobi ima jedna do dvije osobe*) and at the head. A verb
  that is missing goes into its list; forms that are also a noun's or an
  adjective's into `NO_OBJECT_FORMS`.
- **The same with words between the numbers** (*Traje 1 do 2 dana, Uzmi 1 ili 2
  tablete*): `range_in_words()`; and one unit behind such a verb (*Košta jednu kn*).
- **A zero before a period** begins no thousands (*0.005 mg, 0.500 €*; I-135).
- **A range of numbers with their thousands set off** says *do* (I-137):
  `Text::thousands_range()`, behind a hyphen only before the thousands of a
  greater number. The left number is written with its *do*, and the loop reads
  the right one.
- **The period after the second number alone** is both ordinals' (*5-7.
  listopada, 1–4. razred, 5–7. 10. 2026.*; I-138), where something is counted.
- **What the second number is written on to** belongs to both (*2-3x* dva do tri
  puta, *2-3-dnevni* dvodnevni do trodnevni, *2-3-krat* dvakrat do trikrat;
  I-139): `times_at()` and `compound_word()` of `hr`, `sr`, `bs`, `compounded()` of
  `sl`, which a single number uses too.
- **A range of ordinals with blanks around the hyphen** (*10. - 15. svibnja*):
  `Text::is_ascending_range()`; only with a greater second number and a noun,
  else the hyphen is a dash between two sentences.
- **The lower number of a fraction** (*1/2 žličice*) agrees with nothing:
  `Text::is_denominator()`.
- **Neuter nouns in -e**: `NEUTER_E` and the endings of `is_neuter_e()`
  (*stoljeće, poduzeće, dostignuće*).
- **Slovenian *ob 1***: only the end of the phrase makes it the hour
  (`is_punct_or_end()`; for a period, a comma and a colon written on to it
  `ends_phrase()`, *Pridem ob 5.*, I-194), never a letter that is not ASCII (*ob 1 šoli*).

Tests: the ten before `versions_marks_and_sections_are_no_dates` in
`src/common/text/numbers/tests.rs`.

### What a number belongs to: versions, files, years, steps, lists (2026-12-25, I-142 to I-154)

The helpers are on `Text` in `scan.rs`, the grammar in each language's
`numerals.rs` (three copies for `hr`, `sr`, `bs`; `sl` has its own).

- **No date** (I-142): `Text::is_version()` (names of systems, programs and
  standards, *verzija, inačica, različica*, a glued *v*; a name that a
  pronunciation dictionary rewrites, *iOS* to *AjOEs*, is found before the
  dictionaries by `versioned_programs()` and handed to the converter in `Text`,
  I-193: **a rule that asks for a word sees it as the dictionaries left it**), and `is_labelled()` of the
  language: sections (`DECIMAL_LABELS`) and what is measured (`MEASURES`, also
  across *je, iznosi, od*). A date is the default. Before adding a name, ask
  whether a date can stand behind it (*Zoom 5.3.*, *Dela 5.3.*).
- **File names** (I-143): `EXTENSIONS` in `silent_dot_end()`. An extension that is
  a word of a language does not go in.
- **Years** (I-144, `hr`, `sr`, `bs`): `is_year()` (1000 to 2100) with a silent
  period is a year whatever follows; `year_ending()` takes the case from the word
  before. Slovenian years are cardinals.
- **Ranges with a decimal** (I-145): `Text::decimal_range()`, only with the dash
  written on to both and a greater second number; not before a date
  (*15-20.3.*).
- **Steps** (I-146): `Grammar::is_command()`; the period then stays and ends the
  clause. `hr`, `sr`, `bs`: *-ite*, *-jte* without `NOT_COMMANDS`, *-iraj*,
  `COMMANDS`; `sl`: the table of finite verbs and `COMMANDS`.
- **Lists** (I-147, I-148): `Text::ordinal_chain()` finds ordinals that commas or
  slashes join, `chain_words()` reads them with one ending; a slash is the short
  pause. Two with a comma alone are no list.
- **1 and 2 before a verb** (I-149, `hr`, `sr`, `bs`): `is_verb()`; nouns so spelled
  are named there (*oluje, država*). `is_masculine_o()`: *dio, posao*, every *-ao,
  -eo, -io, -uo*. `LABELS` got only nominatives: *u sezoni 2 pobjede* counts.
- **IP addresses** (I-150): `Text::is_ip_address()`, before anything reads
  thousands.
- **The noun behind a later ordinal** (I-151): `Text::shared_noun()` and
  `shared_ending()`; nouns of time and classes only.
- **Classes with a letter** (I-152): `Text::class_letter()`. The Latin *v* is the
  Slovenian preposition.
- **Prices with the currency in front** (I-153): `prefixed_range_end()` in
  `currency.rs` and `Grammar::currency_range()`.
- ***2. dana*** (I-154): `ORDINAL_GENITIVE`.

The new methods of `Grammar` have defaults, so a language without them reads as
before. Tests: the thirteen from `versions_marks_and_sections_are_no_dates` on in
`src/common/text/numbers/tests.rs`.

### Labels, ranges of times, classes, decades (2026-12-25, I-155 to I-169)

`hr`, `sr` and `bs` are three copies with two differences besides the number words:
Serbian *minut* is masculine, and in Serbian and Bosnian *stavka* is an item
(feminine), since a paragraph is *stav*.

- **Behind a label the number agrees with the label** (I-157): `label()` (the parts
  of a law or a document in every form, with the ordinal's ending),
  `before_label()` (goes back to the preposition: *u člancima 5. i 6.* petom i
  šestom, *propisano člancima 5. i 6.* petim i šestim), `label_ending()`. This is
  the default. What stands behind the number and has a number of its own is
  listed there (`COUNTED`, `BOOKS`, and for *član* `member_ending()`: *član 3. bataljona*, *završni
  stavak 9. simfonije*); add a word there, never a verb or a participle to a list
  of what is not counted. A capital ends the sentence unless it is a law's
  (`law_follows()`: *u članku 5. Zakona o radu*). `numbered_label()` goes back over a
  list or a range to its label (*točke od 1. do 5.*, *stavovi 3, 4. i 5.*).
- **At the end of a sentence the number behind a label is an ordinal too** (I-170,
  the maintainer's decision: *Vidi članak 5.* peti): `label_at_end()`. Whether its
  period is silent or also ends the sentence is `ordinal_period()`, which lists and
  ranges ask too. `counts_labels()` keeps the cardinal (*Broj članova 5.*), and so does
  a neighbour without a period (*članci 5 i 6.*, `is_behind_plain_number()`).
- **An abbreviated label** (*čl., st., toč., tač., t.*) has the case of the word written
  out: `case_of_abbreviated()` goes back over the labels before it
  (`citation_before()`, and `cited_before()` past the names of laws in a list),
  `governed_case()` asks the word before the first of them. A verb or a noun read in
  the wrong case goes into one of its lists; what a word governs can be measured on
  *članak, članka, članku, člankom* in a corpus. *Stavku* uses it too, for the item
  beside the paragraph. **Corpora have next to no abbreviated labels**, so an old
  against new comparison shows nothing here: abbreviate the labels written out in
  them and compare the number with that of the whole word (95 % the same), and look
  at what was right before and is not now.
- **Ranks and rulers** (I-157): `before_verb()` (*Klub kao 3. ulazi*, *Marija je 3.
  došla*), `ruler_ending()` by a list of names (*Karlo 5. bio je*).
- **Nouns like *problem, tim, razlog*** (I-169): their last letters are an ending's
  too, so `own_ending()` names them. Add a noun there when its ordinal comes out in
  an oblique case.
- **Verbs** (I-157, I-159): `is_verb()` by lists and endings, `is_predicate()` with
  the word before the number: behind a preposition *udaje, predaje, pobjedi* are
  nouns. A noun in *-ira, -avlja, -aju* that is missing goes into `NOUNS`.
- **Years** (I-155, I-158): `is_counted_year()` (*1700. godišnjica*, *na 1050.
  mjestu*, *svoj 2000. koncert*; a year is the default), `before_godina()` (the
  nominative, but *-ih* for decades: *početkom 1990. godina, 1960-1970. godina*),
  `season_begin()` (*u sezoni 2020/21., od 1998-99.*).
- **Names with a number** (I-160): behind `NUMBERED_NAMES` only units of time and
  *utakmica* are counted. Two labels in a row have their own numbers (*Sezona 1
  epizoda 2*).
- **Clock times with a hyphen** (I-156): `Text::clock_range()` for colons.
  With periods `period_range()` (`hr`, `sr`, `bs`) and `period_times()` (`sl`) want a
  word of time before or behind them, or an en dash between round minutes, and no
  unit; `Text::behind_time_word()` and `before_joined_times()` find the word before
  the first of several and past a colon (*Radno vrijeme: 8.00-12.00 i
  13.00-15.00*).
- **The unit on both numbers** (I-167): `Text::unit_range()`; not behind a ratio
  (*omjer, odnos, razmjer*).
- **A date behind a measure** (I-162): `is_labelled()`; behind *iznosi, znaša* the
  number is always the value. `Text::before_joined_decimal()` finds the label of a
  second section (*u točkama 3.1. i 3.2.*).
- **Classes and seasons** (I-163, I-164): `Text::class_chain()`, also with the
  preposition again (*u 5. a i u 5. b razredu*); `chain_words()` for seasons.
- **A list is read again from every number in it**: `class_chain()` and
  `ordinal_chain()` stop after 16 and 32 items. Give a new one a limit too.
- **Days before a verb** (I-157): `before_verb()`: behind *od, do, između, nakon*, a
  weekday, *dana, sutra, se* the number is a day (*Od 15. važi*), behind *kao, svaki,
  ponovno* and a comma or a surname in *-ić* a rank, else the cardinal.
- **Two dates with a dash** (I-156): `Text::date_range()` and `dates()` of the
  language, before the times; months of one digit without the last period only
  behind *od* (*od 5.10-12.10.*).
- **Shares** (I-167): `Text::are_shares()`: two percentages that make a hundred behind
  a word of dividing are no range.
- **Lists whose first number has no period** (I-157): `is_first_of_list()` (*učenici 3,
  4. i 5. razreda*); a hall, a house or a line has its own number.

Tests: the last eighteen of `src/common/text/numbers/tests.rs`; the last four hold the
third review's sentences.

### Agreement across words, ranks, results (2026-12-26, I-173 to I-189)

Three copies for `hr`, `sr`, `bs`; `sl` has its own. What is in `scan.rs` serves all four.

- **The preposition before a joined phrase** (I-175): `governing()` goes back over *i,
  ili, te* and commas (`Text::counted_before()`); `sl` `governing_before()`.
- **1 before a genitive** (I-177): `is_genitive_a()` by `MASCULINE_GENITIVE`,
  `NEUTER_GENITIVE`, `OTHER_GENITIVE` and endings; only for a bare 1, never behind a
  locative or in a range. A noun of a user interface that comes out as *jedna* goes into
  `OTHER_GENITIVE`, unless it is also a feminine nominative (*lista, snimka*).
- **Hexadecimal** (I-179): `read_hexadecimal()` in `mod.rs`, before the currency.
- **The *s* behind a number** (I-180): `is_preposition_s()`.
- **First persons** (I-181): `FIRST_PERSON`, `FIRST_PERSON_TAILS`; `sl`
  `is_first_person()` by the table of finite verbs.
- **Two ordinals and a preposition** (I-182): `Text::noun_of_next()`.
- **1 before a unit** (I-183): `governed_by()`, `one_of_unit()`; `sl` `before_unit()`, for
  1 and 2 only. *Nad* and *pod* leave the Slovenian number plain (SUK 1.1: 28 to 21).
- **Ranks** (I-184): `ranking_end()` lists what one ranks by, `ranked_ending()` takes the
  gender from the noun behind it, else from the subject.
- **Written endings** (I-187): `with_ending()`. A single letter behind a hyphen is a class
  (*5-a*).
- **Results and ranges** (I-188, I-189): a dash between small numbers that do not rise is
  silent unless a unit or *od, između* says otherwise; `is_counted_range()` for three
  digits.

Tests: the ten from `a_number_agrees_across_a_conjunction` on in
`src/common/text/numbers/tests.rs`.

### What a number counts: signs, units, halves, centuries (2026-12-28, I-203 to I-213)

- **Whether a number is part of a word** (I-204): ask `Text::is_written_on()`, never
  `is_word(start - 1)`, to which a bullet, an arrow and ≥ are letters. A dash counts only
  behind a letter or a digit. `Text::is_multiplied()` is the 1 of *3x1 tableta* (I-208),
  which counts.
- **21, 31 before a noun in -a** (`hr`, `sr`, `bs`; I-206): `is_feminine_in_a()`: the lists,
  then the longest ending of `GENITIVE_TAILS` or `FEMININE_TAILS`, else feminine. A noun
  with the wrong gender goes into `FEMININE_IN_A` (*21 torta*, I-230; `sr` and `bs` have *planeta*
  there, `hr` has it as the genitive of *planet*) or `GENITIVE_IN_A`. A bare 1 and the
  first number of a range do not ask it (`one_of_range()` has `range_gender()`).
- **The genitive plural in -i** (*21 sekundi, torbi, milijardi*; I-207) is feminine and is the
  dative only behind a preposition of the dative or the locative.
- **A unit written on to its number** (*2min*; I-209) is counted as one behind a blank. A single
  letter is a name's when it is a capital or the word before has one inside (*iPhone 2s*).
- **Before a half** (*2 i pol godine*; I-210) the noun behind *pol, po, pola* decides. In `sl`
  `two_and_a_half()` (I-329): *dva in pol metra, dve in pol uri, po dveh in pol letih*.
- **Centuries** (`hr`, `sr`, `bs`; I-215): *st.* and *stolj.* behind a number of up to two
  digits and its period are written out before the numbers are read (`write_out_centuries()`,
  through `Grammar::write_out()`), so every rule that knows *stoljeća* reads them. The case is
  that of the word before the first of the numbers (`century_case()`). Not a paragraph (*čl. 5.
  st. 2.*) nor a burn (*opekline 2. st.*). In `sl` (I-330, the tester's answer of 2026-12-29)
  `write_out_centuries()` of its `numerals.rs` does it for *st., stol.* and *stolj.*, with the
  ending of *stoletje* from `century_ending()`; not a degree (*opekline 2. st., študij 2. st.*).
- **Abbreviations that are written out** (`hr`, `sr`, `bs`; I-332, the maintainer's decision of
  2026-12-29): the century above, *br.* before a number (*u br. 5* is *u broju pet*, *r. br. 5*
  *redni broj pet*) and *dr. sc., mr. sc., mr. pharm., dr. med. (dent., vet.), dipl. ing./inž.,
  dipl. oec., dipl. iur.*, in `written_out.rs`, one text in the three folders. The periods may be
  missing, since a screen reader takes those between two letters away (*dr sc.*, *br 5*). The case
  is the preposition's (*s dr. sc. Anom*), else what the name shows; the gender is the given
  name's (`person()`: *Ivana Horvat* a woman, *Ivana Horvata* a man in the genitive). What differs
  between the languages is `Titles`, in their `numerals.rs`.
- **A title before a name** (`hr`, `sr`, `bs`; I-336, the maintainer's answers of 2026-12-30, "Sam
  zaključi gdje bi pasalo a gdje ne bi"): `before_a_name()` in `written_out.rs` for *dr., prof., doc.,
  akad., ing., mr., izv. prof., red. prof., g., gosp., gđa, gđica, mons., vlč., preč., pok.* and *sv.*,
  with the gender of `person()` and the case of the word before it or of the name (*otkriće dr.
  Vučića*, *Ulica dr. F. Tuđmana*). **Only where a name follows** (*akad. god., i dr.*) or, for
  *prof.* and *ing.*, stands before a comma. *Mr. Bean* and *DR Kongo* are other things; *gđa* and its
  cases are always read out. A period behind a name ends the sentence, so the first word of the next
  is no name (`names_after()`).
- **Abbreviations of one reading** (`of_one_reading()`, I-336): *npr., itd., itsl., tj., odn., cca,
  i sl., i dr.*, in small letters, everywhere but in an address. *i dr.* is *i drugi, i drugih* behind
  names, *i drugo* behind things, and a doctor where one was named before or a surname follows.
- **Slovenian** (I-340, the tester's answer of 2026-12-30, "da, ali pazi na kontekst"):
  `languages/sl/written_out.rs`, of its own. `person()` tells gender and case by the given name
  (`tables/given_names.txt`, `MEN_IN_A`, `WOMEN`, `WOMEN_IN_A`), the surname (a man's declines, a
  woman's does not: *z dr. Novak* is *z doktorico Novak*), the word before (a preposition, *hvala*,
  *po mnenju*, an office) and the verb (*Dr. Novak je povedala*); with nothing to go by *doktor*.
  *ga.* is also the pronoun that ends a sentence: `is_madam()`. `saint()` for *sv.*, `so_called()`
  for *t. i.*, which stays as it is where the word behind it does not show the form. After a change
  compare it with the tags of the names in SUK 1.1 and read every moved word.
- **Slovenian *št.* and *str.* with a number** (I-346): `number_or_page()` in the same file. *številka*
  stands in the nominative beside a noun (*v hiši številka 12*) and in the case of the preposition or the
  verb right before it (`case_before()`: *pod številko, glej številko*; *na* and *v* have the locative, but
  the accusative behind a verb of going or calling: *pojdi na stran 7, pokličite na številko*). *str.* before
  a range is the plural (*na straneh 5 do 7*), and it is written out behind its number too (*240 strani*).
- ***str.* with a number** (`hr`, `sr`, `bs`; I-348, the maintainer's answer of 2026-12-30): `page()` in
  `written_out.rs`; the word is *stranica*, in Serbian *strana* (`Titles::page`, the maintainer's word).
  Before a number (*otvori str. 7*), behind one it counts (*240 str.*) and behind an
  ordinal (*na 7. str.*). `page_case()` has the case: the preposition's (*na* the accusative behind a verb
  of going, `leads_to()`; *sa* the genitive, *tekst sa stranice 7*, but *usporedi sa stranicom 7*), the
  adjective's, the verb's whose object it is (`object_before()` of the numerals and `VERBS`), the genitive
  behind *nema* and a part of a page. `has_more_pages()` has the plural (*5-7*, *5 i 7*, *5, 7 i 9*; not
  *od str. 5 do 7* nor *7-2*). The number before it that is another one's gets a comma (*sv. 2. str. 45* is
  *sv. dva, stranica 45*, not *druga stranica*).
- Every other abbreviation is read as it is written (*km, tzv., ul., god.*; *str.* without a number).
- **Centuries in Roman numerals** (I-218): `roman::centuries()` (`numbers/roman.rs`) writes them
  as *19.* before anything else, by the `CENTURIES` of the language (its nouns, what joins two
  numerals, whether the period may be missing). Only before the noun, or joined to a numeral
  that stands before it. *I* without a period is the conjunction at the head of a sentence.
- **The other Roman numerals** (I-220): `roman::numerals()` writes them as ordinary digits (*2.* or
  *2*) behind `centuries()` and before `write_out_centuries()`, so the rules for digits read them:
  give a rule for a number, never for a numeral. What a language says about them is its `ROMANS`
  (`Romans`, in `numerals.rs`; `sl/rules.rs`). A single *I, V, X* counts only with its period before
  the noun of an ordinal, behind a part of a book, or behind a ruler. A noun missing behind a name
  (*Zagrebu V. gimnazija*) goes into `numbered`.
- **A numeral that is also a word needs a reason** (I-224 to I-229). *VI* and *IV*:
  `is_surely_numeral()` (a noun of `is_ranked` or `numbered` behind it, a part, a name or a model
  before it, its period). *I*, Slovenian *V*, between two capitals joins a title
  (`joins_a_title()`), but not behind one of `headings` (singular only) nor behind a ruler with a
  byname. Behind a number in digits only before a ranked noun (*ZG 1234 IV*). A missing noun
  goes into `is_ranked`, a word that begins a sentence and names nothing (*Terapija IV*) into
  `no_names`. When in doubt it stays letters: do not make the default a number again.
- **Rulers** (I-220): `rulers.rs`, the same text in `hr`, `sr` and `bs`, and one of its own in `sl`.
  `ruler()` gives a name's ordinal ending in every case; it is written out as a word. A name that
  anybody has is in `EVERYDAY` as well: with a single letter (*Ivan V.*) it is a ruler only beside a
  title, a second name, a byname (*Habsburški*), or in a sentence that speaks of rulers (`is_royal()`
  of `rulers.rs` for the words, of `roman.rs` for the sentence, a century or a year). A missing ruler
  goes into `KINGS`, `KINGS_IN_A` or `QUEENS`. **`is_royal()` takes no word that is said of anybody**
  (*naslijediti, opsada*), and no beginning that another word shares: *kralj-* is also *kralježnica*
  and Kraljevica, *velik-* Velika Gorica (I-226). Whole forms, or stems long enough, and the ones a
  place may have only with a small letter. An age behind the initial (`has_age()`) makes it nobody's.
- **Before *sv.* and *svj.*** (I-232) `Text::noun_at()` gives the noun behind the abbreviation, so *2.
  sv. rat* is *2. svjetski rat* to every rule; the abbreviation is read as written.
- **Behind a part of a law** (I-231) a demonstrative is not counted (`DEMONSTRATIVES`: *Prilog 2. ovoj
  Uredbi*). *Dio* is no label, since it is mostly a part of something counted (*dio 19. stoljeća*):
  `part_ending()` knows it before a demonstrative.
- **Compounds** (I-233): `compound()` drops the joining o a writer has put down (*15-ogodišnjak*); the
  second parts are listed there.
- **Length** (I-222, I-223): `prev_word()` and `next_word()` stop after `LONGEST_WORD`, `governor()`
  after eight words. A rule that goes back in a loop needs a limit.
- **A person that is counted** (`hr`, `sr`, `bs`; I-214): *Vidim 21 učenika* and *Imamo 1 učenika*
  have *jednog*, where a verb asks for an object (`object_before()`) and behind 1 alone. *21
  učenika* elsewhere is written against the grammar (for *21 učenik*) and keeps *jedan*: the
  noun is read as it is written. A person that is missing goes into `is_animate()`.
- **A range before a sign or an abbreviation** (I-212): `one_before_sign()`; only where
  the unit's noun has cases (`dative_singular`), so *posto* keeps *jedan*.
- **Serbian min** is in `MASCULINE_UNITS` (I-213).
- **`versioned_programs()`** (I-203) hands the dictionaries the last eight words before
  every version in one piece. Whatever is done once per number must not read the text
  from its beginning.

Tests: the nine from `a_sign_before_a_number_is_no_letter` on in
`src/common/text/numbers/tests.rs`, and its last ten for I-221 to I-233.

### Blanks around a dash, capitals, adverbs, endings on digits (2026-12-28, I-236 to I-254)

- **`spacing.rs` runs before the numbers are read**, behind `dates::normalize()`: it writes what
  stands apart as the form that the rules know, so that no rule has to know the blanks. The table
  at its head has every form: *15. 3. – 20. 3.*, *8.00 - 16.00*, *08-16h*, *od 100 - 200*,
  *1:25 000*, *12. TRAVNJA*. A new form of a range with blanks goes there, not into
  `number_at()`. What a language says about it is its `RangeWords` (`Grammar::range_words()`,
  `RANGES` in `numerals.rs`): the words that ask for a range and what they put for the dash, the
  words of time, the months. A language without it reads as before.
- **It needs a reason**: a word of time or the *h* beside hours, *od* or *između* before plain
  numbers, a second date later than the first. *Šifra 08-16* and *Karta 20 - Novo* stay.
- **Months with a capital** (I-243): only the genitive, only behind a day and its period. *Marta,
  Maja, Juna, Jula, Augusta* are names: with a year behind them, or in capitals without a surname.
- **Telephone numbers** (I-237): a domestic number with a slash or in pairs is one only behind a
  telephone word (`is_named()` in `phone.rs`).
- **Adverbs** (I-244): `counted_behind()` of `hr`, `sr`, `bs`, `past_adverbs()` of `sl`: 1 and 2 agree
  with the word behind *teško, vrlo, malo*. A missing adverb goes into `ADVERBS`; a word that shows
  that nothing is counted (*1 malo kasnije*) into `LATER`.
- **1 before a word in -u** (`hr`, `sr`, `bs`; I-245): `is_feminine_in_u()`, only behind *u, na, po*; a
  masculine noun that comes out as *jednu* goes into its `MASCULINE`.
- ***KM*** in capitals (I-246): `is_mark()`; *km* is the kilometre, and so is *KM* before */H* or in a
  line of capitals.
- **Gender** (I-247 to I-249): `is_feminine_i()` has the tails of the masculines (*-test, -fest, -rest*);
  *finale* and *polufinale* are neuter by usage and the maintainer's decision (*prvo finale*), Slovenian
  masculine; `MOTHER_AND_DAUGHTER`.
- **Endings written on to the digits** (I-251): `with_ending()` and `compound_word()` (`sl`
  `compounded()`) take them without the hyphen too, but no letter alone, no *em*, no name of the
  net, and of the compounds only the parts in `GLUED`, which are no words of their own.
- ***70%-tni*** (I-252): `percent_adjective()`, asked before every unit sign.
- **A Roman numeral behind a capital** (I-253) is a name's number, but not before a noun that
  ordinals count, since every word that begins a sentence has a capital; an abbreviation (*ERM II*)
  keeps it.
- **Length** (I-236): `is_grouping_comma()` looks at the numbers near it only.

Tests: the last nineteen of `src/common/text/numbers/tests.rs`.

### Signs, addresses, the border between two items, agreement (2026-12-29, I-256 to I-308)

The order of `convert_numbers_with()`: the blanks of the typesetter, `signs::write_out()`,
`addresses::mark_periods()`, `dates::normalize()`, `formulas::write_minus()`, `write_out()` of the
grammar, `spacing::close()`, then the numbers. Each writes a form that the rules behind it know.

- **The border between two items** (I-268, I-269): NVDA and Linda put three blanks between two items
  of what they read (two end an item, the driver joins with one more). `is_item_end()` in `scan.rs`:
  three blanks, or a tab, which stands between two cells. Over it nothing is counted, joined,
  declined or continued. For the front end the word behind it begins a sentence
  (`Word::after_item`), without a pause: a preposition is one, and a verb with a capital a command
  (*gumb   Zatvori*; in small letters it goes on, *-d, --udp   koristi*). A capital letter
  before the border is that letter (*gumb   S   gumb   M*); a small one is the preposition it is
  without the border, which also stands where a link begins inside a sentence (*u suradnji s
  poveznica   Hrvatskim savezom*). The engine's `STYLE_MARK` has blanks around it that are no border. A new
  rule that looks at the next word gets this from `next_word()`; one that goes over the bytes itself
  has to ask. `prev_word()` still looks over it.
- **Signs of amounts** (I-275): `signs.rs` writes ½, ², ³, CO₂, µ, ‰, ℃ and × in words or in the form
  the rules know; the words are the language's `SIGNS` (`SignWords`). Behind a letter a fraction is
  none (a text in the wrong code page has them), a small figure behind a word or a year a footnote,
  and two small digits behind an hour are its minutes (*od 8⁰⁰ do 16⁰⁰ sati*).
- **Square and cubic metres** (`hr`, `sr`, `bs`; I-275, the maintainer's answer of 2026-12-30):
  `metres.rs`, one text in the three folders, through `Grammar::write_metres()` before anything
  else: *65 m²* and *65 m2* are *65 metara kvadratnih*, *€/m²* *po metru kvadratnom*, *m³* *kubičnih*
  (`sr`, `bs` *kubnih*), with *dm, cm, mm, km* too. Slovenian keeps *m na kvadrat*.
- **A fraction that comes in pieces** (I-275): Speech Dispatcher's server writes *1½* as *11⁄2* (NFKC)
  and NVDA and Linda name ½ by their tables. `join_fractions()` in `signs.rs` puts the first
  together, and the add-ons carry a number with a fraction as *1⸱1／2* at every level.
- **Slovenian one and two and a half** (I-329, I-338): `one_and_a_half()`, `two_and_a_half()`: *en
  in pol metra, ena in pol ure, pred eno in pol ure, dva in pol metra*.
- **Minus** (I-259): `read_glued_minus()` for a minus glued behind *=, <, >, (* and the like;
  `formulas.rs` for a calculation, solved (*5-3=2*) or with an equals sign before it that no name
  longer than a letter stands before (*x = 10 - 4*, not *id=50-3*). *5-3* alone is a range or a score.
- **Addresses** (I-257): `addresses.rs` marks the periods of a web or e-mail address and of a name
  with three parts and more, so that `split_clauses()` and the number rules leave them alone.
- **Abbreviations before a number** (I-258): `behind_abbreviation()` in `scan.rs`: the period of
  *br.5, str.7, čl.5* is silent as in *br. 5*. Titles (*dr.sc., dipl.ing.*) are `is_title()` in
  `clauses.rs`.
- **Ranges** (I-262): the preposition gives the word (*od* ... *do*, *između* ... *i*, *med* ... *in*);
  a price or a unit has to stand on both sides or on the second. The dashes U+2010 to U+2015 end a
  word as the hyphen does (`is_dash_edge()`; I-279), so *1. lipnja–31. kolovoza* is two dates;
  between two months and two spans of time `spacing::nouns()` writes the dash apart.
- **Capitals** (I-263): `in_capitals()` asks for most of the words of the sentence. Never decide it by
  the word before the number: *TRAVNJA* alone made a text in capitals of any line.
- **A zero before the day or the hour** (I-276, I-280): `spacing::day()` and `hour()` leave it out
  before the name of a month and before a word of time. `names_month` has the months in every case,
  `short_months` the abbreviations of programs (*5. sij 2026.*).
- **Ordinals** (I-278): the gender of the noun first (`is_feminine_i()`, `is_feminine_in_a()`,
  `is_neuter_a()`, `is_adjective_i()` ...), then the word before the number, which shows the case
  (*u svom 2. mandatu, svojom 1. knjigom*). The treebanks are the measure: hr and sr 552 of the 565
  ordinals they have in words, SUK 1.1 608 of 680. A noun that comes out wrong goes into the list of
  its gender, in all three folders; a genitive in *-a* (*komandant 5. puka*) into `GENITIVE_IN_A`.
- **The number of a label** (*broja 1 svjetskog tenisa, Greška 401 prilikom prijave*) counts nothing:
  `is_numbered()`, `LABELS`, and in a text of capitals too (*KORAK 2 ODABERITE*).
- **1 before a word in -u** (I-277): the commonest masculine and neuter nouns of hrLex and srLex are in
  `COMMON` and `TAILS` of `is_feminine_in_u()`. Serbian *minut* is masculine, Croatian *minuta*
  feminine: the lists of the three folders differ there.
- **What only describes the noun** (I-280): `is_modifier()` (*2 SMS poruke, 1 PDF datoteka*) and
  `whole_compound()` (*2 e-poruke*) look past it.
- **A colon** (I-306) belongs to a number only with a digit right behind it: `is_colon_in_number()`.
- **The beginning of a sentence** (I-304, I-305): `opens_clause()`: also behind a quotation mark, a
  bracket, a bullet and a dash; `lowercase_first()` knows Cyrillic.
- **Telephone numbers** (I-303): the digit of an earlier number makes none (*Od 5 000 do 10 000*).

Tests: the modules of `signs.rs`, `addresses.rs`, `formulas.rs`, `spacing.rs`, and the last twenty of
`src/common/text/numbers/tests.rs`.

### Telephone numbers

`convert()` of `src/common/text/numbers/phone.rs` runs before grammatical number rules
in both reading modes. `+` / `00` international numbers and domestic leading-zero
numbers accept compact digits, spaces, slashes, dashes and parenthesized codes.
Country code, area/network code and the subscriber number after its third digit
are separated by the user's comma pause (`+385 91 1234567` → `+385 | 91 | 123 | 4567`,
six digits `123 | 456`; up to four digits are one group, eight are 4+4).
Digit mode uses standalone digit names (Slovenian *dve*); whole-number mode reads
cardinal groups. Surrounding words never inflect phone groups. Preserve every
leading zero, including optional `(0)` and Italy's significant zero. A dash, a
slash, a bracket, a tab or two blanks end a number that is whole by its length,
and a comma pause stands before what follows (*+385 91 234 5678 - 20 €*, *01
2345 678 / 091 234 5678*; `ends_before()`, 2026-12-24, I-109); a single blank
ends it only before a price. A shorter number goes on (*+385 91 - 234 - 5678*).
A bracket around the whole number is not an area code's (*Ivan (091 234 5678)*,
I-119).
A screen
reader may take the plus sign before the engine sees it (NVDA at the
punctuation level "none" sends a space for it, at higher levels the word): a
number after the word *plus* / *плус* (`plus_word_before()`; not after a
number, `2 plus 385`) is international like one after the sign, and with
nothing at all a number that begins with 385, 386, 387 or 381 and goes on as
a national number of that country by first digit and length
(`bare_international_ok()`; written together or with the code as the first
group; not groups of three throughout, `385 912 345 678`; not behind a period
or a comma glued to it, but behind *Tel.* and a blank, I-120) is one too:
` 385 91 123 4567  `, `385911234567`. `385 kuna`, `385 911 234` and another
country's number without its sign stay numbers. Country
codes and regional exceptions, ambiguity limits and sources are documented in
`docs/formant.md`, "Telephone numbers". Tests: the `telephone_*` cases of
`src/common/text/numbers/tests.rs` and the audio tests
`telephone_grouping_reaches_the_audio_and_honors_comma_pauses` (`tests/formant.rs`)
and `recorded_voices_pause_between_telephone_groups` (`tests/recorded.rs`).

### Currency amounts

`convert()` of `src/common/text/numbers/currency.rs` recognizes clear grouped decimals such as
`2.150,00` before the phone/identifier guards, so UI labels such as *Stanje*
and *Račun* cannot turn the thousands separator into a spoken dot. Explicit
`€` / `$` / `EUR` / `USD` amounts accept prefix/suffix currency, European and
US separators, space/NBSP/thin-space and apostrophe grouping, Unicode minus,
negative suffixes and accounting parentheses. Minus, decimal and currency
become words before punctuation segmentation; currency follows the amount
with the existing language's grammatical forms. Preserve fractional zeros
and the number mode. Digit mode also speaks an ordinary unary minus. Do not
infer a negative value from parentheses without a currency marker or mistake
an identifier/range hyphen for a minus. A hyphen behind the currency is the
amount's minus unless a word, a number, an opening bracket or a quotation
follows (`is_trailing_minus()`; *Karta 20 € - (novo)* is a dash since
2026-12-24, I-98); a line's end ends the amount, so the rows of a statement
keep their signs. A hyphen or an en dash **before** an amount is a dash where
it has a blank on both sides and text before it (*€20 - €30*, *Pizza - 8 €*)
or is written together with an amount before it (*€20-€30*), and a bracket
behind text is a remark (*Pizza (8 €)*, *100 $ (92 €)*): no *minus*
(2026-12-24, I-106; `is_dash()`, `remark_begin()`, `stands_behind_text()`). It
stays one written on to its amount (*Konzum -30,00 €*), at the start of a text
or a line, after a colon, a bullet, two blanks (the end of a screen reader's
item) or the amount's own currency (*$ - 2,150.00*), and as U+2212. A number
without a currency gets the short pause before such a dash's amount
(*300 - 50 €* and *300 (50 €)* are not 350). A sign or a currency is an
amount's only while the output still ends with it as written: what an earlier
amount was read with is not the next one's (a cell *1.000 €*, then *(500 €)*).
A dash in place of the cents is silent (*8,- €*, *1.250,-- €*, *€ 8.-*;
`no_cents_end()`, 2026-12-24, I-108), with a currency only.
A minus between an amount and its currency stays the amount's (*30,00- EUR
24.12.2026.*), except in *20 - EUR 30* and *20-$30* (`is_next_prefix()`).
Plain numbers read digit by digit follow the same rule for a dash with a blank
on both sides (*8:00 - 16:00*, *Poglavlje - 5*: no *minus*; the short pause
between two numbers, *20 - 30*; `read_digit_mode_minus()`, 2026-12-24, I-111);
as whole numbers they are untouched. Sources, ambiguities and limits are in
`docs/formant.md`, "Currency amounts"; the currency tests cover normalization
(`currency_*` in `src/common/text/numbers/tests.rs`) and both audio renderers
(`currency_amounts_speak_their_value_minus_and_unit_before_punctuation` in
`tests/formant.rs`, `recorded_voices_speak_currency_signs_and_localized_amounts`
in `tests/recorded.rs`).

### The numbers of names: MP3, MPEG-4, ID3 (2026-11-26)

The maintainer's report of 2026-11-25: MP3, MP4, MPEG4, MP1, MP2, ID3 and
the like must never be read as ordinals, in any language. Written together
they never were (`MP3` *em pe tri*: a designation's letters, `LETTER_CODE_MARK`
above), but the period of an ordinal made them one in other spellings, and
the thousands with spaces joined them to the next number. In every language:

- `silent_dot_end()` (`src/common/text/numbers/mod.rs`, the ordinal with a
  silent period before a lowercase word) refuses the number of a name: after
  letters and a hyphen (`MPEG-4. datoteka` was *MPEG četvrta datoteka*, now
  *MPEG četiri*, and the period ends the clause, as after `MP3.`), after
  *MP*, *MPEG* or *ID* written apart (`FORMAT_NAMES`: `MP 3. datoteka` was
  *MP treća*), and before a file's extension glued to the period with a
  digit in it (`1.mp3` was *jedan mp tri* with the period silent, now *jedan
  točka em pe tri*, as `pjesma.mp3`). `U 3. razredu`, `7. listopada`,
  `7.listopada`, `3.–4. mjesto` stay ordinals.
- The thousands with spaces (`number_at()` of `hr`, `sr`, `bs` and `sl`
  `numerals.rs`) do not start from a number glued to letters: `MP3 128 kbps`
  was *MP tri tisuće sto dvadeset osam kbps*, now *MP tri*, the pause
  before a number after a designation, *sto dvadeset osam kbps*.

Where the maintainer heard the ordinal is still open (`TODO.md`). Test:
`the_number_of_a_format_name_is_never_an_ordinal` in
`src/common/text/numbers/tests.rs`. The golden corpus did not move (none of
49,358 renderings), and of SUK 1.1 one sentence has such a shape, unchanged.

### Short pauses inside a clause: clock times, dates, cell addresses

A listener's report of November 2026: a screen reader says a spreadsheet
cell's contents and then its address, and "Marjan A17" was heard as "Marijana
17" (the A was the conjunction *a*, unstressed and leaning on the number); the
hours of a clock time ran into its minutes and the day of a date into the
month. The number converter now leaves three marks in the text
(`src/common/text/marks.rs`; Unicode noncharacters, which no host's text
contains, where a private use character can come from an icon font; they
count up from U+FDD0, and U+FDE8 to U+FDEF are the marks of a Slovenian
clause, `languages/sl/marks.rs`):

- `MINOR_BREAK_MARK` (U+FDD0, written as a word of its own): a short pause
  before the next word. Where: between the hours, minutes and seconds of a
  clock time (`12:30:45`, also `u 8.30`, `24:00`, Slovenian `ob 8.30`) and
  between the day, month and year of a numeric date (`10.11.2026.`,
  `10. 11. 2026.`, `5.3.`, the right side of `15.–20. 3.`).
- `ITEM_BREAK_MARK` (U+FDD2, written the same way): the pause between two
  items a screen reader says in one breath, the **whole comma pause** at every
  rate (`item_break_pause_ms()`; `Word::item_break`, `Phone::item_break`,
  `Utterance::item_break` next to the short pause's flags). Where: before a
  cell's address that follows other words (`Marjan A17`, `1250 C3`, `A1 B2`)
  and before a number that follows an address (`A20 5` is not A25). Not at the
  head of a clause, not after a preposition or conjunction (`u A1`,
  `od A1 do B5`, `v A1`; `leans_on_next()`), not in a range or formula
  (`A1:B5`, `=A1+B2`), and since 2026-12-30 not in the middle of a sentence (`Plin CO2 je`,
  `vitamin B12 je`; `ends_an_item()`): the maintainer heard a pause there without a reason. It was the short pause until 2026-11-10: NVDA sends a
  cell as `Marjan   A17  ` (two items of one sequence, two spaces after each,
  joined by the driver), the engine paused for 54 ms at NVDA's rate 60, and
  the listener heard no pause in Excel. And still none after that: the
  driver's debug log showed that NVDA's Excel support says the address as two
  words, `'Marijan  '` then `'A 3  '`. `spaced_code_begin()` takes that form
  as an address too, but only as an item of its own, since written apart the
  letters are usually a word (`U 5 sati`, `A 3 su došla`, `NA 5 mjesta`): one
  space between one or two capitals and the number, and after the number the
  end of the text, of the line, or two spaces (the end of a screen reader's
  item); not after a word of three or more capitals (`DOLAZIM U 5`). To see
  what NVDA sends, create `%TEMP%\laprdus_debug` and restart NVDA: the driver
  logs every sequence to `%TEMP%\laprdus_debug.log`. Do that before believing
  a replay of what NVDA "should" send.
- `LETTER_CODE_MARK` (U+FDD1, right after the letters): one or two capital
  letters of the English alphabet glued to a number of up to seven digits
  (`A17`, `F5`, `S22`, `U21`, `AB12`, `H2O`, `A4-format`; `code_begin()`) are
  letters, not the words they spell: one letter by the spelling mode like any
  lone letter (*bə* or *be*; a vowel is a stressed word of its own), two by
  their names (*NA5* is *en a pet*). Not small letters (`u20:03` is the
  preposition), not three letters (`TOP10`, `HRT1`), not after a hyphen or
  slash (`R2-D2`, `PS/2`), not before a time or decimal (`U20:03`, `V1.5`).

The tokenizer (`tokenize()`) turns them into `Word::break_before` /
`Word::code`, `expand_words()` reads the letters, `finish_utterance()` puts
`Phone::break_before` on the word's first phone. The front end still reads the
clause whole, so every context rule sees all the words; the synthesizers then
call `split_at_breaks()` and render the parts one after another
(`FormantSynthesizer::synthesize_clause()`, `ConcatSynthesizer::synthesize_clause()`)
with a silence of **half the user's comma pause** between them, shorter by
the square root of the rate when speech is fast (`minor_break_pause_ms()`,
`MINOR_BREAK_PAUSE_PERCENT` 50: 50 ms at the default 100, 35 ms at 2x, 29 ms
at 3x; the whole comma pause at first and 65 % of it next, both of which the
listener found too long; `Engine::synthesize_clauses()` passes it). A part before a pause is a
continuation with under half of a comma's boundary movement
(`Utterance::minor_break`, `MINOR_BREAK_MOVEMENT` 0.45, last syllable
lengthened by `MINOR_BREAK_STRETCH` 1.15 instead of 1.30), a part after one
does not start again (`Utterance::continued`: no high first accent, no
wh-question peak), the last part keeps the clause's kind. A comma would have
ended the clause ("u dvanaest, trideset u uredu"). Singing presets ignore the
pauses. Both number modes; the digit mode now also sets a number off from the
letters it is glued to (`A17` was "Ajedan sedam", `mp3` "mptri").

Dates fixed in the same round (hr, sr, bs unless noted): the period after a
date's year before a lowercase word is the ordinal's and ends no sentence
(`10.11.2026. godine`, `od 1.12.2026. do 5.12.2026.`, `Rođen je 10.11.1985. u
Zagrebu`; `date_period_end()`); a day and month with leading zeros are a date
(`05.03.`, also Slovenian) and so are `Danas je 07.10.2026.` (nominative) and
`u 08.30` (a time); a day and month written together before *do, i* are a
date, as are two written apart before *do* and another date (`od 1.12. do
5.12.`, `od 1. 12. do 5. 12.`, also Slovenian; `1. 2. i 3. mjesto` stays an
enumeration); a hyphen after an ordinal's period stands for the dash
(`10.-15.11.2026.`, `3.-4. mjesto`, `1991.-2000.`). A date written together
and one written with spaces were already the same words; they are the same
samples. Tests: `src/common/text/numbers/tests.rs`
(`clock_times_and_numeric_dates_have_a_short_pause_between_their_parts`,
`numeric_dates_inside_a_sentence_with_leading_zeros_and_in_ranges`,
`a_cells_address_is_set_off_from_the_cells_contents`),
`src/common/languages/tests.rs` and `languages/sl/tests.rs`
(`a_short_pause_inside_a_clause_splits_it_into_parts`,
`the_letters_of_a_designation_are_letters_whatever_word_they_spell`),
`tests/formant.rs` `clock_times_dates_and_cell_addresses_have_short_pauses`,
`tests/recorded.rs` `recorded_voices_pause_inside_a_time_and_before_a_cells_address`;
details and measurements in `docs/formant.md`, "Short pauses inside
a clause".

### A date in every written form (2026-11-18)

A listener's report: a date must be read as a date however it is written.
`dates::normalize()` (`src/common/text/numbers/dates.rs`) rewrites the other
written forms into the dotted one before the numbers are read, at the top of
`convert_numbers()` and `convert_digits()`, so every form has the words, cases,
pauses, nominative (*Danas je*, *Danes je*) and silent final period of
`18.11.2026.` in all four languages, and is taken before the telephone numbers
and the ranges (`05/03/1985` was a telephone number, `18-11-2026` half a
range): slashes (`18/11/2026`, `18/11/26`), hyphens (`18-11-2026`, U+2011
too), the year first (`2026-11-18`, `2026/11/18`, `2026.11.18`, with the time
of ISO 8601 `2026-11-18T10:30`), the month first where the second number is no
month (`11/18/2026`), a Roman month I-XII in capitals (`18.XI.2026.`,
`18. XI. 2026.`, `18/XI/2026`); a no-break or thin space after the periods is
an ordinary blank by then (`ordinary_blanks()`, above). Not dates: a day and
month without a year with slashes or hyphens (`1/2`, `24/7`, `10-15`), a
two-digit year with hyphens (`10-12-14`),
a Roman month without a year (`1. I. Kant`), numbers glued to more groups or
letters, a number after *telefon, tel, mob, faks*. `parse_date()` refuses a
date followed by more dotted groups (`10.10.10.10`). hr, sr, bs: the year
after a month's name in the genitive is the ordinal of *godine*
(`7. listopada 2026.` sedmog listopada dvije tisuće dvadeset šeste, with or
without the period; three copies in `number_at()`); Slovenian
`Danes je 07.10.2026` has the nominative.

**NVDA** was where the report came from: NVDA processes symbols by the table
of the language being spoken before the synthesizer gets the text, and at
the level "none" drops what is not preserved. Its Slovenian table drops a
period between digits (`18.11.2026` arrived as `18 11 2026`; hr, sr, bs, en
preserve it), every table the slashes. An add-on's symbol dictionary cannot
define patterns, so the add-on rewrites the text **right in front of the symbols**:
`_speechFilter.ProcessTextHook` stands before `characterProcessing.processSpeechSymbols()`,
which `processText()` of NVDA's speech module calls behind the user's speech
dictionaries, in every NVDA from 2019.3 on and in Linda (since 2026-12-29, I-283;
until then it was done before the dictionaries, where an entry of the user's own for
*24/7* or *°C* found another sign, and NVDA's last spoken text, speech viewer and
braille had the other sign too). Before the dictionaries only the soft hyphens go
(`before_dictionaries()`), through `speech.extensions.filter_speechSequence` (NVDA
2024.2+) or in front of `processText()` (2019.3 to 2024.1; "NVDA before 2024.2 and
2024.4" below); an NVDA without `processSpeechSymbols()` would get all of it there.
Since 2026-11-23 the **global plugin** registers it
(`globalPlugins/laprdus/__init__.py`, unregistered in `terminate()`; the
synth driver registers nothing), so it works whenever Laprdus speaks: through
its own NVDA driver and through NVDA's SAPI5 driver (`sapi5`, `sapi5_32` in a
64-bit NVDA) with a Laprdus voice, found by "laprdus" in the voice's id or
name (`laprdus_speaker()` in `_speechFilter.py`). A tester's report of
2026-11-23: through SAPI5 dates were read in Croatian and not in Slovenian,
because the filter lived in the synth driver; the installed SAPI5 engine
itself read `18.11.2026` and `18. 11. 2026` to the same samples. For each text
Laprdus speaks, `filter_text()` (`_speechFilter.py`, no NVDA imports)

1. writes a date with slashes, hyphens or a Roman month as `18. 11. 2026`
   (`spaced_dates()` in `globalPlugins/laprdus/_dates.py`; the shapes of
   `dates.rs`, **change the two together**), only where NVDA would not speak
   the separator at the user's level (slashes and the periods of a Roman
   month below "some", hyphens below "most"), then
2. writes every period between two digits as a one dot leader (U+2024),
   which no table of NVDA names, wherever NVDA's table for that stretch would
   not keep it at the user's level, at every level (at "some" the Slovenian
   table says *18 pika 11 pika 2026*; the Croatian one keeps the period at
   every level): the probe is
   `characterProcessing.processSpeechSymbols(locale, "0.0", level) != "0.0"`,
   so in practice Slovenian and nothing else. The engine reads a one dot
   leader between two ASCII digits as the period again, first thing in
   `Engine::preprocess()` (`restore_carried_signs()` in
   `src/common/text/numbers/mod.rs`; before the dictionaries, so a user entry
   `1.5` matches too), so dates, `ob 8.30`, `3.14`, `132.457` and addresses
   get exactly the text they get in Croatian. A comma between digits goes the
   same way (U+066B, the probe `"0,0"`): the Slovenian table made `2 celih,5` of
   *2,5* (2026-12-26, I-195).

**The other signs a number is read by** (2026-12-26, I-196; `_signs.py`,
`carried_signs()`, between the two steps above). With the punctuation off NVDA
drops the period of `1., 2. i 3. razred` and `2023./2024.`, the slash and the
degree sign, and at every level it takes a hyphen behind any sign for a minus
(`10.-15. svibnja`, `10%-20%`: *minus*). So the fixes of the engine were right in
every program but NVDA. The add-on writes such a sign as a character no table of
NVDA names (checked in the hr, sr, bs, sl and en tables, symbols and CLDR), and
`restore_carried_signs()` makes it the sign again:

| Sign | Carried as | Where, and up to which level |
|------|-----------|------------------------------|
| `.` behind a digit | U+2024 | before `,` `;` `:` `!` `?` (below *all*), a dash (below *most*), a slash and a digit (below *some*) |
| `.` behind a digit or a Roman numeral, before a mark that closes a quotation or a bracket (“ and « among them) | U+2E33 | below *all*; the engine puts a quotation mark behind it, since NVDA makes a blank of the mark and *„Imam ih 5.“ rekao je* would be *peti rekao* |
| `.` of *st.*, *stol.*, *stolj.* | U+2024 | behind the ordinal of a century, before all of these marks (below *all*) |
| `.` between a digit and a letter | U+2E33 | below *some* |
| `/` | U+FF0F | between numbers, below *some* |
| `.` and `/` behind a Roman numeral | the same two | *I., II. i III. razred*, *XIX./XX. stoljeće* (I-220), *XVI.-XVII. stoljeće*, at the same levels |
| `%` | U+FF05 | in a range, both of them (behind *od, između, med* with blanks around the dash too), behind these words before another unit (*od 20% - 49,99 €*, no range), and before the ending of *70%-tni*, below *most* |
| `°` | U+2E30 | before C or F and in a range, every level |
| `,` | U+066B | between digits, where the table does not keep it |
| `-` | U+2011 | behind `.` `%` `‰` `°` `€` `$` `£` and before a digit, below *most* |

- **Two signs are not carried but taken care of** (I-281), since the user's level says that they
  are not named: a sign between two numbers that would be one with a blank in its place
  (*160×200*, *125;300*, *10 000×200*, *2×50=100*) gets blanks of its own, so that NVDA leaves three, the border between two
  items; and the bracket before a plus or a tilde goes (*(+20 €)*), because with a blank for the
  sign it is the one accounts write a negative amount in.
- **The user's punctuation level decides which signs are named**; the add-on only
  sees to it that the number is read right. A lone `20 %`, a plus and an equals sign
  are NVDA's. So are the signs of `signs.rs`: *65 m²* is *65 em* there with the punctuation
  off, and stays so (*1½* is carried since 2026-12-30: NVDA named the half at every level, *jedan
  jedna polovina*). The maintainer's decision of
  2026-12-29: other synthesizers do not say them either with the punctuation set to none.
- **The end of a sentence** (I-325) is not carried but gets a blank behind it: NVDA leaves *.* and
  *!* alone before a blank and before ” " ' ), and drops them before an emoji, “ « » and the other
  closing marks, and all but one of *!!!*. So *Hvala!👍* had no exclamation and *„Idemo.“ rekla
  je* was one sentence. `sentence_ends()` in `_signs.py`, for *!* below *all*, for the period
  below *some*; a text with nothing else to rewrite passes `may_rewrite()` for it.
- **A period before a letter** (`7.listopada`, `125.pdf`) is carried whatever the word is; the
  engine keeps it for an ordinal and drops it for a file name, since only
  `silent_dot_end()` knows the two apart.
- **NVDA's Unicode normalization** (NFKC, by default on since 2025.1) runs after the
  symbols and the dictionaries (`processText(..., normalize=True)`; I-198). It makes the
  sign itself of U+2024, U+FF0F and U+FF05, which is what the engine would do. A carrier
  the engine has to tell from the sign, or whose normal form is not the sign, must be one
  it leaves alone: until 2026-12-26 the degree was U+02DA, which became a blank and a
  loose mark (*20 C*), and the period of *125.pdf* U+2024, which became one that is read.
- **Not used**, because a table names them: U+2010, U+2044, U+2215, U+201A, U+2212,
  U+00AD. U+2010 is read as the hyphen all the same: NVDA's Unicode normalization
  makes it of U+2011.
- **Change the two sides together**: `test_signs` of
  `tests/nvda/test_global_plugin.py` and
  `the_carried_signs_of_a_number_are_themselves_again` of
  `src/common/text/numbers/tests.rs` hold the same examples.
- **Before a fix of a number is called done for NVDA**, put its sentence through
  NVDA's own `processText()` at the level *none*, with `normalize=True`: most
  users have the punctuation off and all have the normalization on, and the
  engine's tests do not see what is lost there.

The filter follows `LangChangeCommand`s as `speech.speak()` does (automatic
language and dialect switching): the stretch's locale decides the probe, and
through SAPI5 a stretch in a language other than hr, sr, bs, sl is left alone
when another vendor's voice of that language is installed (SAPI switches to
it on `<lang>`; with a Laprdus token SAPI switches to the Laprdus token of the
language, verified). Applying it twice is applying it once; an error leaves
the sequence as it was. Not covered: SAPI5 hosts other than NVDA (they do no
such symbol processing). The add-on's mandatory Slovenian symbol dictionary
(`locale/sl/symbols-laprdus.dic`) also preserves `-` and `—` (`most always`,
as the hr, sr, bs and en tables do; NVDA's Slovenian table turned them into
spaces below "most": `2-krat`, `10-letnica`, `2-3 dni`, `1991-2000`; in
2023.3.4 and later a Slovenian row without a preserve field takes the
English one, which preserves them, but 2019.3 says `2 krat`); it applies to
every synthesizer that speaks Slovenian in NVDA.

**NVDA before 2024.2 and 2024.4** (a tester's report of 2026-11-24 from
Windows 7, whose last NVDA is 2023.3.4: dates were read in Croatian, Serbian
and Bosnian but not in Slovenian, through the add-on's driver and SAPI5
alike). That NVDA has no `filter_speechSequence`
(`speech/extensions.py` has it from `release-2024.2`), so nothing ran and
`16.4.1986` reached Laprdus as `16 4 1986` (checked by running 2023.3.4's
own `characterProcessing.py` on its Slovenian and English tables); slashed
dates lost their slashes in every language. Without the filter the plugin
installs `_speechFilter.ProcessTextHook`: in 2019.3 to 2024.1 `speak()`
hands each text, with its stretch's language already worked out, to
`processText(locale, text, symbolLevel)`, a global of its module
(`speech.speech` from 2021.1, the `speech` package before; `_speakModule()`
in `__init__.py`), which applies the user's speech dictionaries and then the
symbols, and `speak()` is its only caller; the hook runs `filter_text()` (the
per-text body of `filter_sequence()`) in front of it, at the level `speak()`
was given, so the text is what the filter would hand on (the test compares
the two paths in 672 cases). NVDA reads the manifest's `symbolDictionaries`
from 2024.4 (`listAvailableSymbolDictionaryDefinitions`); before that it
ignored `symbols-laprdus.dic`, and » « were spoken at every level as "double
dvojni zaključni narekovaj". `_symbols.SymbolDictionaryHook` therefore wraps
`SpeechSymbolProcessor.localeSymbols._localeDataFactory` (the same in 2019.3
to 2024.3: it returns `(builtin, user)`), loads the add-on's file into the
locale's `builtin` after NVDA's table and clears the caches
(`clearSpeechSymbols()`): the user's own symbols still come first, as in
2024.4. Both hooks are removed in `terminate()` (a later add-on's wrapper of
the same function is left in place, ours stops working). Checked against the
real `characterProcessing.py` and tables of 2023.3.4 and 2019.3:
`16․4․1986`, `ob 8․30`, `18. 11. 2026`, `»Dober dan«` unspoken with the
punctuation off, `2-krat`, and NVDA's own output again after `terminate()`.
Not run on Windows 7 itself.

Tests: `a_date_is_read_in_every_written_form` (all 15
written forms in all four languages since 2026-11-23, Slovenian had six) and
`a_one_dot_leader_between_digits_is_a_period`
(`src/common/text/numbers/tests.rs`), the date rows of `tests/formant.rs`
and `a_period_nvda_carries_as_a_one_dot_leader_is_a_period`,
`tests/nvda/test_global_plugin.py` (no build needed: registration, the
synthesizers, Slovenian at every level, Croatian, language switching, the
dates, the symbols file, and an NVDA before 2024.2 and 2024.4: the hook in
both layouts of the speech module, the same text as through the filter, the
symbol dictionary in NVDA's data), `test_carried_periods_and_the_settings_file` of
`tests/nvda/test_driver.py`; `tests/numbers_against_cpp.rs` and
`tests/frontend_against_cpp.rs` list the intended differences
(`INTENDED`). See "Every written form of a date" in `docs/formant.md`.

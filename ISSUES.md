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

## Fixed, waiting for confirmation

### I-197 NVDA split *iPhone* and *MP3* before Laprdus got them

- **Where:** the NVDA add-on, through its own driver and through SAPI5
- **Reported:** found while the listening test of 2026-12-26 was written
- **Was:** NVDA's built-in speech dictionary writes *i Phone*, *You Tube*, *MP 3*, *A 17*, *0x 80070005*, so what was fixed in the engine did not reach a user of NVDA: *iPhone* was not *Ajfon* (I-46, I-54), *MP3 128 kbps* was *tri tisuće sto dvadeset osam* (I-7), and a hexadecimal number was a number of millions (I-179)
- **Now:** while Laprdus speaks, that one dictionary leaves the words alone, but for two capitals or more before a word (*NVDA Object*). The user's own dictionaries of NVDA work as before, and other synthesizers get NVDA's rules
- **Checked:** with the code and the tables of the installed NVDA 2026.3.3; the layout of its earlier versions by a model
- **Test:** `test_builtin_dictionary` (`tests/nvda/test_global_plugin.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear, in NVDA: *iPhone*, *MP3 128 kbps*

### I-196 NVDA took away signs that a number is read by

- **Where:** the NVDA add-on, through its own driver and through SAPI5; the engine
- **Reported:** found while the listening test of 2026-12-26 was written
- **Was:** with the punctuation off, NVDA drops the period of *1., 2. i 3. razred*, the slash of *2023./2024.* and *1/2* and the sign of *20 °C* (*dvadeset C*), and at every level it says *minus* for the hyphen of *10.-15. svibnja* and *10%-20%*. So I-127, I-147, I-148, I-158, I-161, I-164 and I-167 were right in every program but NVDA. It also puts a space where a soft hyphen was (I-128)
- **Now:** the add-on carries these signs past NVDA as characters no table of NVDA names, and the engine reads them as the signs again. The punctuation level still decides what is named: a lone *20 %* is as before, and from the level *some* on NVDA names the slash
- **Checked:** every text with a number in the engine's tests, 2,223, through the tables of the installed NVDA: of 293 that NVDA changed with the punctuation off, 152 are left, nearly all with a plus, a lone percent sign or an underscore
- **Known:** quotation marks or asterisks before a price with a dash (*„Pizza“ - 8 €*) still make it *minus osam eura* in NVDA, which writes two spaces there
- **Tests:** `test_signs` (`tests/nvda/test_global_plugin.py`), `the_carried_signs_of_a_number_are_themselves_again` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear, in NVDA: *1., 2. i 3. razred*, *2023./2024.*, *10%-20%*, *20 °C*

### I-195 Slovenian decimals in NVDA: *2,5* was *dveh celih, pet*

- **Where:** the NVDA add-on, Slovenian
- **Reported:** found while the listening test of 2026-12-26 was written
- **Was:** NVDA's Slovenian table writes a decimal comma as *celih,*, so the engine got *2 celih,5*
- **Now:** *dve celi pet*: the add-on carries the comma as it does the period
- **Tests:** `test_signs` (`tests/nvda/test_global_plugin.py`), `the_carried_signs_of_a_number_are_themselves_again` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear, in NVDA; the listener

### I-194 The Slovenian hour at the end of a sentence: *Pridem ob 5.*

- **Where:** the engine, Slovenian
- **Reported:** found while the listening test of 2026-12-26 was written
- **Was:** *ob pet*, *ob ena*; right only without the period, before `!` and `?`
- **Now:** *ob petih*, *ob enih* before a period, a comma and a colon too (SP 2001 *pét*: *priti ob petih*). *Ob 5. uri* stays *ob peti uri*, and the first of several (*ob 5, 6 in 7*) is as before
- **Checked:** old engine against new on 49,000 Slovenian sentences and texts with a number: only such hours moved. The same number before each of `.`, `,`, `:`, `!`, `?` and `)` behind 17 Slovenian and 16 Croatian prepositions and verbs: no other reading depends on the sign
- **Test:** `a_slovenian_hour_before_a_punctuation_mark` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the listener

### I-193 A version behind a name that a dictionary rewrites was still a date

- **Where:** the engine, all four languages, wherever the bundled dictionary is loaded
- **Reported:** found while the listening test of 2026-12-26 was written; what I-142 had left
- **Was:** *Koristim iOS 18.2.* and *Windows 8.1.* were *osamnaestog drugog* and *osmog prvog* in the programs, though right in the engine's tests: the numbers are read after the pronunciation dictionary, which makes *AjOEs* and *Vindous* of the names. An entry of the user's (*Claude* as *Klod*) did the same
- **Now:** *osamnaest točka dva*, *osam točka jedan*: the names are looked for before the dictionaries are applied
- **Checked:** old engine against new on 68,000 texts with a number, with the bundled dictionary and one of a user's: 119 moved, by this and I-194, each as intended
- **Test:** `a_version_behind_a_rewritten_name_is_no_date` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Koristim iOS 18.2.*, *Koristim Windows 8.1.*

### I-192 The log of the Apple speech extension could hold spoken text

- **Where:** the Apple speech extension
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** the log wrote each tag of a request whole, and the `alias` of `<sub>` is text to be spoken; a comment and a CDATA section were written too
- **Now:** a tag is written from its name and a list of attributes that ask for something (rate, pitch, volume, language and the like); of any other attribute only the name
- **Checked:** by reading; the code is built only by the workflow
- **Test:** `theLoggedMarkupHoldsNoText` (`src/platform/apple/Laprdus/LaprdusTests/LaprdusTests.swift`)
- **Fixed in:** the commit of this entry
- **To confirm:** on the Mac, that the log of a request names no text

### I-191 An entry of the user's dictionary was a regular expression

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** a user's entry with a sign in it did something else than it says: *C++* and *(R)* never matched or matched something else, *a.b* matched *axb* too, and a `$` in the pronunciation was lost
- **Now:** a user's entry is plain text, sign for sign. The bundled dictionary keeps its patterns
- **Decided:** by the maintainer, 2026-12-26; an entry somebody wrote as a pattern on purpose no longer works as one
- **Test:** `a_users_entry_is_plain_text` (`src/common/dictionary/pronunciation.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-190 *Napravio sam to sam*: the second *sam*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** both were the auxiliary, short and unstressed
- **Now:** the second is *sâm*, alone, where the clause has its auxiliary already (*Uvijek sam bio sam, Došao sam kući sam*); a second statement keeps the auxiliary (*Bolestan sam i zaljubljen sam*)
- **Checked:** 504 sentences of the corpora with two *sam*, read one by one
- **Test:** `the_second_sam_of_a_clause_is_alone` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-189 Ranges of three digits: *200-250 ml*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *dvjesto-dvjesto pedeset ml*, without *do*
- **Now:** *dvjesto do dvjesto pedeset ml* where the second number is greater and a unit or a counted noun follows
- **Decided:** by the maintainer, 2026-12-26: *716-844* alone, a room or a flight stays two numbers
- **Test:** `results_and_ranges_of_three_digits` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-188 A result is no range: *Pobijedili su 3–1*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *tri do jedan*
- **Now:** *tri jedan*, where the second number is not greater and no unit follows
- **Not told apart:** *1–4*, which could be a range too, and is *jedan do četiri*
- **Test:** `results_and_ranges_of_three_digits` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-187 An ending written on to a number: *90-ih, 10-ak, 5-ero*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *devedeset-ih, deset-ak, pet-ero, tri-ći*; Slovenian *devetdeset-ih, dvajset-ega, štiri-ih*
- **Now:** *devedesetih, desetak, petero, treći, jedanaestorica*; Slovenian *devetdesetih, dvajsetega, ob štirih, v treh*
- **Test:** `masculine_nouns_in_a_and_endings_written_on_to_a_number` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-186 *2 kolege*, *1 oko*, *51 lipa*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *dvije kolege, jedan oko, pedeset jedan lipa*
- **Now:** *dva kolege, jedno oko, pedeset jedna lipa*; the masculine nouns in *-a* are listed
- **Test:** `masculine_nouns_in_a_and_endings_written_on_to_a_number` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-185 *u 5. min*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** the ordinal before *min* was masculine
- **Now:** *u petoj min*, *do devedesete min*; Serbian *minut* stays masculine, *u petom min*
- **Test:** `one_before_a_unit_is_in_the_case_of_the_preposition` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-184 *3. po veličini grad*, *2. po redu*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *tri po veličini grad, Ona je dva po redu*; Slovenian *dva po vrsti*
- **Now:** *treći po veličini grad, Ona je druga po redu, Marko je treći po redu*; Slovenian *drugi po vrsti, tretje po velikosti mesto*
- **Test:** `an_ordinal_that_ranks_is_an_ordinal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-183 1 before a unit behind a preposition: *od 1 €*, *za 1 min*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *od jedan euro, za jedna min*; Slovenian *od ena min, z dva GB*
- **Now:** *od jednog eura, za jednu min*; Slovenian *od ene min, z dvema GB*, for 1 and 2
- **Left as it was:** Slovenian from 3 on before an abbreviation (*do 5 kg* do pet kg), a question for the Slovenian tester in TODO.md
- **Found with it:** Slovenian *8 h 30 %*, where the hour was taken for the preposition *h* (*tridesetim odstotkom*)
- **Test:** `one_before_a_unit_is_in_the_case_of_the_preposition` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-182 *u noći s 24. na 25. prosinca*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *s dvadeset četiri na dvadeset petog*; Slovenian *s štiriindvajset na petindvajseti*
- **Now:** *s dvadeset četvrtog na dvadeset petog, iz drugog u treći razred*; Slovenian *s štiriindvajsetega na petindvajseti, iz drugega v tretji razred*
- **Test:** `an_ordinal_before_a_first_person_and_before_another_ordinal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-181 A verb in the first person taken for a noun: *Od 1. radim*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *Od prvim radim, Do petnaestim platim, U petak petem idem*; Slovenian *Od prvi delam*
- **Now:** *Od prvog radim, Do petnaestog platim, U petak petog idem*; Slovenian *Od prvega delam, V petek petega grem*
- **Test:** `an_ordinal_before_a_first_person_and_before_another_ordinal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-180 *Soba za 2 s doručkom*: the *s* was seconds

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *za dvije s doručkom*; Slovenian *za dve s zajtrkom*
- **Now:** *za dva s doručkom*: before a number or a word in the instrumental the *s* is the preposition; *traje 2 s* stays *dvije*
- **Test:** `an_s_before_the_instrumental_is_no_second` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-179 A hexadecimal number: *0x80070005*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *nula puta osamdeset milijuna sedamdeset tisuća pet*
- **Now:** digit by digit with its letters by name: *nula iks osam nula nula sedam…*, in both number modes
- **Not told apart:** *0x0*, which is *nula puta nula* as before
- **English and Spanish:** their readers do not reach the shared rule and have one of their own, on their branches
- **Test:** `a_hexadecimal_number_is_read_digit_by_digit` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-178 A time with the offset of its time zone, through NVDA

- **Where:** the NVDA add-on
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** the engine sets the offset of *2026-11-11T11:09-05:00* off from the time, but the add-on, which writes such a date anew first, did not: a range from 11:09 to 5:00 was read
- **Now:** the add-on sets it off as the engine does
- **Test:** `test_dates` (`tests/nvda/test_global_plugin.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-177 1 before a genitive: *Instaliranje 1 dodatka*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *jedna dodatka, Cijena jedna sata, Imam jedna psa*; Slovenian *cena eno ure*
- **Now:** *jednog dodatka, jednog sata, jednog psa*; Slovenian *cena ene ure*. The masculine and neuter genitives are listed from hrLex and srLex, with some ninety words of user interfaces (*elementa, podatka, zadatka, ključa*)
- **Not told apart:** *1 lista, 1 snimka*, also the nominative of a feminine noun, which stays *jedna*
- **Test:** `one_agrees_with_a_genitive_that_no_preposition_shows` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-176 *2 obavijesti*, *2 mogućnosti*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *dva obavijesti*: a noun in *-ti* was taken for an infinitive
- **Now:** *dvije obavijesti, dvije vijesti, od pete obavijesti*
- **Test:** `a_number_agrees_across_a_conjunction` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-175 A preposition governs what *i* joins: *s 1 retkom i 1 stupcem*

- **Where:** the engine, every language
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *s jednim retkom i jedan stupcem*; Slovenian *z dvema vrsticama in trije stolpci*
- **Now:** *i jednim stupcem*, Slovenian *in tremi stolpci*; also with a comma, *ili, te* and across several
- **Test:** `a_number_agrees_across_a_conjunction` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-174 *s 1 stavkom*, *s 1 kolonom*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** *s jednim stavkom, s jednim kolonom*
- **Now:** *s jednom*: more feminine nouns in *-om* are listed, and a *stavka* that is counted is the item
- **Test:** `a_number_agrees_across_a_conjunction` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-173 *Temperatura je 36 točka 6.*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a fourteenth code review of `beta`, 2026-12-26
- **Was:** since I-170 *trideset šest točka šesta*: the name of the decimal point, which some speech recognition writes out, was taken for the point of a law
- **Now:** *trideset šest točka šest*; *Vidi točku 6.* stays *šestu*
- **Test:** `a_number_agrees_across_a_conjunction` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-172 *luka*, *šuma* and *kod*: long or short

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** the maintainer, 2026-12-25, after hearing I-171: *luka* is long in any case but for the onion, *šuma* is short but for the noise *šum* and *Voda šumi*, and *kod* is long in *bar kod, QR kod, PIN kod, PUK kod*
- **Was:** *luka* was the onion wherever nothing showed the harbour (*Tri luka, Šetali smo lukom*); *Voda šumi, Nema više šuma u zvučnicima, šumovi* were short; *Bar kod proizvoda* and *PUK kod kartice* had the preposition
- **Now:** *luka* is long unless the clause shows the onion (*crvenog luka, ćevapi s lukom, glavicu luka*); the noise and the verb *šumiti* are long in every form; the code is long after those words and where no preposition can stand (*Kod mi ne radi*), while *bar kod mene* and *u bar kod plaže* keep it
- **Decided:** the genitive plural of the forest stays long (*mnogo šuma*), as in the queue and the dictionaries
- **Found with it:** *Luki* at the head of a sentence, *luk i strijela*, *šumárak*, *barkod*
- **Checked:** some 440 labelled sentences, half written before the rules, 643 of an independent review, 89,643 sentences and 124,792 words old against new
- **Not told apart:** *Luku dodajte žlicu šećera, planina, rijeka i šuma* as genitives, *Pošalji kod Ani*
- **Then:** *kod* at the end of a sentence (*PIN kod*) had its long vowel but still the weight of the preposition, and was some 25 ms short; it is a noun like any other now, and so is *sam*, alone (*živim sam*)
- **Test:** `luka_suma_and_kod_are_told_apart` (`src/common/languages/tests.rs`), `a_code_at_the_end_of_a_sentence_is_as_strong_as_any_noun` (`tests/formant.rs`)
- **Fixed in:** 79cc3b91, the weight at the end in the commit of this line
- **To confirm:** by ear

### I-171 The accent queue of 25 December: 162 Croatian lines

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** the maintainer's accent queue, 2026-12-25; the Serbian and the Bosnian queue asked for the Croatian fixes
- **Now, words:** every line as marked, in all its forms, with the words formed from it after HJP and Školski rječnik: *tórba, obítelj, trȃg, sȗd, učìniti ùčinim, milijárda, spásiti, budžèta, napústiti nàpustim, stáblo, incidènt, statút, Jugoslávija, Dávid, Lúka* and the others (`docs/formant.md`, "The accent queue, 25 December 2026")
- **Now, by the sentence:** spellings of two words are told apart by the words around them: *sam* (*Danas sȃm sam* / *Danas sam luda*), *te* (*te žene* / *ušao je te zaustavio*), *kod* (*programski kȏd* / *kod kuće*), *vas* after a preposition, *misli, vode, voda, nogu, šuma, živa, rasulo, odrasti*, and *luka, uštedi, samo po sebi, Tim, Baku, koka-kola* found with them
- **Decided earlier and changed by the queue:** *stàblo*, *nìvoa* and *zatvòreno* (I-76) are *stáblo, nivòa, zàtvoreno*; *vas* after a preposition is long, like *nas*
- **Checked:** 2,700 forms in each language against their target; old engine against new on 124,792 words and 29,147 tagged sentences, every kind of change read; about 1,800 readings written by an independent review, which found most of the first version's rules too wide for everyday speech (*Daj mi vode, Gdje te boli?, kod mora*), and after the repair 8,826 sentences of Tatoeba that no rule was written after
- **Not told apart:** most of a noun, *te* and a noun (*autor i vlasnik te kuće*), which is read as before; *luka, šuma* and *kod* went on in I-172
- **Tests:** `the_accent_queue_of_2026_12_25`, `readings_by_context_of_the_accent_queue_of_2026_12_25` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-170 The number of an article at the end of a sentence: *Vidi članak 5.*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** left as a question by I-157; the maintainer's answer, 2026-12-25: an ordinal there too
- **Was:** *Vidi članak pet*, while *članak 5. stavak 2. kaže* had *članak peti*
- **Now:** *Vidi članak peti*, in the case of the label: *To je propisano u članku petom. Prema članku dvanaestom. Odluke se donose…, Točka treća.* The period still ends the sentence
- **Found with it, and right now:**
  - An abbreviated label is read as the word written out, also in the middle of a sentence: *Vidi čl. 5.* peti, *iz članka 5. st. 2.* drugog, *Briše se toč. 2.* druga, *Prema čl. 5. radnik ima* petom (it was *čl. peti radnik*), *u st. 3. riječi* trećem (*st. treće riječi*). In a list each article has the case of the list, past the names of laws: *Prema čl. 5. ZOR-a i čl. 6. Pravilnika*. In *U čl. 5. st. 2. mijenja se i glasi* the paragraph is the subject, *st. drugi*
  - A period that is the ordinal's alone is silent: *Radnik (članak 5.) ima pravo, iz članka 5. (u daljnjem tekstu: radnik), Članak 10. – stavak 2. – točka a*. Years and lists too: *(2012. i 2013.) na području*
  - *Stavka* as an item: *Račun, stavka 5.* peta, *Osporavam stavku 3.* treću; in *iz članka 5. stavka 2.* it stays the paragraph
  - Serbian Cyrillic at the head of a sentence: *Члан 5. 1. Послодавац* was read as a date
  - A law by its initials ends no sentence: *na osnovu čl. 39. ZPP odlučio je, čl. 28. st. 1. KZ/11*; nor does *Tarife, Odluke, Konvencije* behind an article in a list
  - The number of a section behind an abbreviation is no date: *Prema toč. 4.3. ovog Ugovora*
- **Still a cardinal:** a number without a period (*članak 5*, also *članci 5 i 6.* at the end), how many there are (*Broj članova 5., Broj usvojenih amandmana 12.*), a year (*Objavio je članak 2019.*), a section (*točka 3.1.*), a flat or a century (*br. 5, st. 3.*)
- **Checked:** old engine against new on 994,495 sentences with a number in four languages (3,429 moved, none of them Slovenian); every kind of change was read, and three rounds of reviewers tried sentences of their own. Those sentences have next to no abbreviated labels, so the labels written out in them were abbreviated and the reading compared with that of the whole word: in sentences not used while the rules were written, 6,538 of 6,847 numbers are what they are behind the whole word, where 1,206 were before (5,343 better, 11 worse)
- **Tests:** `the_number_of_an_article_that_ends_a_sentence_is_an_ordinal`, `an_abbreviated_label_has_the_case_of_the_word_written_out`, `an_abbreviated_label_in_a_list_and_behind_every_kind_of_word`, `an_abbreviated_label_among_laws_clauses_and_addresses`, `the_number_of_an_item_that_ends_a_sentence` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-169 Nouns whose last letters look like a case ending: *1. problem*, *1. tim*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** found while fixing the thirteenth code review of `beta`, 2026-12-25. Older than the review's other findings
- **Was:** *prvem problem, prvim tim, drugog razlog, prvoj broj, prvim zima, drugim programa*: *-em, -im, -og, -oj, -om* and *-ima, -ama* were always read as endings
- **Now:** *prvi problem, prvi tim, drugi razlog, prvi broj, prva zima, drugog programa*. The nouns are named, from hrLex and srLex 1.3 (CLARIN.SI) by frequency; those in *-olog* (*arheolog*) by their ending
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `a_noun_whose_last_letters_look_like_an_ending` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-168 `cargo xtask install` with a build target of its own

- **Where:** the build steps `build`, `install` and `dist` for Linux and macOS (`tools/xtask/src/install.rs`)
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** with `CARGO_BUILD_TARGET`, or `build.target` in a Cargo configuration file, Cargo builds into `target/<target>/release`, and the steps went on looking in `target/release`: they stopped, or installed the program of an earlier build that was still there without a word
- **Now:** Cargo itself says where the files it built are (`--message-format=json-render-diagnostics`), and a file it does not name is an error. `scripts/build-all.sh` no longer looks for them itself
- **Checked:** `install` and `build` on macOS with and without `CARGO_BUILD_TARGET`: the old step failed with it, the new one installs the same tree both times; `build --universal` makes the program and the library for both architectures
- **Tests:** `built_files_are_where_cargo_says` (`tools/xtask/src/install.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** a Linux package built with `CARGO_BUILD_TARGET` set

### I-167 A range with the unit on both numbers: *10%-20%*, *5 °C–10 °C*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *deset posto-dvadeset posto*, with nothing said between the two
- **Now:** *deset posto do dvadeset posto*; Slovenian with both numbers in the case of the preposition (*od petih odstotkov do desetih odstotkov*); also *–5 °C–10 °C* and *1000 °C–1200 °C*, and *med 5 °C-10 °C* *in* for *do*. Where the dash is written on to both and the second number is the greater. The euro and the dollar stay two amounts (*€20-€30*, I-153), and with blanks around the dash it stays a pause, as behind *omjer* and *odnos*, also *Omjer je 30%-70%*, and between two shares that make a hundred behind *podjela, rezultat, izbore*
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `a_range_with_the_unit_on_both_numbers` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Popust 10%-20%*

### I-166 A range with a decimal before an accusative: *za 1-1,5 godinu*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *za jedan do jedan zarez pet godinu*
- **Now:** *za jednu do jedan zarez pet godinu*
- **Checked:** by the test and the sentences of the review; the corpora have no such place
- **Tests:** `a_range_with_a_decimal_before_the_accusative` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-165 The gender in a Slovenian range with a decimal: *2-2,5 metrov*

- **Where:** the engine, Slovenian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *dve do dve celi pet metrov*, *ena do ena cela pet let*
- **Now:** *dva do dve celi pet metrov*, *dva do dve celi pet dni*, *eno do ena cela pet let*, *eno do ena cela pet uro*; *2-2,5 ur* and *2-2,5 meritev* keep *dve*, *2-2,5 kubičnih metrov* has the gender of the noun behind the adjective
- **Checked:** on the Slovenian corpora: nothing else moved
- **Tests:** `a_slovenian_range_with_a_decimal_has_the_nouns_gender` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by the listener: *2-2,5 metrov*, *1-1,5 let*

### I-164 Several seasons: *u sezoni 2019./20. i 2020./21.*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** only the last was read as a season; the first was *dvije tisuće devetnaest./dvadeset*, with the end of a sentence in it
- **Now:** both, with the short pause of a slash: *u sezoni dvije tisuće devetnaestoj, dvadesetoj i dvije tisuće dvadesetoj, dvadeset prvoj*. In lists too (*2009./10., 2010./11. i 2011./12.*). A season with one period or a hyphen has its case as well: *u sezoni 2020/21. igrao je* *dvadeset prvoj*, *od 1998-99.* *devedeset devete*
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `several_seasons` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-163 Several classes with letters: *učenici 5. a i 5. b razreda*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *učenici pet a i petog b razreda*, *u četiri a i četvrtom b razredu*: the noun was looked for behind the first letter only (I-152)
- **Now:** *petog a i petog b razreda, u četvrtom a i četvrtom b razredu, peti a, b i c razred*, *od petog a do šestog razreda*, *u petom a i u petom b razredu*; Slovenian *petega a in petega b razreda*. *č* is a class there too, the preposition *v* still is not
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `classes_with_letters_share_their_noun` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-162 A date behind what is measured: *Temperature od 5.3. do 10.3.*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25. It came with I-142
- **Was:** *od pet točka tri do desetog trećeg*, *Verzija je pet točka tri objavljena*
- **Now:** a date: *od petog trećeg do desetog trećeg*, *Verzija je petog trećeg objavljena*. With a word between the noun and the number, a decimal has its last period only at the end of a sentence (*Ocjena je 4.5.*, *s prosjekom od 3.8.* stay decimals), behind *iznosi* anywhere, and before *i* or *po Richteru* (*Verzija je 3.2. i dostupna je*). *Vrijednost 31.12. iznosila je* is the date. The second of two sections is a section: *u točkama 3.1. i 3.2. ovog priloga*, *poglavji 4.8 in 5.1.*, and of two decimals with a dash the second is one too: *Slike 5.10–5.12. prikazuju*
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `a_date_behind_what_is_measured` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear. Not told apart: *Verzija je 5.3.* at the end of a sentence is the version

### I-161 A unit before a dash or an arrow: *22 °C→24 °C*, *50%—*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** the sign was left in the text (*dvadeset dva °C→*), because every character that is not ASCII counted as a letter behind it
- **Now:** *dvadeset dva stupnja Celzija*. Only a letter behind the sign keeps it from being a unit
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `a_unit_before_a_dash_or_an_arrow` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-160 1 and 2 behind a name that also counts: *Taj igrač 2 godine nije igrao*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25. It came with I-149
- **Was:** *Taj igrač dva godine nije igrao*, *Ekran jedan minutu ostaje uključen*: behind *igrač, uređaj, ekran* and the like the number was always the name's
- **Now:** *dvije godine, jednu minutu*, before units of time and *utakmica* alone: *igrač 1 pobjeđuje, epizoda 2 serije, terminal 2 zračne luke* stay as they were
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `one_and_two_behind_a_name_agree_with_a_noun` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-159 Nouns that look like verbs: *bez 1 krumpira*, *za 1 postaju*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25. It came with I-149
- **Was:** *bez jedan krumpira, od jedan poglavlja, za jedan postaju, od jedan do dva krumpira*: their endings (*-ira, -avlja, -aju*) were a verb's
- **Now:** *bez jednog krumpira, od jednog poglavlja, za jednu postaju, od jednog do dva krumpira*. The nouns and adjectives with these endings are named, from hrLex and srLex 1.3 (CLARIN.SI); the list of common verbs grew with them, for I-157. Behind a preposition *udaje, izdaje, predaje, pobjedi* are nouns: *nakon druge udaje, u prvoj pobjedi*. Found with it and right now: *s 1 medaljom* (*jednom*), *od 101 odluka*, *od preostalih 21 poglavlja* (*jednog*), *od ukupno 21 zemlje*
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `nouns_spelled_like_verbs_are_counted` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-158 *godina* behind a year: *školska 2023./2024. godina*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *Nova školska dvadeset trećih, dvadeset četvrtih godina*, *Nova 2011. godina* *jedanaestih*: the word is also the genitive plural of decades. Found with it: *do 80. godina* was *do osamdesetog godina*
- **Now:** *dvadeset treća, dvadeset četvrta godina*, *jedanaesta godina*, *do osamdesetih godina*. A decade is told by the word before it: *početkom 1990. godina, konac 80. godina* keep *-ih*, as do two round years, *1960-1970. godina*, and what *prošlog stoljeća* follows. *Kad je počela 1990. godina* is one year
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `godina_behind_a_year_is_the_nominative` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-157 An ordinal behind the part of a law or before a verb: *Stavak 1. primjenjuje se*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** the word behind the number gave the ending, whatever it was: *Stavak prvo primjenjuje se, iz stavka druge točke, u članku osmu stavku*, *7. naglašava* *sedma naglašava*
- **Now:** behind *članak, stavak, točka, alineja, odjeljak, član, stav, poglavlje* and the like the number agrees with that word, in every case and in lists: *stavak prvi, iz članka petog stavka drugog, u točkama prvoj i drugoj, članci osmi i deveti*. Before a law with a capital too: *u članku petom Zakona o radu*. What is numbered itself keeps its own ending by a list: *član trećeg bataljona, završni stavak devete simfonije, glavna točka dvanaeste sjednice*. In Serbian and Bosnian *stavka* is the item, a feminine noun (*pod stavkom četvrtom, kliknite na stavku treću*). In ranges and lists too (*točke od prve do pete*, and *stavovi 3, 4. i 5.*, which Serbian writes without a period before the comma), before a comma and behind *čl.* A rank and a ruler are ordinals: *Klub kao 3. ulazi, Karlo 5. bio je car*; an everyday name before a day is the day (*Ivan 5. nije na poslu* petog). A day before a verb is *petog*: *Od 15. važi novi red vožnje, U petak 5. zatvara se most*. A list whose first number has no period is one list (*učenici 3, 4. i 5. razreda*), but not behind a house or a hall. Letters behind the number go with it: *članci dvanaesti a i dvanaesti b*. Shortened labels too: *čl. petom st. drugom Zakona*. A verb with no such word before the number leaves the cardinal: *sedam naglašava*
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `an_ordinal_behind_the_part_of_a_law_agrees_with_it` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear. A question: *Članak 5.* at the end of a sentence is *članak pet*, as before; should it be *članak peti*?

### I-156 A range of clock times with a hyphen: *8:30-16:00*

- **Where:** the engine, all four languages
- **Reported:** a thirteenth code review of `beta`, 2026-12-25
- **Was:** *osam trideset-šesnaest nula nula*, with nothing said between the two; only a dash was read as *do*. With a zero in front (*08:00–16:00*) not that either
- **Now:** *osam trideset do šesnaest nula nula*; Slovenian as with the dash: *od osmih do šestnajstih*, *od osme do šestnajste ure*. With a period only where a word says that it is a time (*od 9.00-17.00 sati*, *Radno vrijeme: 8.00-12.00 i 13.00-15.00*) or one of the two has a colon, so *oko 0.02-0.03 mg* is no longer a time, nor *CI 1.07–1.19*. The second hour may have no minutes (*od 7:30-20 sati*, *od 7.30-20h*), and a date may stand before the range (*Sastanak 5.10. 18:00-19:00*). Slovenian *med 8:00-10:00* is *med osmo in deseto*, *od 5.10-12.10.* two dates. Two dates joined by a dash say *do* (*1.10.–31.12.2026.*), *od 8h-16h* as well, and the scores of sets (*Setovi: 21:18-19:21*) are no times. The offset of a time zone (*T11:09-05:00*) is no range
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `a_range_of_clock_times_with_a_hyphen` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear; the listener: *Odprto 8:00-16:00*, *od 8:00-16:00*

### I-155 Anniversaries and places over a thousand: *1700. godišnjica*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a thirteenth code review of `beta`, 2026-12-25. It came with I-144
- **Was:** the number was a year: *sedamstote godišnjica*, *na tisuću pedesetu mjestu*, *Rođeno je tisućite dijete*. Found with it: *Slavi se 50. godišnjica* was *pedesetog godišnjica*, *na 20. godišnjicu* *dvadesetom*
- **Now:** *tisuću sedamstota godišnjica, na tisuću pedesetom mjestu, tisućito dijete*, *pedeseta godišnjica, na dvadesetu godišnjicu*. *Godine 2000. mjesto je raslo, Već 1800. mjesto je imalo crkvu, Od 1500. član je, Klub je 1950. obljetnicu proslavio* stay years
- **Checked:** old engine against new on 994,495 sentences with a number in four languages; every kind of change was read
- **Tests:** `an_anniversary_and_a_place_over_a_thousand_are_counted` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear

### I-154 An ordinal before *dana* at the head of a phrase: *2. dana*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** found on the way in the twelfth code review of `beta`, 2026-12-25
- **Was:** *2. dana* was *druga dana*, *3. dana liječenja* *treća dana*, *i 3. stupnja* *i treća stupnja*: a word in *-a* there was taken for a feminine noun
- **Now:** *drugog dana, trećeg dana liječenja, i trećeg stupnja*, by a list of the masculine nouns of time and degree. *2. nagrada* is *druga nagrada* as before
- **Checked:** in the same comparison: some 200 places moved with this and the *0.* of I-147, those read were right
- **Tests:** `an_ordinal_before_dana_at_the_head_of_a_phrase` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *2. dana*, *8. i 11. dana*

### I-153 A range of prices with the currency before it: *€5–10*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *€5–10* was *pet eura – deset*, which is heard as five euros ten
- **Now:** *pet do deset eura*, as *5–10 €*; Slovenian *pet do deset evrov*, *do petih do desetih evrov*. *€20-€30* stays two amounts, and *$5–10 milijuna* is as it was, because the scale would belong to both. Digit by digit nothing changed. A test of I-106 had the old reading of *€20–30* as its expected text, for the missing *minus*; it expects the range now
- **Checked:** old engine against new on 104,907 amounts in every combination of sign, currency, grouping and ending, in each language: some 720 moved, all of them ranges; digit by digit none
- **Tests:** `a_range_of_prices_with_the_currency_before_it` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Karta €5–10*. Still open: a range with a scale behind it

### I-152 A school class with a letter: *učenici 3. b razreda*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *3. b razreda* was *tri b razreda*, *u 3.a razredu* *u tri a razredu*, *4. C razred* the end of a sentence
- **Now:** *trećeg b razreda, u trećem a razredu, četvrti C razred*; Slovenian *tretjega b razreda*. Before a letter from *a* to *h* and a form of *razred*, *odjel* or *odjeljenje*. *Bil je 1. v razredu* keeps its preposition
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian
- **Tests:** `a_school_class_with_a_letter` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *učenici 3. b razreda*. Not covered: *č* and *ć* as the letter

### I-151 Two ordinals with one noun behind the second: *krajem 19. i početkom 20. stoljeća*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *krajem devetnaest i početkom dvadesetog stoljeća*
- **Now:** *krajem devetnaestog*; Slovenian *konec devetnajstega in začetek dvajsetega stoletja*, *v devetnajstem in zgodnjem dvajsetem stoletju*. Only before nouns of time and classes, and only where the word before the first number shows its case
- **Checked:** on the Slovenian corpus SUK 1.1: the three such sentences moved, to the right case
- **Tests:** `an_ordinal_shares_the_noun_behind_the_next_one` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear; the listener: *konec 19. in začetek 20. stoletja*

### I-150 An IP address was read as thousands: *192.168.100.200*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *sto devedeset dvije milijarde sto šezdeset osam milijuna sto tisuća dvjesto*, where every group behind the first has three digits
- **Now:** group by group, as *192.168.0.1* was. Four groups up to 255, none beginning with a zero, so *1.200.000.000* is still a number and *1.200.100.200 €* an amount
- **Checked:** the only such number in the sentences compared was an address, 74.125.226.212
- **Tests:** `an_ip_address_is_read_group_by_group` (`src/common/text/numbers/tests.rs`)
- **Spanish:** its reader is its own and had the same fault (*ciento noventa y dos mil ciento sesenta y ocho millones*); fixed on `lang-es-419` (`in_ip_address()` in `languages/es/reading.rs`), *$1.200.100.200* and *1.200.100.200 pesos* stay amounts. Test: `decimal_signs_and_thousands` (`languages/es/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *192.168.100.200*. A plain number of four such groups (*1.125.200.100*) is read as an address

### I-149 1 and 2 before a verb, and *dio*: *igrač 1 pobjeđuje*, *1. dio*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** the verb was taken for a noun: *igrač jedno pobjeđuje, epizoda dvije počinje, terminal jedno ostaje*. Found with it: *1. dio* was *prvo dio*, *3. dio filma* *treće dio*, *1 posao* *jedno posao*
- **Now:** *igrač jedan pobjeđuje, epizoda dva počinje*; *prvi dio, treći dio, jedan dio, jedan posao*, *jedna misao*. By the endings of which nearly every word in hrLex and srLex 1.3 is a verb (*-uje, -činje, -staje, -ira, -ava* of some verbs), a list of common verbs, and names of things that have a number (*igrač, epizoda, sezona, terminal*). Nouns so spelled are named: *2 oluje, 2 radiopostaje, 1 država*
- **Checked:** every such place that moved in the three languages was read: 90, all right but *2 radiopostaje*, since corrected
- **Tests:** `a_number_before_a_verb_is_a_name_and_dio_is_masculine` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *1. dio*, *Igrač 1 dobiva*. A rarer verb can still be taken for a noun

### I-148 Two ordinals with a slash: *školska godina 2023./2024.*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** the first was a cardinal and ended a sentence: *dvije tisuće dvadeset tri. / dvije tisuće dvadeset četiri*, *u noći dvadeset četiri. / dvadeset petog prosinca*; so did the first date of *31.12./1.1.*
- **Now:** *školska godina dvije tisuće dvadeset treća, dvije tisuće dvadeset četvrta*, *u noći dvadeset četvrtog, dvadeset petog prosinca*, with the short pause of a date between them. Slovenian years stay cardinals
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian
- **Tests:** `ordinals_joined_by_a_slash_have_a_short_pause` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *školska godina 2023./2024.*; the listener: *šolsko leto 2023./2024.*

### I-147 Ordinals with a comma: *1., 2. i 3. razred*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** every number but the last two was a cardinal and ended the sentence: *jedan. drugi i treći razred*; *učenici 1., 3. i 5. razreda* was *treća i peta razreda*
- **Now:** *prvi, drugi i treći razred, učenici prvog, trećeg i petog razreda, u nultom, drugom i šestom tjednu*, all with the ending of the noun they share. Where nothing is counted the periods end sentences as before; two numbers with only a comma are left alone (*u stavku 3., 5. svibnja*)
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian
- **Tests:** `ordinals_joined_by_commas_share_their_noun` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *1., 2. i 3. razred*; the listener: *v 1., 2. in 3. razredu*

### I-146 Numbered steps in small letters: *1. otvorite aplikaciju*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** the command was taken for a noun: *prve otvorite aplikaciju, druge kliknite*, *prvi otvori datoteku*
- **Now:** *jedan. otvorite aplikaciju*, with the pause of a sentence, as before a capital. Commands in *-ite* and *-jte* but for the 97 of 100 nouns and adjectives so spelled (*1. zaštite* stays *prve zaštite*), *-iraj*, and a list for one person; Slovenian by its table of finite verbs from Sloleks
- **Checked:** the exceptions are the commonest words in *-ite* of hrLex and srLex 1.3, by frequency
- **Tests:** `the_number_of_a_step_is_no_ordinal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: a list of steps in small letters

### I-145 Ranges with a decimal: *0,5-1 ml*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *nula zarez pet-jedan ml*, with the dash unread; *1,5–2 sata* had a pause for it
- **Now:** *nula zarez pet do jedan ml, jedan zarez pet do dva sata, dvije do dva zarez pet godine, nula zarez pet do jedne žlice*; Slovenian *nič celih pet do en ml, eno do ena cela pet leta*. Only for a dash written on to both numbers and a greater second one; *1,5 - 2 sata* keeps its pause (I-137)
- **Checked:** every decimal range that moved in the four languages, some 300, was a range
- **Tests:** `a_range_with_a_decimal_says_do` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *0,5-1 ml*; the listener: *1-1,5 leta*

### I-144 A year took its ending from the word behind it: *1995. osnovan je klub*

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *devedeset peti osnovan*, *devedeset peto postao*, *Od dvije tisuće deseti radi*; a cardinal before *je, i, do, g.*
- **Now:** the year is the feminine ordinal of *godine* in the case the word before it asks for: *klub je 1995. osnovan* devedeset pete, *u 1995. je* petoj, *za 2012. planira* dvanaestu, *sezona 1995.* peta. Before a capital the period ends the sentence as before. Not behind *članak, rezolucija, zakon, broj*
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian. Some 9,000 years moved; of those read, a sample of each language, all to the right case
- **Tests:** `a_year_is_a_year_whatever_follows_it` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Klub je 1995. osnovan*, *u 2010. je*

### I-143 File names: *125.pdf*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** *sto dvadeset peti pdf*, *slika prvi jpg*, *druge exe*: the period was an ordinal's
- **Now:** *sto dvadeset pet točka pdf*, for 138 extensions and ends of addresses. Any other word written on to the period is counted as before (*7.listopada*, *na 2.katu*)
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian
- **Tests:** `the_number_of_a_file_is_no_ordinal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *125.pdf*. Extensions that are words (*bat, log, dat*) are not in the list

### I-142 Versions, marks and sections were read as dates: *iOS 18.2.*

- **Where:** the engine, all four languages
- **Reported:** a twelfth code review of `beta`, 2026-12-25
- **Was:** at the end of a sentence *iOS osamnaestog drugog*, *Windows osmog prvog*, *Ocjena je četvrtog petog*, *slika trećeg četvrtog prikazuje*, *Chrome 18.2.12* a full date
- **Now:** *osamnaest točka dva, četiri točka pet, slika tri točka četiri prikazuje*. Behind the names of systems, programs and standards, the words for a version, a section or a mark, also with *je, iznosi, od* between. Any other such number is the date it was (*Vidimo se 18.2.*, *Na primjer 5.3.*), and so is *verzija 18.2.2026.*
- **Checked:** old engine against new on 324,000 sentences with a number (news, leaflets, web pages, programs): 148,000 Croatian, 68,000 Serbian, 45,000 Bosnian, 62,000 Slovenian. *U dijelu 6.1.* of the medicine leaflets alone moved some 200 times
- **Tests:** `versions_marks_and_sections_are_no_dates` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Koristim Firefox 18.2.*, *Ocjena je 4.5.* A program that is not in the list is still read as a date. The names a dictionary rewrites, iOS and Windows among them: I-193

### I-141 The words formed from *dijeta* lost a syllable

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** *dijetalna* was read *djetalna*, *dijetetičar* *djetetičar*, *radijestezija* *radjestezija*: the *ije* of a loan was taken for the jat of *mlijeko*
- **Now:** every word from *dijeta*, *dijelektrik* and *radijestezija*, and what the check of a word list found beside them: *alijenacija, facijes, empijem, mijelom, bakterijemija, multijezičan, nehigijenski*, and the participles in *-bijen* (*suzbijen, zbijen, pridobijen, prenabijen*). *Dijete* keeps its two syllables. Accents after HJP and Školski rječnik: *dȉjetalan, dȉjetni, dijetètičar, dijètetski*
- **Checked:** old engine against new on the 71,211 words of hrLex 1.3 with *ije* before a consonant: 500 moved in each language, all of these groups. *Dijelektrik* and *radijestezist* are in neither dictionary and have the accent of the rules
- **Tests:** `ije_is_two_syllables_where_it_is_not_jat`, `the_words_formed_from_dijeta_keep_their_accents` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *dijetalna hrana*, *dijetetičar*, *suzbijen*

### I-140 Ranges from 1 to 5 or more had the wrong gender

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** every noun in *-a* in no list was feminine: *1-6 igrača* was *jedna do šest igrača*, *1-10 pitanja* *jedna*; *1-5 gostiju* was *jednu*, *1-5 sekundi* *jednoj*, *nakon 1-5 minuta* *jednog*
- **Now:** *jedan do šest igrača, jedno do deset pitanja, jedan do pet gostiju, jedna do pet sekundi, nakon jedne do pet minuta* (Serbian *jednog*, where *minut* is masculine), *s jednim do pet prijatelja*; *2-5 žlica* is *dvije do pet žlica*. The gender comes from lists of the commonest nouns and from endings; a noun in neither is masculine
- **Checked:** on the genitive plurals in *-a* of hrLex and srLex 1.3, by frequency: 96 of 100 are right in Croatian and Serbian, 56 and 54 before
- **Tests:** `a_range_from_one_to_five_or_more_has_the_nouns_gender` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *1-6 igrača*, *1-5 gostiju*, *2-5 žlica*. Rarer nouns can still have the wrong gender

### I-139 What a range is written on to was lost: *2-3x dnevno*

- **Where:** the engine, all four languages
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** *2-3x dnevno* was *dva do tri iks dnevno*, *2–3× dnevno* lost the *puta*, *2-3-dnevni izlet* was *dva do tri dnevni*
- **Now:** *dva do tri puta dnevno, dvodnevni do trodnevni izlet*, Slovenian *dvakrat do trikrat, dvoletni do triletni*; *2x–3x* and *1.000x* too
- **Checked:** every reading that moved in the probes was read
- **Tests:** `a_range_of_times_and_of_compounds` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *Uzimati 2-3x dnevno*; the listener: *2-3x dnevno*, *2-3-letni otroci*. The dictionaries have *dvakrat* and *trikrat* but no example of such a range

### I-138 A range of ordinals with a period only after the second number

- **Where:** the engine, Croatian, Serbian and Bosnian
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** *5-7. listopada* was *pet do sedam*, the end of a sentence, *listopada*; so were *1–4. razred*, *u 5-8. razredu*, *1991-1995. godine* and *5–7. 10. 2026.*
- **Now:** *petog do sedmog listopada, prvi do četvrti razred, u petom do osmom razredu*, as with both periods. Where nothing is counted the period ends the sentence as before (*Ima ih 5-7. Sutra dolaze.*)
- **Checked:** every reading that moved in the probes was read. Slovenian was right
- **Tests:** `a_range_of_ordinals_with_one_period` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *od 5-7. listopada*, *1–4. razred*

### I-137 Thousands before a dash, a unit or a degree sign

- **Where:** the engine, all four languages
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** *10.000–15.000 kuna* was *deset točka nula nula nula petnaest tisuća kuna*; so were *1.500kg* and *1.000°C*. A dash, a degree sign and an arrow were letters to the number reader. *1.000-2.000* and *500–1.000 kuna* had no *do*
- **Now:** *deset tisuća do petnaest tisuća kuna, tisuću petsto kg, tisuću stupnjeva Celzija, petsto do tisuću kuna*, also with blanks between the thousands (*10 000–15 000*, *1 500kg*)
- **Checked:** every reading that moved in the probes was read; 60,000 random strings of numbers and signs in each language read without a failure. A dash with blanks around it stays a pause, as in *2 – 3 dana*
- **Tests:** `thousands_before_a_dash_a_unit_or_a_sign` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *10.000–15.000 kuna*, *1.500kg*, *1.000°C*; the listener: *1.000–2.000 ljudi*

### I-136 The Configurator wrote over a dictionary it could not read

- **Where:** the Laprdus Configurator (Windows), the dictionary editor
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** of a file saved in a Windows code page it listed every *č, ć, đ, š* and *ž* as an unknown character, and a file in UTF-16 or held by another program as empty; the first change saved that over the user's file
- **Now:** a message names the file and says how to save it as UTF-8. Nothing can be added to such a dictionary, and it is never written
- **Checked:** the reading of the files, on Linux; compiled for Windows. The dialog has not run here. The Android and Apple apps write their dictionaries themselves
- **Tests:** `a_file_that_is_not_utf_8_is_not_taken_for_an_empty_one` (`src/platform/windows/configurator/src/dictionary.rs`, runs on Windows alone)
- **Fixed in:** the commit of this entry
- **To confirm:** on Windows: `user.json` saved from Notepad as ANSI with a *č* in it, then the dictionary editor; with a screen reader, that the message is read

### I-135 A decimal with a leading zero was read a thousand times greater

- **Where:** the engine, Croatian, Serbian and Bosnian; amounts of money and the signs % and °C also in Slovenian
- **Reported:** an eleventh code review of `beta`, 2026-12-25
- **Was:** *0.005 mg* was *pet mg*, *0.500 kg* *petsto kg*, *0.500 €* *petsto eura*: the period was a thousands separator
- **Now:** *nula točka nula nula pet mg, nula točka petsto kg, nula zarez pet nula nula eura*. *1.500 kg* stays *tisuću petsto*. After a decimal with a period the degree sign is read whole too (*2.5 °C* dva točka pet stupnja Celzija, was *stupnjeva ce*), and in Slovenian the unit is in the singular, as after the comma (*21.3 %* odstotka)
- **Checked:** old engine against new: nothing moved in the golden corpus, and of 8,867 sentences of SUK 1.1 with a digit one, to the right reading (*21.3%*)
- **Tests:** `a_zero_before_a_period_begins_a_decimal` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** by ear: *0.005 mg*, *0.500 kg*, *2.5 °C*; the listener: *2.5 %*, *0.500 €*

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

### I-132 SAPI5: text marked as Serbian with today's language ids stayed in the voice's language

- **Where:** the SAPI5 driver
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** `<lang xml:lang="sr-Latn-RS">` arrives as 0x241A, and the driver knew 0x081A alone (found by reading the code)
- **Now:** every id Windows has for the four languages is known (`Language::from_lcid()`, which the Configurator uses too). Two ids of one language are no change of language
- **Checked:** compiled for Windows on Linux; the driver has not run
- **Tests:** `windows_language_identifiers` (`src/common/language.rs`), `only_a_change_of_language_is_one` (`src/platform/windows/sapi5/src/runs.rs`, runs on Windows alone)
- **Fixed in:** the commit of this entry
- **To confirm:** "Build and test" on GitHub, and a Croatian voice with `<lang xml:lang="sr-Latn-RS">` in SSML

### I-131 Slovenian: *ob 1* before a word in *č*, *š*, *ž* was the hour

- **Where:** the engine, Slovenian
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *ob 1 šoli* was read *ob enih šoli*, *ob 1 članu* *ob enih članu*
- **Now:** *ob eni šoli*, *ob enem članu*; *ob 1*, *ob 1 zjutraj* and *ob 1…* stay *ob enih*
- **Checked:** on SUK 1.1 one sentence moved, to the right reading (*Ob osem čevljev dolgo napravo*)
- **Tests:** `slovenian_ob_1_before_a_word_in_s_with_a_caron_is_not_the_hour` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the listener: *ob 1 šoli*, *ob 1*

### I-130 Letters of neighbouring languages split a name

- **Where:** the engine, all four languages
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *Erdoğan* was read *erdo an*, *Wałęsa* *vals a*, *Brașov* *bra ov*, *Чайковский* *ča kovski*
- **Now:** *Erdogan*, *Valensa*, *Brašov*, *Čajkovskij*: Turkish, Romanian, Polish, Baltic, Vietnamese and other letters have a near reading, and so have the letters of Russian, Ukrainian and Bulgarian. A letter without one is left out and the word stays one
- **Checked:** old engine against new: in the golden corpus only texts written in phonetic signs moved
- **Tests:** `letters_of_other_languages_leave_a_name_one_word` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *Erdoğan*, *Wałęsa*, *Brașov*, *Чайковский*

### I-129 Letters written as a base letter and a combining mark were not understood

- **Where:** the engine, all four languages; file names of a Mac, text copied from a PDF
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *čaša* so written was read *ce as a*, *kuća* *kuca*
- **Now:** a letter and its mark are one letter, in the text, in the pronunciation dictionaries and in spelling. A mark the engine does not know is passed over and does not split the word
- **Checked:** the same samples as the plain text
- **Tests:** `a_letter_and_its_mark_are_one_letter` (`src/common/text/characters.rs`), `a_text_sounds_the_same_however_its_letters_are_written` (`src/common/engine.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: the name of a file made on a Mac, or *čaša i kuća* (written so here)

### I-128 A soft hyphen or another invisible character split a word

- **Where:** the engine, all four languages; texts of web pages
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *razumijevanje* with soft hyphens, as web pages have it, was read as four words, each with a stress
- **Now:** soft hyphens, zero-width characters and the marks of the direction of text are left out before anything reads the text. The joiner inside an emoji stays, and a zero-width space behind a punctuation mark
- **Checked:** the same samples as the plain text
- **Tests:** `what_cannot_be_seen_is_not_there` (`src/common/text/characters.rs`), `a_text_sounds_the_same_however_its_letters_are_written` (`src/common/engine.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: a web page with soft hyphens, or *raz­u­mije­vanje* (three soft hyphens in this word)

### I-127 The lower number of a fraction agreed with the noun

- **Where:** the engine, all four languages
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *1/2 žličice* was read *jedan dvije žličice*. In Slovenian the *dve* of *ena dve ure* is right, the name of the number; there *1/2 meseca* had *dva*
- **Now:** *jedan dva žličice*, as *1/2* alone; Slovenian *ena dve*, whatever follows
- **Left as it is:** a fraction is not said in words (*pola žličice*)
- **Tests:** `the_lower_number_of_a_fraction_does_not_agree` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *1/2 žličice soli*, *3/2 godine*

### I-126 A range of ordinals with a blank before its hyphen was cut in two

- **Where:** the engine, all four languages
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *10. - 15. svibnja* was read *deset.* and *petnaestog svibnja*, *od 1. - 4. razreda* *od jedan.* and *četvrta razreda*; in Slovenian with an en dash too, and *10.-15. maja* had *deset* for *desetega*
- **Now:** *desetog do petnaestog svibnja*, *od prvog do četvrtog razreda*, *desetega do petnajstega maja*. A dash behind which nothing is counted or a smaller number stands still ends the sentence
- **Checked:** old engine against new on the golden corpus and SUK 1.1: only ranges moved
- **Tests:** `ordinals_with_a_spaced_hyphen_are_a_range` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *10. - 15. svibnja*, *od 1. - 4. razreda*; Slovenian *10. – 15. maja*

### I-125 A range that begins with 1 had the wrong gender

- **Where:** the engine, all four languages
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *1-2 dana* was read *jedna do dva dana*, *1-2 godine* *jedne do dvije godine*, *2-5 godina* *dva do pet godina*, Slovenian *1–3 leta* *ena do tri leta*
- **Now:** *jedan do dva dana*, *jedna do dvije godine*, *jedno do dva mjesta*, *za jednu do dvije godine*, *dvije do pet godina*; Slovenian *eno do tri leta*, *en do dva meseca*, *eno do pet let*
- **Left as it is:** *Lotus 1-2-3* is still taken for a range; masculine and neuter nouns the lists do not know take the masculine
- **Checked:** old engine against new on the golden corpus and on 8,867 sentences of SUK 1.1 with a digit; the Slovenian forms in SSKJ² and SP 2001
- **Tests:** `a_range_that_begins_with_one_has_the_nouns_gender` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *1-2 dana*, *1-2 godine*, *za 1-2 godine*; the listener, Slovenian: *1–3 leta*, *1–2 meseca*, *1–5 let*

### I-124 Neuter nouns in *-e* took the feminine numeral

- **Where:** the engine; Croatian, Serbian and Bosnian
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *21. stoljeće* was read *dvadeset prve stoljeće*, *1 poduzeće* *jedne poduzeće*, *2. poluvrijeme* *druge poluvrijeme*
- **Now:** *dvadeset prvo stoljeće*, *jedno poduzeće*, *drugo poluvrijeme*; so *vijeće, piće, prezime, raskršće, prase* and others. The feminine genitives that end alike (*1. kuće*, *1. zime*) stay
- **Checked:** old engine against new: no reading of the golden corpus moved
- **Tests:** `neuter_nouns_in_e_take_the_neuter_numeral` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *21. stoljeće*, *1 poduzeće*, *2. poluvrijeme*

### I-123 Names in *-ijević* and words such as *Kijev* and *popijen* lost a syllable

- **Where:** the engine; Croatian, Serbian and Bosnian
- **Reported:** a tenth code review of `beta`, 2026-12-25
- **Was:** *Dimitrijević* was read *Dimitrjević*, *Kijev* *Kjev*, *litijeva baterija* *litjeva*, *popijena* *popjena*, *Vijetnam* *Vjetnam*: every *ije* before a consonant was taken for the long jat of *lijep*
- **Now:** before *v* the jat is a list of roots (*lijevo, cijev, crijevo, kolijevka, prijevod, zahtijevati* ...) and every other *-ijev-* has two syllables; so have the participles of *piti* and *viti* and thirty groups of loans
- **Checked:** the 12,574 words with *ije* before a consonant in the Hunspell dictionaries of the three languages, old rules against new: every word that moved was read; and 8,867 sentences of SUK 1.1 read as Croatian (*laboratorijev*, *medijev*, *natrijevega* moved, nothing for the worse)
- **Tests:** `ije_is_two_syllables_where_it_is_not_jat` (`src/common/languages/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *Dimitrijević*, *Kijev*, *litijeva baterija*, *Voda je popijena*, *Vijetnam*; and unchanged *lijevo*, *crijevo*, *kolijevka*

### I-122 The dark mode test failed where Windows shows the access keys from the start

- **Where:** `tests/windows/test_configurator_dark_mode.py` alone; the Configurator was right
- **Found:** while testing I-121, 2026-12-25
- **Was:** *unticked looks as before* and *its access key is underlined* failed. The test took its first picture of the check box for one without access keys and focus, and Windows had opened the dialog with both shown, which it does at some times and not at others
- **Now:** the test hides the two before its first picture
- **Checked:** with both switched on before that picture the old test fails in these two checks, and the new one passes all 52
- **Fixed in:** the commit of this entry
- **To confirm:** the test on the maintainer's computer, at a time when Windows shows the access keys by itself

### I-121 A number beside a no-break space lost its grammar, a telephone number its groups

- **Where:** the engine, every language, in both number modes; texts of web pages above all, where a no-break space keeps a number and its word on one line. NVDA sends a blank for the ordinary no-break space (checked with the code of NVDA 2026.3.3) and hands on the narrow no-break and the thin space
- **Reported:** found while fixing I-120, 2026-12-24
- **Was:** with a no-break, a narrow no-break or a thin space in place of the blank, before the number or behind it, *do 7. listopada* was *do sedam. listopada*, *u 1. razredu* *u jedan. razredu*, *za 2 kuće* *za dva kuće*, *ima 1 000 000 ljudi* digit by digit, *traje 2x* *traje dva x*, and *Nazovi 091 234 5678* had no groups. The number reader took these spaces for letters, and several of its rules looked for the ordinary blank alone
- **Now:** every space of Unicode is an ordinary blank to it
- **Checked:** the golden corpus, the 17,836 sentences of SUK 1.1 and the 1,449 telephone spellings, each with a no-break, a narrow no-break and a thin space in place of every blank, are read as with blanks. Old engine against new, no word of them moved
- **Tests:** `a_no_break_space_is_an_ordinary_blank` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** 4a9116b1
- **To confirm:** the maintainer, by ear, with the text of a web page (examples in `TODO.md`)

### I-120 A telephone number without its plus sign was not recognized after *tel.*

- **Where:** NVDA with the punctuation level "none", which takes the plus sign of *Tel. +385 91 234 5678* before the engine sees it; every language, in both number modes
- **Found:** while fixing I-119, 2026-12-24
- **Was:** *Tel. 385 91 234 5678* had no pauses between its groups, and neither had the second number of *385 91 234 5678, 385 1 2345 678*; written together such a number was read as billions. A period or a comma before the number was taken for a decimal separator even with a blank behind it
- **Now:** it is one only where it is glued to the number (*3,385 91 123 4567*)
- **Checked:** old engine against new: no reading of the golden corpus, of 17,836 sentences of SUK 1.1 and of 1,449 telephone spellings moved
- **Tests:** `a_telephone_number_without_its_plus_sign_follows_a_period_or_a_comma` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** 309843e7
- **To confirm:** the maintainer, by ear, with NVDA's punctuation level "none": *Tel. +385 91 234 5678*

### I-119 A telephone number wholly in brackets was read without its groups

- **Where:** every platform (the engine), every language, in both number modes
- **Reported:** found while fixing I-109, 2026-12-24
- **Was:** *Ivan (091 234 5678)* had no pauses between the groups: the bracket was taken for that of an area code, *(091) 234 5678*. *(+385) 91 234 5678* had none either, and *Ivan (0912345678)* lost the pause of the bracket
- **Now:** all of them are read as the number is without brackets
- **Tests:** `a_telephone_number_in_brackets_keeps_its_groups` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *Ivan (091 234 5678)*

### I-118 A number in typographic quotation marks lost its grammar, a price its currency

- **Where:** every platform (the engine), every language, in both number modes
- **Reported:** found while fixing I-108, 2026-12-24, first as a fault of prices alone
- **Was:** in *„Kava 8 €“* the euro sign was not read as *eura*; *„7. listopada“* was *sedam. listopada*, *„1. mjesto“* *jedan. mjesto*, *„1 kuća“* *jedan kuća*, and a telephone number in such marks had no groups. The number reader took every character that is not ASCII for a letter
- **Now:** typographic quotation marks („ “ ” » « ‚ ‘ ’ ‹ ›) and the ellipsis are to a number what the straight marks are
- **Left as it is:** an em dash written on to a number (*8 €—novo*), and symbols and emoji glued to one
- **Checked:** old engine against new: no reading of the golden corpus moved; of 17,836 sentences of SUK 1.1 with a digit eleven changed, only by a blank beside the mark, and their phones are the same
- **Tests:** `typographic_quotation_marks_are_what_the_straight_ones_are` (`src/common/text/numbers/tests.rs`): sixty forms, eight pairs of marks, four languages
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *„Kava 8 €“*, *„7. listopada“*, *„1. mjesto“*

### I-109 A price or a number behind a telephone number was read as part of the number

- **Where:** every platform (the engine), every language, in both number modes
- **Reported:** found in the review of I-106, 2026-12-24
- **Was:** *Taksi +385 91 234 5678 - 20 €* ended in *petsto šezdeset sedam, osamsto dvadeset €*; so did *- 20 min*. Where the digits were too many for a number (*091 234 5678 - 20 €*, *01 2345 678 / 091 234 5678*, *+385 91 234 5678 (20 €)*, and *385 91 234 5678 - 20 €* without the plus sign, as NVDA sends it), the telephone number lost the pauses between its groups
- **Now:** behind a number that is whole by its length, a dash or a slash with a blank beside it, a bracket, a tab or two blanks end it, and the pause of its groups stands before what follows. A dash inside a number stays one: *+385 91 - 234 - 5678*
- **Left as it is:** a number behind a single blank, *+385 91 234 5678 24 sata*, unless it is a price
- **Checked:** old engine against new: 9,066 texts of the golden corpus in four languages and both modes, and 17,836 sentences of SUK 1.1 with a digit, no reading moved; of 1,449 spellings of telephone numbers with 31 country codes, none
- **Tests:** `a_number_behind_a_telephone_number_is_not_its_last_group` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *Taksi +385 91 234 5678 - 20 €*, *Nazovi +385 91 234 5678 - 24 sata dnevno*, *Taksi 091 234 5678 - 20 €*

### I-108 Prices written *8,- €* were not known

- **Where:** every platform (the engine), every language, in both number modes
- **Reported:** found in the review of I-106, 2026-12-24
- **Was:** *8,- €* was read *osam*, a pause, and the currency's sign by itself; *8,- € - 10,- €* had a *minus*
- **Now:** the dash in place of the cents is silent, and the amount is read as without it: *osam eura*, *osam eura - deset eura*. So are *8,-- €*, *8,– €*, *8.- €* and *€ 8,-*
- **Left as it is:** *8,-* without a currency, and with one the engine does not know as such (*8,- KM*, *8,- RSD*): the comma's pause stays
- **Checked:** with I-109; and with the symbol tables of NVDA 2026.3.3, which hand the voice the comma and the dash as they are at the levels "none" and "some"
- **Tests:** `a_dash_in_place_of_the_cents_is_not_spoken` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear: *Kava 8,- €*, *Cijena: 1.250,- €*, *Cijena: 8,- € - 10,- €*

### I-116 A failed question to GitHub could have deleted add-ons the NVDA store links to

- **Where:** the nightly builds: the step that keeps the add-ons for the NVDA add-on store
- **Reported:** a ninth code review of `beta`, 2026-12-24
- **Was:** the step asked GitHub which versions the store has and took every failure (a rate limit, a server fault) for "none", so the cleanup after 14 days would have deleted the add-ons the store links to. In the same way, any failure of the question whether the night's add-on is there already counted as "not there", and a second nightly on one day could have replaced a file whose SHA-256 the store has. Neither has happened: Laprdus was not in the store on 2026-12-24
- **Now:** both are asked before anything is uploaded or deleted. Only GitHub's "not found" for Laprdus, while the folder of all add-ons answers, is a store without it; any other failure ends the step with a message, and "Re-run failed jobs" repeats it
- **Checked:** the step's own script with stand-ins for `aws`, `gh` and `date`; GitHub's real answer today is that "not found". Not run on GitHub
- **Tests:** `test_addon` of `tests/nightly/test_nightly_list.py`, which the Apple job of "Build and test" runs
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer: the step "The add-on for the NVDA add-on store" passes and the night's add-on is in `nvda/`

### I-114 One letter that is not UTF-8 cost the user a whole dictionary, without a word

- **Where:** every platform (the engine): the user's pronunciation, spelling, emoji and accent dictionaries
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** a dictionary saved from an editor in a Windows code page (č, ć, đ, š, ž in Windows-1250) was not read at all, and the report of the hand-edited dictionaries (I-63) did not name it. Version 1.0 had read its other entries. The Configurator reads such a file, so it went on listing them
- **Now:** only the entries with such a letter in one of their two texts are left out; a letter in a comment costs nothing. The report names the file and the first line: *user.json: not UTF-8 at line 3; 11 of 12 entries read*. An accent entry with such a letter is rejected with that reason
- **Tests:** `a_file_that_is_not_utf_8_keeps_the_entries_that_are` (`src/common/dictionary/mod.rs`), `a_dictionary_in_a_windows_code_page_keeps_its_ascii_entries_and_is_reported` (the C API)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer: `user.json` saved as ANSI from Notepad, with one entry in ASCII and one with a *č*

### I-113 A failed reading of the nights' list would have emptied the nightly site

- **Where:** the nightly builds: the step that makes the page
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** the list of the nights before was read from the site, and any failure (a server fault, no connection) was taken for a first night. The page and the list would have been written anew with one night alone, and the folders of the other nights would have stayed in the storage for good. It has not been seen to happen
- **Now:** the step asks the storage whether the list is there. Only a missing one is a first night; one that could not be asked for or read ends the step before anything is uploaded
- **Checked:** the step's own script with stand-ins for `aws`, `python3` and `git`. Not run on GitHub
- **Tests:** `tests/nightly/test_nightly_list.py`, which the Apple job of "Build and test" runs
- **Fixed in:** the commit of this entry
- **To confirm:** waits until the nightly builds run (they do not yet, and are not a priority now: the maintainer, 2026-12-24). Then the maintainer, at the second one: the earlier nights are still on the page

### I-112 A SAPI5 voice could miss settings saved at the moment it read them

- **Where:** Windows, the SAPI5 voices, while the Configurator saves; every program that reads `settings.json`
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** the voice read `settings.json` and noted the files' times afterwards, so a save that ended in between counted as read and did not apply until the next change. The Configurator emptied the file and wrote it anew, so a voice that read it in between spoke with the default settings, and because of the times could keep them
- **Now:** the times are noted before the reading. The Configurator, and whatever else writes `settings.json` or a dictionary through the engine, writes a file next to it and gives it the name, so a reader finds the old content or the new. Where another program holds the file open for longer than a tenth of a second, it is written in place as before
- **Checked:** 300 savings while another thread reads: never a file in part. The order of the times by reading the code only
- **Tests:** `a_reading_during_a_save_finds_whole_settings` (`src/common/config.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer: the Configurator saves the settings and a dictionary as before, also while a SAPI5 voice speaks

### I-111 Digit by digit, a dash before a number was read as a minus

- **Where:** every platform (the engine), every language, with numbers read digit by digit
- **Reported:** an eighth code review of `beta`, 2026-12-24
- **Was:** *Radno vrijeme 8:00 - 16:00* was *osam nula nula minus jedan šest nula nula*, *Poglavlje - 5* *poglavlje minus pet*. For amounts with a currency this was corrected with I-106; plain numbers had been left as they were
- **Now:** a hyphen or an en dash with a space on both sides and text before it is a dash, as before an amount. Between two numbers it is a short pause, so that *20 - 30* is not 2030. A minus as before: *Temperatura -5*, *20 -30*, *- 5* at the start of a text or a line, after a colon, a bullet or two spaces, and every U+2212
- **Checked:** the golden corpus, old engine against new: 50,851 renderings, none moved (it has no such dash); of twelve lines with prices, times and ranges, only the three with such a dash changed, and only digit by digit
- **Tests:** `digit_by_digit_a_dash_before_a_number_is_not_a_minus`, `a_price_behind_a_dash_or_in_brackets_is_not_negative` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, with numbers digit by digit: *Radno vrijeme 8:00 - 16:00*, *20 - 30*, *Temperatura -5*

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

### I-98 A price with a dash after it was read as a negative amount

- **Where:** every platform (the engine), every language
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** a hyphen after an amount with a currency counted as the minus of a bank statement (`2.150,00 €-`) unless a word, a number or a dollar sign came next. *Karta 20 € - (novo)* and *Cijena je 20 EUR - "akcija"* were read as *minus dvadeset eura*
- **Now:** a hyphen before an opening bracket or a quotation is a dash too, and so is a double hyphen (*20 € --*). Everywhere else it is read as before: *Stanje 20 €-*, *Stanje 20 € -*, the rows of a statement and the cells of a table are negative, and so is *20 €- (dug)*, where the hyphen is written on to the currency and the bracket is not written on to the hyphen
- **Checked:** 2052 Croatian texts (three amounts, six kinds of dash, fifty-seven endings) with the engine before and after the change, numbers as words and digit by digit: only the endings with a bracket, a quotation or a double hyphen moved. A price with the currency in front after a dash is a fault of its own (I-106)
- **Tests:** `a_dash_after_a_price_is_not_a_minus` (`src/common/text/numbers/tests.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer or a tester: *Karta 20 € - (novo)* without a minus, *Stanje 20 €-* with one

### I-97 NVDA could crash when Laprdus was closed while it was speaking

- **Where:** the NVDA add-on, when NVDA closes the synthesizer in the middle of speech: on exit, when another synthesizer is chosen, on a configuration reset (NVDA+Ctrl+R). It took an unlucky moment, so it was rare; nobody has reported it
- **Reported:** a seventh code review of `beta`, 2026-12-24
- **Was:** the driver waited a second for its speech thread and then destroyed the engine, whether the thread had ended or not. The thread hands a clause to NVDA's player from inside the engine's call, and the player keeps it there until there is room for more audio, which at a slow rate takes seconds. When it came back, the engine it went on in was gone. NVDA stops the speech once before it closes a synthesizer, but a stop that comes just before the thread hands the next clause over does not reach it
- **Now:** the driver stops the player and the engine until the thread has ended, for a second at most, and destroys the engine only after it. A thread that an audio device holds for longer keeps the engine, and nothing is freed under it. With a device that has died NVDA 2019.3 to 2020.3 still wait in their own player, as before; later versions do not
- **Checked:** the driver with the real engine and a stand-in for NVDA's player, closed while a clause is fed, just before one, and with a player that hangs. The old driver takes the test's own process down (Windows reports a corrupted heap, 0xC0000374) with the thread still inside the engine's call; with the new one the thread ends at once and the engine after it. Not tried in NVDA itself
- **Tests:** `test_terminate_while_speaking` (`tests/nvda/test_driver.py`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer or a tester: reset NVDA's configuration (NVDA+Ctrl+R), exit NVDA or change the synthesizer in the middle of a long text at a slow rate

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

### I-92 With the emoji on, a cell's address said as two words was read as words

- **Where:** every platform (the engine), with the reading of emoji switched on
- **Reported:** a fifth code review of `beta`, 2026-12-23
- **Was:** the step that names the emoji gave every run of spaces back as one space and trimmed the text, also in a text without any emoji. The number converter, which runs after it, tells the end of a screen reader's item by two spaces. So with the emoji on, what NVDA says in Excel, `Marijan  A 3  B 4  `, was read as *Marijan A 3 B 4*: no pause before the first address, and its letter a word
- **Now:** the text's own spaces stay as they are, and a text without an emoji comes back unchanged. The name of an emoji is set off by one space only where the emoji was glued to something (*Bravo👍!* is *Bravo palac gore !*, as before)
- **Checked:** every text of the golden corpus with the emoji on, in the four languages, old against new (36,264 renderings): 8 moved, `A  5` and `Marijan   A 3  odabrano  ` in each language, to the samples they have with the emoji off. Every text without an emoji now gives the same samples with the switch on and off, and the texts with an emoji are the samples they were. With the emoji off nothing moved (the 68,207 renderings of the golden sets). The new engine test fails on the code before
- **Tests:** `the_spaces_of_the_text_stay_as_they_are` (`src/common/dictionary/emoji.rs`), the emoji rows of `clock_times_dates_and_cell_addresses_have_short_pauses` (`tests/formant.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer or a tester, with NVDA in Excel and the emoji switched on: a cell's contents and its address, with the pause between them

### I-91 The Windows programs and the Apple engine were taken from `target/` whatever folder Cargo built into

- **Where:** the build: `cargo xtask windows`, `windows-legacy`, `install` and `dist`, and the "Build the Rust engine" phase of the Apple app. Nothing changes for a build into `target/` of the repository
- **Reported:** a fifth code review of `beta`, 2026-12-23
- **Was:** after the build, `windows` and `windows-legacy` copied the driver, the CLI and the Configurator from `target/` of the repository, and `build-rust-engine.sh` took the engine's library from there. `install` and `dist` knew of `CARGO_TARGET_DIR`, but not of `build.target-dir` of a Cargo configuration file. With Cargo told to build elsewhere and an earlier build still in `target/`, the old programs were staged in `dist/`, and the installer and the NVDA add-on shipped them, without a word; with nothing there the copy failed with "No such file" and no path
- **Now:** these steps and the script ask Cargo where it builds (`cargo metadata`), so every way of naming the folder is followed. A program that is not there is named with its path
- **Checked:** on macOS, `cargo xtask install` into a scratch folder with `CARGO_TARGET_DIR` and with `CARGO_BUILD_TARGET_DIR` (the same as `build.target-dir`) set: the installed CLI and library are those of that folder; with the second the code before installed those of `target/`. The Apple script with `CARGO_TARGET_DIR` set and without. The Windows steps do not build on a Mac: their copying has a test, and the build on Windows is the workflow's
- **Tests:** `the_target_folder_is_the_one_cargo_builds_into`, `windows_programs_are_staged_from_cargos_folder` (`tools/xtask/src/main.rs`)
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, at the next build on Windows: `cargo xtask windows` and `windows-legacy` stage the programs as before

### I-90 Croatian, Serbian, Bosnian: lepeza, bilježiti, ljepota; Serbian leptir, beležiti, mlekar

- **Where:** every platform (the engine), Croatian, Serbian and Bosnian
- **Found:** 2026-12-23, with I-89; the maintainer gave the accent of *lepeza*: the second syllable, long
- **Was:** in Serbian the entries of *lep*, *beo* and *mleko* also took *leptir*, *lepeza*, *lepota*, *lepši*, *beleži*, *beleg* and *mlekar*, with a long *e* on the first syllable. In the three languages *lepeza*, *leptirica*, *ljepota*, *mljekarstvo*, *lepršav* and *leprša* were on the first syllable, *bilježiti*, *bilježenje* and *mljekarnica* on the second
- **Now:** *lepéza* in every form, and after HJP and Školski rječnik *lèptīr*, *leptìrica*, *bìlježiti*, *bìlježēnje*, *ljepòta*, *mljekárstvo*, *mljèkārnica*, *bjelútak*, *lepr̀šav* and *lepr̀šati* (*lepr̀šām*, *lepr̀šao*), with the ekavian *bèležiti*, *lepòta*, *mlèkār*, *lȅpšī*; *lȇp*, *lépa*, *bȇl*, *bélac*, *mléko* keep their long vowel
- **Tests:** `lepeza_and_the_words_that_begin_like_lep_beo_and_mleko`
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-89 Serbian: rekao, rekla, rekli with the accent of reka

- **Where:** every platform (the engine), Serbian; *izrekao* and its like in Croatian and Bosnian too
- **Found:** 2026-12-23, while the words of October went into Serbian (I-88); the maintainer wants it fixed
- **Was:** the entry of *réka* "river" also took the forms of *reći*: *rékao*, *rékla*, *rékli*, some 400 of the words of the Serbian sentences of SETimes.SR, and made *rekord*, *rektor* and *reket* long
- **Now:** *rȅkao*, *rèkla*, *rȅklo*, *rȅkli*, *rèkoh*, *rȅče*, *rȅknēm*, as Školski rječnik and HJP have them; *réka* only in its own forms
- **Related words:** *ìzrekao*, *òdrekao*, *pòrekao*, *zàrekao*, *pròrekao*, *ùrekao*, *dòrekao* in the three languages, which had been on the second syllable; Serbian *rȇčnī*, which was short; and *u réci*, *prema réci* "in, towards the river" beside the command *rèci*
- **Tests:** `rekao_is_not_a_form_of_reka`
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-88 Serbian, Bosnian: the Croatian words of October and of 26 November

- **Where:** every platform (the engine), Serbian and Bosnian; *ispuni*, *ispune*, *vuče*, *zvuče* in Croatian too
- **Reported:** the maintainer, 2026-12-23: the words of the October audits and of the list of 26 November (I-3) have to go into Serbian and Bosnian too
- **Was:** they were Croatian alone. Serbian and Bosnian read some 1,570 spellings otherwise: *nísam*, *pȋvo*, *glȃs*, *budúćnost*, *zárez*, *sávjet*, *dȋšem*, *dóći*, *problémi* short or on another syllable
- **Now:** the same words in every form, with the unstressed lengths and the ekavian spellings (*sávet*, *ȍsećāj*, *veština*, *pòbednīk*, *èvropski*), the same readings by the clause (*pet sátī*, *godinu dánā*, *na rádu*, *na vlásti*, *vlada se nȃda*) and the names. "The words of October and of 26 November in Serbian and Bosnian" in `docs/formant.md`
- **Otherwise than in Croatian, on purpose:** *biće* and *biću* are the future *bȉće* unless the clause shows the being *bíće* (*ljudsko biće*); what is each language's own (*Beògrad*, *profèsor*, *dirèktor*), the shift of the present, and the maintainer's wishes for Croatian alone (the short *nas*, *vas*, *mnom*)
- **The three languages:** *ispuni*, *ispune* are the verb *ìspuni* unless the clause shows the filling *ȉspuna*; Croatian had read the noun after every word but the first (*da vlada ispuni uvjete*). *vuče*, *zvuče* are the verbs *vúčē*, *zvúčē*
- **Known:** *nada* far from its *se* (*kako se ta zemlja nada*) is read as the noun, as in Croatian
- **Checked:** every form of the entries in Serbian and Bosnian against Croatian: the same syllable, length and tone but for those named above. Old against new over 104,010 spellings and the 29,147 sentences of hr500k and SETimes.SR; the readings by the clause that moved in the Serbian sentences were read, by samples where a word has many; all 27 Croatian sentences with *ispuni*, *ispune* are the verb. Some 1,200 forms in each language through the whole engine with the bundled dictionary: the plain and the marked spelling sound the same. Slovenian reads as before. Not judged by ear
- **Tests:** the tests of October and November (`kolica_to_dragojevic_keep_sourced_accents_in_their_ordinary_forms` to `a_croatian_testers_accents_of_2026_11_26`) in the three languages, and `the_croatian_words_of_october_and_november_in_serbian_and_bosnian`
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-87 Serbian, Bosnian: the Croatian tester's lists of December

- **Where:** every platform (the engine), Serbian and Bosnian; four forms in Croatian
- **Reported:** the maintainer, 2026-12-23: the Croatian tester's lists of 8 to 17 December (I-35, I-43, I-48, I-49, I-51 to I-53, I-57, I-58, I-76) have to go into Serbian and Bosnian too
- **Was:** they were Croatian alone. Serbian and Bosnian read *radi*, *vlada*, *put*, *jako*, *stranka*, *razvoj*, *zemalja*, *muškarac* and some 2,000 other spellings short or on another syllable, and every third person in *-i* as the command (*da se održi*, *da završi*)
- **Now:** the same words in every form, with the unstressed lengths and the ekavian spellings (*vȇrnīk*, *rȇčnīk*, *prímer*, *sávest*); the third person *zàvrši* beside the command *zavŕši*; the same readings by the clause (*bója* and *bòjī se*, *vrȅmena* and *vremèna*, *prȃva stvar* and *ljudska práva*, *u grádu*, *nȋz*), with these languages' own words; the names. "The tester's December lists in Serbian and Bosnian" in `docs/formant.md`
- **Otherwise than in Croatian, on purpose:** the present shifts as in every Serbian and Bosnian verb and in the dictionaries (*nàstūpam*, *ràzmīšljam*, *pròtīvim*), where the tester has *nastúpam*; *nijèdan* stays (I-44); *napada*, *pregleda*, *prekida*, *pristupa* are the verb after "da" and "ne"
- **Croatian:** *smétaju*, *krížaju*, *pokušávaju*, *zamíšljaju*, as Školski rječnik has them; the lists' entries had given them the accent of the singular
- **Known:** *imena* as the object of a verb is read as the genitive singular, *prekida* after a noun as the subject as the noun, as in Croatian
- **Checked:** every form of the lists in Serbian and Bosnian against Croatian: the same syllable, length and tone but for *nijedan*. About 800 forms of the two longest lists in each language through the whole engine with the bundled dictionary: the plain and the marked spelling sound the same. 75 sentences with the reading decided first. Old against new over 103,957 spellings and the 29,147 sentences of hr500k and SETimes.SR: Croatian moves in 3 spellings, the plurals above; in the Serbian sentences 142 verbs in *-i* went from the command to the third person, each read and each right. Slovenian reads as before. Not judged by ear
- **Tests:** the tests of the lists (`a_croatian_testers_accents_of_2026_12_08` to `_12_17`, `croatian_readings_by_context_of_2026_12_15` and `_12_17`, and those of single words) in the three languages, and `the_testers_lists_of_december_in_serbian_and_bosnian`
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-86 Croatian, Serbian, Bosnian: the third accent queue of 23 December

- **Where:** every platform (the engine), Croatian, Serbian and Bosnian
- **Reported:** the maintainer, 2026-12-23, in the Croatian accent queue: 55 lines; Serbian and Bosnian are to have them too, with whatever they lacked of the queues of the last days
- **Was:** the words had another syllable (*budala*, *distanca*, *laboratorij*, *vukojebina*, *proročanstvo*, *Jugosloven*, *osuđenik*, *pirotehnika*, *priupitam*) or a short vowel where the queue has a long one (*Sviđala*, *stalno*, *mediji*, *brak*, *naučnik*, *mračna*, *zatvor*, *mafija*, *krila*, *tigar*, *sina*, *list*, *kat*). *upita* the noun was read like the verb. *tvornica*, *žena*, *vijest* and *vijesti* were read as marked already.
- **Now:** every line is read as marked, with every form of its word. "The third accent queue, 23 December 2026" in `docs/formant.md` has every word. By the clause: *ùpita* and *upíta*, *kríla* the wings and *krȉla* of *kriti*, *zátvori* the prisons and *zatvòri* the command, *lȋsta* of the sheet or newspaper and the list *lȉsta*, *Káta* the name and *kȃta*, and the genitives plural *žénā*, *budálā*, *svjedókā*.
- **By the maintainer's answers of the same day:** the marks over the dictionaries in *kat*, *tigar*, *mafija*, *naučnik*, *fantazija*, *mafijaš*; *distànca* with a short *a* in every case. A long *katu* replaces the short one of 2026-12-15
- **Eight related words the maintainer named after the report:** *ȉntiman*, *mȇdijski*, *jugoslòvenski* and *jugoslàvenski*, *pirotèhničar*, *zátvorski*, *zatvorènik*, *blȗdnica* and *dòpustim*, in every form; *dopustite* and *dopustimo* are the present or the command by the clause (*ako mi dòpustite*, *Dopùstite da pomognem*)
- **The words formed from them** (the maintainer's rule: related words always follow trusted sources; now in `AGENTS.md`): *jugoslòvenka*, *zatvorènica* and *intímnost* as marked, and some 60 more after HJP and Školski rječnik (*mafìjaški*, *novinárstvo*, *svjedočànstvo*, *osúditi*, *dopúštati*, *ùzrokovati*, *lȋšće*, *nedopùstiv*); *laboratórijski* follows the mark of its noun
- **Three words the dictionaries do not have, as the maintainer marked them:** *uzròčiti*, *zatvorenìštvo*, *fantázijski*
- **Serbian and Bosnian:** all of the above with the unstressed lengths and the ekavian spellings (*svèdok*, *svedočànstvo*, *vȇsnīk*), the same readings by the clause, and the metres and grams of I-81 (*kȉlometar*, *mȅtārā*), which were Croatian alone. The queues of 21 and 22 December and the second of the 23rd (I-78, I-79, I-85) were there already. The rule for later queues is in `AGENTS.md`
- **Left as they were:** *naučni*, which was right already; the short plurals *brakovi*, *katovi*, *listovi*, *sinovi*
- **Known:** some readings need more than the clause shows (*Zatvori za žene*, *Na meniju je krila*, *Urednik lista papire*, *bez svjedoka*); `docs/formant.md` lists them. A lone *Zatvori* or *Dopusti* that is not at the head of the clause (*Gumb Zatvori*) has the accent of the present, as before
- **Checked:** every line of the queue against its mark, and 378 forms in Croatian and 389 in Serbian and in Bosnian through the whole engine with the bundled dictionary: the plain and the marked spelling sound the same. Old against new over 103,942 spellings and the 29,147 sentences of hr500k and SETimes.SR: 295 Croatian spellings move and 327 Serbian and Bosnian ones, all forms of these words and of the units. Slovenian reads as before. An independent review of the readings by the clause, 1,860 sentences, found 791 read otherwise in the first version (*Ana upita kako je*, *Zašto je majka krila istinu*, *Vrh krila je oštećen*, *Na dnu lista*); 99 are left, the same in the three languages, most of them fragments and sentences that can be read both ways. 128 new Croatian sentences written after that were all read right; of 78 new Serbian ones two faults were found and corrected (*Gde se krilo blago*, *pet hiljada žena*), and two are left that can be read both ways (*Bez svedoka nema suđenja*, *Dali su hranu osuđenici*)
- **Tests:** `the_third_accent_queue_of_2026_12_23`, `readings_by_context_of_the_third_accent_queue_of_2026_12_23`, `the_accent_queue_of_2026_12_23` (`src/common/languages/tests.rs`), each in the three languages; the older tests that pinned a short *katu* and *novinári* follow the queue
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-83 iPhone: the Settings tab scrolled slowly and had too much space between its controls

- **Where:** the Apple app
- **Reported:** the maintainer, 2026-12-23: with VoiceOver, scrolling the Settings tab with three fingers lags, or there is more space between the controls than in Apple's own Settings and other apps, so that it takes more scrolling
- **Was:** every setting was on one tab, 17 sliders and 9 switches: five screens long at the normal text size, 8.5 screens at a larger one, 8 scrolls with three fingers from the top to the end. Under most controls stood two or three lines of explanation, hidden from VoiceOver because it reads them as the hint: for a finger they were empty space. It was not lag: measured on a phone with VoiceOver on, no frame was dropped on any page. A scroll takes a quarter of a second each time, which is the system's own animation, and there were too many of them. The rows' spacing is the system's.
- **Now:** the tab has the voice, the language, the rate, pitch and volume and the switches, under two screens at the normal text size, 3 at the larger one, 2 scrolls to the end; "More voice settings" (1.6 screens, 2.5 at the larger size) and "Reading pauses" (1 and 1.4) open from it. The explanations are the hints alone, and a section has one short note below it. A step of a slider costs the processor about a third less, since fewer rows follow it. On the iPhone and iPad the name of a "Restore default" button is no longer its hint too. The Speak button has the Liquid Glass look on iOS and macOS 26 and later; the bars and controls had it already, and the app followed the system's dark mode already.
- **Checked:** the length and the scrolling on a phone with VoiceOver on, before and after; in the simulator on iOS 26.5 and 27.3 every screen in light and dark at the normal and the largest text size; every control and every restore button is a stop with its name, value and hint; every slider lands on whole steps. Not on iOS 16 to 18
- **Tests:** none of its own: the layout; `LaprdusTests` pass
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, with VoiceOver on the iPhone

### I-84 Laprdus Configurator: parts of it stayed light or unreadable in dark mode

- **Where:** Windows, the Laprdus Configurator and the installer
- **Reported:** the maintainer, 2026-12-23: the app should be dark on every platform where the system is
- **Was:** with apps set to dark the title bar, the background and the buttons were dark, but the titles of the groups were black on dark grey (a contrast of 1.3 to 1), and on Windows 10 the text of every check box too. The combo boxes and the header of the dictionary list stayed light. Only the main window followed a switch of Windows while it was open. A high contrast theme was painted over with the dark colours. The installer was always light.
- **Now:** every control of every window is dark, and its text is at least 4.5 to 1 from its background. Every open window follows a switch. With high contrast on the colours are those of its theme. The installer is dark where apps are.
- **Checked:** on Windows Server 2022 and 2025, which have the themes of Windows 10 and Windows 11: pictures of the five windows, in dark mode and in high contrast, switched on and off with windows open. Not on Windows 7, 8 and 8.1, which have no dark mode
- **Tests:** `tests/windows/test_configurator_dark_mode.py`, on every push
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer or a tester, on Windows, with NVDA: the check boxes are drawn by the program now, and should be read as before

### I-80 Voice tags, SSML and the pause between words: what a second check found

- **Where:** every platform (the engine), and NVDA, SAPI5 and Apple where named
- **Reported:** the maintainer, 2026-12-22, who asked for a second check of the new features. Two independent reviews and the checks around them found what follows
- **Was, and is corrected:**
  - Emphasis or another rate on a number beside a word that is converted with it fell inside the number: *dvadeset* alone was emphasized in `<emphasis>25</emphasis> €`. It is the whole number now, and nothing else.
  - A change of style behind the separator of a number or a file name (`12:<emphasis>30</emphasis>`, `datoteka.<emphasis>txt</emphasis>`) divided it, so it was not read as a time or a name.
  - An emphasis inside spelled SSML had the engine's own mark spelled, and a voice tag there was carried out instead of spelled.
  - A date in `<say-as>` ended the sentence before a capital letter.
  - A pitch in hertz inside `<voice>` was measured against the voice of the user, and one inside another pitch was multiplied by it. `rate="+10"` was the fastest rate and `"-10"` the slowest; they are 10 percent now.
  - A singing voice began its song again after every `<break>`, paragraph or change of language.
  - A document with a byte order mark, or with a voice tag before its first paragraph, began with a pause. A comment behind the end of a document had it read out as plain text. `<voice languages="sr">` was ignored.
  - The pause between words was added to a longer pause that was there already: between two paragraphs, after a spelled character, and to a silence of NVDA's, SAPI's or VoiceOver's own. It was missing around spelled text in SSML.
  - NVDA: when an utterance began with a single character, the voice tags of the utterance before still held in it.
  - The comments of `settings.json` and the help of the command-line program held working voice tags, which were carried out instead of read.
- **Not a fault of ours:** Speech Dispatcher takes the backquote out of the text with its usual settings, so no voice tag arrives. The manuals (4.10) say which of its settings changes that.
- **Known and left:** a change of style in a sentence takes a formant voice about 55 ms, with a short dip.
- **Checked:** each fault was reproduced before its correction and has a test. Some 108,000 renderings of texts without tags or SSML are what they were before the features, sample for sample.
- **Tests:** `src/common/markup/tests.rs`, `a_number_is_not_divided_by_a_change_of_style_beside_it` (`src/common/engine.rs`), `tests/markup.rs`, `tests/word_pause.rs`, `test_voice_tags` and `test_pause_between_words` (`tests/nvda/test_driver.py`), `LaprdusTests`
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, by ear

### I-77 emoji and One UI were read as they are spelled

- **Where:** every platform (the bundled pronunciation dictionary and the accent lexicons), every language
- **Reported:** the Croatian tester, 2026-12-17: *emoji* is to be *emodži*, in its case forms too (*emodžija*, *emodžiji*, *emodžije*, *emodžijem*, *emodžijima*), and *oneui* is to be *uanJuuAj*
- **Was:** *emoji* was read with a j, *oneui* as one word, and *One UI* as "one u i". *emodži*, written so, had its bare form on the first syllable and its case forms on the second in Croatian, Serbian and Bosnian, and Slovenian read *emodžíja* by the rule for -ija.
- **Now:** the bundled dictionary (`data/hr/dictionary.json`), for every language by the maintainer's decision, as the technical words of I-46: *emoji* with the case endings of Croatian and Slovenian, the longer first, is *emodži* with the same ending (*emojijima* *emodžijima*, *emojijev* *emodžijev*); *OneUI* in any letters and *One UI* with its capitals are *uanJuuAj*, so *one UI element* in an English sentence is left alone. The accent lexicons have *emodži* on its o in every form: an entry in `entries.rs` of `hr`, `sr` and `bs`, and Slovenian *emódži* in `HAND_ENTRIES` (`sl/lexicon.rs`), the headword of Sprotni slovar slovenskega jezika 2014-2017 on Fran; SSKJ², Slovenski pravopis 2001 and Sloleks do not have the word, nor do HJP and Školski rječnik. The Slovenian tables were made again from Sloleks 3.1 and OptiLEX: the new entry changes none, and `forms.txt` is one form shorter, 96,217, without Sloleks's *kindlè*, which had stayed in it when I-60 added the hand entry *kíndle* without regenerating (the reading was the hand entry's either way). Checked: the new tests fail on the tree before the change; old against new over 104,931 spellings, only *emodži* and its forms move, in all four languages; the golden corpus, every hash old against new: 34 of 68,207 renderings differ, the six lines with the word *emoji*, in each language. Tests: `technical_words_of_the_bundled_dictionary_in_every_language` (`tests/formant.rs`), `emodzi_is_stressed_on_the_o_in_every_form` (`src/common/languages/tests.rs`), `slovenian_emodzi_on_the_o_2026_12_17` (`src/common/languages/sl/tests.rs`). "Emoji and One UI, 17 December 2026" in `docs/formant.md`, `.claude/rules/slovenian.md`, both changelogs.
- **Fixed in:** the commit of this entry
- **To confirm:** the Croatian tester (*emodži* on the o, *uanJuuAj* for One UI) and the Slovenian tester (*emódži*, and One UI), both asked in their folders

### I-76 Croatian: a tester's sixth list of accents

- **Where:** every platform (the engine), Croatian; Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-17: 95 words with the stressed syllable marked, a double mark for a long one, each for all its forms unless the list writes the forms out
- **Was:** about 55 of them were read otherwise: on another syllable (*dovŕšena*, *mòtorika*, *kuháča*, *insekáta*, *preskáče*, *smànjenje*, *jèdanput*) or short where the tester wants a long vowel (*zid*, *nož*, *krv*, *meso*, *plaža*, *plava*, *žuta*, *crna*, *prozor*, *vrata*). *navodi* was the noun (*návodi*) wherever it stood inside a sentence and a command (*navòdi*) at its head. 38 were read as marked already.
- **Now:** every word of the list is read as marked, alone and in capitals, with its other forms after the dictionaries (HJP and Školski rječnik, looked up the same day; "The sixth list, 17 December 2026" in `docs/formant.md` has every word and every departure from them). The maintainer's decisions of 2026-12-17 are in `TODO.md`. In short:
  - **Exact forms** (`hr/lexicon/entries.rs`): another syllable (*motòrika*, *vjetròvit*, *povjetárac*, *palačínka*, *smanjénje*, *jedànput*, *razìna*, *kùhača*, *prèvođenje*, the genitives plural *ìnsekata*, *àspekata*, *èfekata* and the other nouns in -kt, which the rule for -ata had read like *kandidáta*); long where the engine was short (*zȃštita*, *zȋd*, *nȏž*, *kȓv*, *mȇso*, *pláža*, *prózor*, *vráta*, *pódne*, *príkaz*, *pótez*, *dváput*, *zvȗčnīk*, *rȃdnī*, *národnī*, the adjectives *plȃv* *pláva*, *žȗt*, *cȓn*, *slȃn*, *žȋv*, *zlátna*, *rávan*, *kváran*); long against the dictionaries at the tester's word (*smȇđ*, *súnčan*, *táblica*); the first syllable in every case by the maintainer's decision (*krùmpira*, *plàfona*, *nìvoa*, *lìmuna*); the falling present of *raditi* (*rȃdim*).
  - **Verbs** (`hr/lexicon/verbs.rs`): the whole verb as the dictionaries where the list marks one form with their shift: the present and the passive participle on the first syllable (*dòvršim* *dòvršen*, *pòtvrdim* *pòtvrđen*, *pònovim*, *òbnovim*, *ìzvršim*, *ùtvrdim*, *prèvodim*, *nàvodim*, *izgòvaram*, and *zàdržim*, *òdržim*, *sàdržim*, *pòdržim*, *ìzdržim*, *prìdržim*), the infinitive, the past and the command as they were. *otvoriti* and *zatvoriti* have their present moved (*òtvorim*) and keep *otvòreno*, as the list marks it. New stems: *pòpraviti*, *skákati*, *preskákati*, *dávati*, *skrétati*, *prúžati*, *sáditi*, *posáditi*, *kváriti*, *pokváriti*.
  - **By the clause** (`homographs()` and `process()` in `hr/clause.rs`): *navodi* and *navode* are the verb (*nàvodi*) unless the clause shows the noun (*návodi*): after a word that agrees (*ti*, *svi*, *njegovi*, *medijski*, *ruski*), with *su*, *nisu*, *postoje*, *će*, *bi* beside it (*Ti su navodi netočni*, *Postoje navodi da*), before *o* and what they are about, after a preposition or beside a verb of claims (*odbacio je navode*, *Te navode odbacio je ministar*), alone as a heading. The *-i* of the verbs with the shift is the command at the head of its clause and where the clause shows one: joined to a command that is no third person (*Za više opcija dodirni i zadrži*), as a button's name with a capital (*Kliknite Dovrši*), after a word of sequence and its object (*zatim je zadrži*), after *dvaput*, *triput*, *potom*, *najprije*, *hajde*, *barem*, and after *dugo* and *kratko* before a gesture's verb (*Dugo pritisni i zadrži*). Elsewhere it is the present (*On pònovi pitanje*, *kad dòvrši posao*). *-imo* at the head of a clause is "let us" (*Ponòvimo gradivo*, *Otvòrimo prozore*), the present past it. *Crna Gora* has the definite *cȓnā* of HJP beside the list's *cŕna*; *u kvaru*, *na zidu* are Školski rječnik's locatives *kváru*, *zídu*.
  - **Left as they were:** the bare *zlatan* (it is also the name Zlatan; the list marks *zlatna*) and the bare *sistem* (the lexicon sees the English *system* as the same letters; it was on the first syllable already). The Croatian window is now *prózor* like the town Prozor, so the two no longer differ in Croatian.
  - **Known:** a command after its object, an adverb or a phrase is read as the present (*Tipku zadrži dvije sekunde*, *Nakon toga ponovi postupak*): nothing in the clause tells it from *Loptu zadrži vratar*. So it has been for *završiti* and *uključiti* since I-43; now it holds for *zadržati*, *ponoviti* and *dovršiti* as well. Asked of the tester.
  - **Checked:** the two new tests fail on the tree before the change. Old against new over 104,931 spellings (hr500k, the golden corpus, the documents, sources and tests) and the 24,763 sentences of hr500k (CLARIN.SI 11356/1792): 446 Croatian spellings and 2,320 sentences move, every one read, each a form of the list or of a family named in the documentation; Serbian, Bosnian and Slovenian read every spelling as before. *navodi* in hr500k: 84 of 84 verbs, *navode* 13 of 13 verbs and 3 of 3 nouns (of the 97 verbs 60 had been read as the noun and 37 as the command). The golden corpus, every hash old against new: 85 of 68,207 renderings differ, all Croatian, each in a line with a word of the list. An independent review of the change wrote some 700 sentences against it, the language of phone screens among them, which the corpus does not have: commands that had become the present, "let us" forms, cues of *navodi* that took surnames and adverbs in *-ski* and nouns that begin like a verb of claims, *dugo* and *kratko* opening a command where there was none. Those are fixed and their sentences are in the test; what was left is under "Known" and in `docs/formant.md`.
  - **Tests:** `a_croatian_testers_accents_of_2026_12_17` and `croatian_readings_by_context_of_2026_12_17` (`src/common/languages/tests.rs`); the older tests that pinned *zàštita*, *otvòrim*, *potvŕđeno* and the window against the town follow the list.
- **Fixed in:** the commit of this entry
- **To confirm:** the Croatian tester, by ear. Asked in the tester's folder: the 38 words that were read as marked already (what is still heard as wrong?), *krumpira*, *plafona*, *nivoa* on the first syllable, *pokretati* beside *pokrétanje*, *odgovara* and *dogovara* like *izgòvara*, *uvođenje* and *izvođenje* like *prèvođenje*, *súnčano* and *táblice* long, the bare *zlatan*, *otvòreno*, and a command that does not open its sentence

### I-23 Android: a dictionary written while the speech service was not running was not heard

- **Where:** Android, the speech service
- **Reported:** found on 2026-12-02 by the instrumented tests on the S22, run in another order (on `lang-pl`): `aSlovenianUserEntryAppliesInSlovenianOnly` fails after `SlovenianSpeechInstrumentedTest` or `PolishSpeechInstrumentedTest`, and passes alone or first
- **Was:** the service reloaded the user dictionaries when `DictionaryRepository.changes` moved, but dropped the count it found when it started (`drop(1)`), and a service started again in the same process found its engine's voice loaded and did not read the dictionaries (`ensureConfiguredVoiceLoaded()`). The engine (`LaprdusTTS.service`) outlives the service. So an entry written while no client was bound (TalkBack on another engine, the app open) was not heard until the next write. The same held for the user dictionaries switch turned while the service was stopped.
- **Now:** each engine keeps what it last read its dictionaries from: the count of writes, the folder and the switch (`DictionarySource`, taken before reading, so a file written during the read is read again). `LaprdusTTS.reloadDictionariesIfStale()` reads them again when any of the three differs. The service calls it from `ensureConfiguredVoiceLoaded()` (so before the first utterance of a service started again, synchronously) and on every count of `changes`, the first included; the app's preview (`TTSViewModel`) on every count too. An engine without a voice reads nothing: its first `setVoice()` reads them. Checked on 2026-12-16 on `lang-wip` (670bebd, which has this fix), built on the Linux laptop: the unit tests, 356 of 356; lint without errors; on the S22 (Android 16) by `am instrument`, `SlovenianSpeechInstrumentedTest`, `PolishSpeechInstrumentedTest` and `LaprdusTTSEngineEndToEndTest` in that order, 12 of 12, `aSlovenianUserEntryAppliesInSlovenianOnly` and the new test among them; the six other non-UI classes, 59 of 59; no crash in the phone's log. Not run: the two UI classes (`SettingsScreenAccessibilityTest`, `TalkBackSpeechTest`), and the new test on a build without the fix. Tests: `DictionarySourceTest` (unit), `LaprdusTTSEngineEndToEndTest.anEntryWrittenWhileTheServiceIsStoppedIsHeard` (instrumented: a client, then none for two seconds, the entry written, a new client hears it without another write). `.claude/rules/android.md`, "The app and the TTS service".
- **Fixed in:** 310c9b9
- **To confirm:** the maintainer, by ear on the S22: with TalkBack on another engine, save a dictionary entry in the app, switch TalkBack to Laprdus, and the entry is heard without another save. The tests above passed

### I-75 NVDA: the Laprdus menu was also on the sign-in screen and other secure screens

- **Where:** Windows, the NVDA add-on
- **Reported:** a fourth code review of `beta`, 2026-12-16
- **Was:** the add-on put its Laprdus menu into the NVDA menu whenever it was loaded, and the menu's two items started the Configurator and a web browser without asking whether NVDA ran in its secure mode. Where the user had copied their NVDA settings, add-ons with them, to the sign-in screen and the other secure screens, the menu was there too, and either item started its program on that screen under the system's own account, for anyone at the keyboard, signed in or not. NVDA leaves its own items of that kind out of its menu in secure mode. Version 1.0's add-on had the same menu.
- **Now:** in secure mode the add-on adds no menu, and the two items start nothing even if they are reached (`_secure_mode()`, the check of `globalVars.appArgs.secure` that the add-on's driver already had for its debug log). The rest of the add-on is as it was on those screens: Laprdus speaks, and dates and Slovenian symbols are read as in the ordinary session. Outside secure mode nothing changes. Checked: on the add-on before the fix the new test has the plugin asking for its menu in secure mode and both items starting their program; all 195 checks pass now, the 188 there were among them. Test: `test_secure_mode` (`tests/nvda/test_global_plugin.py`). `.claude/rules/windows.md`, "No menu in NVDA's secure mode"; the four manuals, `docs/laprdus.md`, both changelogs.
- **Fixed in:** the commit of this entry
- **To confirm:** the maintainer, on Windows (NVDA on the sign-in screen with the settings copied to it: no Laprdus submenu in the NVDA menu; in the ordinary session it is there and both items work). Not run on a secure screen here.

### I-74 The pause getters answered pauses that were not spoken

- **Where:** every platform (the engine); reached through the C API, by a program other than ours
- **Reported:** a fourth code review of `beta`, 2026-12-16
- **Was:** the engine kept the pauses after a sentence, a comma and a new line twice: in its parameters, which the getters answer and the pause setters start from, and in a copy, which was spoken. `Engine::set_params()`, which is meant to leave those pauses to their setters, left the copy and wrote the parameters. So after `laprdus_set_comma_pause(h, 500)` and a `laprdus_set_voice_params()`, `laprdus_get_comma_pause()` answered 100 while a comma still paused for 500 ms, and a `laprdus_set_sentence_pause()` after that put the 100 in force. None of the Laprdus programs does that: each sets its parameters one by one, or sets the pauses right after `set_params()`.
- **Now:** the pauses are kept once, in the parameters. `set_params()` takes every parameter but those three pauses, which stay as their setters left them; the spelling pause is taken, as before. The header says so at `laprdus_set_voice_params`. Nothing sounds different for a program that set no pause after such a call. Checked: on the engine before the fix both new tests fail, the engine answering 100, 100, 100 for pauses of 700, 500, 300, and they pass now; all 68,207 renderings of the golden corpus have the hash they had. Tests: `set_params_leaves_the_clause_pauses_to_their_setters` (`src/common/engine.rs`), `the_pause_getters_answer_the_pauses_that_are_spoken` (`src/platform/c_api/tests/c_api.rs`). `.claude/rules/synthesis.md`, "The pauses after clauses have setters of their own".
- **Fixed in:** 825c1e6
- **To confirm:** the maintainer (nothing new to hear: the pauses of the settings are what they were)

### I-73 NVDA: a switch of the wrong kind in settings.json read as on

- **Where:** Windows, the NVDA add-on
- **Reported:** a third code review of `beta`, 2026-12-15, of the fix of I-66
- **Was:** the add-on took the force switches, the emoji switch and the switch of the user's dictionaries of `settings.json` by what Python holds true, so any text was on: `"force": {"speed": "false"}` forced the Laprdus rate and NVDA's rate slider stopped working, and `"emoji": "false"` turned emoji reading on. A `"user_enabled": null`, an empty text or an empty list turned the user's dictionaries off. The engine and the SAPI5 voices read each of those as its default. Version 1.0's add-on did the same.
- **Now:** `_switch()` reads them: a true or false is itself; text that says which (`true`, `yes`, `on`, `1`; `false`, `no`, `off`, `0`, in any case) and a number, zero or not, are taken, so what turned a switch on until now still does, and `"false"` turns it off; anything else (other text, a list, an object, null, NaN) is the switch's default, as in the engine: the force switches and the emoji off, the user's dictionaries on. The volume boost, taken from the file once, is read the same way. The add-on stays more lenient than the SAPI5 voices, which take a real true or false alone, as it is for numbers (I-66): the decision is recorded in `TODO.md`. Checked: the driver test with the add-on before the fix has `"false"`, `"no"`, `"off"`, `"0"` and `"fast"` on, and `""`, `[]`, `{}` and null turning the user's dictionaries off; every one of the 34 new checks passes now, with the 133 there were. Test: `test_a_switch_of_the_wrong_kind_is_not_on` (`tests/nvda/test_driver.py`). `.claude/rules/windows.md`, "The dictionaries under NVDA"; both changelogs.
- **Fixed in:** a19929e
- **To confirm:** the maintainer, on Windows (NVDA with `"force": {"speed": "false"}` in `settings.json`: NVDA's rate slider works)

### I-72 A commented-out key inside an accent lexicon entry was read as live

- **Where:** every platform (the engine)
- **Reported:** a third code review of `beta`, 2026-12-15, of the fix of I-65
- **Was:** the scanner passed over a comment between the entries of `accents.json`, but an entry's keys were then looked for in its text as it stood, a comment inside it included: of `{ // "word": "kontr'o:l*"` and, on the next line, `"word": "kontr'ol*" }` the engine took the commented-out form, while the Configurator listed the other; an entry with a commented-out `"verb"` beside its `"word"` was rejected as "both word and verb", and a commented-out `"language"` was the entry's language.
- **Now:** an entry that holds a comment is read without it (`without_comments()`, which the dictionaries read their files with and the Configurator its entries): a key that is commented out is none. What is rejected is still shown as it is written, and in a text the signs of a comment are text. An entry without a comment is read as before. Checked: of an `accents.json` with two such entries the command-line program before the fix says "0 words, 0 verbs; 2 rejected (first: kabina: no stress or length mark)", naming a form that is commented out, and now "2 words, 0 verbs". Test: `the_users_lexicon_counts_what_it_takes_and_what_it_skips` (`src/common/text/frontend/tests.rs`). "Dictionary Updates" in `CLAUDE.md`; `docs/dev.md`.
- **Fixed in:** 9b40412
- **To confirm:** the maintainer (an `accents.json` whose entry has an old form behind `//` on a line of its own: the new form is heard)

### I-71 The Configurator's dictionary editor corrupted \uXXXX escapes

- **Where:** Windows, the Configurator
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** the editor's reader knew the escapes `\n`, `\t` and `\r` and took the character after any other backslash, so `\u010dok`, which the engine reads as čok, was listed as `u010dok`, and a save wrote that into the file. Programs that write JSON in ASCII alone (Python's `json.dump` by default) write every č, š and emoji that way. Version 1.0's editor did the same.
- **Now:** the reader takes JSON's escapes: `\uXXXX`, and two of them that make a surrogate pair as the one character they stand for (an emoji), `\b` and `\f`. Half of a pair alone is no character and is listed as U+FFFD; a `\u` without its four digits is read as it always was. Saving writes a control character other than a line break or a tab as its `\u00XX`, so what was read comes back as JSON. Checked: the editor before the fix lists `\u010dok` as `u010dok` and `\ud83d\ude00` as `ud83dude00`; it now lists čok and 😀, and the engine reads the saved file as it read the first. Test: `unicode_escapes_are_read` (the Configurator's `dictionary.rs`, which runs on Windows; here through a crate that includes the file: 8 pass). `.claude/rules/windows.md`, "Laprdus Configurator languages"; both changelogs.
- **Fixed in:** 37ca7c9
- **To confirm:** the maintainer, on Windows (a `user.json` whose entry is written with `\u010d` for č: the Configurator's editor shows č)

### I-70 The Configurator's dictionary editor erased spelling and emoji entries written with their documented keys

- **Where:** Windows, the Configurator
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** the editor read an entry's `grapheme` and `phoneme` only. The engine also reads `character` and `pronunciation` in a spelling dictionary and `emoji` and `text` in an emoji dictionary, and the manual shows the spelling dictionary with `character` and `pronunciation`. A `spelling.json` written as the manual shows applied, the editor listed nothing of it, and a save from the editor wrote the file anew with the entries added in the editor alone. Version 1.0's editor did the same.
- **Now:** the editor reads the text to match and its replacement under the names the engine reads them under, in the engine's order, from one list: `laprdus::dictionary::Kind::entry_keys()`, which the engine's spelling and emoji dictionaries use too, so the two cannot drift apart. Saving writes `grapheme` and `phoneme` as before, which the engine reads in every kind, so a file in the manual's form comes out of the editor with the same entries under the other names. A pronunciation dictionary has its two names alone, as in the engine. Checked: of a spelling dictionary with two entries in the manual's form the editor before the fix lists none and saves an empty list; the editor now lists both, and the saved file gives the engine the same entries. The engine reads every dictionary as before (its tests, and the golden corpus at the end of the round). Test: `the_keys_of_a_kind_are_those_the_engine_reads` (the Configurator's `dictionary.rs`, which runs on Windows; here through a crate that includes the file: 7 pass). `.claude/rules/windows.md`, "Laprdus Configurator languages"; both changelogs.
- **Fixed in:** 08364c0
- **To confirm:** the maintainer, on Windows (a `spelling.json` written as the manual shows, with `character` and `pronunciation`: the Configurator's editor lists its entries, and they are still there after a save)

### I-69 Without a settings.json that can be written, the user's dictionaries were not loaded

- **Where:** Windows SAPI5, Linux (Speech Dispatcher), the command-line program, hosts of the C API
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** when there was no `settings.json` and none could be written (a configuration folder that cannot be written to), `Engine::load_user_config()` returned before it loaded the user's dictionaries, and the SAPI5 driver and the command-line program skipped them the same way: `user.json`, `spelling.json`, `emoji.json` and `accents.json` of that folder did not apply. I-62 had closed this for the NVDA add-on alone; version 1.0 had it everywhere.
- **Now:** the settings are the defaults then, and the user's dictionaries are loaded all the same. `Engine::load_user_config()` applies the configuration whatever `load_settings()` returns and still returns false when no default file could be written, so `laprdus_load_user_config()` still answers `LAPRDUS_ERROR_LOAD_FAILED` there, now with the defaults applied and the dictionaries loaded (the header says so); the SAPI5 driver's `Voice::new()` and the command-line program apply the configuration always. A host that had set a rate before a call that fails gets the default rate, as after a call that succeeds without a file. Checked: with `user.json` in a folder that cannot be written to, the command-line program before the fix speaks without the entry and now gives the audio of the same folder made writable. Test: `the_users_dictionaries_load_where_no_settings_file_can_be_written` (`src/common/engine.rs`; on Unix, where a folder can be closed to writing). `docs/dev.md`; `.claude/rules/windows.md`, "The driver's setup is every platform's"; `.claude/rules/linux.md`; both changelogs.
- **Fixed in:** 8e6a7c5
- **To confirm:** nothing to hear in ordinary use; the maintainer may leave it to the tests

### I-68 A settings.json that could not be read was written over with the defaults

- **Where:** Windows SAPI5, Linux, macOS, the command-line program (every program that reads `settings.json` through the engine)
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** `UserConfig::load_settings()` took a file it could not read as UTF-8, an empty one and one that was no JSON object for no file, and wrote one with the defaults in its place: a `settings.json` saved from Notepad as "Unicode" (UTF-16), or in a Windows code page with one letter outside ASCII, lost every setting at the next utterance. A SAPI5 voice that read the file at the moment the Configurator had emptied it to write it anew wrote the defaults into it. Version 1.0 did the same.
- **Now:** a reading writes `settings.json` only when there is none. A file that is there keeps its content whatever it holds: one that cannot be opened, an empty one and one that is no JSON object give the defaults until they are mended. The file is read as bytes, and text that is not UTF-8 costs the characters that are not, so a file saved in a Windows code page keeps every setting (their names and values are ASCII); UTF-16 is not read. `load_settings()` returns false only when there is no file and none could be written, as before. Checked with the command-line program before and after the fix, each with a file in Windows-1250, in UTF-16, an empty one and one of plain text: the old program wrote over all four, the new one leaves each byte for byte, and speaks with the rate of the Windows-1250 file as with the same file in UTF-8. Test: `a_settings_file_that_is_there_is_never_written_by_a_reading` (`src/common/config.rs`). `docs/dev.md`; `.claude/rules/windows.md`, "The driver's setup is every platform's"; the manual, 5.8; both changelogs.
- **Fixed in:** 930a707
- **To confirm:** the maintainer, on Windows (a `settings.json` with a changed rate saved from Notepad as "UTF-16 LE": after a SAPI5 voice speaks, the file is as it was saved)

### I-67 A spelling entry that read like an announcement of its character crashed the screen reader

- **Where:** every platform (the engine)
- **Reported:** a third code review of `beta`, 2026-12-15
- **Was:** a request such as "veliko A" or "Izbrisano: w" is a screen reader's announcement of a character: its words are spoken and the character is spelled, so that the user's spelling entry of the character applies. The text of that entry was read the same way. An entry that reads like the announcement of its own character (`"character": "A", "pronunciation": "veliko A"`, or two entries that name each other) was therefore taken for an announcement, spelled the character, found the entry again, and so on until the stack ran out: spelling or typing the character, or the screen reader's own "veliko A", ended NVDA, the SAPI5 program or the Android speech service. A stack overflow is not an error the engine's guards catch.
- **Now:** what the engine speaks for itself is read as text and never taken for an announcement: the text of a spelling entry, a character's name and the words of an announcement (`Engine::speak_plain()`; only a host's request goes through `Announcement::of`). No path leads from spelling a character back to an announcement, so no chain of entries can loop. Such an entry is spoken as its text, "veliko a". Checked: with that entry in `spelling.json` the command-line program before the fix aborts with "stack overflow" for `-s "A"` and for "veliko A", and now speaks both; the 68,207 renderings of the golden corpus, its spelled texts and announcements among them, and 19 announcements in every language and both spelling modes (266 renderings, Zvonko and Josip) are the audio of before the fix. Test: `a_spelling_entry_that_reads_like_an_announcement_is_text` (`src/common/engine.rs`). `.claude/rules/spelling.md`, "The user's spelling entries".
- **Fixed in:** 58e0d35
- **To confirm:** the maintainer (a `spelling.json` with `{"character": "A", "pronunciation": "veliko A"}`: typing and spelling A under a screen reader speaks "veliko a" and the screen reader goes on)

### I-66 NVDA: one unusable value in settings.json left the other settings unread

- **Where:** Windows, the NVDA add-on
- **Reported:** a second code review of `beta`, 2026-12-15, of the fix of I-62
- **Was:** a rate, pitch or volume that was no number (`"speed": "fast"`) ended the add-on's reading of `settings.json` there: the rate and pitch were not applied again, and the emoji switch and the spelling pause were not read, so the values of the reading before stayed, while the force switches, read first, were already the new ones. The engine and the SAPI5 voices read such a value as its default and every other setting as written. Python's JSON reader also lets `NaN` and `1e999` through, and those reached the engine as a rate.
- **Now:** such a value reads as its own default and costs no other setting: `_number()` for the rate, the pitch and the volume (1.0 for text that is not a number, a list, null or a number that is not finite), and a spelling pause that is no number is 200 ms, the engine's default, where it was 100. A number written as text (`"1.5"`) is still taken, as it always was under NVDA. Test: `test_a_value_of_the_wrong_kind_costs_only_itself` of `tests/nvda/test_driver.py` (a running driver with a forced rate of 2.0 gets a file whose rate, pitch and volume are no numbers: all three are 1.0, the emoji switch is on and the spelling pause is the file's); the driver before the fix fails three of its five checks, with the rate still 2.0. `.claude/rules/windows.md`, "The dictionaries under NVDA".
- **Fixed in:** 7435aba
- **To confirm:** the maintainer, on Windows (NVDA with `"speed": "fast"` in `settings.json`: the emoji switch and the spelling pause of the file apply)

### I-65 A commented-out dictionary entry was still applied

- **Where:** every platform (the engine); Windows, the Configurator
- **Reported:** a second code review of `beta`, 2026-12-15, of the fix of I-63
- **Was:** a `//` before an entry made the file something other than JSON, so it was read entry by entry (I-63), and the scanner did not know comments: the entry the user had commented out was applied, and the report said every entry was read. The Configurator's own reader, a counter of braces, listed such an entry too and wrote it back as a live one on save; it also cut an entry at a `}` in its text and read nothing after an entry without its closing brace.
- **Now:** a dictionary may hold comments, `//` to the end of the line and `/* ... */` (the maintainer's decision). A pronunciation, spelling or emoji file that is JSON but for them is read whole and is not reported, like one with trailing commas; an entry that is commented out is none, and a note beside an entry or a field costs nothing. In a file that is not JSON in another way too, and in the accent lexicon, the scanner passes over comments, and the report names the line and column of the file (`without_comments()` blanks a comment byte for byte). The Configurator's dictionary editor finds its entries with the engine's scanner (`laprdus::dictionary::entry_texts()`), so it lists the entries the engine reads; saving writes the file anew, without the comments. `settings.json` is as it was: a comment there still means the defaults. Checked: with a third entry commented out, the command-line program gives the audio of the file with the other two, and reports nothing; the tests of the Configurator's `dictionary.rs` pass on macOS through a crate that includes the file (6), and the Configurator compiles for `x86_64-pc-windows-msvc`. Tests: `comments_are_read_as_comments`, `an_editor_gets_the_entries_the_engine_finds` (`src/common/dictionary/mod.rs`), `the_users_lexicon_counts_what_it_takes_and_what_it_skips` (`src/common/text/frontend/tests.rs`), `the_entries_are_those_the_engine_finds` (the Configurator's `dictionary.rs`). "Dictionary Updates" in `CLAUDE.md`; `docs/dev.md`; `.claude/rules/windows.md`; the manual, 5.8.
- **Fixed in:** 1911ec3
- **To confirm:** the maintainer (a `user.json` with an entry behind `//`: it is not heard; on Windows, the Configurator does not list it)

### I-64 A slip in one dictionary entry lost every entry after it

- **Where:** every platform (the engine)
- **Reported:** a second code review of `beta`, 2026-12-15, of the fix of I-63
- **Was:** of a pronunciation, spelling or emoji file that is not JSON the engine reads every entry that is a JSON object by itself (I-63), and the scanner that finds the objects never recovered from a missing closing quote or brace: every entry after it was lost, and the report counted only what the scanner had found ("1 of 1 entries read" for a file of a hundred). The accent lexicon, read by the same scanner, lost its entries the same way.
- **Now:** one slip costs one entry. `json_entries()` scans flat, since no entry of any dictionary holds an object: a string ends with its line at the latest (JSON has no line break in a string, so this acts only on a file that is not JSON), a `{` inside an open entry begins the next one, a stray `}` is passed over, and an entry without its closing brace is returned as not closed, so that it counts: the dictionaries report it as not read, the accent lexicon rejects it ("no closing brace"; it may end in the middle of a word). The text of such an entry is searched for another `{`, which finds the entries a missing quote hid on the same line, also in a file written on one line; the re-reading is bounded, so the scan stays linear. A file cut short now says "1 of 2 entries read", not "1 of 1". Checked: the old and the new scanner return the same objects for the bundled dictionaries and for files as the three dictionary editors write them (12 files, 4,656 entries); with a quote missing in one of four entries of a `user.json` the command-line program said "1 of 1 entries read" and left the two entries after it unapplied, and now says "3 of 4" and gives the audio of the valid file. Tests: `a_slip_in_one_entry_costs_that_entry_alone` (`src/common/dictionary/mod.rs`), `the_users_lexicon_counts_what_it_takes_and_what_it_skips` (`src/common/text/frontend/tests.rs`). "Dictionary Updates" in `CLAUDE.md`; `docs/dev.md`.
- **Fixed in:** a507227
- **To confirm:** the maintainer (a `user.json` with a quote missing in one entry: the entries after it are heard)

### I-63 A user dictionary with a trailing comma was dropped whole

- **Where:** every platform (the engine)
- **Reported:** a code review of `beta`, 2026-12-15
- **Was:** the engine read a pronunciation, spelling or emoji dictionary as strict JSON, so one trailing comma, or a missing comma between two entries, left the file without a single entry, and nothing said so. Version 1.0 read such a file entry by entry, `settings.json` forgives trailing commas, and the Configurator, whose own reader is tolerant, still listed the entries.
- **Now:** `dictionary::parse()` reads a file in three steps. A file that is JSON is read as before. One that is JSON but for trailing commas is read without them, as `settings.json` is, and nothing is said. Of any other file every entry that is a JSON object by itself is read, as in 1.0 (the accent lexicon's scanner finds the objects, so a `}` or `]` as a spelled character does not end one): a comma forgotten between two entries costs nothing, an entry broken inside costs that entry. For such a file of the user's `Engine::user_dictionary_report()` and the new C API function `laprdus_get_user_dictionary_report()` say what the parser stopped at and how many entries were read; the command-line program prints it with `-w`, the NVDA driver writes it to NVDA's log. No settings screen has new text. Checked: the old and the new command-line program give the same audio for 505 texts of the golden corpus in six ways (3,030 renderings, with the bundled and a valid user dictionary); with a trailing comma or a missing comma the old one ignores the user's dictionary and the new one sounds as with the valid file. Tests: the tests of `src/common/dictionary/mod.rs`, `a_hand_edited_dictionary_of_the_user_keeps_its_entries` (`engine.rs`), `a_hand_edited_user_dictionary_keeps_its_entries_and_is_reported` (`c_api.rs`), `test_a_hand_edited_user_dictionary_keeps_its_entries` (`tests/nvda/test_driver.py`). "Dictionary Updates" in `CLAUDE.md`; `docs/dev.md`.
- **Fixed in:** c6ec3d2
- **To confirm:** the maintainer (a `user.json` with a comma after its last entry: the entries are heard)

### I-62 NVDA: no user dictionaries without a readable settings.json

- **Where:** Windows, the NVDA add-on
- **Reported:** a code review of `beta`, 2026-12-15
- **Was:** the add-on's `_loadSharedSettings()` returned when `settings.json` was missing or not JSON, before it loaded the user's dictionaries, and a section that was not an object ended it the same way. NVDA then started without the entries of `user.json`, `spelling.json`, `emoji.json` and `accents.json`, which the SAPI5 voices and the command-line program applied, and in a running session a later change of those files was not read. Version 1.0 had the same fault.
- **Now:** a missing or unreadable `settings.json` counts as an empty one: the defaults apply, with the user's dictionaries on, which is what the engine and the SAPI5 voices do then (`UserConfig::load_settings()`). A section that is not an object counts as missing, and the dictionaries are loaded in a step of their own after the settings, so a value the settings code cannot use (`"speed": "fast"`) no longer costs them. When the file breaks while NVDA runs, a forced rate, pitch or volume goes back to the default until it is mended, as with the SAPI5 voices. Test: `test_user_dictionaries_without_a_readable_settings_file` of `tests/nvda/test_driver.py` (no file, not JSON, a section that is not an object, a value of the wrong kind: the entry applies and a change of `user.json` is read; the user's switch still turns the dictionaries off); the driver before the fix fails eight of its nine checks. `.claude/rules/windows.md`, "The dictionaries under NVDA"; both changelogs.
- **Fixed in:** 6b6a9b3
- **To confirm:** the maintainer, on Windows (NVDA with `settings.json` moved away: an entry of `user.json` is heard)

### I-61 Voice files packed with a key could not be loaded

- **Where:** the build (`cargo xtask data`), the recorded voices of every platform
- **Reported:** a code review of `beta`, 2026-12-15
- **Was:** `cargo xtask data --key HEX`, or a set `LAPRDUS_PHONEME_KEY`, which the step read without saying so, packed `Josip.bin` with a key. The programs open a voice's file without one (`Engine::set_voice()`, `set_voice_from()`), so Josip, Detence, Baba and Đedo could not be chosen in any of them, and the tests of the recorded voices failed. No script, workflow or package of the repository set a key.
- **Now:** the voice files are always packed without a key; `--key` or the variable gets a warning and is ignored, so such a build gives voices that load. The other way, a key in every program, was not taken: the key would have to be the same in the data step and in every later build (Cargo, Gradle, Xcode, the packages), one mismatch would cost the four voices, and it was an XOR over the audio. The engine and the C API still read a file packed with a key when a host hands them the key (`Engine::load_recordings()`, `laprdus_init_from_file()`). Checked: with the variable set, and with `--key`, the step writes the same `Josip.bin`, byte for byte, as without.
- **Fixed in:** 00c2e1a
- **To confirm:** the maintainer (a build without a key is what it was)

### I-60 App names stressed on the middle syllable

- **Where:** Croatian, Serbian, Bosnian, Slovenian
- **Reported:** the maintainer's general notes, 2026-12-15: Laprdus stresses many foreign app names on the middle syllable instead of the first; it must be `` `messenger, chat`gpt, `Instagram, `TikTok, `Facebook, `Whatsapp, Outlook, Notepad, Firefox, "....." ``
- **Found:** of the nine only *Notepad* was wrong, in all four languages (notèpad, Slovenian notépad); the Slovenian ones were fixed on 2026-12-10 (I-47). About 200 names of apps, makers and devices read in each language, with the bundled dictionary: Croatian, Serbian and Bosnian had nine wrong, Slovenian some fifty, since it has no rules for English words.
- **Now:** on the syllable English stresses (CMUdict), in the case forms too. Croatian, Serbian, Bosnian (`entries.rs` of each): Notepad, Amazon, Acrobat, Deezer, Foobar, Patreon, Binance; Telegram and Mastodon in `persons.tsv`, so Telegram with a capital is the app, also at the head of a sentence; the Croatian telegram is tȅlegram too, as in HJP and Školski rječnik, the Serbian and Bosnian one stays telègram; Amazona, also the river, is left as it was, but the river's Amazonu and Amazonom are read like the app's. Slovenian (`HAND_ENTRIES`): nótepad, ámazon, pájpal, phótoshop, blúetooth, gármin, mínecraft, ícloud, ítunes and others; PowerPoint, OneNote, OneDrive and LinkedIn were right as two words. Android stays as the dictionaries have it (HJP andròīd, Fran androíd). Tests: `app_names_are_stressed_as_in_english`, `slovenian_app_names_on_the_syllable_of_english_2026_12_15`; `docs/formant.md`, "App names in Croatian, Serbian and Bosnian" and "More app names".
- **Fixed in:** 4e2cb90
- **To confirm:** the maintainer and both testers (Android on the first syllable? Other names?)

### I-59 Slovenian: samodokončanje

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-15: *samodokončanje* is read with the stress on an o, and that o close; it must be on the a, both o's open, in every case. *samopovezovanje* and *samopoškodovanje* are right. The tester thinks it had been right once.
- **Was:** samodokónčanje. Sloleks does not have the word, so the rule for nouns in -anje stressed the third-last syllable. The first version with Slovenian (e3abb20) has the same rule, so no version is known that read it right.
- **Now:** a compound of samo- that the lexicon does not know has the accent of its second part, when the lexicon knows that (`samo_compound()` in `sl/phonemize.rs`): samodokončánje like dokončánje, in every case, and samodokončáti, samodokončáj. SSKJ² accents such words so (sámoocenjevánje, sámopoškodovánje), and 398 of the 430 comparable samo- words of the tables do. Old against new over 131,000 spellings: besides the word itself only unknown samo- words move (samoproglašèn, samonanesèn, samoirónični). Test: `slovenian_compounds_of_samo_take_the_accent_of_the_second_part`; `docs/formant.md` 4a, "Compounds of samo-".
- **Fixed in:** ddca916
- **To confirm:** the Slovenian tester

### I-58 Croatian: the tester's fifth list

- **Where:** Croatian only (the folder's rule); Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-15: about 150 words with the stressed syllable marked, a double mark where it is long, in every case and tense; ten of them names.
- **Was:** 16 of the 155 marked forms read so.
- **Decided** (the maintainer, 2026-12-15): *oblika* always oblíka, also in the singular, while oblik, obliku, oblikom stay on the first syllable; *pojave* the verb pojáve next to "se", otherwise the noun on the first syllable; *plaća* long as the verb and the noun; *uključi*, *isključi* the command (ukljúči), the third person (ùključi) only where the sentence shows it. By the approved plan only the listed verbs change, and the bare dokument, element, eksponent and citat stayed at first, like paket (I-57). The maintainer then heard the bare *dokument* as wrong in build 64: *dokumènt* and *eksponènt* now, like their other forms, while *element* stays èlement, the tester's own request of 2026-12-10 (I-43), beside elemènti, and *citat* stays cìtat.
- **Now:** the tester's syllable and length, the dictionaries' tone (HJP, Školski rječnik; every word looked up on 2026-12-15), in exact paradigms at the end of `hr/lexicon/entries.rs` and verbs at the end of `hr/lexicon/verbs.rs`; the names Faruk, Marko, Mirko, Toma, Kata, Marković, Zdravković, Vinković, Kitić, Ivkić, Divić as Croatian rows of `persons.tsv` (kata, toma and marko in small letters stay the common words). What the clause decides is in `hr/clause.rs`: uključi and isključi; boji, boje, pojavi, pojave by their "se"; niz and poradi (poradi toga) the noun or verb, or the preposition; nastupa, poziva (and pristupa, pregleda, prekida) the noun or the verb; u plánu, u nízu. Each measured on hr500k; the numbers, and every departure from the dictionaries, are in `docs/formant.md`, "The fifth list". Old against new: the front end over 131,000 spellings moves only forms of the list and its relatives; Serbian and Bosnian as before; the golden corpus: every Croatian line that differs has one of the words. Not as marked: *profili*, where the dictionaries have profíli (a question). Tests: `a_croatian_testers_accents_of_2026_12_15`, `croatian_readings_by_context_of_2026_12_15`.
- **Known limits:** a noun as the subject right before *uključi* (Ivan uključi svjetlo) reads as the command; *pristupa*, *pregleda*, *prekida* after a noun as the subject read as the noun. An independent review found 14 readings that had become worse; all but the river Amazon (I-60) were put right before the commit, their sentences are in the tests. Serbian and Bosnian *Marko* at the head of a sentence keeps its short reading, since the list is Croatian.
- **Fixed in:** d5303e8, and c733b0f (the bare dokument and eksponent)
- **To confirm:** the Croatian tester (`pitanja_2026-12-15.txt`)

### I-57 Croatian: napredak and paket

- **Where:** Croatian only (the folder's rule); Serbian and Bosnian since I-87
- **Reported:** the Croatian tester's list of 2026-12-11, evening (`accentuation.txt` in the maintainer's folder): *``napretka*, *``napredak*, *pa``keta*: in the tester's marks the stressed syllable, long, in every form.
- **Was:** both read with the default accent, short and on the first syllable, in every form: nȁpredak, nȁpretka, pȁketa, pȁketi.
- **Wanted:** nápredak, nápretka, the first syllable long; pakéta, the second syllable long; in every case.
- **HJP and Školski rječnik** (looked up 2026-12-11): nàpredak, G nàpretka, N mn nàpreci (Školski nàpretci), G mn nàpredākā, short rising: the tester's place, without the length they ask for. pàkēt, G pakéta, N mn pakéti, G mn pakétā: the tester's pakéta, with the bare nominative on the first syllable. The diminutive pakètić, read on the first syllable too, is pakètić in both. napredan and paketni are first-syllable words in both (nàpredan, pàkētnī), as the engine reads them; so is the verb, nàpredovati, nàpredovao, nàpredovānje, which the engine read on the o (napredòvati).
- **Decided** (the maintainer, 2026-12-11): the bare *paket* stays pàket, as the dictionaries have it; the other forms are pakéta.
- **Now:** exact paradigms in Croatian's own part of `hr/lexicon/entries.rs`: nápredak, nápredaka, nápretka, nápretku, nápretkom, nápretke, nápretci and nápreci, nápretcima and náprecima, long rising (the tester's length, the dictionaries' tone); pakéta, pakétu, pakétom, pakéti, pakéte, pakétima, long rising, and the bare paket as before, pàket; in any letters (Napredak, PAKETA). The same families, where the engine went against both dictionaries: pakètić in every form, and the verb nàpredovati, nàpredovao, nàpredovānje, which the rule for -ovati had on the o (napredòvati), now a stem like vjȅrovati with the verbal noun and the fused future (its present nàpredujem was right already). The adjectives nàpredan and pàkētnī keep the first syllable; a stem napred- or paket- would have taken them. Old against new: the front end over 23,852 words moves only paketi, paketima and paketom (the list has no other form), in Croatian; Serbian and Bosnian read every word as before. Test: `napredak_and_paket_follow_the_tester_in_every_form` in `src/common/languages/tests.rs`; `docs/formant.md`, "Napredak and paket".
- **Fixed in:** 82e2c2f
- **To confirm:** the Croatian tester (items 14 to 16 of the questions file of 2026-12-11)

### I-56 Slovenian: the long a is drawn out

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-11: "the long a could be a little shorter; it sounds more Bosnian than Slovenian, a little drawn out".
- **Found:** Slovenian has the vowel lengths of Croatian (nothing Slovenian was measured), and nearly every Slovenian stressed vowel is long (×1.90 of the inherent length: 152 ms for an a inside a clause, before the rate).
- **Now:** the stressed long a of Slovenian keeps 0.88 of its length (`SL_LONG_A_SHARE` in `builder.rs`, `assign_durations()`, gated to Slovenian): Srebot-Rejec (1988) measured the Slovenian stressed long a at 1.67 times the unstressed one, Croatian's model has 1.90. the stressed a of táta now lasts 134 ms in Slovenian against the 145 of the é of téta (153 before), Croatian 153 against 141 as before; every stressed long a, in function words and words of one syllable too (kaj 158 to 139 ms); hr, sr and bs sample for sample. The other long vowels (1.5 times in the same measurements) are left alone, a question for the tester. Whisper: no measurable cost (0.449 against 0.452 without it, both sets). Test: `the_slovenian_stressed_long_a_is_shorter_than_croatians`; `docs/formant.md` 4a; `.claude/rules/slovenian.md`; both changelogs.
- **Fixed in:** d6763bd, and ddaaaa4 (the review: the lengths given were the words', not the vowels')
- **To confirm:** the Slovenian tester (questions 5 and 6 of 2026-12-11)

### I-55 The r is Spanish or Italian

- **Where:** Croatian, Serbian, Bosnian, Slovenian; Polish on `lang-pl` (the maintainer, 2026-12-11)
- **Reported:** the Slovenian tester, 2026-12-11: "the r should be more Slavic than Spanish or Italian in the Slavic languages (Croatian, Serbian, Slovenian, Bosnian, Polish); only take care that it does not get lost in speech, which we solved recently" (I-39).
- **Found:** the r's model was measured on Italian and Spanish *ara, arra, cara* and a recorded Croatian speaker (`docs/formant.md`, "r"): contacts 20 dB under the vowel, as deep as a Spanish trill, and two of them at the start of a word and before a consonant or a pause.
- **Now:** one tongue-tip contact at every r that is not syllabic (`PhClass::Tap` in `builder.rs`, `R_CONTACT_MS` 18 ms): 0.10 between vowels, across a word boundary too, and after a consonant; 0.06 after a 40 ms onset at the start of a word after a consonant or a pause; 0.07 before a consonant or a pause; a j after the r counts as its vowel (rijeka); a lone letter by its sound ("Obrisano R", Slovenian "veliki R") has the word-start form wherever it stands. The syllabic r keeps I-39's release. Measured on 150 FLEURS sentences of each of hr, sr, sl: speakers have one contact or none, medians 4.7, 4.2, 5.3 dB deep; the voices now 5.2-7.3. The phoneme recognizer heard the r in 58 and 48 of 168 trials in hr and sl (54 and 42 before); Whisper on the 149 and 147 FLEURS dev sentences: 406 of 721 Slovenian words with an r right (395 before), 459 of 704 Croatian (472 before), mostly an r at the start of a word after a vowel heard as v (krokodilska rijeka as vijeka); a short trill there won back a few words and lost as many others, a question for both testers with listening files. Every formant rendering with an r at the start of a word, before j, before a consonant or a pause, or a lone letter r changed, in every language; an r inside a word between vowels or after a consonant and the syllabic r are as before; Josip's renderings none. Tests: `every_r_has_one_contact_at_the_level_of_its_place` (`builder.rs`), `the_r_is_one_tap_in_every_place`; `docs/formant.md`, "/r/"; both changelogs.
- **Fixed in:** d6763bd, and ddaaaa4 (the review: a lone letter R after a vowel had the shortest r; the segments of each r are now tested)
- **To confirm:** the Slovenian tester (questions 4 and 8 of 2026-12-11), the Croatian tester (question 13)

### I-54 The technical words in their case forms

- **Where:** Croatian, Serbian, Bosnian (the bundled dictionary is every language's)
- **Reported:** the Croatian tester's answer to question 12 of 2026-12-10: the case forms too, iPhonea Ajfona, na iPhoneu na Ajfonu, Windowsa Vindousa, u Windowsima u Vindousima, na iPadu na Ajpedu.
- **Was:** the fourteen entries of I-46 match the whole word only; iPhonea, Windowsima are read by their letters ("iphonea", "vindovsima").
- **Now:** nine entries of `data/hr/dictionary.json` take the Croatian and Slovenian endings, the longer first (iPhone also without its e, iPad, iPod, Windows, TestFlight, github `(oma|ima|ih|ov|om|a|u|e|i)?`, VoiceOver also the -ja endings, boost `(om|a|u|e)?`, play `(em|a|u)?`): iPhonea Ajfona, na iPadu Ajpedu, u Windowsima u Vindousima; iPhones, playlist, player, boosted, iPadOS and Windows-aplikacija as before. mac is left out (maca, macu), and PC and the -OS systems, written with a hyphen (PC-a): after every acronym the hyphenated ending is read as a word (USB-a u es be a), a question for the testers. Croatian reads the forms on the first syllable already; Slovenian `HAND_ENTRIES` put them there (ájfon, ájped, ájpod, gíthab, fláit, búust, víndous; óver by -ja). Test: `technical_words_of_the_bundled_dictionary_in_every_language`; `docs/formant.md`, "The technical words in their case forms"; both changelogs.
- **Fixed in:** e232efe, and ed95db8 (the review: the Slovenian verb overja, of overjati, is no longer VoiceOver's genitive, which is read only inside VoisOverja)
- **To confirm:** the Croatian tester; the Slovenian forms the Slovenian tester

### I-53 Croatian: the adjective prav before a noun

- **Where:** Croatian only; Serbian and Bosnian since I-87
- **Reported:** the Croatian tester's answer to question 13 of 2026-12-10: the adjective before a noun is prȃva, prȃvom (To je prava stvar, u pravom trenutku).
- **Was:** prava, pravo, pravu, pravom take the noun's právo everywhere (I-43).
- **Now:** `homographs()` (`hr/clause.rs`) reads the adjective prȃva, prȃvo, prȃvu, prȃvom (HJP prȃvī) where the next word, or the word after je, is a noun the form agrees with (by ending, with lists of feminine nouns and i-stems), not after s (s pravom) or an adjective of law (međunarodno pravo), never before the noun's genitive complements; the adjective's own forms pravog, pravoj, pravih ... are prȃv- in the lexicon; pravi, prave, pravim (also praviti) as before, a question for the tester. Measured on hr500k, every token read: about 72 of 80 adjectives before a noun found, one noun of about 235 read as the adjective. Test: `the_adjective_prav_before_a_noun`; `docs/formant.md`, "The adjective prȃvī before a noun".
- **Fixed in:** 1fc0f93, and ed95db8 (the review: the noun in Pravo je ukinuto, Zaštita prava osoba, Imaš pravo ovdje biti)
- **To confirm:** the Croatian tester

### I-52 Croatian: vremena and imena, plural and genitive singular

- **Where:** Croatian only; Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-10 (answer 17): *vremena* as a plural (kakva su vremena) on the second syllable, as the genitive singular (imam li vremena, malo vremena) on the first; *imena* as a plural on the second, as the genitive singular (nečijeg imena) on the first.
- **Was:** both on the first syllable everywhere, with no length (vr'emena, 'imena), vremenima and imenima too.
- **Now:** the lexicon has the singular, HJP's vrȅmena, vrȅmenu, vrȅmenom, ȉmena, ȉmenu, ȉmenom, and the plural vremènima, imènima; `homographs()` (`hr/clause.rs`) reads vremena and imena as the plural vremèna, imèna after a neuter plural modifier (also before su: kakva su vremena), after na, u, uz, kroz, before su, and as the long G pl vreména, iména after a modifier in -ih and, for imena, after a word of quantity. Measured on hr500k: all 193 genitives singular kept, 27 of 36 plurals found (the nine missed are objects of verbs). Test: `vremena_and_imena_by_number`; `docs/formant.md`, "Vremena and imena, by number".
- **Fixed in:** 5f3cf45, and ed95db8 (the review: the singular in Puno vremena su proveli, Ona vremena nema)
- **To confirm:** the Croatian tester

### I-51 Croatian: a tester's fourth list, and the words of the questions file

- **Where:** Croatian only (the folder's rule); Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-11, relayed by the maintainer. A mark before the syllable that must be stressed, a double mark where it must also be long; every case and tense unless said otherwise:
  - Kristijan: the genitive and accusative Kristijana, and Kristijanovim, on the first syllable;
  - long, on the first syllable: tuga, zgroženi, grozno, naslov, nasilje, tema, povijest, stvarno; on the first syllable: promatram, postavljati, postaviti; on the second: elipsa, zaboravljaju.
- **Also reported** (the answer to question 17 of 2026-12-10, words heard while Laprdus read the questions file): pozoran and pozorno long on the first syllable; pridjev first syllable, long i; naglašeni first, short a; padež first, long a; oblici second, long i (the plural only: the maintainer, 2026-12-11); nijedanput on *dan*; ugrađenom, dopuna, elementaran first; popis, opis first, long o; primjer first, long i; množina second; stranci first, long a; naziv long a; genitivu and the names of the other cases first, instrumental on the third, dativ first with a long a; Severina with a long i.
- **Was:** every word but instrumental and Severina on the default or another accent: short on the first syllable (naslov, nasilje, tema, pridjev, padež, popis, opis, primjer, naziv, stranci, oblici, množina, zgroženi, grozno, stvarno, pozoran), on the second or later (elipsa and zaboravljaju on the first; promatram, postaviti, postavljati, naglašeni, ugrađenom, dopuna on the second; elementaran on the a; genitivu, akuzativ and the other case names on the i or a), *túga* long rising with the peak heard on *-ga*, *Kristijana* at a clause's head the female name kristijána, *Kristijanovim* on *-ja-*, nijedanput on the first syllable.
- **Now:** exact paradigms in Croatian's own part of `hr/lexicon/entries.rs` with HJP's tone (looked up 2026-12-11; a short vowel the tester wants long keeps its tone: pȏvijest, pópis, ópis), the verbs pòstaviti, pòstavljati, zabòravljati, promátrati (pròmātrām) in `hr/lexicon/verbs.rs`; tȗga falling and the female Kristijana like the male name, both questions back to the tester; oblíci, oblícima, oblíke and the singular òblik. Old against new over 32,301 words: 121 Croatian readings move, each a form of one of the words; Serbian and Bosnian none. Two older tests followed the dictionaries and now follow the tester (elementaran; Zvonko's povijest and tuga in the sixth listener list). Test: `a_croatian_testers_accents_of_2026_12_11`; `docs/formant.md`, "The tester's fourth list".
- **Fixed in:** 2d1f0ac, and ed95db8 (the review: padežem, not padežom; the imperative Dopuni tekst as before)
- **To confirm:** the Croatian tester

### I-50 One before a feminine noun in -e: "jedno minute"

- **Where:** Croatian, Serbian, Bosnian
- **Reported:** the maintainer, 2026-12-11: "1 minute" is read *jedno minute*, not *jedne minute*; check how a numeral agrees with the word after it.
- **Found:** the number converter guesses the noun's gender from its ending (`agreeing_form()` of `hr/`, `sr/`, `bs/numerals.rs`): every word in -me, -te, -re, -đe counts as a neuter in -e (`is_neuter_e()`), so the feminine genitives minute, ure, litre, mjere, teme, karte get *jedno*, unless a genitive preposition stands right before the number (prije 1 minute is right). 1 minutom and 1 minuti have no feminine form either (jedan).
- **Now:** the feminine a-stems the ordinals already knew (`FEMININE_A`: godina, minuta, sekunda, ura, kuća, škola, žena ...) decide by their stem in every case: 1 minute and 1 ure jedne, 1 minutom jednom, 1 minuti jednoj, za 1 minutu jednu (Serbian *minut* is masculine but for its feminine genitive: s jednim minutom). A word in -e is a neuter only in -je, -lje, -nje (not -ije, nor the feminine genitives zemlje, nedjelje, volje, želje, boje ...), in -ište, or when it is one of the neuters listed (ime, vrijeme, rame, sjeme, pleme, dijete, tele, pile, mače, uže, more, srce, sunce, lice, proljeće ...); finale, rezime, kafe and the like are masculine (jedan finale). A preposition before a word of degree governs too (prije otprilike 1 minute, za samo 1 minutu). The same in `hr/`, `sr/` and `bs/numerals.rs`. Old against new, the front end over the golden corpus: one line moves in each language, *v 1 uri* (Slovenian text read in Croatian) jednoj uri. Tests: `one_agrees_with_a_feminine_noun_in_e` in `src/common/text/numbers/tests.rs`, rows in `croatian_serbian_and_bosnian_numerals_agree_with_their_nouns` (`tests/formant.rs`).
- **Fixed in:** b50a7d6, and ed95db8 (the review: jedno oruđe, posuđe, drvce, smeće; Serbian 1 minuti jednoj minuti)
- **To confirm:** the maintainer

### I-48 Croatian: ljubimci and narudžba

- **Where:** Croatian only (the folder's rule); Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-10 (afternoon), relayed by the maintainer: "lju``bimci", "``narudžba". A mark before the syllable that must be stressed, a double mark where it must also be long; every case and tense of each word unless said otherwise.
- **Was:** both read with the default accent, short and on the first syllable, in every form: ljȕbimci, nȁrudžba.
- **Wanted:** ljubímci, the second syllable long, and nárudžba, the first syllable long, in every case.
- **HJP and Školski rječnik** (looked up 2026-12-10): ljubímac, G ljubímca, N mn ljubímci, the rising tone, as the tester; they move the vocative and the genitive plural to the first syllable (V ljȕbīmče, G mn ljùbīmācā), which the tester's "every case" does not. nárudžba, G nárudžbē, G mn nárudžābā / nárūdžbā / nárudžbī: the tester's reading, with the rising tone. The feminine ljubìmica and narudžbènica, read on the first syllable too, are ljubìmica and narudžbènica in both.
- **Now:** exact paradigms in Croatian's own part of `hr/lexicon/entries.rs`, with HJP's rising tone: ljubímac, ljubímca, ljubímcu, ljubímcem, ljubímci, ljubímce, ljubímcima, and at the tester's word the vocative ljubímče and the genitive plural ljubímaca; nárudžba, nárudžbe, nárudžbi, nárudžbu, nárudžbo, nárudžbom, nárudžbama, nárudžaba; the feminine ljubìmica and narudžbènica as the two dictionaries have them (ljubìmica, short, confirmed by the maintainer the same evening). Not a stem, which would have taken the verb's ljȗbīm, ljȗbīmo. In any letters (Ljubimci, NARUDŽBA). Old against new: the front end over 23,852 words (the golden corpus, the documents, every string of the language sources and tests, eSpeak's Croatian list) changes only the forms of these four words, in Croatian; Serbian and Bosnian read every word as before; every rendering of the golden corpus is the same (it has none of the words). Test: `ljubimci_and_narudzba_are_long_in_every_form` in `src/common/languages/tests.rs`.
- **Fixed in:** 0ec6daf
- **To confirm:** the Croatian tester

### I-47 Slovenian: app names stressed on the middle syllable

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-10: "Foreign app names: Laprdus stresses many of them on the middle syllable instead of the first. It must be `messenger, chat`gpt, `Instagram, `TikTok, `Facebook, `Whatsapp..."
- **Was:** a word in no Slovenian table takes the second-last syllable, and Slovenian has no rules for English words: instágram, mesíndžer (the bundled Mesindžer), the GPT of ChatGPT džipíti (Čet Džipiti), and also telegrám, spotífi, firéfoks, copílot, pinterést, ubér, majkrósoft, džiméil, džeminái, lukáut, and the new Vindous vindóus. Facebook (Fejzbuk), WhatsApp (Watsap) and TikTok were already on the first syllable.
- **Wanted (the maintainer's answer, 2026-12-10):** the named apps, every name the bundled dictionary rewrites, and about 20 other common app names, each with the stress of its English pronunciation; Slovenian only.
- **Now:** whole forms in `HAND_ENTRIES` of `sl/lexicon.rs`, on the syllable English stresses (CMUdict; Wiktionary /ˌmækoʊˈɛs/ for macOS: ajoès, mék oès), the stressed e and o long and close as in the English loans of SP 2001 (ménedžer, ténis, séndvič, džéz; pilót, krós); Fran has none of the names. The dictionary's spellings and the English ones with their Slovenian case forms: mésindžer, džípiti, ínstagram, tíktok, féjzbuk, vátsap, jútjub, gúgl, džímeil, májkrosoft, áutluk, lúkaut, víndous; Facebook, Microsoft, WhatsApp, YouTube, Google, Gmail, Outlook in the forms the dictionary does not rewrite (na Facebooku, Microsofta, Microsoftovih, na YouTubu; SUK 1.1 has them), with the dictionary's sounds; spótifi, fírefoks, cópilot, pínterest, úber, póver (PowerPoint), tvítter, víber, nétfliks, díscord, dròpboks, réddit, each with its case forms; the unstressed e of an English -er is a full e and the noun goes by -ja, as kompjúter -ja [kompjúter], skéner, póster, láser of SSKJ² and SP 2001 (Twitter, Viber had a schwa). Telegram, spelled like the telegrám of SSKJ², is télegram only with a capital inside a clause (Pošlji na Telegram, na Telegramu; Telegram je prišel and telegram stay telegrám: `APP_NAMES_INSIDE` in `sl/readings.rs`). Messenger and WinTalker take the Slovenian endings in the bundled dictionary too (Messengerja, Messengerjem: Mesindžerja ...), the longer endings first, since the whole-word check does not take a match back. WinTalker is Vintóker, on the second syllable as the maintainer asked for it (vin-TO-ker, the Croatian accent lexicon's; Slovenian had read it on the first syllable, víntokər): a question for the tester. Netflix was right alone, and its case forms now follow it (na Netflixu nétfliksu had been netflíksu); Glovo, Wolt, Bolt, Android (SSKJ² andróid) and Signal were right and are kept. Windows has its case forms spelled the English way too (na Windowsu, which the dictionary does not rewrite, had been vindóusu), and Google and YouTube their possessives (Googlove, YouTubov). Slovenian *Windows meni* is the menu again: the meni rule knew Windows by its letters, vindovs, and the dictionary's Vindous of I-46 had made it the verb méni. Copilot keeps its c, read [ts] as before: a question for the tester. A form list after spelling=pronunciation now puts the ending on both sides (`facebook=féjzbuk|a` is facebooka=féjzbuka; it gave every form the same key), in `Lexicon::add()` and in `slovenian_words.py`, which mirrors it. The generated tables regenerate byte for byte. SUK 1.1, all sentences through the old and the new build: the 66 tokens that move are forms of Facebook, Microsoft, Twitter and Google, each to the first syllable. The golden corpus, every set rendered by the library and the dictionary before this round and after it: 28 Slovenian renderings differ, each with an app name (Instagram, Messenger, ChatGPT, TikTok, WinTalker, gmail, and their forms) or a word of the dictionary's I-46 (boost, iPhone); every other Slovenian rendering is the same. Tests: `slovenian_app_names_on_the_first_syllable_2026_12_10` in `sl/tests.rs`, `slovenian_app_names_through_the_bundled_dictionary` in `tests/formant.rs`.
- **Fixed in:** cb169ee, and 930b0dd (the review: Windows, the possessives of Google and YouTube, Windows meni)
- **To confirm:** the Slovenian tester

### I-46 Technical words in the bundled dictionary

- **Where:** Croatian, Serbian, Bosnian, Slovenian
- **Reported:** the Croatian tester's list of 2026-12-10, for the four languages, whole words only, whatever the letters: iOS = AjOEs, MacOS = MekOEs, mac = Mek, VoiceOver = VoisOver, TestFlight = TestFlait, iPhone = Ajfon, iPad = Ajped, iPadOS = AjPedOEs, iPod = Ajpod, boost = buust, play = plej, Windows = Vindous, PC = PiiSii, github = GitHab.
- **Was:** read by the letters as written: "ios", "macos", "voiceover", "testflikht", "iphone", "boost", "plaj", "vindovs", PC spelled "pe ce".
- **Now:** the fourteen entries in `data/hr/dictionary.json`, the bundled dictionary for every language, as the tester wrote them, case-insensitive and whole words only (iPhonea, playlist, macro, boosted, Windowsima, PCja stay as they were). The doubled vowels of buust and PiiSii are read as two vowels by the front ends, but sound as one: Zvonko holds the first u of buust for about 100 ms and the second 5 dB softer for about 60 ms, with no dip between them, as a long vowel whose end falls (written bȗst, the vowel would hold its level for 170 ms); kept as written (the tester's answer of 2026-12-10: right so). In the golden corpus four lines change, each by its word: two English sentences with boost, iPhone, iphone. Test: `technical_words_of_the_bundled_dictionary_in_every_language` in `tests/formant.rs`.
- **Fixed in:** 4c574cb
- **To confirm:** the Croatian tester

### I-45 HRT in capitals is the broadcaster

- **Where:** Croatian only
- **Reported:** the Croatian tester's answer of 2026-12-09 (asked whether HRT should be read as the word *hrt* or spelled): "as the word is fine, except when written in all capitals, because then it means the Croatian radio-television".
- **Was:** HRT in capitals is read as the word *hrt*, like the dog, as hrt and Hrt.
- **Wanted:** HRT in capitals spelled by the letters' names, ha-er-te; hrt and Hrt stay the word. This is an exception to the maintainer's rule that the letters do not change the reading (I-36, I-41, I-42), at the tester's word.
- **Now:** a language may name words that in capitals are spelled though they could be read (`LanguageWords::is_acronym()`, checked first by `needs_spelling()` in `src/common/text/frontend/tokenizer.rs`); Croatian names *hrt* (`hr/words.rs`). HRT, HRT-a, GLEDAM HRT: ha-er-te, three letter names; hrt and Hrt the greyhound. Serbian, Bosnian and Slovenian unchanged; in the golden corpus three Croatian lines change, each to the spelled HRT (jedan na HRT dva, na HRT2, HRT1). Test: `hrt_in_capitals_is_spelled_in_croatian` in `src/common/text/frontend/tests.rs`.
- **Fixed in:** d4011bd
- **To confirm:** the Croatian tester

### I-43 Croatian: a tester's third list of accents

- **Where:** Croatian only (the folder's rule); Serbian and Bosnian since I-87
- **Reported:** the Croatian tester, 2026-12-10, relayed by the maintainer: texts copied from social media with about 110 wrongly stressed words marked, and a list of 32 more. The notation: a mark before the syllable that must be stressed, a double mark where it must also be long; every case and tense of each word unless said otherwise.
- **Was:** most of the words had the default first-syllable accent with no length and no tone (drúženje, opásnost, státus, vjȇrnīk read short and on the wrong syllable); some verbs kept the infinitive's accent where the tester wants the dictionary's (govòrim, pokušávaš, zamìšljam, pročìtajte). Already right: organizáciji, inicijatívama, instalírate, deinstalírate, rúke.
- **HJP** (looked up 2026-12-10) agrees with the tester on most words and gives the tone; the tester departs from it on kriterij (HJP krìtērij), the length of stranka, gležanj, potrošnja, natjerati, raspravljati, nijedan (nijèdan), element (elèment), varijanta (varìjanta), mjenjačnica (mjènjāčnica), muškaraca (mùškārācā), udobnost (ȕdobnōst), vjerodostojnost (vjerodostójnōst), ustaštvo (ȕstāštvo), pročitajte (pročìtajte). The tester's description is the specification.
- **Now:** every marked word in every form: exact paradigms and stems in Croatian's own part of `hr/lexicon/entries.rs`, the verbs in `hr/lexicon/verbs.rs` (the Croatian shift `!` added to govoriti, razgovarati, izgubiti, izgovoriti, odrediti, pomaknuti, završiti, iznenaditi, razočarati, frustrirati; first-syllable verbs obaviti, poginuti, podsjetiti, nakupiti, suprotstaviti, natjerati, raspravljati; namijeniti with na- only), the locative after a preposition for gradu and miru (u grádu, u míru; grȃdu, mȋru elsewhere), and Severína and Séve in the Croatian table of names (Severin keeps only its nominative in Croatian). The third person in -i of a verb whose Croatian present shifts is the present except at the head of a clause, and after *da* or a *ne* that does not open it: Rat zàvrši, da zàvrši, ali ne zàvrši, but Zavŕši! and Ne izgúbi nadu. A second command stays a command (the review of the round: it had made the present of every such verb in mid-clause, uključiti, isključiti, podijeliti, proslijediti, rasporediti ... included): after a conjunction in a clause that opened with a command (Otvori postavke i isključi obavijesti, Pritisni tipku i uključi zvuk), after samo or slobodno opening the clause, and after molim vas (Samo isključi zvuk, Molim vas proslijedi poruku); On samo ùključi, Ivan dođe i ùključi, Novi korisnik dođe i ùključi stay the present (`VerbCue` in `hr/stress.rs`); a name in -i opening the clause (Toni dođe i uključi) is taken for a command, and the verb after it reads as before the round. pročitati: only the imperative follows the tester (pròčitajte); the present stays pročìtām, as HJP has it (the tester's answer of 2026-12-10: right so). Kept as they were: the words of another kind spelled like a form of the list (the verb napraviti, stranci, the adverb jako, pustiti, razlikovati, usud, zamjenik, karakterističan, elementaran) and pojedinaca, which the tester left unmarked. Twins the new entries also take, named in the lexicon: prava, pravo, pravu, pravom of the adjective prȃv take the noun's právo (the noun wins, as for every such twin; both long, the tone differs); napada is the noun nápada, and the present nàpadā of napádati after an object clitic (On me napada, On me stalno napada; Bojim se napada stays the noun). tragedija and svjetonazor are exact paradigms, not stems, which had taken tragedijski and svjetonazorski but not tragedijskog and svjetonazorskih; prȃvdānje joins prȃvdati. All 153 marked words of the texts and the list read as marked (završi on its own is the command). The golden corpus and the word lists of the last rounds, old against new: only these words move; Serbian and Bosnian render as before. Test: `a_croatian_testers_accents_of_2026_12_10` in `src/common/languages/tests.rs`.
- **Fixed in:** 2f02db9, and 930b0dd (the review: second commands, the twins)
- **To confirm:** the Croatian tester

### I-44 nijedan read "njedan"

- **Where:** Croatian, Serbian, Bosnian
- **Found:** with I-43, 2026-12-10: nijedan and every form of it (nijedna, nijednoj, nijedanput) are read with the long *ije* of a jat, n + j + long e, "njédan". The prefix *ni-* before *jedan* is no jat.
- **Wanted (the maintainer's answer, 2026-12-10):** the sounds fixed in the three languages; Croatian with the tester's stress (nìjedan), Serbian and Bosnian with their dictionaries'.
- **Now:** *ni-* before *jedan* is no jat (`is_ije_diphthong()` of `hr/`, `sr/` and `bs/phonemize.rs`): three syllables in every form. Croatian nìjedan (the tester), Serbian and Bosnian nijèdan (HJP, Wiktionary's Serbo-Croatian нијѐдан), nijednu too (the review: it had been left out of the paradigm). Test: `nijedan_is_three_syllables_in_every_form`.
- **Fixed in:** 2f02db9, and 930b0dd (nijednu)
- **To confirm:** the Croatian tester

### I-40 Slovenian: words Sloleks's hand-checked part lacks, and homographs

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-09: "Look at what Laprdus left out of Sloleks, the homographs as well as the ordinary words with their accents. Fill what Sloleks lacks from OptiLEX. Decide the accents of what is missing, and the conditions of each reading, on strong sources."
- **Found:** the tables hold every hand-accented Sloleks lemma and those of the neural network's of frequency 100 or more; the rest is read by rules. OptiLEX (Slovar izgovarjav OptiLEX, ZRC SAZU 2022, CC BY-SA 4.0) has the 698,357 forms of the headwords of SSKJ² with their pronunciation.
- **Now:** the network-accented forms of the 4,709 Sloleks lemmas written small that OptiLEX covers (their citation form and 4 of 5 forms) take OptiLEX's stress: the place and the quality and length of the stressed vowel, every other sound staying Sloleks's (OptiLEX reduces an unstressed e to a schwa where SSKJ² does not). Before that, 120 of the 3,100 spellings where the two disagree were looked up on Fran, with the rule set first: 105 sided with OptiLEX, 2 with the network, 10 with both, 3 were not there (`tools/formant/slovenian_optilex_checks.tsv`); OptiLEX agrees with the hand-accented forms on the place of the stress in 97.95 % of them, which stay first. `tools/formant/slovenian_optilex.py` reads the PDF and merges; the tables regenerate byte for byte from the PDF and Sloleks. forms 95,128 → 96,218, stems 79,671 → 81,278. SUK 1.1, every sentence without numbers: 21 tokens moved, each to the dictionaries' reading where Fran has the word (algébrski, nikógaršnji, évribor, ávtoodpádov ...); the hand-accented measure 408,826 → 408,827 of 412,131. mirovališče, which a new stem had taken off -íšče, keeps it by the rule of -lišče, extended to a stem ending in its l. Croatian, Serbian and Bosnian render as before. The homographs: 4,393 spellings stressed in two places, 2,053 read by context; the commonest 100 of the others (model, zlato, sedel, voda, nalog, sveta, srca ...) are a question for the tester, as is the final l of a genitive plural (del, pravil: [u̯] in OptiLEX, [l] here and in Sloleks; neither SSKJ² nor SP says).
- **Fixed in:** 6632754
- **To confirm:** the Slovenian tester

### I-42 Words in capitals with a syllabic r spelled letter by letter

- **Where:** Croatian, Serbian, Bosnian, Slovenian
- **Found:** while checking I-41, 2026-12-09: VRSTA, ČRKA, PRST, SRBI, KRKA, TRST in capitals were spelled letter by letter ("ve er es te a"), in every language; the same words in small letters, and SMRT, TRG, VRT in capitals, were read as words. The rule for four or five capitals (NVDA, HDMI: three consonants that cannot open a word) took a syllabic r after the first letter for such a cluster. Under the maintainer's rule that the letters must not change the reading (I-36, I-41).
- **Now:** a syllabic r after the first letter, with a vowel later or before a final st, keeps the word (`needs_spelling()` in `src/common/text/frontend/tokenizer.rs`). SUK 1.1, every token of this shape in capitals (48): 44 words, of which the 40 that were spelled are read now as in small letters (KRKA, KRŠKO, VRSTO, ŽRTEV, VRHU; PRVA, PRVE, PRVI were words already), and 4 acronyms, of which SRDF stays spelled and PRSPO, CRPOV are read as words. The golden corpus has no such word: all four languages render as before. Test: `a_syllabic_r_in_capitals_is_no_acronym` in `src/common/text/frontend/tests.rs`.
- **Fixed in:** 8611710
- **To confirm:** the Slovenian tester

### I-41 Slovenian: names stressed differently in small letters

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-08: Kristina is stressed right only with a capital letter, wrong in small letters; everything must be stressed the same whatever the letters (I-36 for the other languages).
- **Was:** "kristina", "KRISTINA" and "videl sem kristino" on the first syllable (the lexicon's krístina, the possessive "Krista's"), Kristina inside a sentence on the second.
- **Now:** a spelling of the tables of names that no common word has is the name in small letters and in capitals too, at the head of a clause as well: kristína, KRISTINA, v bohínju (the maintainer's rule of 2026-12-08). A name spelled like a common word keeps the common word in small letters (v murski soboti sobóti, pero, roman, vera, samo). The generated `tables/name_only.txt`: 1,732 of the 2,471 spellings, those no form of a Sloleks lemma written small has (form frequency above 0), nor OptiLEX (641, kept in `tools/formant/slovenian_names_common.tsv`), nor the hand entries; cafe, des and kat left out after SUK. SUK 1.1, the 817 sentences with such a spelling as written, small and in capitals: every word that moved is a proper noun. The golden corpus is unchanged in all four languages. Test: `slovenian_names_in_any_letters_2026_12_09`.
- **Fixed in:** 7db7b06
- **To confirm:** the Slovenian tester

### I-37 Slovenian: naglasi inside a sentence was the noun

- **Where:** Slovenian
- **Reported:** the Slovenian tester, 2026-12-09: "Laprdus večino besed naglasi pravilno": naglasi should be stressed on the i, it is on the a. At the head of a sentence, and as the noun (Afriški naglasi so zanimivi), on the a.
- **Was:** naglási in "Laprdus večino besed naglasi pravilno". The third person in -i of a verb whose noun is spelled the same is the verb only after a subject pronoun (on, ona, kdo …) or a how-adverb before it.
- **Now:** a masculine noun's plural (naglási, odgôvori, gôsti) needs a verb in its clause, so where the clause has no other verb the spelling is the verb (naglasí), unless the word before agrees with the noun (ti, vsi, and trije, štirje, also as digits: 3 gosti, 4 odgovori, which a review of the round found read as the verb), is a conjunction or a degree word; the head of a clause stays the noun. Only the 139 spellings Sloleks's tags mark as mostly a masculine plural (`m` in `tables/verb_noun.txt`): the rule over all 315 spellings in -i lost 7 tokens on SUK. SUK 1.1: 2,352 → 2,358 of 2,680; 8 tokens moved, 7 to the tagged verb, 1 away (a list in brackets). Test: `slovenian_testers_report_of_2026_12_09`.
- **Fixed in:** 7537d87; trije and štirje before the noun: 9baaee8
- **To confirm:** the Slovenian tester

### I-38 Slovenian: dvopičje and podpičje stressed on the second part

- **Where:** Slovenian; also the names of the colon and the semicolon
- **Reported:** the Slovenian tester, 2026-12-09: "the stress goes to the i, the second part gets it; it should be on the o: dvópičje, not dvopíčje"
- **Was:** dvopíčje, podpíčje. Sloleks and OptiLEX give both words two accents (dvópíčje, pòdpíčje), and the engine takes the last as the main stress.
- **Now:** dvópičje and pòdpičje, one accent on the first part in every form, as the tester wrote it, also as the names of the colon and the semicolon (`CORRECTIONS` of `slovenian_words.py`; only the two stems of `tables/stems.txt` changed). SSKJ² and SP 2001 give two accents (dvópíčje, pòdpíčje); eSSKJ dvópíčje in dvopíčje, but podpíčje alone, from which the tester departs. The 11,408 other entries with two accents are unchanged: a question for the tester.
- **Fixed in:** 7537d87
- **To confirm:** the Slovenian tester

### I-39 Slovenian: the r of a syllabic r is hardly heard

- **Where:** Slovenian, every formant voice
- **Reported:** the Slovenian tester, 2026-12-09: "nova vrsta", although written right, is heard as "nova vsta"; the r is blurred.
- **Found:** the front end gives [ʋə̀rsta], as the dictionaries have it. The builder renders the r of the schwa and r as one tongue contact of 18 ms with nothing after it, so before the s almost no r is left.
- **Now:** after the contact, a release vocoid of 30 ms (before the rate) about 5 dB under the schwa, as Apple's Slovenian voice has before the next consonant (20-40 ms, 6-7 dB under, in vrsta, vrt, prst, črka, smrt, vrstica). Only Slovenian: Croatian, Serbian and Bosnian have their second schwa there and are sample for sample what they were. The phoneme recognizer hears an r in 62 of 240 trials of 20 such words (16 before; Zvonko's Croatian syllabic r 59). Test: `the_slovenian_syllabic_r_is_released_before_a_consonant` in `tests/formant.rs`.
- **Fixed in:** 56ada59
- **To confirm:** the Slovenian tester

### I-36 Names stressed differently in small letters (Croatian, Serbian, Bosnian)

- **Where:** Croatian, Serbian, Bosnian
- **Reported:** the maintainer, 2026-12-08, with the Slovenian report I-41: "Everything must be stressed the same whatever the letters it is written in; that is the rule for Croatian, Serbian and Bosnian too, not only Slovenian." The Croatian tester's list of the same day has katić, written small.
- **Was:** the tables of place names and personal names are read only for a word written with a capital, not in all capitals: Katić is Kátić, katić and KATIĆ are not.
- **Wanted (the maintainer's decision of 2026-12-09):** a word that is only a name reads as the name in small letters and in all capitals too; a word that is also a common word keeps the common word in small letters and is the name with a capital inside a sentence, as today.
- **Now:**
  - `proper_names.py` marks `+` the forms of a name none of whose forms is a common word (Hunspell hr_HR or bs_BA; Serbian sr-Latn only when it also knows another form of the name, since it lists many places small, drina, zagreb; HJP for the nominative: pȕla beside Púla; neda, ne da written as one word); the verdicts are cached in `tools/formant/proper_names_common.tsv`. `Lexicon::proper_any` holds them, and `clause.rs` of hr, sr and bs reads the table for them in any case, unless the built-in lexicon has the spelling or the word is a letter's name.
  - katić = Katić = KATIĆ (Kátić); knin, drina, velebit, vladimir, rovinju likewise. Bar and bar, Prózor and prozor, Púla and pula, Vera and vera (Serbian) keep the common word written small.
  - Measured: 53 forms of the corpus words move in Croatian, 47 in Serbian and Bosnian, every one a name; golden.py old/new: 9 of 45,700 renderings differ, each a name written small.
  - Tests: `a_word_that_is_only_a_name_is_the_name_in_any_case` (`src/common/languages/tests.rs`), `place_names_follow_the_dictionaries_in_their_case_forms` (`tests/formant.rs`).
- **Fixed in:** 06d640f
- **To confirm:** the maintainer, the Croatian and the Slovenian testers

### I-35 Croatian: započeto, otključan, zaključan, heroj, zec, zečevi

- **Where:** Croatian only; Serbian and Bosnian since I-87
- **Reported:** a Croatian tester, 2026-12-08, relayed by the maintainer
- **Tester's notation:** a mark before the syllable that must be stressed, a double mark where it must also be long; every case and tense of the word unless said otherwise
- **Wanted:** započeto on za; otključan on o; zaključan on za; heroj on he, and heroji, herojima, heroju, herojem, heroja long on ro; zec long; zečev, zečevi, zečevima, zečeve on the first syllable; katić long on ka (see I-36)
- **HJP:** zapòčēti, prid. rad. zȁpočeo, prid. trp. zȁpočēt; otkljùčati, prid. trp. ȍtključān; zakljùčati, prid. trp. zȁključān; hèrōj, G herója; zȇc, N mn zȅčevi. The tester and HJP agree on every word.
- **Was:** započeto, započeta on the e, započet on the o; otključan and zaključan on klju; heroj and its cases on the first syllable with no length (it was in no lexicon); zečev and zečevo with no tone.
- **Now:**
  - zȁpočet, zȁpočeto, zȁpočeo … (both participles, every form); otkljùčati and zakljùčati with ȍtključan and zȁključan in every form; hèroj, then herója, heróju, herójem, heróji, herójima (and hèrojskī, herójstvo, HJP); zȅčev and the possessive adjective zȅčev like zȅčevi.
  - The spelling započeti stays the infinitive (zapòčeti), and the present keeps zapòčnem.
  - zec has been long and falling since October 2026. Measured: its e is 195 ms alone against 115 ms for a short zȅc, and about 155 ms in "Vidim zeca" (Apple's Croatian voice: 140 and 110 ms). Not changed; the tester answered on 2026-12-09 that it is long enough.
  - katić written small: I-36.
  - Serbian and Bosnian unchanged. An old/new run of the front end over every word of the golden corpus, `docs/laprdus.md`, the Croatian changelog and the tests' strings changes exactly these forms.
  - Test: `a_croatian_testers_accents_of_2026_12_08` of `src/common/languages/tests.rs`.
- **Fixed in:** 5ad51d7
- **To confirm:** the Croatian tester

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
- **2026-12-09:** the TalkBack on the S22 is Samsung's (16.0.01.0). The strings of its APK, read from the phone: `template_text_removed` as Google's above (hr "Tekst %1$s izbrisan", without je; "Tekst w je izbrisan" is the Serbian Latin wording), and a template of its own, `read_out_deleted`: "Izbrisano: %s" (hr, sr Latin, bs), "Избрисано: %s" (sr), "Besedilo »%s« je izbrisano" (sl), which the engine now recognizes too (6cffbf6; the colon is required, so "Izbrisano m" stays text with a lone letter). A deleted period after the colon, "Izbrisano: .", is the character (9baaee8; it had been trimmed as the end of a sentence). Still open: which of the two TalkBack sends for Backspace and for Delete, logged on the phone, which was locked.
- **Fixed in:** e63237e
- **To confirm:** on the phone, what TalkBack really sends (the debug build's `SpeechRequestLog`), then the maintainer by ear

### I-3 Croatian: the accents of 38 words

- **Where:** Croatian only; Serbian and Bosnian since I-88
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

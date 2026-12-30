/// The accent entries of Croatian, Serbian and Bosnian: one text in the three
/// folders (the maintainer, 26 December 2026, ISSUES.md I-199; a test compares
/// them). A later entry overrides an earlier one of the same spelling: the
/// words collected later stand last, and correct
/// what the entries before them say of the words the language shares with
/// its neighbours.
#[rustfmt::skip] // the entries stand in rows under the comments that give their sources
pub(super) static ENTRIES: &[&str] = &[
    // Preserve verbal readings outside Croatian's exact ispuna paradigm.
    // The noun-twin verb below handles clause-initial imperative ìspuni.
    "/ispun|i|e:",
    // ---- Numbers (Hrvatski jezični portal; Wiktionary and the Serbian
    // dictionaries for the Serbian forms) ----
    "n^ul*", "j/edan", "j/edna", "j/edno", "d^va:", "dv^ije", "dv^e:",
    "t^ri:", "č/etiri", "p^e:t", "š^e:st", "s^edam", "^osam",
    "d^evet", "d^eset",
    // The teens and their ordinals (jedànaest, jedànaestī) share a stem; the
    // length of -naēst is in the Serbian and Bosnian tables.
    "jed'anaest*", "dv'a:naest*", "tr'i:naest*", "čet'rnaest*", "p'etnaest*",
    "š'esnaest*", "sed'amnaest*", "os'amnaest*", "dev'etnaest*",
    // Shared listening-based rendering of twenty and thirty: long falling
    // accents were chosen when a short vowel or a later pitch peak was
    // heard as two words ("dva deset"). The Croatian exact entries below
    // now restore dictionary dvádeset and its ordinal, and distinguish
    // dvadesétak. The remaining shared entries keep their existing tone.
    // Forty to ninety stress the "de"
    // (četrdèsēt); the Croatian voice has them without the final length
    // (its own forms, below), the Serbian and Bosnian ordinals are dvadèsētī.
    "dv^a:deset*", "tr^i:deset*", "trides/e:tak",
    "četrd'ese:t*", "ped'ese:t*", "šezd'ese:t*",
    "sedamd'ese:t*", "osamd'ese:t*", "deved'ese:t*",
    "st^o:", "dvj^esto", "dvj^esta", "dv^esta", "tr^isto", "tr^ista",
    "č^etiristo", "p^e:tsto", "š^e:ststo", "s^edamsto", "^osamsto",
    "d^evetsto",
    // The ordinals of the hundreds keep the accent of the cardinal: stȏtī,
    // dvjȅstōtī, trȉstōtī, petstȏtī (the length of -ōtī in the Serbian and
    // Bosnian tables)
    "st^o:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome", "dvj^estot*", "dv^estot*",
    "tr^istot*", "č^etiristot*", "p^e:tstot*", "š^e:ststot*", "s^edamstot*",
    "^osamstot*", "d^evetstot*",
    // tìsuća, tìsuću, tìsuće, tìsućītī; after a number the genitive plural
    // tȉsūćā is a phrase rule of the front end. hȉljada, hȉljaditī.
    "t/isuć*", "h^iljad*",
    // milìjūn but milijúna, like the other nouns with a long last stem
    // syllable (StressRules::long_stem); milìjūntī, milìōnitī; milìjārda
    // (its length after the accent in the Serbian and Bosnian tables)
    "mil'iju:n", "milij'u:n|a|u|om|e|i|ima|sk*", "mil'io:n", "mili'o:n|a|u|om|e|i|ima|sk*",
    "mil/ijunt*", "mil/ionit*", "milij/a:rd*",
    "bil'iju:n", "bilij'u:n|a|u|om|e|i|ima", "bil'io:n", "bili'o:n|a|u|om|e|i|ima",
    // Ordinals one to ten: pȓvī, drȕgī, trȅćī, čètvr̄tī, pȇtī, šȇstī, sȇdmī,
    // ȏsmī, dèvētī, dèsētī; the cardinals (pȇt, dȅvet) keep their own exact
    // entries, so the ordinals are paradigms
    "p'rv*", "dr^ug*", "tr^eć*", "č/etvrt|i|a|o|e|u|og|oga|om|ome|oj|ih|im|ima",
    "p^e:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome", "š^e:st|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    "s^e:dm|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome", "^o:sm|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    "d/evet|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome", "d/eset|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    // dvȍje, trȍje, ȍba, ȍbje, dvòjica, tròjica, četvòrica, petòrica
    "dv^oje", "tr^oje", "^oba", "^obje", "dv/ojic*", "tr/ojic*",
    "četv/oric*", "pet/oric*",
    "c^ije:l*", "c^e:l*",

    // ---- Very frequent words: tone and length ----
    "d^a:n", "d^obar", "d/obro", "d/obra", "hv/a:la", "m^oli:m",
    "n^o:ć", "j^utro", "v^eče:r", "zdr^avo", "b^o:g", "d^a", "n^e",
    "v/oda", "v/ode", "ž/ena", "ž/ene", "j/ezik*", "k^uć*", "gl/a:v*",
    "r/u:k*", "n/og*", "s/estr*", "z/emlj*", "gr^a:d", "s^i:n",
    "m^a:jk*", "/otac", "br^at", "lj^u:di", "d/ije:te", "sv^ije:t",
    "r^ije:č", "vr/ije:me", "l/ije:p*", "ml/ije:k*", "r/ije:k*",
    "b/ije:l*", "mj^esto", "p/osao", "r/a:di*", "r^a:d",
    "zn^a:m", "zn^a:š", "zn^a:", "zn^a:mo", "zn^a:te",
    "^ima:m", "^ima:š", "^ima:",
    "s/ada", "s^ad", "t/ada", "k/ada", "/o:vdje", "/o:vde",
    "t/a:mo", "/ovamo", "d/anas", "s^utra", "j/uče:r", "j/uče:",

    // ---- Words with non-initial stress ----
    "doviđ'e:nja", "dobrod'oš*", "izv'ol*", "izv'i:ni*", "opr'osti*",
    "zahv'a:lj*", "gosp'odin*", "gosp'odo", "međ'utim", "več'eras",
    "ov'ako", "on'ako", "tol'iko", "ukol'iko", "odj'ednom",
    // ȉnāče against the rule for -ač (ináče); uòstālom, ionàkō
    "^inače", "u'ostalom", "ion'ako",
    "otpr/i:like", "zan'imljiv*", "izgl'e:da*", "post'oj*", "p/o:stojeć*",
    "raz'umije*", "raz'ume*", "raz'umje*", "gov'orio", "gov'orila",
    "gov'orili", "gov'oril*", "poč'e:tak", "poč'e:tk*", "završ'e:tak",
    "završ'e:tk*", "dod'a:tak", "dod'a:tk*", "pod'a:tak",
    "pod'a:tk*", "zad'a:tak", "zad'a:tk*", "ost'a:tak", "ost'a:tk*",
    "izuz'e:tak", "izuz'e:tk*", "tren'u:tak", "tren'u:tk*",
    "slob'od*", "zadov/o:ljstv*", "nem'oguć*",
    // jȅdnostavan, jȅdnostavno, jednostàvniji, jednostávnōst
    "j^ednostav*", "j^ednostavn*", "jednost'avnij*",
    "jednost'a:vno:st", "jednost'a:vnost*", "jednost'a:vnošću",
    // lègalan, ȉlegalan (the rule for -alan gives the first syllable, these
    // set the tone) and legálnōst, ilegálnōst
    "l/egal*", "l/egaln*", "leg'a:lno:st", "leg'a:lnost*", "leg'a:lnošću",
    "^ilegal*", "ileg/a:lac", "ileg/a:lc*", "il/egalaca", "^ilegaln*", "ileg'a:lno:st", "ileg'a:lnost*", "ileg'a:lnošću",
    // slobòda, but the adjective and adverb slȍbodan, slȍbodno; the name
    // Slobòdan keeps its cases (Slobòdana), the nominative goes to the
    // commoner adjective
    "sl^obodan", "sl^obodn*", "slob/odnij*", "sl^obodn|oga|ome|ima",
    // snága, snázi, snážan, snážno
    "sn/a:g*", "sn/a:zi", "sn/a:žan", "sn/a:žn*", "sn/a:žnij*",
    "intelig'ent*",

    // ---- Abstract nouns in -ina ----
    "brz'in*", "b/rzinsk*", "vis'in*", "v/isinsk*", "duž'in*", "šir'in*", "dub'in*", "dalj'in*",
    "topl'in*", "t/oplinsk*", "tiš'in*", "vruć'in*", "velič'in*", "količ'in*",
    "tež'in*", "sred'in*", "plan'in*", "pl/aninsk*", "plan/inar", "planin/a:r|a|u|om|i|e|ima", "dol'in*", "već'in*", "v/ećinsk*",
    "manj'in*", "m/anjinsk*", "cjel'in*", "cel'in*", "bliz'in*", "jač'in*",
    "glasn'oć*",

    // ---- Technology and screen reader vocabulary ----
    "sint'e:z*", "rač'unal*", "rač'una:r*", "kompj/uter*", "m/obitel*",
    "datot'e:k*", "pretraž/ivač", "pretraživ/a:č|a|u|em|i|e|ima", "kontr'o:l*", "adr'es*", "adres/a:r|a|u|om|i|e|ima", "adres/a:t|a|u|om|i|e|ima", "tastat'u:r*",
    "^internet*", "^instagram*", "/auto", "/autor*", "aut/o:bus*", "autom'obi:l*",
    "aut'omat*", "autom/a:t|a|u|om|i|e|ima", "tel/evizor*", "kil'omet*", "cent'imet*", "mil'imet*",
    "sek/und*", "min'u:t*", "minut/a:ž*", "r/a:dio", "L'aprdus*", "l'aprd*",
    // emòtikon in every case; not in the dictionaries, accented like
    // emòcija, against the rule for loans in -on (emotikóna)
    "em'otikon*",
    // ubrzánje (HJP), the participle and adverb ȕbrzan, ȕbrzano; the verb
    // ubr̀zati is in VERBS
    "ubrz'a:nj*", "^ubrzan*",
    // podèsiv, podèsivo like the other adjectives in -iv from prefixed
    // verbs (izvèdiv, dokàziv, podnòšljiv, prilagòdljiv in HJP; the word
    // itself is in no dictionary), podesívōst like održívōst
    "pod'esiv*", "nepod'esiv*", "podes'i:vost*", "podes'i:vošću",
    // mȍnoton, mȍnotono in every form (HJP); the noun monotònija and the
    // comparative monotòniji need their own stem, the shorter one would
    // take them
    "m^onoton*", "monot'onij*",
    // pàuza, sȁuna, fàuna (HJP): the long-stem rule had taken "au" for a
    // long u (paúza)
    "p/auz*", "s^aun*", "f/aun*",
    // rȍđendān, rȍđendāna (HJP, Školski rječnik, Wiktionary); the default
    // rules stressed the second syllable (rođèndan, rođendána)
    "r^ođendan*",
    // kòrisnīk, kòrisnica, kòrisnički (HJP) and kòristan, kòrisna, kòrist
    // (Školski rječnik; HJP kȍrīstan, kȍrīst); the verb kòristiti is in VERBS, and
    // "koristi" is read as the noun
    "k/orisnik*", "k/orisnic*", "k/orisniče", "k/orisničk*",
    "k/oristan", "k/orisn|a|o|i|e|u|og|om|oj|ih|im|ima|oga|ome",
    "k/orist", "k/oristi",
    // rédak, rétka, réci, rȇdākā (HJP), also spelled redka, redci; "reci"
    // stays the imperative rèci, the far commoner word
    "r/e:dak", "r/e:tk|a|u|om|e|i|o|ih|im|ima|og|oj", "r/e:dk|a|u|om|e|i",
    "r/e:tc|i|ima", "r/e:dc|i|ima", "r/e:cima", "r/eci", "r^e:daka",

    // ---- Age and time ----
    // čèstitka, čèstitke, G pl čèstitākā/čèstitkā, DL čèstitki/čèstitci
    // (Školski rječnik and Rečnik Matice srpske; HJP čȅstitka); the rule for
    // a long last stem syllable had čestítka
    "č/estitk*", "č/estitaka", "č/estitci",
    // gòdišnjāk, gòdišnjāka (HJP, Školski rječnik, Rečnik Matice srpske);
    // its compounds (petogòdišnjāk) and the other compounds of -godišnji,
    // -mjesečni, -dnevni, -tjedni and -ljetan are a rule
    // (StressRules::time_compound)
    "g/odišnjak*", "g/odišnjac|i|ima", "g/odišnjače",

    // ---- Places ----
    "Z'a:greb*", "Be'ograd*", "S/arajev*", "Eur'o:p*",
    "Evr'o:p*", "Am'erik*", "H'rva:tsk*", "H'rva:t*",
    "S'rbij*", "s^rpsk*", "B^osn*", "b/osansk*", "H/ercegovin*",
    "'Austrij*", "Austr'a:lij*", "C'rn*",
    // The adjectives of the counties and regions (Zagrebačka, Primorsko-
    // goranska, Ličko-senjska, Šibensko-kninska, Splitsko-dalmatinska,
    // Dubrovačko-neretvanska, Međimurska, Koprivničko-križevačka,
    // Karlovačka županija), HJP: zágrebačkī, kȃrlovačkī, kòprīvničkī,
    // kríževačkī, prímorskī, lȋčkī, knȋnskī, dalmàtīnskī, nerétvanskī,
    // međìmurskī
    "z/a:grebačk*", "k^a:rlovačk*", "k/oprivničk*", "kr/i:ževačk*", "pr/i:morsk*",
    "l^i:čk*", "kn^i:nsk*", "dalm/atinsk*", "ner/e:tvansk*", "međ/imursk*",
    // àustrījskī, aùstrālījskī (HJP): the rule for -ijski would take the
    // forms the stems above do not reach (austrijskog)
    "/austrijsk*", "a/ustralijsk*",

    // ---- Days ----
    "pon'edjelj*", "pon'edelj*", "/utor*", "sr/ije:d*", "sr/e:d*",
    "četv/r:tak", "četv/r:tk*", "p/e:tak", "p/e:tk*", "s/ubot*", "n^edjelj*", "n^edelj*",

    // ---- Exceptions to the -ina rule (see StressRules::strong) ----
    "g^odin*", "^istin*", "c^arin*", "l/avin*", "st^otin*", "lj^etin*",
    "p/okrajin*", "/otadžbin*", "p/ostojbin*", "des/etin*",
    "sv^injetin*", "g/ovedin*", "p/iletin*", "j/anjetin*", "j/agnjetin*",
    "t/eletin*", "j/unetin*", "p^aučin*", "K^utin*", "Kr^apin*",
    "j/edina", "j/edine", "j/edini", "j/edinu", "j/edino", "j/edinom",
    "j/edinog", "j/edinoj", "j/edinih", "j/edinim", "j/edinoga",
    // loans with a long i
    "maš'i:n*", "kab'i:n|a|e|i|u|om|ama", "vitr'i:n*", "medic'i:n*", "vakc'i:n*",
    "b/enzin", "benz/i:n|a|u|om|i|e|ima", "b/enzinsk*", "discipl/in*", "d'isciplinsk*", "rut/in*", "r/utinsk*", "kuž'i:n*", "terr'i:n*",

    // ---- Nouns in -ica with non-initial stress ----
    "učit'eljic*", "jed'inic*", "tipk'o:vnic*", "uči/o:nic*", "radi'onic*",
    "lub'enic*", "gol'ubic*", "kob'asic*", "prodava'onic*", "spava/o:nic*",
    "čita/o:nic*", "bolnič'a:rk*",

    // ---- Frequent words the rules get wrong ----
    "ob'i:telj*", "kal/endar", "kalend/a:r|a|u|om|i|e|ima", "kal/endarsk*", "svej'edno", "bic'ikl*", "g^ospođic*",
    "tak'o:đer", "stan'o:vni*", "stan'o:vnik*", "sve/učilišn*",
    "^izuzetn*", "pojed'in*", "pojed'inac", "pojed'inc*", "ist'ovremen*",
    "vjer'ojatn*", "vjeroj/a:tnost|i|ima", "vjeroj/a:tnošću", "ver'ovatn*", "nar'avn*",
    "objašnj'e:nj*", "/obrazovanj*", "/obrazovn*", "/obrazov*", "/obrazuj*", "infor'ma:cij*",

    // ---- Nouns in -tak: the plural loses the t (podátak, podáci), the
    // genitive plural moves the accent to the front (pòdātākā; Zvonko
    // without the lengths after the accent, as gùbitaka below; the
    // lengths are in the Serbian and Bosnian tables) ----
    "pod'a:|ci|cima|tci|tcima|tče", "p/odataka",
    "dod'a:|ci|cima|tci|tcima|tče", "d/odataka",
    "zad'a:|ci|cima|tci|tcima|tče", "z/adataka",
    "ost'a:|ci|cima|tci|tcima|tče", "/ostataka",
    "poč'e:|ci|cima|tci|tcima|tče", "p/očetaka",
    "završ'e:|ci|cima|tci|tcima|tče", "zav'ršetaka",
    "izuz'e:|ci|cima|tci|tcima|tče", "iz'uzetaka",
    "tren'u:|ci|cima|tci|tcima|tče", "tr/enutaka",
    // The adjectives and adverbs keep the first syllable (dȍdatno, trȅnutno).
    "d^odatan", "d^odatn*", "d^odatno*", "d^odatni*",
    "tr^enutan", "tr^enutn*", "tr^enutno*", "tr^enutni*",
    // nȅpregledan is an adjective of its own (vast; unreviewed), with the
    // first syllable in every form, unlike the negated participles
    // (nepròčitan, neprèslušan, nedòvršen; see StressRules::form_of);
    // the comparative is nepreglèdniji
    "n^epregledan*", "n^epregledn*", "nepregl'ednij*",
    // nȅpoznat the same (pòznat, but the negated adjective moves to ne-)
    "n^epoznat*",

    // ---- obavijest / obavest and the verbs beside it ----
    // Noun: ȍbavijēst in every case. "obavijesti" is also the verb's
    // imperative, aorist and third person; the noun has priority.
    "^obavijest*", "^obaviješću", "^obave:st*", "^obave:šću",
    // obavijéstiti: infinitive, future, imperative, aorist, participle
    "obav'ijest|iti|it|ite|io|ila|ilo|ili|ile|ih|ismo|iste|iše|ivši",
    "obav'ijest|iću|ićeš|iće|ićemo|ićete",
    "obav'e:st|iti|it|ite|io|ila|ilo|ili|ile|ih|ismo|iste|iše|ivši",
    "obav'e:st|iću|ićeš|iće|ićemo|ićete",
    // present obàvijēstīm, passive participle obàvijēšten
    "ob'avijest|i:m|i:š|i:mo|e:", "ob'aviješten*",
    "ob'ave:st|i:m|i:š|i:mo|e:", "ob'ave:šten*",
    "obavešt'e:nj|e|a|u|em|ima",

    // ---- Irregular verbs whose commands are everywhere on a screen ----
    // započeti, preuzeti, oduzeti...: zapòčni, preùzmi; pronaći: pronáđi;
    // prevesti: prevèla. (The present of these is in the Croatian table.)
    "zap'oč|eti|ni|nimo|nite", "pre'uz|eti|et|mi|mimo|mite",
    "od'uz|eti|et|mi|mimo|mite", "pod'uz|eti|et|mi|mimo|mite",
    "za'uz|eti|mi|mimo|mite", "pron'a:đ|i|imo|ite",
    // zauzeti is the exception among them: the dictionaries' zȁuzēt (also
    // the adjective "busy"), zȁuzeo, zȁuzētōst on the prefix in every voice,
    // the verbal noun zauzéće (HJP, Školski rječnik); only the infinitive and
    // imperative keep zaùzēti, zaùzmi, and the plural adjective zȁuzēti
    // gives way to the infinitive
    "z^auzet*", "z^auz|eo|ela|elo|eli|ele", "zauz'e:ć*",
    "prev'el|a|o|i|e", "dov'el|a|o|i|e", "uv'el|a|o|i|e", "izv'el|a|o|i|e",
    "prov'el|a|o|e", "odv'el|a|o|i|e", "nav'el|a|o|i|e", "zav'el|a|o|i|e",

    // Verbs in -ovati that keep the accent on the first syllable in the
    // present, against the rule for -ujem (nàpredujem, sùdjelujem,
    // sávjetujem), and nouns that look like such a present (olúja, kravàta)
    "n/apreduj*", "n/azaduj*", "s/udjeluj*", "s/a:vjetuj*", "p/o:sjeduj*",
    "/obraduj*", "p/ovjeruj*", "d/oručkuj*", "pr/isustvuj*",
    "ol'u:j*", "krav'at*", "samo'uprav*", "/obustav|a|e|i|u|om",
    "z/aborav|a|u|om",

    // Words that look like forms of a verb from VERBS: sprȅman (ready) is not
    // the participle of spremati; náčin, náčina (HJP; long since a tester's
    // report of 2026-11-26) are not forms of načiniti and not nouns in -ina
    // either
    "spr^eman", "n/a:čin||a|u|om|i|e|ima",

    // "Too ..." adjectives that look like verbs from IJE_VERBS (prȅlijep)
    "pr^elijep*", "pr^etijesn*", "pr^elijen*", "pr^ebijel*", "pr^esvijetl*",

    // ---- Names of the voices ----
    // Zvónko and Vládo have a long rising accent (Stòjan, Mìrsad and Jòsip
    // are the default). "vlada", "vlade" stay with the noun.
    "Zv/o:nk*", "Zv/o:nkov*", "Vl/a:do", "Vl/a:din*",
    // Zvȍnimīr in every case (the length after the accent is left out, as
    // in the other entries); the rule for loans in -ir would give Zvonimíra
    "Zv^onimir*",

    // ---- Nouns in -enje of three syllables ----
    // The rule for -enje starts at four syllables, because the short ones
    // go both ways: rođénje, rješénje, kršténje, pošténje, stvorénje,
    // snižénje, but ùčenje, mìšljenje, vȉđenje, which the default gets
    // right. (rȍđendan keeps the first syllable.)
    "rođ'e:nj*", "rješ'e:nj*", "reš'e:nj*", "kršt'e:nj*", "pošt'e:nj*",
    "stvor'e:nj*", "sniž'e:nj*", "zn/a:čenj*",

    // ---- Abstract nouns in -nost with a long rising accent ----
    "mog'u:ćno:st", "mog'u:ćnost*", "mog'u:ćnošću",
    "nemog'u:ćno:st", "nemog'u:ćnost*", "nemog'u:ćnošću",
    "sig'u:rno:st", "sig'u:rnost*", "sig'u:rnošću", "sig'u:rnosn*",
    "nesig'u:rno:st", "nesig'u:rnost*", "nesig'u:rnošću",
    "priv'a:tno:st", "priv'a:tnost*", "priv'a:tnošću",

    // ---- Nouns whose accent moves in the oblique cases ----
    // sìgnal, signála; telèfon, telefóna; novčànīk, novčaníka
    "s/ignal", "sign'a:l|a|u|om|e|i|ima",
    // telèfon, telefóna (the nominative comes from the rule for -fon)
    "telef'o:n|a|u|om|e|i|ima", "gramof'o:n|a|u|om|e|i|ima", "tel'efonsk*",
    // pȍruka, prȅporuka, ȉsporuka: falling tone on the first syllable
    "p^oruk*", "p^oruci", "pr^eporuk*", "pr^eporuci", "^isporuk*", "^isporuci",
    // mȉkrofon, sȁksofon, mȅgafon keep the first syllable in every case
    "m^ikrofon*", "s^aksofon*", "m^egafon*",
    "novč'ani:k", "novčan'i:|ka|ku|kom|ke|ci|cima", "n^ovčani:če",

    // ---- pòzadina against the -ina rule, kòntrolnī against kontróla ----
    "p/ozadin*", "p/ozadinsk*",
    "k/ontroln*", "k/ontrolno*", "k/ontrolni*",

    // ---- First names with non-initial stress ----
    "Aleks'a:ndar", "Aleks'a:ndr*", "Katar'i:n*", "Krist'i:n*", "Valent'i:n*",
    "Nikol'i:n*", "Karol'i:n*", "Paul'i:n*", "Jasm'i:n*", "Em'i:n*", "Am'i:n*",
    "Sab'i:n*", "Alb'i:n*", "Reg'i:n*", "Georg'i:n*", "Ir'e:n*", "Hel'e:n*",
    "mart'i:na", "mart'i:ne", "mart'i:ni", "mart'i:nu", "mart'i:nom",
    "mar'i:na", "mar'i:ne", "mar'i:ni", "mar'i:nu", "mar'i:nom",
    "marij/ana", "marij/ane", "marij/ani", "marij/anu", "marij/anom",
    "kristij'a:na", "kristij'a:ne", "kristij'a:ni", "kristij'a:nu", "kristij'a:nom",
    // Nàtaša like Mìrjana (the rule for -aš would give Natáša)
    "N/ataš*", "N/atašin*",
    "Daj'a:n*", "T/ijan*", "Dij'an*", "Mih'ovil*", "Muh'amed*", "Hus'ein*",
    "Ibr'a:him*", "Sul'ejman*", "Slob'odan*", "S/iniš*", "Mih'ael*",
    "elv'i:ra", "elv'i:re", "elv'i:ri", "elv'i:ru", "elv'i:rom",
    "Ant'o:nio", "Ant'o:nij*", "Ant'o:nia", "Ant'o:nie", "Ant'o:niu",
    "Ren'a:t*", "S^a:ndr*", "Natal'ij*", "Vikt'o:rij*", "D/anijel*", "D/aniel*",

    // ---- Surnames: exceptions to the -ović/-ević rule ----
    "'ivanović*", "j'osipović*", "m'aksimović*", "dr'agović*", "v'idović*",
    // Listener corrections: Ìsaković stresses the initial short i (a is
    // unstressed and short); Spàsojević stresses Spa, with short unstressed
    // o. Override the generic
    // surname rule in every language, including cases and possessives.
    "/Isaković||a|u|em|i|e|ima", "/Isakovićev*",
    "Sp/asojević||a|u|em|i|e|ima", "Sp/asojevićev*",
    // HJP onomastics under knez: Knȇzović and Knéžević, both long initial e.
    // Full surname stems avoid changing the noun plurals knȅzovi / knéževi.
    "Kn^e:zović||a|u|em|i|e|ima", "Kn^e:zovićev*",
    "Kn/e:žević||a|u|em|i|e|ima", "Kn/e:ževićev*",

    // ---- More places ----
    // Varàždin, Vukòvār and Kòprīvnica are the second forms of HJP (Vȁraždīn,
    // Vȕkovār); Bjȅlovār, Virovìtica, Ȍgulīn, Ivánec, Slàvōnija and Dàlmācija
    // as HJP has them. The place-name table (`tables/places.txt`) has these
    // and some four thousand more with their case forms; the entries here
    // also serve lowercase text and the derived words their stems reach.
    // (visok* is the adjective vìsok, visòka, visòko; the town Vìsokō is in
    // the place-name table.)
    "Var'aždin*", "Kr'agujevac", "Kr'agujevc*", "Mak'edo:nij*", "At'e:n*",
    "Kopenh'a:gen*", "Vuk'ova:r*", "Bj^elovar*", "Virov/itic*", "Crikv'enic*",
    "^Ogulin*", "Iv/a:nec", "Iv/a:nc*", "S'ubotic*", "P'odgoric*", "K'oprivnic*",
    "Prij'e:dor*", "Vis'ok*", "Sl/avonij*", "D/almacij*", "Mad'ri:d*",
    "Berl'i:n*", "Par'i:z*", "Lond'o:n*", "Ljublj'an*", "Beogr'a:đan*",
    "Zagrepč'an*", "Spl'ićan*", "Riječ'an*", "Sarajl'ij*",

    // ---- Food, places in town, everyday loans ----
    "rest'ora:n*", "'aerodrom*", "apot'e:k*", "apot/ekar", "apotek/a:r|a|u|om|i|e|ima", "lj/ekarn*", "trg'ovin*", "t/rgovinsk*",
    "kupa/o:nic*", "bibliot'e:k*", "bibliot/ekar", "bibliotek/a:r|a|u|om|i|e|ima", "ban'a:n*", "čokol'a:d*", "č^okoladn*", "sal'a:t*",
    "parad/ajz*", "fak/ultet", "fakult/e:t|a|u|om|i|e|ima", "fak/ultetsk*", "sve/učilišt*", "ćev'a:p*",

    // ---- Words shaped like the loans with a long last stem syllable
    // (StressRules::long_stem) that keep their native accent ----
    // zákon, nágrada; spȍmenīk, zàmjenīk, ùdžbenīk, zlòčin next to zločínac;
    // vòjnīk but vojníka; mȅnadžer, hȁmburger
    "z/a:kon*", "n^agrad|a|e|i|u|o|om|ama", "n^agradn*", "sp^omenik*", "z/amjenik*", "'udžbenik*",
    "zl/očin*", "zl/očinc*", "zl/očinac", "v/ojnik", "v/ojniče",
    "vojn'i:|ka|ku|kom|ci|cima|ke", "m^enadžer*", "h^amburger*",
    "čvrst'in*", "četv/rtin*", "pol'ovic*", "činj'enic*", "b'aterij*",
    "b'aterijsk*",
    "ogl/edal*", "četvrt'i:nk*", "Dalmat'i:nk*", "b/ogat*", "bog/ataš", "bogat/a:š|a|u|em|i|e|ima", "pr^evar*", "s/udar*",
    "dom'aćin*", "dom'aćic*", "B/alkan", "Balk'a:n|a|u|om|e|i|ima", "b/alkansk*",
    // Three-syllable nouns in -ina (the rule needs four syllables, see
    // StressRules::strong): abstract nouns and loans with a long i
    "ravn'in*", "niz'in*", "n/izinsk*", "treć'in*", "osm'in*", "pet'in*", "šest'in*",
    "sedm'in*", "dev/etin*", "čist'in*", "l/edin*", "vrl'in*", "tuđ'in*",
    "crn'in*", "bjel'in*", "bel'in*", "modr'in*", "vedr'in*", "p/učin*",
    "turb'i:n*", "t/urbinsk*", "doktr'i:n*", "kant'i:n*", "d/elfin", "delf/i:n|a|u|om|i|e|ima", "d/upin", "dup/i:n|a|u|om|i|e|ima", "p/ingvin", "pingv/i:n|a|u|om|i|e|ima",
    "term'i:n|a|u|om|e|i|ima",
    // ùmire (umrijeti), not umíre (umiriti) and not papíre
    "'umir|e|em|eš|emo|ete|u|ući", "'izumir|e|em|eš|emo|ete|u|ući",
    // zȅmlja against zemljáka, bolèsnīk, bolesníka
    "z/emljak", "zemlj'a:|ka|ku|kom|ci|cima|ke|če|kov*", "bol'esnik", "bol'esniče",
    "bolesn'i:|ka|ku|kom|ci|cima|ke", "bol'esnic*",
    // Verbs in -ovati that keep the first syllable against the rule for
    // -ovati (vjȅrovati, vȅrovati, rȁdovati se, mìlovati, ljȅtovati), with
    // their present (vjȅrujēm, ljȅtujēm), verbal noun (vjȅrovānje, rȁdovānje,
    // ljȅtovānje) and the fused future forms the stems do not reach
    "vj^erov*", "v^erov*", "r^adov*", "m/ilov*", "lj^etov*", "l^etov*",
    "vj^eruj*", "v^eruj*", "lj^etuj*", "l^etuj*",
    "vj^erovanj*", "v^erovanj*", "r^adovanj*", "lj^etovanj*", "l^etovanj*",
    "vj^erov|aćeš|aćemo|aćete|avši", "v^erov|aćeš|aćemo|aćete|avši",
    "r^adov|aćeš|aćemo|aćete|avši", "m/ilov|aćeš|aćemo|aćete|avši",
    "lj^etov|aćeš|aćemo|aćete|avši", "l^etov|aćeš|aćemo|aćete|avši",

    // ---- Words checked in October 2026 against Školski rječnik
    // hrvatskoga jezika, Hrvatski mrežni rječnik, HJP and Wiktionary, with
    // their whole paradigms (the lengths after the accent are in the
    // Serbian and Bosnian tables) ----
    // The personal pronouns: jȃ, tȋ, ȏn, mȋ, vȋ, òni, òna, òno, òne and
    // their long forms; the clitics (me, ti, ga, nas, ...) stay unstressed
    "j^a:", "t^i:", "^o:n", "m^i:", "v^i:", "/oni", "/ona", "/ono", "/one",
    "mn^o:m", "nj^i:m", "nj^e:", "nj^o:j", "nj^u:", "n^a:s", "v^a:s",
    "nj^i:h", "nj^ima", "m^ene", "m^eni", "t^ebe", "t^ebi", "t^obom",
    "nj^ega", "nj^emu", "n^ama", "v^ama",
    // zȁjednički; vȋd, vȋda, u vídu, vȉdovi; iskústvo, ìskūstāvā; àlāt,
    // aláta; mòdel, modèla; progràmērskī; èkrān, ekrána; záslon; znánje;
    // modèrātor, modèrātorica; surádnja (Školski rječnik; HJP suràdnja),
    // saràdnja; sùdjelovati, ùčestvovati (the present sùdjelujēm,
    // ùčestvujēm with the verbs in -ovati below)
    "z^ajedničk*", "v^i:d", "v^i:da", "v^i:dom", "v/i:du", "v^idov|i|a|e|ima",
    "isk'u:stv*", "/iskustava", "/alat", "al'a:t|a|u|om|i|e|ima",
    "m/odel", "mod/el|a|u|om|i|e|ima", "progr/amersk*", "/ekran",
    "ekr'a:n|a|u|om|i|e|ima", "z/a:slon*", "zn/a:nj*", "mod/erator*",
    "mod/eratoric*", "mod/eratork*", "sur'a:dnj*", "sar/adnj*", "s/udjelov*",
    "s/udjelovanj*", "s/udelov*", "s/udeluj*", "s/udelovanj*", "/učestvov*",
    "/učestvuj*", "/učestvovanj*",
    // razvíjajū against the other persons (ràzvījām); razvìjen from
    // ràzviti; pòtaći, pòtakao, pòdstaći
    // pòtpun(o), potpùnijī; mȁslina, mȁslinov (Školski rječnik; HJP and the
    // Serbian dictionary also mà-, in the Serbian and Bosnian tables);
    // oáza; rakèta; krȃlj, králja, králjevi, králjevina; ùistinu;
    // higijéna; jȃvnī, jȃvno, jàvnijī; srȅdnjī; ekípa; žèljezničār,
    // žèljeznica, žèljeznīčkī; streljáštvo; dìrektan, dìrektno, dirèktnijī;
    // drȃg, drága, drȃgo, drȁžī (nȃjdražī by the rule for naj-);
    // međunárodnī; odr̀živ, odr̀živōst;
    // kampànja (HJP and Wiktionary; also kàmpānja)
    "p/otpun*", "potp/unij*", "m^aslin*", "m^aslinov*", "o/a:z*", "rak/et*",
    "kr^a:lj", "kr/a:lj|a|u|em|om", "kr/a:ljev*", "/uistinu", "/uistini",
    "higij'e:n|a|e|i|u|o|om|ama", "j^a:vn*", "j^a:van", "j/avnij*", "sr^ednj*",
    "ek'i:p*", "ž/eljezničar*", "ž/eljeznic*", "ž/eljezničk*", "ž/elezničar*",
    "ž/eleznic*", "ž/elezničk*", "strelj'a:štv*", "d/irektan", "d/irektn*",
    "dir/ektnij*", "dr^a:g", "dr/a:ga", "dr^a:gi", "dr^a:go",
    "dr^až|i|a|e|eg|em|oj|ih|im", "međun'a:rodn*", "međun'a:rodan",
    // Superlative adverbs outside the rule for naj- (StressRules::strong):
    // nȃjposlije, nȃjposlē, nȃjprē, nȁjzad; pònājprije, pònājviše
    "n^a:jposlije", "n^a:jposle", "n^a:jpre", "n^ajzad", "p/onajprije",
    "p/onajviše",
    "od/rživ*", "održ/ivij*", "kamp/anj*",
    // The nouns in -ost and the adjectives beside them, whose stems would
    // otherwise end the entries above after three letters (jȃvnī but
    // jávnōst, javnosti; pòtpunōst; odr̀živōst) or take the noun's accent
    // (iskùstven against iskústvo); srȅdnjoškolskī like srȅdnjī
    "j/a:vnost*", "j/a:vnošću", "p/otpunost*", "p/otpunošću", "od/rživost*",
    "od/rživošću", "isk/ustven*", "sr^ednjoškolsk*",
    // protéza in every form, protètika, protètičār; zȗbnī, òčnī (zubna,
    // očna proteza)
    "prot/e:z*", "prot/etik*", "prot/etičar*", "z^u:bn*", "/očn*",
    // inspirírati with the dictionaries' shifts (inspìrīrām, inspìrīrān,
    // inspirírajū), Serbian inspìrisati, inspìrišēm, inspìrisan
    "inspir'i:raju", "inspir'i:rajući",
    "razv'i:jaju", "razv'i:jajući", "razv/ijen*", "p/otaći", "p/otakao",
    "p/otakl|a|o|i|e", "p/odstaći", "p/odstakao", "p/odstakl|a|o|i|e",
    // Names (HJP, Wiktionary): Sȃndra, Sìniša, Dànijel(a), Dàniel(a),
    // Mìhājlo, Ànita, Ȇva, Mája, Máto (from Máte; no stem, mati and matu are
    // words), Mátić, Ìvanović, Aleksándar, Teodóra (the man's name is
    // Tèodor; "Teodora" is read as hers), Crnògorac with Crnogórci,
    // Ivànščica, bȑkljača. Without a dictionary entry, from names and words
    // of the same shape: Nàida, Adrijàna like
    // Dijàna and Marijàna, Mȉlosava like Mȉroslava, Márkovina from Mȃrko like
    // králjevina, Prȗgovečkī from Prȗgovac, Vládić from Vládo,
    // Tȉhić, Rȍtić, Lȅtić, Jȕsić
    "M/ihajl*", "/Anit*", "^E:v|a|i|u|om", "M/a:j|a|e|i|u|o|om", "M/a:to",
    "M/a:tić*", "Teod/o:r|a|e|i|u|o|om", "T/eodor", "Crn/ogorac",
    "Crn/ogorc|a|u|em", "Crn/ogorče", "Crnog'o:rc|i|ima|e", "Crn/ogoraca",
    "Crn/ogork*", "crn/ogorsk*", "Iv/anščic*", "Iv/ančic*", "B^rkljač*",
    // Enída: the listener's long stressed i replaces the earlier analogy
    // Ènida; the possessive needs its own stem for forms such as Enídinima.
    "En/i:d|a|e|i|u|o|om|ama", "En/i:din*",
    "N/aid*", "Adrij/an|a|e|i|u|o|om", "M^ilosav*", "M/a:rkovin*",
    // Listener correction: gre-BLIČ-ki, retaining the short vowel.
    "Pr^u:govečk*", "Grebl/ičk*", "Vl/a:dić*", "T^ihić*", "R^otić*",
    "L^etić*", "J^usić*",

    // Foreign app names after internal.json's pronunciation replacements.
    // Collins/Oxford: initial stress in Messenger and TikTok; falling tone
    // is our Croatian adaptation, not an English lexical pitch accent.
    // WinTalker: the user's vin-TO-ker, with short rising o.
    "m^esindžer||a|u|e|om", "t^iktok||a|u|e|om",
    "vint/oker||a|u|e|om",

    // ---- The listener's third October 2026 list (prijateljstvo,
    // nevidljiv, potencijal, snalaženje, simulacijski, doživjeti,
    // poštovanje, interesantno) and the families of these words, checked
    // against HJP, Školski rječnik, Mrežnik, Wiktionary, Rečnik Matice srpske
    // and Alić's Bosnian accent handbook. The classes behind them are rules
    // (StressRules: -teljstvo, -ljiv, -laziti, -antan/-entan, -ijski);
    // the lengths after the accent are in the Serbian and Bosnian tables ----
    // prȉjatelj and nèprijatelj in every case (Bosnian prìjatelj, in its
    // table); their derivatives have the accent of -telj-: prijatèljica,
    // prijatèljskī, neprijatèljica, neprijatèljskī, and prijatèljstvo by the
    // rule for -teljstvo, except the G pl neprijàtēljstāvā (HJP, Wiktionary)
    "pr^ijatelj*", "prijat/eljic*", "prijat/eljič*", "prijat/eljsk*",
    "prijat/eljuj*",
    "n/eprijatelj*", "neprijat/eljic*", "neprijat/eljsk*", "neprij/ateljstava",
    // potencìjāl by the rule for -al, potencijála in the other cases, like
    // the other nouns in -ijal (materìjāl, materijála; serìjāl, memorìjāl,
    // tutorìjāl, ceremonìjāl); the adjective pȍtencijālan, pȍtencijālno in
    // every form, but potencijálnōst
    "potencij'a:l|a|u|om|e|i|ima", "materij'a:l|a|u|om|e|i|ima",
    "serij'a:l|a|u|om|e|i|ima", "memorij'a:l|a|u|om|e|i|ima",
    "tutorij'a:l|a|u|om|e|i|ima", "ceremonij'a:l|a|u|om|e|i|ima",
    "p^otencijal|an|na|no|ni|ne|nu|nog|nom|noj|nih|nim|noga|nome|nomu|nima",
    "potencij'a:lno:st", "potencij'a:lnost*", "potencij'a:lnošću",
    // snȃći, snȃđēm, but snáđi, snáđoh and snàšao (Školski rječnik; HJP has
    // snȁšao); snàlaziti and snàlažēnje come from the rule for -laziti,
    // snalàžljiv from the rule for -ljiv
    "sn^a:ći", "sn^a:đ|em|eš|e|emo|ete|u", "sn/a:đ|i|imo|ite|oh|osmo|oste|oše",
    "sn/aš|ao|la|lo|li|le|avši",
    // simùlātor, simùlātorskī (HJP, Rečnik Matice srpske) against the rule
    // for -ator; simulácija and simulácījskī are the rule for -ij
    "sim/ulator*", "sim/ulatorsk*",
    // dožívjeti, dožívio, dožívjela; the forms in -im, -i, -ite (dòživim, but
    // the command dožívi) are in VERBS. The participle is dòžīvljen, the noun
    // dȍživljāj. The same for preživjeti, proživjeti, nadživjeti; poživjeti,
    // oživjeti and žívjeti keep the accent in the present (Školski rječnik)
    "dož'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|jeću|jećeš|jeće|jećemo|jećete",
    "dož'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "prež'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|jeću|jećeš|jeće|jećemo|jećete",
    "prež'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "prož'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|jeću|jećeš|jeće|jećemo|jećete",
    "prož'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "nadž'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|jeću|jećeš|jeće|jećemo|jećete",
    "nadž'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "pož'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "pož'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "ž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|jesmo|jeste|ješe|jevši|io|im|iš|imo|ite|jeću|jećeš|jeće|jećemo|jećete",
    "ž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    // The participle as an adjective (prežívjelī, broj prežívjelīh): its
    // declension falls back to these stems
    "dož'i:vjel*", "dož'i:vel*", "prež'i:vjel*", "prež'i:vel*", "prož'i:vjel*",
    "prož'i:vel*", "nadž'i:vjel*", "nadž'i:vel*", "pož'i:vjel*", "pož'i:vel*",
    "ž/i:vjel*", "ž/i:vel*",
    // dòžīvljen, but the nouns preživljénje, doživljénje
    "d/oživljen*", "pr/eživljen*", "pr/oživljen*", "n/adživljen*",
    "doživlj'e:nj*", "preživlj'e:nj*", "proživlj'e:nj*", "nadživlj'e:nj*",
    "d^oživljaj*", "doživlj'a:jno:st", "doživlj'a:jnost*",
    // poštovánje, the noun (HJP, Školski rječnik, Rečnik Matice srpske),
    // nepoštovánje, samopoštovánje; the verb poštòvati, pòštujēm by the
    // rules for -ovati and -ujem; its participle pȍštovān, pȍštovānī;
    // poštòvatelj, poštòvalac
    "poštov'a:nj*", "nepoštov'a:nj*", "samopoštov'a:nj*", "p^oštovan*",
    "pošt/ovatelj*", "poštovat/eljic*", "pošt/ovalac", "pošt/ovalaca",
    "pošt/ovaoc*", "p/oštuj", "pošt/ova",
    // ȉnteres and ȉnterēsnī in every form (an exact paradigm: a stem would
    // take interesira); interesàntan is the rule for -antan, interesírati
    // the rule for -irati. The Serbian and Bosnian ȉnteresovati,
    // ȉnteresujēm, zàinteresovati, zàinteresujēm, nezàinteresovān (Rečnik
    // Matice srpske) against the rules for -ovati and -ujem
    "^interes||a|u|e|om|i|ima|ni|na|no|ne|nu|nog|nom|noj|nih|nim|nima|noga|nome|nomu",
    "^interesov*", "interesov/a:nj|e|a|u|em|ima", "^interesuj*", "^interesujući",
    // The adjectives of nouns in -ant, -ent keep the noun's accent against
    // the rule for -antan (fòrmant, fòrmantnī; pàtentnī, gàrantnī,
    // dijàmantan, cèmentnī, sègmentan, pìgmentnī, tàngentnī, prézentnī in
    // HJP and Školski rječnik), and so does mòmēntan
    "f/ormant*", "f/ormantn*", "p/atentn*", "g/arantn*", "dij/amant*",
    "dij/amantn*", "c/ementn*", "s/egmentan", "s/egmentn*", "p/igmentn*",
    "t/angentn*", "m/omentan", "m/omentn*", "pr/e:zentn*",
    "z/ainteresov*", "z/ainteresovan*", "z/ainteresovanost*", "z/ainteresuj*",
    "z/ainteresujući", "nez/ainteresovan*", "nez/ainteresovanost*",
    "^interesov|aćeš|aćemo|aćete|avši", "z/ainteresov|aćeš|aćemo|aćete|avši",

    // ---- The fourth October 2026 list (HJP, Školski rječnik, Wiktionary,
    // Rečnik Matice srpske; all agree) ----
    // Ègipat, Ègipta in every case against the rule for -at; ègipatskī,
    // Ègipćanin, Ègipćani, Ègipćānka
    "/egip*", "/egipatsk*", "/egipćan*", "/egipćank*",
    // proizvòdnja in every case; the noun proizvod is with the test results of
    // 27 December 2026 below (an exact paradigm: a stem would take proizvòditi,
    // proizvòdio). The adjective stays on the first syllable as in HJP
    // (prȍizvodnī). The verbs are in VERBS, except proìzvesti, proìzveo and the
    // verbal noun proìzvođēnje
    "proizv'odnj*", "pro'izvodeći",
    "pro'izve|sti|st|o|la|lo|li|le|vši|šću|šćeš|šće|šćemo|šćete", "pro'izvođenj*",
    // vòdīč, but vodíča, vodíči in the other cases; poluvòdīč the same
    "v/odič", "vod'i:č|a|u|em|i|e|ima", "poluv'odič", "poluvod'i:č|a|u|em|i|e|ima",
    // nȁpomena in every case. nȁpomene, nȁpomenu and nȁpomeni are also
    // spelled like forms of napoménuti (VERBS): the noun has them, except
    // the imperative at the head of a clause (Napoméni mu ...)
    "n^apomen|a|e|i|u|o|om|ama",

    // ---- The fifth October 2026 list (Školski rječnik, HJP, Hrvatski
    // mrežni rječnik, Wiktionary, Rečnik Matice srpske; all agree). The
    // verbs' other forms are in VERBS ----
    // ȍdabīr in every case (an exact paradigm: a stem would take
    // odàbirati); "odabire" and "odabiru" are also forms of odàbirati, the
    // noun has them. odàbrati, odàberēm, odabèri (VERBS), but ȍdabrao,
    // ȍdabrān on the first syllable and the aorist odàbrah
    "^odabir||a|u|om|i|e|ima",
    "^odabra|o|la|lo|li|le", "^odabran||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "od/abr|a|ah|asmo|aste|aše|avši",
    // asìstent, asìstenta in every case, the genitive plural asìstenātā
    // against the rule for -at; asìstentica (HJP also asistȅnt, asistȅntica)
    "as/istenata", "as/istentic|a|e|i|u|o|om|ama",
    // ȕčenīk, ȕčenīka, ȕčenīci: the nouns in -nik of three syllables keep
    // the first syllable (StressRules::long_stem), these set its falling
    // tone; ȕčenica, ȕčeničkī
    "^učeni|k|ka|ku|kom|ke|ci|cima|če", "^učenic|a|e|u|om|ama", "^učeničk*",
    // ...but ugljènīk, ugljeníka (Rečnik Matice srpske) moves like the
    // longer ones
    "uglj/enik", "ugljen'i:|ka|ku|kom|ke|ci|cima",
    // ȉzglēd, ȉzglēda in every case. "izgleda" is also the third person of
    // izglédati (ìzglēdā): the noun has it. The other persons and the
    // imperative are ìzglēdām, ìzglēdāj; the rest of the verb keeps
    // izgléd- (above)
    "^izgled||a|u|om|i|e|ima", "/izgled|am|aš|amo|ate|aj|ajmo|ajte",
    "izgl'e:dajući",
    // žìvot, but živòta, živòte in the other cases; žìvotnī; živòtinja
    "ž/ivot", "živ/ot|a|u|om|i|e|ima", "ž^ivotan", "ž^ivotn*", "živ/otnij*",
    "ž^ivotn|oga|ome|omu|ima", "živ/otinj*", "živ/otinjama", "živ/otinjsk*",
    // spávati, némati (VERBS), but the present and the imperative spȃvām,
    // spȃvā, spȃvāj, nȇmām, nȇmā, nȇmāj have the falling accent
    "sp^a:v|am|aš|a|amo|ate|aj|ajmo|ajte", "n^e:m|am|aš|a|amo|ate|aj|ajmo|ajte",
    // líce in every case
    "l/i:c|e|a|u|em|ima",
    // krèdīt, but kredíta in the other cases; krèdītnī
    "kr/edit", "kred'i:t|a|u|om|i|e|ima", "kr/editn*",
    // stȃvka, stȃvci, stȁvākā
    "st^a:vk|a|e|i|u|o|om|ama", "st^a:vci", "st^avaka",
    // krétati, kréći, krénuti, kréni (VERBS), but the present krȇćēm,
    // krȇćēte, krȇnēm, krȇnē
    "kr^e:ć|em|eš|e|emo|ete|u", "kr^e:n|em|eš|e|emo|ete|u",
    // dokumentárac, dokumentárca, dokumèntārācā (dȍkumentārnī keeps the
    // first syllable)
    "dokument'a:r|ac|ca|cu|cem|ci|ce|cima", "dokum/entaraca",
    // vlȃst, vlȃsti, vlȃšću, vlástima; the locative vlásti after a
    // preposition is a rule of the front end
    "vl^a:st||i", "vl^a:šću", "vl/a:stima",
    // nòvac, nóvca, nóvcem; nȏvci, nȍvācā
    "n/ovac", "n/o:vc|a|u|em", "n^o:vc|i|e|ima", "n^ovaca",
    // sústav, sústāvan, sústavno, but sustàvnijī
    "s/u:stav*", "s/u:stavn*", "sust/avnij*",
    // rádnja in every case
    "r/a:dnj|a|e|i|u|o|om|ama",
    // dȃr, dȃra, dȁrovi, dȁrōvā; the locative dáru after a preposition is a
    // rule of the front end
    "d^a:r||a|u|om|em|e", "d^arov|i|a|e|ima",
    // vážiti, vážio (VERBS), but the present vȃžīm, vȃžī, vȃžē; vážēćī
    "v^a:ž|im|iš|i|imo|ite|e", "v/a:žeć*",

    // ---- The sixth October 2026 list (Školski rječnik, HJP, Hrvatski
    // mrežni rječnik, Wiktionary, Rečnik Matice srpske, Alić's Bosnian
    // handbook). karijéra, premìjer, premijéra and the other loans in -ijer
    // are a rule (is_ije_diphthong, StressRules::long_rhyme), except
    // prȅmijērnī, hotelìjērskī, hijèrātskī, hijeròglīf, arhijèrej; zanímati, odmòriti and obèležiti are in
    // VERBS. The comparatives keep the accent of the rule for -ij against
    // the stems below (jedinstvènijī, zaobilàznijī, kompromìsnijī) ----
    "pr^emijern*", "hotel/ijersk*", "hotel/ijerstv*", "hij/eratsk*",
    "hijer/oglif*", "arhij/erej*",
    "jedinstv/enij*", "zaobil/aznij*", "nezaobil/aznij*", "komprom/isnij*",
    "beskomprom/isnij*", "neukrot/ivij*",
    // ùmjetnīk, ùmjetnica, ùmjetnōst, ùmjetničkī, ùmetnīk, ùmetnōst in every
    // form (not ùmjetan, umjetnína, which these stems do not reach)
    "/umjetnik*", "/umjetnic*", "/umjetniče", "/umjetničk*", "/umjetnost*",
    "/umjetnošću", "/umetnik*", "/umetnic*", "/umetniče", "/umetničk*",
    "/umetnost*", "/umetnošću",
    // àlbūm, but albúma in the other cases
    "/album", "alb'u:m|a|u|om|e|i|ima",
    // jedìnstven, jedìnstvenōst, but jedínstvo (HJP)
    "jed/instven*", "jed/instvenost*", "jed/i:nstv|o|a|u|om|ima",
    // kompròmis, kompròmisan (HJP, Rečnik Matice srpske, Wiktionary;
    // Školski rječnik kȍmpromis) and bèskompromisan (Školski rječnik,
    // Wiktionary; HJP and Rečnik Matice srpske bȅ-, in the Serbian and
    // Bosnian tables)
    "kompr/omis*", "kompr/omisn*", "b/eskompromis*", "b/eskompromisn*",
    // plȃćenīk, plȃćenica, plȃćeničkī in every form, also as written with č
    "pl^a:ćenik*", "pl^a:ćenic*", "pl^a:ćeniče", "pl^a:ćeničk*",
    "pl^a:čenik*", "pl^a:čenic*", "pl^a:čeniče",
    // pȍvijēst, pȍvijesnī: the falling accent keeps the long ije after it
    // unstressed
    "p^ovijest*", "p^oviješću", "p^ovijesn*",
    // ostávština (HJP, Rečnik Matice srpske; Školski rječnik òstāvština)
    "ost'a:vštin*",
    // odijélo, odélo in every case, and "odjelo" as some write it (not
    // odjela, odjelu: the cases of òdjel)
    "odij'e:l|o|a|u|om|ima", "od'e:l|o|a|u|om|ima", "odj'e:lo",
    // gubítak, gubíci, gùbītākā (HJP, Školski rječnik, Rečnik Matice
    // srpske), and the nouns in -itak, -utak of the same pattern in HJP:
    // dobítak, užítak, primítak, odbítak, razvítak, boljítak, zgodítak,
    // probítak, imútak, osnútak, privítak (the other cases are the rule for
    // -itk-)
    "gub'i:|tak|ci|cima|tci|tcima", "g/ubitaka",
    "dob'i:|tak|ci|cima|tci|tcima", "d/obitaka",
    "už'i:|tak|ci|cima|tci|tcima", "/užitaka",
    "prim'i:|tak|ci|cima|tci|tcima", "pr/imitaka",
    "odb'i:|tak|ci|cima|tci|tcima", "/odbitaka",
    "razv'i:|tak|ci|cima|tci|tcima", "r/azvitaka",
    "bolj'i:|tak|ci|cima|tci|tcima", "b/oljitaka",
    "zgod'i:|tak|ci|cima|tci|tcima", "zg/oditaka",
    "prob'i:|tak|ci|cima|tci|tcima", "pr/obitaka",
    "im'u:|tak|ci|cima|tci|tcima", "/imutaka",
    "osn'u:|tak|ci|cima|tci|tcima", "/osnutaka",
    // privítak, privíci, prìvītākā (HJP, Školski rječnik, Wiktionary); prìvijen
    "priv'i:|tak|ci|cima|tci|tcima", "pr/ivitaka", "pr/ivijen*",
    // debìtant, debìtantica, debìtantskī in every form, against the rules
    // for -ant
    "deb/itant*", "deb/itantic*", "deb/itantsk*", "deb/itantkinj*",
    // neukròtiv in every form
    "neukr/otiv*", "neukr/otivost*",
    // ljúbav, ljúbāvnī, ljúbāvnīk in every form
    "lj/u:bav*", "lj/u:bavn*", "lj/u:bavnik*", "lj/u:bavnic*",
    // dèbīl, but debíla in the other cases
    "d/ebil", "deb'i:l|a|u|om|e|i|ima",
    // izdánje in every case
    "izd'a:nj*",
    // nezaobìlazan, zaobìlazan in every form (Rečnik Matice srpske
    // nȅzaobilāzan, in the Serbian and Bosnian tables)
    "nezaob/ilaz*", "nezaob/ilazn*", "zaob/ilazan", "zaob/ilazn*", "zaob/ilaznic*",
    // boja: at the end, the Croatian tester's bója (I-58)
    // tȇško, tȇškī, but téžak, téška (HJP, Rečnik Matice srpske,
    // Wiktionary; Školski rječnik tȇžak); tȅžē, tȅžī. Not a stem: tèškoća
    "t^e:šk|o|i|og|oga|om|ome|omu|oj|ih|im|ima", "t/e:šk|a|e|u", "t/e:žak",
    "t^ež|e|i|a|u|eg|em|oj|ih|im|ega|emu|ima",
    // òdmor in every case; "odmori" is the imperative of odmòriti (VERBS)
    // only at the head of a clause
    "/odmor||a|u|om|i|e|ima",
    // bȏl, bȏla, bȏli, bȍlovi, bólima (Školski rječnik); the locatives bólu,
    // bóli after a preposition are a rule of the front end. "boli" is also
    // bòlī (it hurts): the noun has it. "bolju" is left to the comparative
    "b^o:l||a|i|om|u", "b/o:lima", "b^olov|i|a|e|ima",
    // bȏlan, bȏlno, bȏlnī, but bólna and bòlnijī (not a stem: bólnica)
    "b^o:lan", "b^o:ln|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b/o:lna",
    "b/olnij*",
    // neprikosnòven in every form, also as it is often misspelled
    "neprikosn/oven*", "neprekosn/oven*",
    // kr̀hotina (HJP, Wiktionary; Školski rječnik kȑhotina), against the
    // rule for -ina
    "k/rhotin*",
    // túga, túzi, tȗgo; túžan, túžna, but tȗžno, tȗžnī and tùžnijī
    "t/u:g|a|e|u|om|ama", "t/u:zi", "t^u:go",
    "t/u:žan", "t/u:žna", "t^u:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t/užnij*",
    // dùga, the adjective (duga noć, dugog: dùga), far commoner than the
    // rainbow dúga and the debt's genitive dȗga
    "d/uga",
    // vážan, vážna, vážnōst, but vȃžno, vȃžnī and vàžnijī
    "v/a:žan", "v/a:žna", "v^a:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "v/ažnij*", "v/a:žnost*", "v/a:žnošću",
    // làžnijī, lȁžnōst; lȃž, lȁži, làžima (lažan, lažna, lažno: at the end,
    // the Croatian tester's, I-58)
    "l/ažnij*", "l^ažnost*", "l^ažnošću", "l^a:ž", "l^až|i|ju", "l/ažima",
    // rúža in every case; not a stem: rȗžan, rȗžno
    "r/u:ž|a|e|i|u|om|ama",

    // ---- The seventh October 2026 list (HJP, Školski rječnik) ----
    // nȉkad, nȉkada, ȉkad, ȉkada, nȅkad, nȅkada, kȁtkad, against the rule
    // for loans in -ad (nikáda); òtkad, dòkad, dòsad, pònekad, kadìkad with
    // their forms in -a, svȁgda ("dosada" is also the noun dȍsada, left
    // as it was). The verbal nouns in -ánje (poboljšánje) are a rule
    // (StressRules::form_of), reproducírati is in VERBS
    "n^ikad", "n^ikada", "^ikad", "^ikada", "n^ekad", "n^ekada", "k^atkad",
    "k^atkada", "/otkad", "/otkada", "d/okad", "d/okada", "d/osad",
    "p/onekad", "p/onekada", "kad/ikad", "kad/ikada", "sv^agda",
    // rȅproduktīvan, rȅproduktīvnī
    "r^eproduktivan", "r^eproduktivn*",

    // ---- The eighth October 2026 list (HJP, Školski rječnik, Wiktionary,
    // Rečnik Matice srpske) ----
    // kȃrta, kȃrte in every case, G pl kȁrātā (the rule for loans in -at
    // had karáta); kàrtica. Not stems: kàrtōn, kàrtel
    "k^a:rt|a|e|i|u|o|om|ama", "k^arata", "k/artic|a|e|i|u|o|om|ama",
    // zdrȃvlje in every case; zdràvstvo, zdràvstvenī
    "zdr^a:vlj|e|a|u|em", "zdr/avstv|o|a|u|om", "zdr/avstven*",

    // ---- The ninth October 2026 list (HJP, Školski rječnik, Wiktionary,
    // Rečnik Matice srpske) ----
    // rázličit, rázličitōst in every form, but različìtijī
    "r/a:zličit*", "r/a:zličitost*", "r/a:zličitošću", "različ/itij*",
    // strána, stránē, stránama, G pl stránā; A strȃnu, N pl strȃne, D
    // strȃni (L stráni after a preposition is a rule of the front end).
    // "strane" is the genitive (s druge strane, od strane, dvije strane),
    // not the plural strȃne; "strani", "stranu", "strano", "stranom" are
    // also the adjective strȃn (strani jezik), which has the falling accent
    "str/a:n|a|e|ama", "str^a:n||i|u|o|om|og|oga|ome|omu|oj|ih|im|ima",
    // dokùment, dokùmenti (unchanged), G pl dokùmenātā
    "dok/umenata",
    // vijȇst, vijȇsti, vijȇšću, but vijéstima, G pl vijéstī (spelled as
    // the far commoner vijȇsti) and L sg vijésti after o, po, pri (a rule
    // of the front end); ekavian vȇst, vȇsti, véstima
    "v^ije:st||i", "v^ije:šću", "v/ije:stima", "v^e:st||i", "v^e:šću",
    "v/e:stima",
    // rázmak, rázmaci, G pl rázmākā; rázmaknica (HJP, Školski rječnik).
    // Exact forms: a stem would take razmàkne, razmàkni of razmàknuti (VERBS)
    "r/a:zmak||a|u|om|e", "r/a:zmac|i|ima", "r/a:zmaknic*",
    // ȉpsilōn (the name of Y, also when spelled), èpsilōn (HJP), against the
    // rule for loans in -on (ipsìlon)
    "^ipsilon*", "/epsilon*",
    // cȃrstvo, cȃrskī and králjevstvo in every case, G pl cȃrstāvā,
    // králjevstāvā (HJP, Školski rječnik, Wiktionary); the kraljev* stem
    // above does not reach them
    "c^a:rstv|o|a|u|om|ima", "c^a:rstava", "c^a:rsk*",
    "kr/a:ljevstv|o|a|u|om|ima", "kr/a:ljevstava",

    // ---- The tenth October 2026 list (HJP, Školski rječnik, Wiktionary) ----
    // ćȃr; čȃr, čȃri, čȃrju, but čárima, G pl čárī and the locative čári
    // after a preposition (a rule of the front end); čárati, čárao,
    // čárajū (VERBS), but the present čȃrām, čȃrā, čȃrāj; čȁroban, čȁrobnī
    // (čaròbnjāk is the rule for -njak). prìtisak, prìtiska, prìtisci,
    // prìtisākā; prìtisnuti and pritískati are in VERBS, and so are
    // ujedíniti, očárati, začárati
    "ć^a:r||a|u|om", "č^a:r||a|i|u|om|ju", "č/a:rima",
    "č^a:r|am|aš|amo|ate|aj|ajmo|ajte", "č^aroban",
    "č^arobn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/itis|ak|ka|ku|kom|ke|ci|cima|aka",
    // minimálac, G pl minimálācā (HJP; the other cases are the rule for
    // -alc-, which cannot take the nominative: glȅdalac, čìtalac); the
    // adjective mȉnimālan, but minimálnōst
    "minim'a:lac", "minim'a:laca",
    "m^inimal|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "minim'a:lnost*", "minim'a:lnošću",
    // fȋrma in every case (HJP, Školski rječnik, Wiktionary)
    "f^i:rm|a|e|i|u|o|om|ama",

    // ---- The eleventh October 2026 list (Školski rječnik, HJP, Rečnik
    // Matice srpske, Wiktionary; all agree unless noted) ----
    // trènūtākā is in the -tak block above. sitnìca in every case
    "sitn/ic*",
    // nezàpažen, zàpažen: the participles of zàpaziti (VERBS), like òpaziti
    // zànāt, zanáta, zanáti, G pl zanátā; zànātskī
    "z/anat", "zan'a:t|a|u|om|i|e|ima", "z/anatsk*",
    // písmo, písma, písmima, G pl pȋsāmā (not pȉsmen, pȉsmeno)
    "p/i:sm|o|a|u|om|ima", "p^i:sama",
    // stȁr, but the definite stȃrī, stȃrōg, stȃrā, stȃrō in every other
    // form (stari grad, stara lozinka; the indefinite stàra, stȁro is
    // the rarer predicate); stàrijī is the rule for -iji
    "st^a:r|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // mlȃd, mlȃdī, mlȃdōg, mlȃdo, but mláda (also the bride)
    "ml^a:d||i|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ml/a:da",
    // dètālj, detálja, detáljem, detálji, G pl detáljā; dètāljan,
    // dètāljna, but the adverb dȅtāljno and detàljnijī (the rule for -iji)
    "d/etalj", "det'a:lj|a|u|em|i|e|ima",
    "d/etaljan", "d/etaljn|a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d^etaljno",

    // ---- Words that only the Serbian or the Bosnian lexicon had until the three
    // became one text (ISSUES.md I-199), without the lengths after the accent ----
    // The months of Serbian and Bosnian (HJP; Rečnik Matice srpske)
    "m^a:j", "j^u:n", "j^u:l", "/oktobar", "j^anuar*", "f^ebruar*", "/april", "/aprilsk*", "apr/i:l|a|u|om|e|i|ima", "/avgust*", "sept'embr*", "okt'o:br*",
    "nov'embr*", "dec'embr*", "^august*",
    // r^eći and its forms (HJP, Školski rječnik), which a stem of réka had taken (I-89)
    "r^eći", "r^ekao", "r/ekla", "r^ekl|o|i|e", "r^ekavši", "r/eko|h|smo|ste|še", "r^eče", "r/ecite",
    "r^ekn|em|eš|e|emo|ete|u",
    // The ekavian spellings, with the accents of their ijekavian words, and the words
    // only Serbian or Bosnian writes (HJP, Rečnik Matice srpske, Alić)
    "d/e:te", "vr/e:me", "sv^e:t", "r^e:č", "/ožuj|ak|ka|ku|kom|ci|ke|cima", "pr/osin|ac|ca|cu|cem|ci|ce|cima",
    "/ostare|ti|t|o|la|lo|li|le|vši|ću|ćeš|će|ćemo|ćete", "vešt/in|a|e|i|u|o|om|ama", "posek/otin|a|e|i|u|o|om|ama",
    "n^e:žan", "n/e:žna", "n^e:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^osećaj||a|em|i|e|ima",
    "svetlopl/a:v|a|o|e|u|om", "sv/e:tloplav||i|og|oga|ome|omu|oj|ih|im|ima", "p/obedni|k|ka|ku|kom|če|ci|cima|ke",
    "p/obedničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d^elomičan", "n^ameštaj||a|em|i|e|ima",
    "s/a:vet||a|u|om|i|e|ima", "v^e:rni|k|ka|ku|kom|ke|ci|cima|če",
    "v^e:rnic|a|e|u|o|om|ama", "z^a:men|a|e|i|u|o|om|ama", "s/a:vest||i|ima", "s/a:vešću",
    "r^e:čni|k|ka|ku|kom|ke|ci|cima|če", "pr/i:mer|ak|aka", "pr/i:mer|ka|ku|kom|ci|ke|cima", "verod/ostojan",
    "verod/ostojn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "verod/ostojnost", "verod/ostojnost|i|ima",
    "verod/ostojnošću", "jev/anđelj|e|a|u|em|ima", "koment/arisanj|e|a|u|em|ima", "pev/ačic|a|e|i|u|o|om|ama",
    "menj/ačnic|a|e|i|u|om|ama", "vj^erovat|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "v^erovat|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "pr/i:dev||a|u|om|i|e|ima",
    "pr/i:mer||a|u|om|i|e|ima", "pr^over|a|e|u|o|om|ama",
    "d^elimič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "podraz/umev|am|aš|a|amo|ate|aj|ajte",
    "podrazum/e:vaju", "podraz/umevan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "slep/oć|a|e|i|u|o|om|ama",
    "svetl/in|a|e|i|u|o|om|ama", "direkt/o:rijum||a|u|om|i|e|ima",
    "gluvosl/ije:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gluvosl/e:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "vetr/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "povet/a:r|ac|ca|cu|cem|ci|ce|cima", "pov/etaraca",
    "kr/ompir||a|u|om|i|e|ima", "v^e:sni|k|ka|ku|kom|ke|če|ci|cima", "svedoč/anstv|o|a|u|om|ima", "sved/očanstava",
    "sv/edočenj|e|a|u|em|ima", "r^e:čn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/e:p|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^e:p", "b^e:l", "l/e:pak", "l/e:pljenj|e|a|u|em|ima",
    "b/e:ljenj|e|a|u|em|ima", "l/e:pk|a|u|om|ovi|ove|ova|ovima", "b/e:l|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "b/e:lac", "b/e:lc|a|u|em|i|e|ima", "b/e:lk|a|e|i|u|o|om|ama", "ml/e:k|o|a|u|om|ima",
    "l^epš|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima", "l^epet||a|u|om|i|e|ima", "b/eleg||a|u|om|i|e|ima",
    "b/elic|a|e|i|u|o|om|ama", "ml/ekar", "ml/ekarsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ć/e:rk|a|e|i|u|o|om|ama", "ć/e:rci", "ć^e:r", "ć^er|i|ju", "ć/erima", "š/u:me|ti|o|la|lo|li|le",
    "zaš/u:me|ti|o|la|lo|li|le", "simul'a:cijsk*", "n/ežnij*", "d^elomičn*", "/evropsk*", "l^ahko",
    // réka, the ekavian rijéka; not its vocative, which is spelled like reko (rekao)
    "r/e:k|a|e|u|om|ama",

    // ---- The words collected since October 2026; a later entry overrides an earlier one ----
    // Collected words, 14 October 2026: Školski rječnik, checked against
    // HJP (sources and variants in docs/formant.md). Exact paradigms keep
    // the accents out of derivatives; omit Croatian unstressed lengths.
    "kol/i:c|a|ima",
    "d/ubinsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // ŠR tȉskara; HJP instead has tìskara. Prefer the Institute's entry.
    "t^iskar|a|e|i|u|o|om|ama",
    "p/odizanj|e|a|u|em|ima",
    "st/a:nj|e|a|u|em|ima",
    "raspol/oživ||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Irregular doći: dȏći/dȏđēm, but dóđi/dóđoh and ŠR dòšao
    // (HJP dȍšao). Ambiguous dođe defaults to the present.
    "d^o:ći", "d^o:đ|em|eš|e|emo|ete|u",
    "d/o:đ|i|imo|ite|oh|osmo|oste|oše",
    "d/oš|ao|la|lo|li|le|avši",

    // Listener's ispuna / Hrvata / -ac plurals audit, 12 October 2026.
    // Školski rječnik and HJP; sources and homographs in docs/formant.md.
    // Exact forms keep these accents out of unrelated derivatives.
    // ȉspuna is falling; the imperative ìspuni uses the noun-twin verb
    // rule at the head of a clause, while u ȉspuni keeps the noun.
    "^ispun|a|e|i|u|o|om|ama",
    // Hr̀vāt has short rising syllabic r (HJP's legacy-font ẕ glyph),
    // but its obliques and plural have long rising a: Hrváta, Hrváti.
    // Hrvate defaults to A plural, not the singular vocative.
    "h/rvat", "hrv/a:t|a|u|om|i|e|ima",
    // Fleeting a disappears in the regular cases; G plural retracts
    // and shortens the accent, V singular has initial short falling.
    "vatrog/a:s|ac|ca|cu|cem|ci|ce|cima",
    "vatr/ogasaca", "v^atrogašče",
    // G plural muškáraca, long on ka like the other cases: a Croatian
    // tester, 2026-12-10 (ISSUES.md I-43); HJP mùškārācā
    "mušk/a:r|ac|ca|cu|cem|ci|ce|cima|aca", "m^uškarče",
    "polic/a:j|ac|ca|cu|cem|ci|ce|cima",
    "pol/icajaca", "p^olicajče",
    // HJP explicitly lists all six negative presents with long rising i.
    "n/i:|sam|si|je|smo|ste|su",
    // Listener-requested long stressed i; neither ŠR nor HJP has these
    // headwords. Rising tone follows the native non-initial convention;
    // case forms extend that preference, not a verified dictionary rule.
    "kafan/i:c|a|e|i|u|o|om|ama", "lagan/i:c|a|e|i|u|o|om|ama",

    // Drinks / ćevap audit, 12 October 2026 (ŠR/HJP, docs/formant.md).
    // Exact paradigms keep these accents out of longer derivatives.
    "p^i:v|o|a|u|om|ima",
    // Colloquial feminine piva follows the same long falling root.
    "p^i:v|e|i|ama",
    "v/i:n|o|a|u|om|ima",
    // ŠR sȏk, but sȍka, sȍkovi (HJP instead gives sòkovi).
    "s^o:k", "s^ok|a|u|om", "s^oče", "s^okov|i|a|e|ima",
    // HJP pèlīnkovac, G pèlīnkōvca; Croatian omits unstressed length.
    "p/elinkov|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "m/edic|a|e|i|u|o|om|ama",
    // ćèvāp -> ćevápa / ćevápi. The shared stem incorrectly stresses
    // the last syllable of the nominative and lengthens ćevàpčić.
    // Ambiguous ćevape defaults to A plural rather than the vocative.
    "ć/evap", "ćev/a:p|a|u|om|i|e|ima",
    "ćev/apčić||a|u|em|i|e|ima",

    // ŠR/HJP svétac, svéci/svétci; V sg svȇče/svȇtče, G pl svȇtācā.
    // Exact cases keep the noun separate from svet, svetica, svečan, etc.
    "sv/e:tac", "sv/e:c|a|u|em|i|e|ima", "sv/e:tc|a|u|em|i|e|ima",
    "sv^e:če", "sv^e:tče", "sv^e:taca",
    // ŠR/Mrežnik nádati se, but nȃdām/nȃdāj. The regular rising
    // infinitive, active forms and third-person plural are in VERBS.
    "n^a:d|am|aš|amo|ate|aj|ajmo|ajte",
    // The noun náda keeps rising tone; adjacent se selects verbal nȃda
    // in the phrase pass. Do not use a stem that would capture nadati.
    "n/a:d|a|e|i|u|o|om|ama",
    // Listener-confirmed vȉšednevni (one short falling accent on VI).
    // ŠR has višèdnēvnī; Martinović/Pudić (2013) records both variants.
    // Exact forms override the time-compound rule only for this adjective.
    "v^išednevn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // ŠR rázlikujēm / rázlikūj; HJP instead shortens the present's a.
    // The bounded -uj- stem covers presents, imperatives and -ujući;
    // the -ov- forms use the regular -ati class in VERBS below.
    "r/a:zlikuj*",
    // ŠR/HJP àpsurdnī; exact positives leave apsùrdnijī to its rule.
    "/apsurdan", "/apsurdn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // ŠR/HJP: sposóbnōst, sposóbnosti.
    // Croatian keeps stressed quantity but omits post-accent lengths.
    "spos/o:bnost||i|ima", "spos/o:bnošću",
    // Listener-requested initial stress (12 October 2026): pȍjedini.
    // ŠR/HJP instead give pojèdīnī; this is a pronunciation preference.
    // Exact adjective forms leave the separate noun pojedìnac alone.
    "p^ojedin|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // ŠR/HJP òstarjeti, òstarjela, òstarjeh. The bounded -je- stem
    // supplements /ostar=i in VERBS for the -jeti forms; it does not
    // capture longer derivatives such as ostarjelost.
    "/ostarje*",
    // vještìna / vještìnu, but G plural vještínā (phrase pass).
    "vješt/in|a|e|i|u|o|om|ama",
    "prv/enstveno",
    // The capitalized name lives in places.tsv. Also accept the requested
    // lowercase/all-capital spelling: it has no common-word homograph.
    "jugosl/a:vij|a|e|i|u|o|om",

    // ŠR: both regret and shore are žȃl. Ambiguous singular obliques
    // default to regret (G žȃla); the shore has G žála and plural žálovi.
    // Do not take žali/žale away from the much more frequent verb žaliti.
    "ž^a:l||a|u|om", "ž/a:lov|i|a|e|ima",
    // ŠR ulágānje / ulágānja: preserve stressed length, omit unstressed
    // length under the existing Croatian policy. Exact noun forms only.
    "ul/a:ganj|e|a|u|em|ima",

    // ŠR/HJP: vrȃg, mrȃk, zrȃk and their long falling singulars.
    // ŠR L vrágu/mráku/zráku and G pl vrágā use the phrase pass.
    "vr^a:g||a|u|om", "vr^a:že",
    "vr^agov|i|a|e|ima", "vr^a:zi",
    "mr^a:k||a|u|om",
    // HJP explicitly records both mrȁkovi and literary mrȃci.
    "mr^akov|i|a|e|ima", "mr^a:ci",
    // Ambiguous zraka/zraku/zrakom default to air. Clear feminine
    // modifiers select the short falling ray noun in the phrase pass.
    "zr^a:k||a|u|om",
    "zr^ak|e|o|ama", "zr^aci",

    // ŠR: pošìljatelj, pošìljatelja, pošìljatelji, G pl pošìljatēljā.
    // Exact noun forms preserve short rising i without reaching derivatives.
    "poš/iljatelj||a|u|em|i|e|ima",

    // ŠR: zvȗčan / zvúčna / zvȗčno, krȋv / kríva / krȋvo.
    // Isolated -a defaults to the indefinite feminine (also masculine G);
    // other ambiguous positive forms use the definite adjective accent.
    "zv^u:čan", "zv/u:čna",
    "zv^u:čn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zv/učnij*",
    "kr^i:v", "kr/i:va",
    "kr^i:v|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "kr^ivlj|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    // ŠR ankèta, ankètē, ankète, but G plural ankétā (phrase pass).
    "ank/et|a|e|i|u|o|om|ama",
    // HJP also gives contracted active forms zàtēgao / zàtēgla.
    // Regular zatégnuo / zatégnula and shifted presents/passives use VERBS.
    "z/ateg|ao|la|lo|li|le",

    // ŠR/HJP: kriminálac, kriminálca/kriminálci, but V krȉminālče
    // and G plural krimìnālācā. Exact forms do not reach kriminalan.
    "krimin/a:l|ac|ca|cu|cem|ci|ce|cima",
    "kr^iminalče", "krim/inalaca",
    // RMS (2011), p. 294: dosìjē, G dosijèa. The Croatian dictionaries
    // list dosje instead; keep the requested spelling and three syllables.
    // As elsewhere in Croatian, omit the unstressed nominative length.
    "dos/ije", "dosij/e|a|u|om|i|e|ima",

    // Očajnički–povucite audit, 12 October 2026. Školski rječnik,
    // cross-checked with HJP; disagreements and sources: docs/formant.md.
    // Keep Croatian's existing omission of unstressed vowel lengths.
    "^očajničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bud/u:ćnost||i|ima", "bud/u:ćnošću",
    // ŠR razočaránje / razočaránja; HJP instead has razočáranje.
    "razočar/a:nj|e|a|u|em|ima",
    // Mixed -ati / -im / -j paradigm: póstojati, póstojīm, póstōj.
    // Exact forms override the earlier post'oj* without reaching postojan.
    "p/o:stoj|ati|at|im|iš|i|imo|ite|e|ao|ala|alo|ali|ale|ah|asmo|aste|aše",
    "p/o:stoj||mo|te|eći|anje|anja|anju|anjem|anjima",
    // The regular -iti class does not generate -eći or verbal nouns.
    "v/i:reći", "v/i:renj|e|a|u|em|ima",
    "v^i:r||a|u|om", "v^irov|i|a|e|ima",
    // D vȋru / L víru, and G/N/A nȍći / L and G plural nòći:
    // the phrase pass recognizes locative and plural-count cues.
    "s^u:nc|e|a|u|em|ima", "s^unaca",
    "n^o:ć", "n^oć|i|u", "n/oćima",
    "tr^u:d", "tr/u:d|a|u|om", "tr/u:dov|i|a|e|ima", "tr/u:dima",
    // Irregular povući: pòvūći / pòvūkao, but povúčem, povúci and
    // short rising povùčen. Do not force these into a regular verb class.
    "p/ovući", "p/ovuk|ao|la|lo|li|le|avši",
    "pov/u:č|em|eš|e|emo|ete", "pov/u:ku",
    "pov/u:c|i|imo|ite", "pov/u:k|oh|osmo|oste|oše",
    "pov/učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // Pacijentima–duša audit, 11 October 2026. Školski rječnik and
    // Mrežnik, cross-checked with HJP; evidence in docs/formant.md.
    // Keep exact paradigms and Croatian's omission of unstressed length.
    "pac/ijent||a|u|e|om|i|ima", "pac/ijenata",
    // The requested adjective vȅseli differs from vesèli (veseliti).
    // Nearby verbal cues restore the verb in the frontend's phrase pass.
    "v^eseo", "v^esel|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP zȃštita, long as a Croatian tester asks (2026-12-17, ISSUES.md
    // I-76; Školski rječnik zàštita, G plural zȁštītā, which it was until
    // then, with the genitive plural read from the clause).
    "z^a:štit|a|e|i|u|o|om|ama",
    "posjek/otin|a|e|i|u|o|om|ama",
    "neprav/i:lnost||i|ima", "neprav/i:lnošću",
    "nj^e:žan", "nj/e:žna",
    "nj^e:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "nj/ežnij*",
    "polikl/inik|a|e|u|o|om|ama", "polikl/inici",
    // HRVATSKI! 1/2023, p. 56 marks short stressed i; its notation omits
    // tone. Rising tone here follows the standard internal-syllable rule.
    "cedev'it|a|e|i|u|o|om|ama",
    "dostoj/anstv|o|a|u|om|ima",
    // ŠR glȃdan (HJP gládan), but gládna, glȃdno and glȃdnī.
    "gl^a:dan", "gl/a:dna",
    "gl^a:dn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gl/adnij*",
    "gl^a:d", "gl^a:di", "gl^a:đu",
    // Isolated dana defaults to G singular dȃna; counts select G plural
    // dánā and locative prepositions select dánu in the phrase pass.
    "d^a:n||a|u|om|i|e|ima",
    "b/i:ć|e|a|u|em|ima",
    // di-jé-ta is not jat. Do not take dijete away from the child noun:
    // its spelling is ambiguous with the diet noun's G sg / N/A pl.
    "dij/e:t|a|i|u|o|om|ama",
    // The words formed from it: HJP dȉjetālan, dijetètičār, dijètetskī,
    // Školski rječnik dȉjētnī (ISSUES.md I-141).
    "d^ijetalan", "d^ijetaln*", "d^ijetn*", "dijet/etičar*", "dijet/etičark*", "dij/etetsk*",
    // Mrežnik: dúša, dúšē, dȗši, dȗšu, dȗšo, dúšōm; N/A/V pl dȗše,
    // G pl dúšā, D/L/I pl dúšama. Isolated duše defaults to N/A plural.
    "d/u:š|a|om|ama", "d^u:š|i|u|o|e",

    // Testament–nogomet audit, 11 October 2026. Školski rječnik,
    // cross-checked with HJP; HJP supplies pediker and pedikerski.
    // Sources, dictionary disagreements and homographs: docs/formant.md.
    // Exact paradigms avoid imposing noun accents on related adjectives.
    "test/ament||a|u|om|i|e|ima", "test/amenata",
    // ŠR bògatstvo (HJP bogàtstvo), including both G plural spellings.
    "b/ogatstv|o|a|u|om|ima", "b/ogatstava",
    // sažétak, sažétka, sažéci/sažétci, but G plural sàžētākā.
    "saž/e:t|ak|ka|ku|kom|ke|ci|cima", "saž/e:c|i|ima", "s/ažetaka",
    "s/alon", "sal/o:n|a|u|om|i|e|ima",
    "s/alonsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // pedìkēr -> pedikéra, but adjective pedìkērskī. The spelling
    // pedikeru defaults to D/L pedikéru rather than V pȅdikēru.
    "ped/iker", "pedik/e:r|a|u|om|i|e|ima",
    "ped/ikersk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "^obzir||a|u|om|i|e|ima",
    // ŠR medìcīnskī/medìcīnskā (HJP mȅdicīnskī). The noun medicína
    // retains its existing long rising accent on the second i.
    "med/icinsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n^ogomet||a|u|om|i|e|ima",
    "n^ogometn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The player nouns differ from the sport: nogomètāš -> nogometáša,
    // nogometàšica, but nogomètāškī. D/L nogometášu is the default
    // for the spelling shared with V nȍgomētāšu.
    "nogom/etaš", "nogomet/a:š|a|u|em|i|e|ima",
    "nogomet/ašic|a|e|i|u|o|om|ama",
    "nogom/etašk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // Stablo / zelenilo / tobogan, 11 October 2026 (ŠR/HJP).
    // Prefer ŠR stàblo over HJP stáblo; G pl stabálā / stáblā differs.
    // The shorter G plural is selected by the phrase-level case cues.
    "st/a:bl|o|a|u|om|ima", "stab/a:la",
    "zel/enil|o|a|u|om|ima", "t^obogan||a|u|e|om|i|ima",

    // Stanovnik–godišnjakinja audit, 11 October 2026. Školski rječnik
    // principal forms, cross-checked with HJP; citations in docs/formant.md.
    // Croatian retains its existing omission of post-accent lengths.
    "stan/ovnik", "stanovn/i:k|a|u|om|e", "stanovn/i:c|i|ima",
    // stanovnici defaults to masculine N pl, not feminine D/L sg.
    "st^anovniče", "stan/ovnic|a|e|u|o|om|ama",
    "stanovn/i:štv|o|a|u|om|ima",
    "st/anar", "stan/a:r|a|u|om|i|e|ima",
    // stanaru/stanare default to D/L sg and A pl, not their vocatives.
    "t^u:", "č^e:sto", "č^ešće",
    "m^agazin||a|u|e|om|i|ima",
    "n^eb|o|a|u|om", "neb/es|a|ima",
    // događaju defaults to the verb dogáđajū; D/L dȍgađāju is contextual.
    "d^ogađaj||a|em|i|e|ima",
    // pada defaults to the frequent verb pȁdā; G pȃda is contextual.
    "p^a:d||u|om|e", "p^adov|i|a|e|ima",
    // User preference: short mnȍm, although ŠR gives dictionary mnȏm.
    "mn^om",
    "r^a:dnik||a|u|om|e", "r^a:dniče",
    "r^a:dnic|a|e|i|u|o|om|ama|ima",
    "dok/ument||a|u|e|om|i|ima", "dok/umenata",
    "z/a:vod||a|u|e|om|i|ima", "n/a:vod||a|u|e|om|i|ima",
    "im/ovin|a|e|i|u|o|om|ama", "mir/ovin|a|e|i|u|o|om|ama",
    // Prefer ŠR ministárstvo over HJP ministàrstvo. G plural shifts.
    "minist/a:rstv|o|a|u|om|ima", "min/istarstava",
    // The bare feminine component follows attested petogodišnjàkinja
    // by analogy; compounds already use StressRules::time_compound().
    "godišnj/akinj|a|e|i|u|o|om|ama",
    // Keep the noun ȍsjećāj separate from the verb òsjećati.
    "^osjećaj||a|em|i|e|ima",

    // ŠR presvláčēnje / presvláčēnja: root á, not the generic -énje.
    // Exact noun forms leave the related verb to its own accent rules.
    "presvl/a:čenj|e|a|u|em|ima",

    // -ivac audit, 11 October 2026 (ŠR/HJP; sources in docs/formant.md).
    // Exact noun paradigms: long rising í in these loans, but short
    // rising on the previous vowel in G pl. No blanket *ivac rule:
    // -ljivac/-njivac, short native words and vocatives differ.
    "pozit/i:vac", "pozit/i:vc|a|u|em|i|e|ima", "poz/itivaca",
    "negat/i:vac", "negat/i:vc|a|u|em|i|e|ima", "neg/ativaca",
    "depres/i:vac", "depres/i:vc|a|u|em|i|e|ima", "depr/esivaca",
    "emot/i:vac", "emot/i:vc|a|u|em|i|e|ima", "em/otivaca",
    "agres/i:vac", "agres/i:vc|a|u|em|i|e|ima", "agr/esivaca",
    "kreat/i:vac", "kreat/i:vc|a|u|em|i|e|ima", "kre/ativaca",
    "primit/i:vac", "primit/i:vc|a|u|em|i|e|ima", "prim/itivaca",
    "operat/i:vac", "operat/i:vc|a|u|em|i|e|ima", "oper/ativaca",
    "konzervat/i:vac", "konzervat/i:vc|a|u|em|i|e|ima", "konzerv/ativaca",
    "rekreat/i:vac", "rekreat/i:vc|a|u|em|i|e|ima", "rekre/ativaca",
    "na/i:vac", "na/i:vc|a|u|em|i|e|ima", "n/aivaca",
    // Prescribe only vocatives explicitly accented in the references.
    // ŠR prȉmitīvče takes precedence over HJP's unshifted -vče.
    "pozit/i:vče", "d^epresivče", "kre/ativče",
    "pr^imitivče", "k^onzervativče", "n^aivče",
    // Native two-syllable nouns have long falling G pl. Prefer ŠR
    // žívac/žívca over HJP žìvac/žìvca; both have G pl žȋvācā.
    "kr/i:vac", "kr/i:vc|a|u|em|i|e|ima", "kr^i:vaca", "kr^i:vče",
    "s/i:vac", "s/i:vc|a|u|em|i|e|ima", "s^i:vaca", "s/i:vče",
    "ž/i:vac", "ž/i:vc|a|u|em|i|e|ima", "ž^i:vaca",
    // Short rising root accents persist in these -ljivac/-njivac nouns.
    "s/umnjiv|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "pl/ašljiv|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "š/utljiv|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "st/idljiv|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "sram/ežljiv|ac|ca|cu|cem|ci|ce|cima|aca|če",
    "zav/idljiv|ac|ca|cu|cem|ci|ce|cima|aca",

    // Household words, 11 October 2026: Školski rječnik principal forms;
    // HJP for bȃjan/bȃjno. Sources and homographs: docs/formant.md.
    // Explicit paradigms keep noun accents out of verbs and derivatives.
    "kont/ejner||a|u|om|i|e|ima",
    // ŠR komòda, G pl komódā (context); HJP instead has komóda throughout.
    "kom/od|a|e|i|u|o|om|ama",
    // L stánu is contextual; stane stays the common verb, not V stȃne.
    "st^a:n||a|u|om", "st^anov|i|a|e|ima",
    // ìspust and ìspustē share the accent. The singular command ispùsti
    // still wins at clause head; the verb's shifting forms use VERBS.
    "/ispust||a|u|om|i|e|ima",
    "s/a:stav||a|u|om|i|e|ima",
    // ŠR ràstava, G pl rȁstāvā (context); HJP instead has rȃstava.
    "r/astav|a|e|i|u|o|om|ama",
    "t^a:jn|a|e|i|u|o|om|ama|og|oga|ome|omu|oj|ih|im|ima",
    // Indefinite sjájan/sjájna/sjájno and trȃjan/trájna/trȃjno differ
    // from definite sjȃjnī/trȃjnī. Ambiguous short endings default to
    // the indefinite; explicitly written accents can select the other.
    "sj/a:jan", "sj/a:jn|a|e|u|o|oj",
    "sj^a:jn|i|og|oga|om|ome|omu|ih|im|ima",
    "sj/ajnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "tr^a:jan", "tr/a:jn|a|e|u|oj",
    "tr^a:jn|o|i|og|oga|om|ome|omu|ih|im|ima",
    "tr/ajnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "b^a:jan", "b^a:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "j^a:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // jáje/jája but the expanded singular stem is short: jàjeta.
    "j/a:j|e|a|u|em|ima", "j/ajet|a|u|om",

    // ŠR/HJP sȉgūran: short falling i, also in the positive adjective
    // forms and sȉgūrno. Exact forms leave sigúrnōst and sigùrnijī alone.
    // Croatian continues to omit unstressed vowel lengths.
    "s^iguran", "s^igurn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Listener-selected HJP variant dirèktan / dirèktno (11 October 2026),
    // short rising e. ŠR and the entry above use dìrektan / dìrektno instead.
    "dir/ektan", "dir/ektn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // Collected nouns and names, 11 October 2026 (Školski rječnik / HJP).
    // Sources, dictionary variants and name capitalization: docs/formant.md.
    // Exact forms keep the noun accents out of verbs and derivatives.
    "kom/a:rac", "kom/a:rc|a|u|em|i|e|ima",
    "k^omarče", "k/omaraca",
    // Prefer ŠR žȁlac / žȁlācā (HJP žálac / žȃlācā); both have žálca.
    "ž^alac", "ž/a:lc|a|u|em|i|e|ima", "ž^alaca",
    "s/a:mac", "s/a:mc|a|u|em|i|e|ima", "s^a:maca",
    "š/a:rac", "š/a:rc|a|u|em|i|e|ima", "š^a:raca",
    "s/okak", "sok/a:k|a|u|om|e", "sok/a:c|i|ima",
    // planinárēnje, not the generic -énje; leave planináriti / planìnārīm
    // to the verb system. Croatian continues to omit unstressed lengths.
    "planin/a:renj|e|a|u|em|ima",
    // Rímac is already in the proper-name table. Also accept the supplied
    // lowercase spelling; no common Croatian noun shares these forms.
    "r/i:mac", "r/i:mc|a|u|em",
    "opć/enit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "medijat/e:k|a|e|i|u|o|om|ama", "medijat/e:ci",
    "r^o:tor||a|u|e|om|i|ima",
    "akt/i:vnost||i|ima", "akt/i:vnošću",
    // HJP elèment; a Croatian tester, 2026-12-10 (ISSUES.md I-43): èlement,
    // the bare word; the forms with an ending are at the end (I-58)
    "/element",
    // Prefer ŠR snȉmka (HJP snȋmka); G pl snȉmākā / snȋmkā / snȉmkī.
    // The homographic snȋmkā is selected by the existing case-cue pass.
    "sn^imk|a|e|i|u|o|om|ama", "sn^imci", "sn^imaka",
    // dȍdīra, not the loanword rule's dodíra; do not capture dodírati.
    "d^odir||a|u|e|om|i|ima",
    "n/a:redb|a|e|i|u|o|om|ama", "n/a:redaba",
    // zvȗk, L zvúku, but short falling zvȕkovi; G plural zvúkā. zvuče is the
    // verb, zvúčē, not the rare vocative zvȗče, and vuče below vúčē, not vȗče.
    "zv^u:k||a|u|om", "zv/u:če", "zv^u:c|i|ima",
    "zv^ukov|i|a|e|ima",
    "gl/avn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // Collected-word audit, 11 October 2026: Školski rječnik and HJP.
    // Full citations, disagreements and ambiguous cases: docs/formant.md.
    // Exact paradigms keep these accents out of unrelated derivatives.
    "sl^a:vlj|e|a|u|em|ima",
    // Listener-preferred evènata: short second e, no long a. The checked
    // dictionaries do not accent this inflection, so keep it exact.
    "ev/enata",
    "fest/ival", "festiv/a:l|a|u|e|om|i|ima",
    "r/a:zlog||a|u|om|e", "r/a:zlo|zi|zima|že",
    "zahv/a:lnost||i|ima", "zahv/a:lnošću",
    "n/asmiješen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "putov/a:nj|e|a|u|em|ima",
    // Prefer ŠR kráfna, nàbava, kònobār where HJP differs.
    "kr/a:fn|a|e|i|u|o|om|ama",
    "n/abav|a|e|i|u|o|om|ama",
    "k/onobar||a|u|om|i|ima", "k^onobare",
    // Listener chose HJP drúštvo (12 October), over ŠR/Mrežnik drùštvo.
    // Keep the separately attested long falling G plural drȗštāvā.
    "dr/u:štv|o|a|u|om|ima", "dr^u:štava",
    "gl^a:s||a|u|e|om|i", "gl^asov|i|a|e|ima",
    "strplj/e:nj|e|a|u|em|ima",
    // pàžnja of Školski rječnik was here; the maintainer's pážnja: the
    // accent queue of 22 December 2026, below
    "hr/a:brost||i|ima", "hr/a:brošću",
    "samopouzd/a:nj|e|a|u|em|ima",
    "samod/opadan", "samod/opadn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "samod/opadnost||i|ima", "samod/opadnošću",
    // Irregular -vesti participles differ from the present and passive:
    // ìzvela but izvèdē/izvèden, and likewise od-/za-/do-.
    "/izvesti", "/izv|eo|ela|elo|eli|ele",
    "/odvesti", "/odv|eo|ela|elo|eli|ele",
    "z/avesti", "z/av|eo|ela|elo|eli|ele",
    "d/ovesti", "d/ov|eo|ela|elo|eli|ele",
    // Irregular passives: ukràden, obìjen, ubìjen, razbìjen, rèčen. The
    // i-je in the -biti participles is hiatus, handled by letter-to-sound.
    "ukr/aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ob/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ub/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "razb/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r/ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "poč/initelj||a|u|e|em|i|ima",
    // Lowercase alias for the requested Zagreb neighbourhood; the proper
    // name and its cases also live in places.tsv. HJP onomastics: Špánsko.
    "šp/a:nsk|o|og|oga|om|ome|omu|im",
    "pr/oblem", "probl/e:m|a|u|e|om|i|ima",
    "tr^a:vnj|ak|aka|aku|akom|ače|aci|acima|ake",
    "t/eren", "ter/e:n|a|u|e|om|i|ima",
    "tr/e:ner||a|u|e|om|i|ima",
    "sm^i:sao", "sm^i:sl|a|u|om|e", "sm/islov|i|a|e|ima",
    "st^a:nk|a|e|i|u|o|om|ama", "st^a:nci",
    // stvȃri defaults to N/A plural or G/D singular. Clear G plural and
    // L singular contexts are resolved in Frontend; DLI plural is stvárima.
    "stv^a:r||i|ju", "stv/a:rima",
    // HJP néću, but nȇćeš/nȇće/nȇćemo/nȇćete; néće (3pl) is
    // homographic with 3sg, which is the unmarked default.
    "n/e:ću", "n^e:ć|eš|e|emo|ete",
    "pr/i:lik|a|e|u|o|om|ama", "pr/i:lici",
    // ŠR komponènta, DL komponènti, but G plural kompònentī.
    // An isolated komponenti keeps the G plural reading.
    "kompon/ent|a|e|u|o|om|ama",
    "komp/onenti", "komp/onenata",
    "kol/ačić||a|u|e|em|i|ima",
    "r^e:p||a|u|e|om", "r^epov|i|a|e|ima",
    // ŠR keeps krokòdil's accent in the cases (HJP G krokodíla).
    "krok/odil||a|u|e|om|i|ima",
    "z^e:c||a|u|om", "z^e:če", "z^ečev|i|a|e|ima",
    "z^ecov|i|a|e|ima",
    "v^u:k||a|u|om", "v/u:če", "v^u:ci", "v^ukov|i|a|e|ima",
    "žir/af|a|e|i|u|o|om|ama", "pant/e:r|a|e|i|u|o|om|ama",
    // Listener's tiflo- compounds keep two component accents (Frontend),
    // including loans whose dictionary accent would be on -flo-.
    // The short initial accent of tiflo is a requested pronunciation;
    // tèhnika/tèhnici are confirmed by Školski rječnik and HJP.
    "t^iflo", "t/ehnik|a|e|i|u|o|om|ama", "t/ehnici",
    // Listener's 11 October 2026 cycle, checked against Školski rječnik
    // and HJP; sources, variants and homographs are in docs/formant.md.
    // Exact paradigms avoid extending a noun's accent to other derivatives.
    // Prefer ŠR pomágalo and kòntakātā (HJP pomàgalo and kȍntakātā).
    // As elsewhere in Croatian, omit unstressed lengths.
    "pom/a:gal|o|a|u|om|ima",
    "k/ontakt||a|u|e|om|i|ima", "k/ontakata",
    "odgov/o:rnost||i|ima", "odgov/o:rnošću",
    "str^učnj|ak|aka|aku|akom|ače|aci|acima|ake",
    // HJP Rijéčanin, Rijéčānka: the first (ije) nucleus, not -čan-.
    // Exact entries also cover lowercase input and the longer case forms.
    "r/ije:čanin||a|u|e|om", "r/ije:čan|i|a|ima|e",
    "r/ije:čank|a|e|i|u|o|om|ama", "r/ije:čanaka",
    // ŠR logòpēd / logopédi and pedìjātar / pedìjātri. The spelling
    // logopede defaults to A plural; rare V singular lȍgopēde can be marked.
    "log/oped", "logop/e:d|a|u|om|i|ima|e",
    "ped/ijatar", "ped/ijatr|a|u|e|om|i|ima", "ped/ijatara",
    "prib/ad|ača|ače|ači|aču|ačo|ačom|ačama",
    "tum/a:čenj|e|a|u|em|ima",
    // Adjectival cases of nastrádao; the regular verb is in VERBS.
    "nastr/a:dal|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Irregular prònāći / prònāđē; keep the earlier imperative pronáđi.
    "pr/onaći", "pr/onađ|em|eš|e|emo|ete|u",
    "pr/onaš|ao|la|lo|li|le|avši",
    // ŠR's indefinite svijetlopláva/svijetloplávo versus masculine
    // svijétloplāv and definite svijétloplāvī. Ambiguous a/o/e/u forms
    // default to the indefinite reading; written accents can select either.
    "svijetlopl/a:v|a|o|e|u|om",
    "sv/ije:tloplav||i|og|oga|ome|omu|oj|ih|im|ima",
    // Listener requests short A in unmarked nas/vas, including isolated
    // words. Dictionaries distinguish emphatic nȃs/vȃs from clitic nas/vas;
    // explicit accent marks still select the long emphatic pronunciation.
    "n^as", "v^as",
    // ŠR komplìcīrān / komplìcīrāna / komplìcīrāno; HJP also has the
    // adverb komplìcīrano and noun komplìcīranōst. Croatian omits unstressed
    // length. Exact positive forms leave komplicírati and komplicirànijī
    // to their separate verb and comparative rules.
    // https://rjecnik.hr/search/?q=kompliciran&strict=yes
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhM%3D
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhQ%3D
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eltuXhU%3D
    "kompl/iciran||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "kompl/icirano|st|sti|stima|šću",
    // HJP: pòbjednīk, pòbjedničkī (feminine pòbjedničkā); keep initial
    // short rising o in every case, including -nici/-nicima/-niče.
    // Croatian omits unstressed lengths. Exact paradigms avoid derivatives.
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxmXxU%3D
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eVxmXxM%3D
    "p/objedn|ik|ika|iku|ikom|ici|icima|ike|iče",
    "p/objedničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Mrežnik: dvádesēt, dvádesētī, but dvadesétak; Školski rječnik:
    // dvádesetero. Restore the long rising a in Croatian, replacing the
    // older falling-accent rendering override only for these exact forms.
    // https://rjecnik.hr/mreznik/dvadeset/
    // https://rjecnik.hr/mreznik/dvadeseti/
    // https://rjecnik.hr/mreznik/dvadesetak/
    // https://rjecnik.hr/?letter=d&page=28
    "dv/a:deset||i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "dv/a:desetero", "dvades/e:tak",
    // Mrežnik / HJP: idéja, bèsplatan (checked 2026-10-08).
    // Exact paradigms keep unrelated derivatives out; Croatian omits the
    // dictionaries' post-accent lengths, as elsewhere in this table.
    // https://rjecnik.hr/mreznik/ideja/
    // https://rjecnik.hr/mreznik/besplatan/
    "id/e:j|a|e|i|u|o|om|ama",
    "b/esplatan", "b/esplatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP súčēlje; HJP / Školski rječnik òtīći, òtišao, òtišla.
    // Keep Croatian's usual omission of unstressed length. Exact noun
    // and irregular verb forms avoid catching sučèliti or otíđi.
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=d1pjWBU%3D
    // https://hjp.znanje.hr/index.php?show=search_by_id&id=eFdmXhI%3D
    "s/u:čelj|e|a|u|em|ima",
    "/otići", "/otiš|ao|la|lo|li|le|avši",
    // Školski rječnik / HJP: sȃt, rȃd, but L sátu/rádu, G pl sátī,
    // and short falling sȁtovi/rȁdovi. Frontend resolves the contextual
    // forms; isolated satu/radu and sati use D sg and N pl respectively.
    // Kapović, Filologija 54 (2010), also records DLI pl sátima.
    // https://rjecnik.hr/search/?q=sat&strict=yes
    // https://rjecnik.hr/search/?q=rad&strict=yes
    // https://hrcak.srce.hr/file/77788
    "s^a:t||a|u|e|om|i", "s/a:tima", "s^atov|i|a|e|ima",
    "r^a:d||a|u|e|om", "r^adov|i|a|e|ima",
    // Forty to ninety without the length of the last syllable (četrdèset,
    // pedèset for the dictionaries' četrdèsēt, pedèsēt), as the other
    // entries for this voice do. Ordinals and -ak forms follow the stem.
    "četrd'eset", "četrd'eset*", "ped'eset", "ped'eset*", "pedes/e:tak", "šezd'eset", "šezd'eset*",
    "sedamd'eset", "sedamd'eset*", "osamd'eset", "osamd'eset*",
    "deved'eset", "deved'eset*",
    "pr/ofesor*", "profes/oric*", "pr/ocent*", "d/irektor*", "direkt/oric*", "V^ojvodin*", "'ukrajin*",
    // HJP and Školski rječnik: trȃvanj, svȋbanj, lȋpanj, rȗjan (long rising
    // until 26 December 2026), tráva
    "s^iječ*", "v/eljač*", "/ožuj*", "tr/a:v*",
    "tr^a:v|anj|nja|nju|njem|nji|nje|njima", "sv^i:b|anj|nja|nju|njem|nji|nje|njima",
    "l^i:p|anj|nja|nju|njem|nji|nje|njima", "r^u:j|an|na|nu|nom|ni|ne|nima",
    "tr^a:vanjsk*", "sv^i:banjsk*", "l^i:panjsk*", "r^u:jansk*",
    "s^r:p|anj|nja|nju|njem|nji|nje|njima", "k^olovoz*", "l^istopad*", "st/uden*",
    "pr/osin*",
    // Školski rječnik obavijéstiti, obàvijēstīm, obàvijēšten; razumijévati,
    // razùmijēvām (VERBS and the entries above); zapòčēti, zȁpočnēm; preùzēti,
    // prȅuzmēm, odùzēti, ȍduzmēm and the others of uzeti. The Croatian voices had
    // kept the infinitive's syllable until 26 December 2026 (I-199)
    "z^apočn|em|eš|e|emo|ete|u", "pr^euzm|em|eš|e|emo|ete|u", "^oduzm|em|eš|e|emo|ete|u",
    "p^oduzm|em|eš|e|emo|ete|u", "z^auzm|em|eš|e|emo|ete|u",
    // HJP: Bȅograd in Croatian (Serbian Beògrad, above)
    "B^eograd*",

    // Listener's second October 2026 list. Školski rječnik hrvatskoga
    // jezika, cross-checked with HJP; sources and homographs in
    // docs/formant.md. As elsewhere in this table, omit unstressed length.
    // The currency stays on the first syllable in every case (dȍlāra,
    // dȍlārā), unlike the productive -ar rule. ŠR ȅuro, HJP èuro: use ŠR.
    "d^olar*", "^eur|o|a|u|om|i|ima|e",
    "n/a:ravan", "n/a:ravn*",
    // Exact noun forms: a priča stem would also swallow príčati/príčao.
    // The present prȋčā shares the noun's tone; Croatian drops its final
    // length. Other present/imperative forms are falling, príčajū rising.
    "pr^i:č|a|e|i|u|o|om|ama|am|aš|amo|ate|aj|ajmo|ajte",
    "pr^i:čan*",
    "dj^elomičan", "dj^elomičn*", "č^injenic*",
    "n^emoguć*",   // nemogúćnost keeps its own longer entry
    "pop/o:dne*", "pop/o:dnevima", "pop/o:dnevn*", "pop/o:dnevan",
    // èuropskī differs from Európa; do not change the place name's stem.
    "/europsk*", "osigur/a:nj*",
    // The noun shifts onto its long i in the oblique cases; the adjective
    // retains the nominative's accent (automòbīlskī).
    "autom/obil", "automob/i:l*", "autom/obilsk*",
    "tek/ućin*", "k/afić", "kaf/i:ć*",
    // pomòćnīk / pomoćníka / pomoćníci, but pomòćnica and pomòćničkī.
    // "pomoćnici" defaults to the masculine plural, not the feminine D/L.
    "pom/oćnik", "pomoćn/i:k*", "pomoćn/i:c|i|ima",
    "p^omoćniče", "pom/oćnic*", "pom/oćničk*",
    "t^amo", "progn/o:z*", "kab/anic*",
    // Mrežnik and HJP: kȉšobrān, kȉšobrāna, kȉšobrāni. Exact noun
    // forms keep the short falling i without imposing it on derivatives.
    "k^išobran||a|u|e|om|i|ima",
    "sloj/evit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sloj/evitost*", "sloj/evitošću",
    // Derivatives checked separately so verb/noun stems cannot take them.
    // proslavi/proslave default to the noun, as other exact homographs do.
    "pr^oslav|a|e|i|u|o|om|ama", "ves/e:lj*",
    // HJP zàštīćenōst, like the participle (zaštititi shifts in VERBS).
    "z/aštićenost*", "z/aštićenošću",

    // Školski rječnik and Mrežnik: batèrija (HJP has bàtērija).
    "bat/erij|a|e|i|u|o|om|ama", "bat/erijsk*",
    // ŠR and HJP: pročìtati/pročìtām, but prȍčitān. The passive needs
    // a separate falling-tone paradigm; the negative stays nepròčitan.
    "pr^očitan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Školski rječnik: the adverb túžno, like the neuter túžno (HJP, Rečnik
    // Matice srpske and Wiktionary tȗžno, kept for Stojan and Mirsad)
    "t/u:žno",

    // A Croatian tester's list of 2026-11-26 (ISSUES.md I-3; "A Croatian
    // tester's list of 38 words" under "Stress" in docs/formant.md, with the
    // sources and homographs): where the stress goes, and where
    // the stressed vowel must be long. HJP (checked 2026-11-26) gives the
    // accent type and the forms the tester did not name. Where HJP differs,
    // the tester's word wins (the maintainer's decision), and the comment
    // says so: pozicija, stressed one syllable after HJP's rising accent; the
    // maintainer's marks of 26 December 2026 (below) took back instrument,
    // pauzira and umetanje. The voices omit unstressed length.
    // HJP nȁmještāj. namještaju is also the present of namještati, so it is
    // left to the verb.
    "n^amještaj||a|em|i|e|ima",
    // HJP prȅcīzan, prȅcīzno (precizírati keeps its own rule)
    "pr^ecizan", "pr^ecizn*", "pr^eciznosti",
    // HJP zárez (until 2026-11-26 the short z^arez), znȃk with the
    // plurals znȃci and znȁkovi, náglasak -ska -sci
    "z/a:rez||a|u|om|i|e|ima",
    "zn^a:k||a|u|om|e", "zn^a:c|i|ima", "zn^akov|i|a|e|ima",
    "n/a:glasak", "n/a:glask|a|u|om|e", "n/a:glasc|i|ima", "n/a:glasaka",
    // HJP duljìna, oktáva, metóda
    "dulj'in*", "okt'a:v|a|e|i|u|om|ama", "met'o:d|a|e|i|u|om|ama",
    // HJP úvod; uvodi and uvode are also the present of uvoditi
    "/u:vod||a|u|om|ima",
    // HJP záseban -bnī
    "z/a:seban", "z/a:sebn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP pauzírati, paùzīrām; the tester: pauzíra. The other forms keep
    // the -irati rule's pauzírati, pauzíram; the stem p/auz* above had
    // taken pauzira
    // HJP tȃj, tȃ
    "t^a:j", "t^a:",
    // HJP nástavak -āvka -āvci; nȃstava (nastave and nastavi are also forms
    // of nastaviti and are left to the verb)
    "n/a:stavak", "n/a:stavk|a|u|om|e", "n/a:stavc|i|ima", "n/a:stavaka",
    "n^a:stav|a|u|om|ama",
    // HJP nàstati, nàstao (the -al rule had read nastálu)
    "n/astao", "n/astal|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP mȃl, odr. mȃlī; the adverb mȁlo is left out
    "m^a:l||i|a|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP sávjet, próstor, rȇgija, rȇd (the tester asked for redu)
    "s/a:vjet||a|u|om|i|e|ima",
    "pr/o:stor||a|u|om|i|e|ima",
    "r^e:gij|a|e|i|u|om|ama",
    "r^e:d||a|u",
    // HJP krȃj, the noun (a tester asked for kraj long); the preposition krȁj
    // is short where the clause shows it: kraj_and_nas() of clause.rs
    "kr^a:j",
    // HJP prázan, prázna, the adverb prȃzno and the definite prȃznī
    "pr/a:zan", "pr/a:zna", "pr^a:zn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP pòzīcija; the tester: pozícija
    "poz'i:cij|a|e|i|u|om|ama",
    // HJP šȗm; šuma and šumu are also forms of šuma, "forest"
    "š^u:m",
    // HJP praznìna
    "prazn'in|a|e|i|u|om|ama",
    // HJP dísati, dȋšēm and spájati, spȃjām: the falling present (VERBS has
    // the infinitives and the verbal nouns dísanje, spájanje)
    "d^i:š|em|eš|e|emo|ete|u", "sp^a:j|am|aš|a|amo|ate|aj|ajmo|ajte",
    // A Croatian tester's list of 2026-12-08 (ISSUES.md I-35): where the
    // stress goes, and where the stressed vowel must be long, in every form.
    // HJP (checked 2026-12-09) agrees with the tester on every word.
    // HJP zapòčēti, prid. rad. zȁpočeo, prid. trp. zȁpočēt: both participles
    // on the prefix (the infinitive's entry above had given zapòčet). The
    // spelling započeti stays the infinitive, and the present keeps zapòčnem
    "z^apoč|eo|ela|elo|eli|ele|et|eta|eto|ete|etu|etom|etog|etoga|etoj|etih|etim|etima|etome|etomu",
    // HJP otkljùčati, zakljùčati (the rules read their other forms so), with
    // the passive participles ȍtključān, zȁključān
    "^otključ|an|ana|ano|ani|ane|anu|anom|anog|anoga|anoj|anih|anim|anima|anome|anomu",
    "z^aključ|an|ana|ano|ani|ane|anu|anom|anog|anoga|anoj|anih|anim|anima|anome|anomu",
    // HJP hèrōj, G herója; the tester: the other cases long on ro (heroja,
    // heroju, herojem, heroji, herojima). HJP hèrōjskī, herójstvo
    "h/eroj", "her/o:j|a|u|em|i|e|ima", "h/erojsk*", "her/o:jstv*",
    // zȇc and zȅčevi are above; the tester: zečev too on the first
    // syllable, and the possessive adjective zȅčev (not in HJP) like it
    "z^ečev||o|u|om|og|oga|oj|ome|omu|ih|im",

    // A Croatian tester's second list, 2026-12-10 (ISSUES.md I-43): copied
    // texts with the wrongly stressed words marked, and a list. The tester
    // gives the syllable, and where it must be long; HJP (checked
    // 2026-12-10) the tone, and the length under a single mark. Where the
    // tester departs from HJP a comment says so (docs/formant.md, "Stress").
    // Every form of each word; a spelling that is also a commoner word of
    // another kind is left out, and named.
    //
    // A long first syllable. HJP drúžēnje, státus, vjȇrnīk, vjȇrnica,
    // šútjeti and šútīm, šútnja
    "dr/u:ženj|e|a|u|em|ima",
    "st/a:tus||a|u|om|i|e|ima",
    "vj^e:rni|k|ka|ku|kom|ke|ci|cima|če",
    "vj^e:rnic|a|e|i|u|o|om|ama",
    "š/u:t|jeti|im|iš|i|imo|ite|e|io|jela|jelo|jeli|jele|eći",
    "š/u:tnj|a|e|i|u|o|om|ama",
    // HJP nȃprava; napravi and naprave are napraviti
    "n^a:prav|a|u|om|ama",
    // HJP zȃmjena (zamjenik is in its own entry above)
    "z^a:mjen|a|e|i|u|o|om|ama",
    // HJP strȁnka; the tester: long. stranci are the foreigners
    "str^a:nk|a|e|u|om|ama", "str^a:naka",
    "vl^a:sništv|o|a|u|om|ima",
    "s/a:vjest||i|ima", "s/a:vješću",
    // HJP právo, the noun. prava, pravo, pravu, pravom are also forms of the
    // adjective prȃv (prava stvar, u pravom trenutku): the noun wins, as for
    // every such twin; both are long, the tone differs
    "pr/a:v|o|a|u|om|ima",
    "z^a:stav|a|e|i|u|o|om|ama",
    // HJP smétati, prez. smȇtām, smétajū
    "sm/e:t|ati|ao|ala|alo|ali|ale|anje|ajući",
    "sm^e:t|am|aš|a|amo|ate", "sm/e:taju",
    // HJP jȃk, odr. jȃkī; jako, the adverb, is left as it was
    "j^a:k||a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP nápad. napada is also the present of napádati (HJP nàpadām):
    // the noun wins, but after an object clitic it is the verb (On me
    // napada; homographs() in clause.rs)
    "n/a:pad||a|u|om|i|e|ima",
    // HJP prȃvda, prȃvdati (se), prȃvdām, prȃvdānje (four letters past the
    // stem, which a stem does not reach)
    "pr^a:vd*", "pr^a:vda:nj|e|a|u|em|ima",
    // HJP spȏl, N mn spólovi
    "sp^o:l||a|u|om", "sp/o:lov|i|a|e|ima",
    "b/u:đenj|e|a|u|em|ima",
    "m/r:žnj|a|e|i|u|o|om|ama",
    // HJP mȋr; u míru by the locative rule (clause.rs)
    "m^i:r||a|u|om",
    "n/a:lik",
    // HJP hrábar, odr. hrȃbrī, hrȃbro
    "hr/a:bar", "hr^a:br|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "j/u:h|a|e|i|u|o|om|ama", "j/u:si",
    // HJP pȗst; pusti and puste are pustiti
    "p^u:st||a|o|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP révan, odr. rȇvnī
    "r/e:van", "r^e:vn|o|a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // drȃg: the forms the entries above lack
    "dr^a:g|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d^a:van", "d^a:vn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:rod||a|u|om|e|i|ima",
    "l/o:pov||a|u|om|e|i|ima|če",
    // HJP krȋž, G kríža, N mn kríževi; krížati, prez. krȋžām, krížajū
    "kr^i:ž", "kr/i:ž|a|u|em|evi|eva|eve|evima",
    "kr/i:ža|ti|o|la|lo|li|le|nje|nja|nju|njem|jući",
    "kr^i:ž|am|aš|amo|ate", "kr/i:žaju",
    // HJP rúka, D L rúci
    "r/u:ci",
    // HJP čȋn, N mn čȉnovi
    "č^i:n||a|u|om", "č^inov|i|a|e|ima",
    "k^r:vn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP glȅžanj; the tester: long
    "gl^e:žanj", "gl^e:žnj|a|u|em|evi|eva|eve|evima",
    // HJP pláćati, gl. im. pláćānje
    "pl/a:ćanj|e|a|u|em|ima",
    "št/e:dnj|a|e|i|u|o|om|ama",
    // HJP cȋlj, N mn cȉljevi
    "c^i:lj||a|u|em", "c^iljev|i|a|e|ima",
    "r/a:zvoj||a|u|em|i|e|ima",
    // HJP rázlika (razlikovati and razlikuje are their own)
    "r/a:zlik|a|e|u|om|ama", "r/a:zlici",
    "rj^e:čni|k|ka|ku|kom|ke|ci|cima|če",
    "pr/i:rod|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "f/a:z|a|e|i|u|om|ama",
    // HJP kȏd, N mn kódovi; kod alone is the preposition
    "k^o:d|a|u|om", "k/o:dov|i|a|e|ima",
    // HJP grȃd; u grádu by the locative rule
    "gr^a:d|a|u|om",
    //
    // The stress later in the word. HJP opásnōst, svjetonázor, prímjerak
    // (G prímjērka), pojedínac (N mn pojedínci) beside pojedìnačan
    "op/a:snost*", "op/a:snošću",
    // HJP krìtērij; the tester: kritérij, in every case
    "krit/e:rij*",
    // HJP svjetonázor; the noun's forms only (a stem would take
    // svjetonazorski and not svjetonazorskih)
    "svjeton/a:zor||a|u|om|i|e|ima",
    "pr/i:mjer|ak|ka|ku|kom|ci|ke|cima|aka",
    "pojed/i:n|ac|ca|cu|cem|ci|ce|cima",
    "pojed/inačan", "pojed/inačn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "kom/unjar|a|e|i|u|o|om|ama",
    // HJP ȕstāštvo; the tester: ustàštvo
    "ust/aštv|o|a|u|om",
    // HJP vjerodòstōjan, vjerodostójnōst; the tester: vjerodòstojnost
    "vjerod/ostojan",
    "vjerod/ostojn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima|ost|osti|ošću|ostima",
    "sirom/a:štv|o|a|u|om",
    // HJP raspolágati, gl. im. raspolágānje
    "raspol/a:ganj|e|a|u|em|ima",
    "simb/olik|a|e|u|om|ama", "simb/olici",
    // HJP rekvìzīt, G rekvizíta; the tester: rekvizít, as the other cases
    "rekviz/i:t||a|u|om|i|e|ima",
    // HJP prepoznávati, prez. prepòznajēm
    "prep/oznaj|em|eš|e|emo|ete|u|ući",
    // HJP jùnāk, G junáka, N mn junáci; junáštvo
    "jun/a:k|a|u|om|e", "jun/a:c|i|ima",
    "jun/a:štv|o|a|u|om",
    // HJP nostàlgičār, jugonostàlgičār
    "nost/algičar||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama",
    "jugonost/algičar||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama",
    "etik/e:t|a|e|i|u|om|ama",
    "reč/enic|a|e|i|u|o|om|ama",
    "ev/anđelj|e|a|u|em|ima",
    // HJP rùkāv, G rukáva (the stem r/u:k* above would take rukav)
    "r/ukav", "ruk/a:v|a|u|om|i|e|ima",
    "dobr/ot|a|e|i|u|o|om|ama",
    // komentarisati, which HJP lacks, like komentírati
    "koment/ariš|em|eš|e|emo|ete|u|ući", "koment/arisa|ti|o|la|lo|li|le|nje",
    // HJP kavàna, G mn kavánā
    "kav/an|a|e|i|u|o|om|ama",
    // HJP ȕdobnōst; the tester: udóbnost
    "ud/o:bnost*", "ud/o:bnošću",
    "pjev/ačic|a|e|i|u|o|om|ama",
    "pol/itičar||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama",
    // HJP mjènjāčnica; the tester: mjenjàčnica
    "mjenj/ačnic|a|e|i|u|om|ama",
    // HJP varìjanta; the tester: varijànta
    "varij/ant|a|e|i|u|om|ama", "varij/anata",
    "in/ačic|a|e|i|u|om|ama",
    // HJP nedostátak, N mn nedostáci, G mn nedòstātākā; the tester:
    // nedostátaka
    "nedost/a:t|ak|ka|ku|kom|ke|aka", "nedost/a:c|i|ima",
    // HJP karàkter (karakterističan and the others are their own)
    "kar/akter||a|u|om|i|e|ima",
    // HJP potròšnja; the tester: long
    "potr/o:šnj|a|e|i|u|om|ama",
    // HJP fònēm, G fonéma; slògān, G slogána
    "f/onem", "fon/e:m|a|u|om|i|e|ima",
    "sl/ogan", "slog/a:n|a|u|om|i|e|ima",
    // HJP preùzimati, gl. im. preùzimānje; nestabílnōst; božànskī;
    // samopròglāšen; anksióznōst
    "pre/uzimanj|e|a|u|em|ima",
    "nestab/i:lnost*", "nestab/i:lnošću",
    "bož/ansk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "samopr/oglašen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "anksi/o:znost*", "anksi/o:znošću",
    //
    // A short first syllable. HJP ȁnksiōzan, V gȍspodo, vjȅrojātno,
    // nàtjecānje, tràgēdija, bȅzgraničan, pȍdržān (podŕžati), pȁrametar,
    // cèntimetar: the entries of the list of common words above had
    // gospòdo, vjeròjatno, centìmetar
    "^anksioz|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "g^ospodo",
    "vj^erojat|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "n/atjecanj|e|a|u|em|ima",
    // HJP tràgēdija; the noun's forms only (a stem would take tragedijski
    // and not tragedijskog)
    "tr/age:dij|a|e|i|u|o|om|ama",
    "b^ezgranič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "p^održan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p^aramet|ar|ra|ru|rom|ri|re|rima|ara",
    "c/entimet|ar|ra|ru|rom|ri|re|rima|ara",
    // HJP pročìtati, pročìtām, imp. pročìtāj; the tester: pròčitajte, so
    // the imperative alone (the present as HJP has it)
    "pr/očitaj||te|mo",
    // HJP nijèdan; the tester: nìjedan (ISSUES.md I-44)
    "n/ijed|an|na|no|nog|noga|nom|nome|nomu|noj|nu|ni|ne|nih|nim|nima|anput",
    // HJP pokušávati, prez. pokùšāvām, pokušávajū: the -av- present's rule gave
    // pokušávām
    "pok/ušav|am|aš|a|amo|ate", "pokuš/a:vaju",
    // HJP zamíšljati, prez. zàmīšljām, zamíšljajū
    "zam/i:šlja|ti|o|la|lo|li|le|nje|nja|nju|njem",
    "z/amišlj|am|aš|a|amo|ate", "zam/i:šljaju",
    // HJP nàvirati, prez. nàvirēm
    "n/avir|ati|ao|ala|alo|ali|ale|em|eš|e|emo|ete|u|anje",
    // HJP kȁmenovati, prez. kȁmenujēm; the tester's kamenjuju beside it
    "k^amenov|ati|ao|ala|alo|ali|ale|anje|anja", "k^amenuj|em|eš|e|emo|ete|u|ući",
    "k^amenj|uju|ujem|uješ|uje|ujemo|ujete|evati|evao|evala|evali",
    // HJP prikòvati, prez. prìkujēm, prid. trp. prȉkovān; the tester:
    // prìkovale
    "pr/ikov|ao|ala|alo|ali|ale", "pr/ikuj|em|eš|e|emo|ete|u",
    "pr^ikovan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The tester: Severína (tables/persons.txt), so her possessive
    // Severínin
    "sever/i:nin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // The same tester, 2026-12-10, afternoon (ISSUES.md I-48): ljubímci and
    // nárudžba, long, in every form. HJP and Školski rječnik give the rising
    // tone: ljubímac, G ljubímca, N mn ljubímci; they move the vocative and
    // the genitive plural to the first syllable (V ljȕbīmče, G mn
    // ljùbīmācā), which the tester's every form does not. Exact forms: a
    // stem would take the verb's ljubim, ljubimo (ljȗbīm)
    "ljub/i:m|ac|ca|cu|cem|ci|ce|cima|aca", "ljub/i:mče",
    // HJP, Školski ljubìmica, G mn ljubìmīcā: the feminine, which the
    // default had on the first syllable too
    "ljub/imic|a|e|i|u|o|om|ama",
    // HJP, Školski nárudžba, G nárudžbē, G mn nárudžābā / nárūdžbā /
    // nárudžbī; narudžbenica, which the default had on the first
    // syllable, is narudžbènica in HJP
    "n/a:rudžb|a|e|i|u|o|om|ama", "n/a:rudžaba",
    "narudžb/enic|a|e|i|u|o|om|ama",

    // The maintainer, 2026-12-10, evening (ISSUES.md I-49): pozórnost, the
    // second syllable, a long o. HJP and Školski rječnik: pozórnōst, G
    // pozórnosti, I pozórnošću / pozórnosti, the rising tone; nepozórnōst
    // the same. pozornica, which the default had on the first syllable
    // too, is pozórnica, G mn pozórnīcā in both (the stage; Školski's
    // pòzōrnica, a woman of the rank pozornik, is rare). The adjective
    // stays on the first syllable (HJP pózōran, Školski pòzōran)
    "poz/o:rnost||i|ima", "poz/o:rnošću",
    "nepoz/o:rnost||i|ima", "nepoz/o:rnošću",
    "poz/o:rnic|a|e|i|u|o|om|ama",

    // The Croatian tester's fourth list, 2026-12-11 (ISSUES.md I-51), and the
    // words they heard wrong while Laprdus read them the questions file of
    // 2026-12-10 (answer 17); every form. The tone is HJP's (looked up
    // 2026-12-11); where the tester wants a long vowel HJP has short, a
    // short falling becomes long falling, a short rising long rising.
    // HJP grȏzan, grȏzno; zgròziti, prid. trp. zgrȍžen (the tester: long)
    "gr^o:z|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima",
    "zgr^o:žen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima",
    // HJP elìpsa; náslov; násīlje; téma
    "el/ips|a|e|i|u|o|om|ama",
    "n/a:slov||a|u|om|i|e|ima",
    "n/a:silj|e|a|u|em|ima",
    "t/e:m|a|e|i|u|o|om|ama",
    // HJP pȍvijēst (the tester: long); stvȃran, stvȃrno
    "p^o:vijest||i|ima", "p^o:viješću",
    "stv^a:r|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima",
    // HJP túga had been the entry: the tester heard it neither long nor on
    // the first syllable, as the rising peak falls on -ga; the falling tone
    // keeps the peak on tu (a question for the tester)
    "t^u:g|a|e|u|om|ama", "t^u:zi",
    // Kristijan (Krìstijan, the table of names) in every form, at the head
    // of a clause too, where the female name kristijána (the shared part)
    // had read Kristijana; the female name reads so now as well (a question
    // for the tester); and the possessive Krìstijanov
    "kr/istijan||a|u|om|e|i|ima",
    "kr/istijanov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP pózōran (the definite pòzōrnī), the tester: long in every form
    "p/o:zor|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima",
    // HJP prídjev, pádež, náziv, dátīv
    "pr/i:djev||a|u|om|i|e|ima",
    "p/a:dež||a|u|em|i|e|ima",
    "n/a:ziv||a|u|om|i|e|ima",
    "d/a:tiv||a|u|om|i|e|ima",
    // HJP nàglāšen, ùgrāđen: the passive participles' adjectives
    "n/aglašen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima",
    "/ugrađen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima",
    // HJP ȍblīk, N mn ȍblīci; the tester oblíci: the plural only, the
    // maintainer's decision of 2026-12-11 (the singular stays òblik)
    "obl/i:c|i|ima", "obl/i:ke",
    // HJP nijedànpūt (the tester: on dan); Croatian's nìjedan stays
    "nijed/anput",
    // HJP dȍpuna; pòpis, òpis (the tester: long); prímjer; množìna
    "d^opun|a|e|i|u|o|om|ama",
    "p/o:pis||a|u|om|i|e|ima",
    "/o:pis||a|u|om|i|e|ima",
    "pr/i:mjer||a|u|om|i|e|ima",
    "množ/in|a|e|i|u|o|om|ama",
    // HJP ȅlementāran (it had been on the a)
    "^elementar|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima",
    // HJP stránac, N mn stránci, G mn strȃnācā; stranci is also the dative
    // of stranka (strȃnka): the tester, long on the first syllable
    "str/a:n|ac|ca|cu|cem|ci|ce|cima", "str^a:naca",
    // The names of the cases on the first syllable: HJP gȅnitīv, ȁkuzatīv,
    // lȍkatīv, vȍkatīv, nȍminatīv; instrumental, which HJP has on the
    // first syllable (ȉnstrumentāl), on the third, as the tester said and
    // the rules read it
    "g^enitiv||a|u|om|i|e|ima",
    "^akuzativ||a|u|om|i|e|ima",
    "l^okativ||a|u|om|i|e|ima",
    "v^okativ||a|u|om|i|e|ima",
    "n^ominativ||a|u|om|i|e|ima",
    "instrum/ental||a|u|om|i|e|ima",

    // The Croatian tester, 2026-12-10, answer 17 (ISSUES.md I-52): vremena
    // and imena on the first syllable in the genitive singular, on the
    // second in the plural. HJP vrijéme, G vrȅmena, N pl vremèna, G pl
    // vreména; ȉme, G ȉmena, N pl imèna, G pl iména. The singular here;
    // homographs() in clause.rs reads the plural where the clause shows it
    "vr^emen|a|u|om", "vrem/enima",
    "^imen|a|u|om", "im/enima",

    // The adjective prȃvī (HJP, long falling) in the forms no noun or verb
    // shares; prava, pravo, pravu, pravom are the noun's (above) unless
    // homographs() in clause.rs finds the noun they agree with (ISSUES.md
    // I-53); pravi, prave, pravim, also forms of praviti, stay as they were
    "pr^a:v|og|oga|ome|omu|oj|ih",

    // The Croatian tester, 2026-12-11, evening (ISSUES.md I-57): nápredak,
    // nápretka, long on the first syllable, and pakéta, long on the second,
    // in every form. HJP and Školski rječnik: nàpredak, G nàpretka, N mn
    // nàpreci / nàpretci, G mn nàpredākā, short rising: the tester's
    // syllable, with the length they ask for and the dictionaries' rising
    // tone. Exact forms: a stem napred- would take nàpredan, nàpredovati
    "n/a:pred|ak|aka", "n/a:pretk|a|u|om|e",
    "n/a:pretc|i|ima", "n/a:prec|i|ima",
    // HJP and Školski nàpredovati, nàpredujēm, nàpredovao, nàpredovānje:
    // the first syllable in every form, which the rule for -ovati
    // (ov_verb() in stress.rs) had on the o (napredòvati, napredòvao); the
    // present already read nàpredujem. As vjȅrovati and ljȅtovati above
    "n/apredov*", "n/apredovanj*", "n/apredov|asmo|aste|aćeš|aćemo|aćete|avši",
    // HJP and Školski pàkēt, G pakéta, N mn pakéti, G mn pakétā: the bare
    // paket stays pàket, the default's reading (the maintainer's decision),
    // the forms with an ending pakéta; pakètić, which the default had on
    // the first syllable, as the two dictionaries have it. pàkētnī stays
    "pak/e:t|a|u|om|i|e|ima",
    "pak/etić||a|u|em|i|e|ima",

    // The Croatian tester's fifth list, 2026-12-15 (ISSUES.md I-58;
    // docs/formant.md, "Stress"), every form of each word. The tester gives
    // the syllable and, with a double mark, the length; HJP and Školski
    // rječnik (looked up 2026-12-15) the tone, and the length under a single
    // mark. Where the tester wants a long vowel the dictionaries have short,
    // a short falling becomes long falling, a short rising long rising. A
    // comment says where the tester's syllable is not the dictionaries'. The
    // verbs are in verbs.rs, the names in tools/formant/persons.tsv.
    //
    // A long first syllable, as in HJP or Školski: fókus (Školski fȏkus),
    // jȃko, jávljānje, náredba, nástup, póziv, prégled, préglednīk, prékid,
    // príručnīk, prístup, próred, svójstvo (G mn svȏjstāvā), tvórnica,
    // tvórničkī, únos, vláda, zȃbrana, záglāvlje, zápis, zápisnīk, rȃsprava.
    // unosi and unose are also the present of unositi and are left out
    "f/o:kus||a|u|om|i|e|ima",
    "j^a:ko",
    "j/a:vljanj|e|a|u|em|ima",
    "n/a:redb|a|e|i|u|o|om|ama", "n/a:redaba",
    "n/a:redben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nen/a:redben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:stup||a|u|om|i|e|ima",
    "p/o:ziv||a|u|om|i|e|ima",
    "pr/e:gled||a|u|om|i|e|ima",
    "pr/e:gledni|k|ka|ku|kom|ke|ci|cima|če",
    "pr/e:kid||a|u|om|i|e|ima",
    "pr/i:ručni|k|ka|ku|kom|ke|ci|cima|če",
    "pr/i:stup||a|u|om|i|e|ima",
    "pr/o:red||a|u|om|i|e|ima",
    "sv/o:jstv|o|a|u|om|ima", "svojst/a:va",
    "tv/o:rnic|a|e|i|u|o|om|ama", "tv/o:rničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/u:nos||a|u|om|ima",
    "vl/a:d|a|e|i|u|o|om|ama",
    "z^a:bran|a|e|i|u|o|om|ama",
    "z/a:glavlj|e|a|u|em|ima",
    "z/a:pis||a|u|om|i|e|ima",
    "z/a:pisni|k|ka|ku|kom|ke|ci|cima|če",
    "r^a:sprav|a|e|i|u|o|om|ama",
    // HJP nȋz, N mn nízovi; plȃn, N mn plȁnovi (the tester marked the
    // singular); mȃlj, G málja; pȗt, G púta, N mn pútevi, pútovi. niz is the
    // noun unless clause.rs finds the preposition (niz stepenice)
    "n^i:z||a|u|om", "n/i:zov|i|a|e|ima",
    "pl^a:n||a|u|om", "pl^anov|i|a|e|ima",
    "m^a:lj", "m/a:lj|a|u|em|evi|eva|eve|evima",
    "p^u:t", "p/u:t|a|u|em|om|i|ima|evi|eva|eve|evima|ovi|ova|ove|ovima",
    // HJP glȗh, glȗp, odr. glȗhī, glȗpī, but glúha, glúpa
    "gl^u:h||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gl/u:ha",
    "gl^u:p||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gl/u:pa",
    // HJP svȏm, svȏg(a); Školski mȏg(a), mȏm(u/e), tvȏg(a), tvȏm(u/e)
    "sv^o:|m|me|mu|g|ga", "m^o:|m|me|mu|g|ga", "tv^o:|m|me|mu|g|ga",
    // HJP pláća, the noun; pláćati, prez. plȃćām. plaća is both, the
    // noun's tone (the maintainer: both long)
    "pl/a:ć|a|e|i|u|o|om|ama",
    "pl^a:ć|am|aš|amo|ate|aj|ajmo|ajte",
    // HJP prȍvjera, the noun, whose provjere is also pròvjeriti's third
    // person plural: it stays short, beside the tester's próvjeriti
    "pr^ovjer|a|e|u|o|om|ama",
    // HJP jȃvljām, prȋmām, gnjȃvīm, vlȃdām, tȋčēm, prȏći prȏđēm próđi: the
    // falling presents (VERBS has the infinitives)
    "j^a:vlj|am|aš|a|amo|ate|aj|ajmo|ajte",
    "pr^i:m|am|aš|a|amo|ate|aj|ajmo|ajte",
    "gnj^a:v|im|iš|imo|ite|e", "gnj/a:vljenj|e|a|u|em",
    "vl^a:d|am|aš|amo|ate|aj|ajmo|ajte",
    "vl/a:dajuć|i|a|e|eg|ega|em|emu|oj|om|u|ih|im|ima",
    "t^i:č|em|eš|e|emo|ete|u",
    "pr^o:ći", "pr^o:đ|em|eš|e|emo|ete|u", "pr/o:đi||te|mo",
    //
    // A long first syllable where the dictionaries have it short: HJP bòja,
    // lȁžan (làžna), nàpredan, pòdrūčje, prèzime (N mn prezimèna)
    "b/o:j|a|e|i|u|o|om|ama",
    "l^a:žan", "l/a:žna", "l^a:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:pred|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "p/o:dručj|e|a|u|em|ima",
    "pr/e:zime", "pr/e:zimen|a|u|om|ima",
    // HJP rȕkujēm (Školski rùkujēm): long falling, since the long rising
    // rúkuje was heard on the next syllable (as tuga, I-51)
    "r^u:kuj||em|eš|e|emo|ete|u|ući|mo|te",
    //
    // A short first syllable: HJP djȅlomično, nȅpravīlan, nȅsebičan,
    // òstālī, ìzgrāđen, ùpīsān (the tester marks its long i too), prilàgođen,
    // lìvada, ùnutar, kòliko (Školski; HJP kolìko), tàlent or tàlenat,
    // sȕdbina (Školski sudbìna), Kìnēz, G Kinéza
    "dj^elimič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "n^epravil|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "n^esebič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "/ostal|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/izgrađen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/ivad|a|e|i|u|o|om|ama",
    "/unutar",
    "k/oliko",
    "t/alent||a|u|om|i|e|ima", "t/alenat", "t/alenata",
    "s^udbin|a|e|i|u|o|om|ama", "s^udbinsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k/inez", "kin/e:z|a|u|om|i|e|ima",
    //
    // Later in the word, as in the dictionaries: algorìtam, logarìtam,
    // cìtāt citáta, definícija, dobrodòšlica, funkcionálnōst, jednàdžba (G mn
    // jednàdžābā), kandìdāt kandidáta, katastrófa, koordináta, performànsa,
    // pogòtovo, poslùžitelj, upràvitelj, podrazùmijēvām, podrazùmijēvān (also
    // written without the i), poravnánje, porinúće, poteškòća, prèčac prečàca,
    // pròmīl promíla, pròfīl profíla, prodavaònica (Školski; HJP
    // prodavaónica: the stem above), razlùčīvōst, račùnār računára, sìmbōl
    // simbóla, slabovídnōst, sljepòća, svjetlìna, tipkóvnica, uvláčēnje,
    // uređìvāčkī, upòrēdīm, zemáljā, direktȏrij
    "algor/it|am|ma|mu|mom|mi|me|mima|ama", "algor/itamsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "logar/it|am|ma|mu|mom|mi|me|mima|ama", "logar/itamsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "c/itat", "cit/a:t|a|u|om|i|e|ima",
    "defin/i:cij|a|e|i|u|o|om|ama",
    "dobrod/ošlic|a|e|i|u|o|om|ama",
    "funkcion/a:lnost||i|ima", "funkcion/a:lnošću",
    "jedn/adžb|a|e|i|u|o|om|ama", "jedn/adžaba",
    "kand/idat", "kandid/a:t|a|u|e|om|i|ima",
    "katastr/o:f|a|e|i|u|o|om|ama",
    "koordin/a:t|a|e|i|u|o|om|ama",
    "perform/ans|a|e|i|u|o|om|ama", "perform/anc|a|e|i|u|o|om|ama",
    "pog/otov|o|u",
    "posl/užitelj||a|u|em|i|e|ima", "upr/avitelj||a|u|em|i|e|ima",
    "podraz/umijev|am|aš|a|amo|ate|aj|ajte", "podrazum/ijevaju", "podraz/umijevan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "podraz/umjev|am|aš|a|amo|ate|aj|ajte", "podraz/umjevan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "poravn/a:nj|e|a|u|em|ima",
    "porin/u:ć|e|a|u|em|ima",
    "nedef/inisan*", // beside defìnisan, which the rules have
    "potešk/oć|a|e|i|u|o|om|ama",
    "pr/ečac", "preč/ac|a|u|em|i|e|ima",
    "pr/omil", "prom/i:l|a|u|om|i|e|ima",
    "pr/ofil", "prof/i:l|a|u|om|i|e|ima",
    "razl/učiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "razl/učivost||i|ima", "razl/učivošću",
    "rač/unar", "račun/a:r|a|u|om|em|i|e|ima",
    "s/imbol", "simb/o:l|a|u|om|i|e|ima",
    "slabov/i:dnost||i|ima", "slabov/i:dnošću",
    "sljep/oć|a|e|i|u|o|om|ama",
    "svjetl/in|a|e|i|u|o|om|ama",
    "tipk/o:vničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uređ/ivačk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uvl/a:čenj|e|a|u|em|ima",
    "up/ored|im|iš|imo|e",
    "zem/a:lja",
    "direkt/o:rij||a|u|em|i|e|ima",
    "pril/agođen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    //
    // Later in the word, where the tester departs from the dictionaries.
    // HJP dokùment, ekspònent, elèment in every case, G mn dòdātākā,
    // glȕhoslijēp (Školski), kònkretan, milisekùnda, òblikovānje. The bare
    // dokument and eksponent have the syllable of their other forms (the
    // maintainer, after hearing build 64), the bare element stays èlement,
    // as the tester asked on 2026-12-10 (I-43); oblika is long also in the singular (the maintainer, 2026-12-15),
    // oblik, obliku and oblikom stay on the first syllable
    "dokum/ent||a|u|om|i|e|ima", "dokum/enata",
    "ekspon/ent||a|u|om|i|e|ima", "ekspon/enata",
    "elem/ent|a|u|om|i|e|ima", "elem/enata",
    "dod/a:taka",
    "gluhosl/ije:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "konkr/et|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "milisek/u:nd|a|e|i|u|o|om|ama",
    "obl/i:ka",
    "oblikov/a:nj|e|a|u|em|ima",
    // The stem kontr'o:l* had taken kontrolira, as the stem p/auz* pauzira; the
    // present as the -irati rule has it (Školski rječnik kontròlīrām)
    "kontr/olira", "pa/uzira",

    // ---- App names the English rules stress in the middle, on the syllable
    // English has (CMUdict: N OW1 T P AE2 D, AE1 M AH0 Z AA2 N, AE1 K R AH0
    // B AE2 T; the rest are not in it), in every form: the maintainer's
    // report of 2026-12-15, ISSUES.md I-60. Amazona is left as it
    // was: it is also the river (HJP Amazòna). Mastodon is in the table of
    // names. The telegram has the accent of the app (HJP and Školski
    // rječnik tȅlegram) ----
    "n'otepad||a|u|om|i|e|ov|ima", "'amazon||u|om|ov|ova|ovo|ovi|ove|ovu|ovog|ovoj|ovom|ovih|ovim",
    "'acrobat||a|u|om", "d'eezer||a|u|om", "f'oobar||a|u|om", "p'atreon||a|u|om", "b'inance||a|u|om",
    "t^elegram||a|u|om|i|e|ima",

    // The Croatian tester's sixth list, 2026-12-17 (ISSUES.md I-76;
    // docs/formant.md, "Stress"), every form of each word, by the rules of
    // the fifth list above: the tester's syllable and, under a double mark,
    // length; the tone of HJP and Školski rječnik (looked up 2026-12-17), and
    // their length under a single mark. The verbs are in verbs.rs, navodi
    // and navode in homographs() of clause.rs.
    //
    // Long, as in the dictionaries: plȃv pláva, žȗt žúta, cȓn cŕna, slȃn
    // slána, žȋv žíva (the definite forms falling, the feminine rising, as
    // glȗh above; živi and žive, also žívjeti's, rising), zlátna zlȃtnī and
    // zlȃto (the bare zlatan, also the name Zlatan, stays), rávan rȃvnī
    // rȃvno, kváran kvȃrnī and kvȃr (kvȁrovi stays), rȃdnī, národnī,
    // rázvōjnī, préthodan, róza, žȇnka, pláža, mȇso, kȓv (kȑvi, kȑvāv stay
    // short), nȏž nóža, zȋd zȋda (zȉdovi stays), prózor, vráta, pódne
    // pódneva, príkaz (HJP; Školski prìkaz), pótez (HJP's second form beside
    // pȍtēz), dváput, tríput, zvȗčnīk, and HJP's záštitnī, záštitnīk beside
    // zȃštita
    "pl^a:v||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pl/a:va",
    "ž^u:t||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ž/u:ta",
    "c^r:n||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "c/r:na",
    "sl^a:n||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "sl/a:na",
    "ž^i:v||o|u|og|oga|om|ome|omu|oj|ih|ima", "ž/i:v|a|i|e",
    "zl/a:tna", "zl^a:tn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zl^a:t|o|a|u|om",
    "r/a:van", "r/a:vna", "r^a:vn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "kv/a:ran", "kv/a:rna", "kv^a:rn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kv^a:r||a|u|om",
    "r^a:dn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:rodn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r/a:zvojn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/e:thod|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "r/o:z|a|e|i|u|om",
    "ž^e:nk|a|e|i|u|o|om|ama",
    "pl/a:ž|a|e|i|u|o|om|ama",
    "m^e:s|o|a|u|om",
    "k^r:v",
    "n^o:ž", "n/o:ž|a|u|em|evi|eva|eve|evima",
    "z^i:d||a|u|om",
    "pr/o:zor||a|u|om|i|e|ima",
    "vr/a:t|a|ima",
    "p/o:dne", "p/o:dnev|a|u|om|ima",
    "pr/i:kaz||a|u|om|i|e|ima",
    "p/o:tez||a|u|om|i|e|ima",
    "dv/a:put", "tr/i:put",
    "zv^u:čni|k|ka|ku|kom|ke|ci|cima|če",
    "z/a:štitn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/a:štitni|k|ka|ku|kom|ke|ci|cima|če",
    // The falling presents of HJP's dávati dȃjēm, skákati skȃčēm, skrétati
    // skrȇćēm, prúžati prȗžām, sáditi sȃdīm, kváriti kvȃrīm and ráditi
    // rȃdīm (VERBS has the infinitives; radi was long rising and is on the
    // list again, as rúkuje was). prèskāčēm beside preskákati
    "d^a:j|em|eš|e|emo|ete|u",
    "sk^a:č|em|eš|e|emo|ete|u",
    "skr^e:ć|em|eš|e|emo|ete|u",
    "pr^u:ž|am|aš|a|amo|ate|aj|ajmo|ajte",
    "s^a:d|im|iš|i|imo|e",
    "kv^a:r|im|iš|i|imo|e",
    "r^a:d|im|iš|i|imo",
    "pr/eskač|em|eš|e|emo|ete|u",
    // sàdržī is no command (Sadrži oglase), and òtvorīm, zàtvorīm have the
    // dictionaries' accent; òtvoren has it since the queue of 23 December, below
    "s/adrži", "/otvor|im|iš|imo", "z/atvor|im|iš|imo",
    // The command like izgòvārām (the maintainer, 26 December 2026, I-58)
    "izg/ovaraj||mo|te",
    //
    // Long where the dictionaries have a short vowel: smȅđ, sùnčan, tàblica
    "sm^e:đ||a|e|i|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "s/u:nčan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t/a:blic|a|e|i|u|o|om|ama",
    //
    // Another syllable, as in the dictionaries: motòrika, vjetròvit,
    // povjetárac (G mn povjètārācā), palačínka (G mn palàčīnākā), smanjénje,
    // jedànpūt, sìstēm sistéma, razìna (Školski; HJP ràzina), kùhača (HJP;
    // Školski kȕhača), prèvođēnje and nàvođēnje, lȉmūn lȉmūna (Školski)
    "mot/orik|a|e|u|o|om", "mot/orici",
    "vjetr/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "povjet/a:r|ac|ca|cu|cem|ci|ce|cima", "povj/etaraca",
    "palač/i:nk|a|e|i|u|o|om|ama", "pal/ačinaka",
    "smanj/e:nj|e|a|u|em|ima",
    "jed/anput",
    "sist/e:m|a|u|om|i|e|ima",
    "raz/in|a|e|i|u|o|om|ama",
    "k/uhač|a|e|i|u|o|om|ama",
    "pr/evođenj|e|a|u|em|ima", "n/avođenj|e|a|u|em|ima",
    "l/imun||a|u|om|i|e|ima",
    // The genitive plural of a noun in -kt keeps its syllable (HJP ìnsekt,
    // G mn ìnsekātā; àspekt, èfekt, dèfekt, dijàlekt, kònflikt, arhìtekt,
    // intèlekt): the default read them like kandidáta
    "/insekata", "/aspekata", "/efekata", "d/efekata", "dij/alekata", "k/onflikata", "arh/itekata",
    "int/elekata",
    //
    // Where the tester departs from the dictionaries: pokrétanje, long on its
    // second syllable (HJP and Školski pòkretānje), and with it okrétanje
    // (HJP okrétati; Školski òkretānje), skrétanje (both), zakrétanje and
    // preokrétanje (HJP zàkretati, preòkretati)
    "pokr/e:tanj|e|a|u|em|ima", "okr/e:tanj|e|a|u|em|ima", "skr/e:tanj|e|a|u|em|ima",
    "zakr/e:tanj|e|a|u|em|ima", "preokr/e:tanj|e|a|u|em|ima",

    // nȅdāvan (HJP), which the new stem of dávati would read as ne- and a
    // participle (the review of the round, 2026-12-17)
    "n'edavan",

    // emodži, which the bundled dictionary writes for emoji in its case
    // forms (a Croatian tester, 2026-12-17, ISSUES.md I-77): on the o in
    // every form, emòdži, where English has it (the rules had the bare word
    // on its first syllable and its other forms on the second)
    "em'odži||ja|ju|jem|ji|je|jima",

    // The accent queue of 21 December 2026 (ISSUES.md I-78; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, the tone and the length
    // of Školski rječnik and Wiktionary (looked up that day), without the
    // unstressed length. restòran restorána, bankárstvo, náslovnī, sȑdačan
    // (srdàčnijī stays with the rule), rȅdovan (redòvit is another word),
    // smȃtrām beside smátrati (VERBS). Against the dictionaries, as marked:
    // međuvrèmena, međuvrèmenu (they have međùvremena, and međuvremèna in
    // the plural). uobìčajen as they have it (uobìčājen), the maintainer's
    // correction of 23 December; the queue had it on the long a
    "rest/oran", "restor/a:n|a|u|om|e|i|ima",
    "bank/a:rstv|o|a|u|om|ima", "bank/a:rstava",
    "n/a:slovn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s^rdačan", "s^rdačn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r^edovan", "r^edovn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uob/ičajen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "neuob/ičajen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uob/ičajenost||i", "uob/ičajenošću", "neuob/ičajenost||i", "neuob/ičajenošću",
    "međuvr/ije:me", "međuvr/e:me", "međuvr/emen|a|u|om|ima",
    // the pie pȉta in its other cases (pita itself: pita_is_a_pie() of clause.rs;
    // piti and pitom are also to drink and tame)
    "p^it|e|u|ama",
    "sm^a:tr|am|aš|a|amo|ate|aj|ajmo|ajte", "sm^a:tran||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // The accent queue of 22 December 2026 (ISSUES.md I-79; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, the tone of Školski
    // rječnik (looked up that day), without the unstressed length.
    // opravdánje, ravnoprávnost, táma, dáma, hidraùlika (and the queue's spelling hidroulika), velikòdušnost
    // (the adjective velikodùšan is another word), gostoprímstvo, gostoljùbiv
    // (exact: the comparative and gostoljubivost keep the rules), blještàvilo,
    // nàzdravljanje, nàzdravljam (only this form was marked), pròveli (its
    // other forms: the second queue of 23 December, below), snijéžilo written snježilo or
    // snežilo (only this form). Against the dictionaries, as marked: domjénak
    // (dòmjenak), ambijènt with the stress on its last syllable (ambìjent;
    // the tone rule makes it rising), pážnja (pàžnja), spróvod (spròvod; not
    // sprovodi and sprovode, which are also sprovoditi), and svježìna, which
    // none of them has
    "opravd/a:nj|e|a|u|em|ima",
    "ravnopr/a:vnost||i", "ravnopr/a:vnošću",
    "t/a:m|a|e|i|u|om|ama", "d/a:m|a|e|i|u|om|ama",
    "domj/e:n|ak|ka|ku|kom|ci|ke|cima|aka",
    "ambij'ent", "ambij/ent|a|u|om|i|e|ima", "ambij/enata",
    "hidra/ulik|a|e|u|om", "hidra/ulici", "hidro/ulik|a|e|u|om", "hidro/ulici",
    "velik/odušnost||i", "velik/odušnošću",
    "gostopr/i:mstv|o|a|u|om",
    "gostolj/ubiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p/a:žnj|a|e|i|u|o|om|ama",
    "pr/oveli",
    "spr/o:vod||a|u|om|ima",
    "snj/e:žilo", "sn/e:žilo",
    "n/azdravljanj|e|a|u|em|ima", "n/azdravljam",
    "svjež/in|a|e|i|u|om|ama", "svež/in|a|e|i|u|om|ama",
    "blješt/avil|o|a|u|om|ima", "blešt/avil|o|a|u|om|ima",
    // posjeti, posjete, poseti, posete are also the noun's plural and the
    // Serbian poseta's cases (pȍsjet, pȍsēta), the commoner words there: they
    // stay on their first syllable as they were, beside pòsjetiti in VERBS
    "p'osjet|i|e", "p'oset|i|e",
    // the passive ùskrāćen of Školski rječnik, beside uskrátim in VERBS
    "/uskraćen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // The accent queue of 23 December 2026 (ISSUES.md I-81; docs/formant.md,
    // "Stress"): units of length and mass on their first syllable in every
    // case, as the maintainer marks them and as Školski rječnik, Hrvatski
    // mrežni rječnik and Wiktionary have them (looked up that day), without
    // the unstressed length: kȉlometar, G mn kȉlometārā, kȉlogram, G mn
    // kȉlogrāmā. The -gram rule had kilògram, the default kilòmetar and
    // decimètar, and the genitive plural was read like karáta (metára,
    // decimetára). The other cases of mȅtar were on the first already
    "m^etara",
    "k^ilomet|ar|ra|ru|rom|ri|re|rima|ara",
    "m/ilimet|ar|ra|ru|rom|ri|re|rima|ara", "d/ecimet|ar|ra|ru|rom|ri|re|rima|ara",
    "d/ekamet|ar|ra|ru|rom|ri|re|rima|ara",
    "k^ilogram||a|u|om|i|e|ima", "d/ekagram||a|u|om|i|e|ima", "m/iligram||a|u|om|i|e|ima",

    // The second accent queue of 23 December 2026 (ISSUES.md I-85; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, in every form of each word,
    // the tone and the length of Hrvatski jezični portal, Školski rječnik and
    // Wiktionary (looked up that day), without the unstressed length.
    // Nouns in -a: aréna, vóžnja (the dictionaries have vòžnja), siròtinja, nóta,
    // hrána, knédla, zȃvjesa, kulìsa, kolègica, koléga, dijàspora, kasèta,
    // kazèta, náslovnica, sȇrija, avénija, emócija, námjernica and námirnica (the
    // queue writes Naamjernice; both words are long), orànica, zȃbava, kolùmna,
    // turnéja, magnézija, dijagnóza, zȃliha, Hrvàtica, gostióna. hrani is also
    // the verb's and stays; zabavi and zabave by the clause (clause.rs)
    "ar/e:n|a|e|i|u|o|om|ama", "v/o:žnj|a|e|i|u|o|om|ama", "sir/otinj|a|e|i|u|o|om|ama", "n/o:t|a|e|i|u|o|om|ama",
    "hr/a:n|a|e|u|o|om|ama", "kn/e:dl|a|e|i|u|o|om|ama", "kn/e:dlima", "z^a:vjes|a|e|i|u|o|om|ama",
    "z^a:ves|a|e|i|u|o|om|ama", "kul/is|a|e|i|u|o|om|ama", "kol/egic|a|e|i|u|o|om|ama", "kol/e:g|a|e|i|u|o|om|ama",
    "dij/aspor|a|e|i|u|o|om|ama", "kas/et|a|e|i|u|o|om|ama", "kaz/et|a|e|i|u|o|om|ama",
    "n/a:slovnic|a|e|i|u|o|om|ama", "s^e:rij|a|e|i|u|o|om|ama", "av/e:nij|a|e|i|u|o|om|ama",
    "em/o:cij|a|e|i|u|o|om|ama", "n/a:mjernic|a|e|i|u|o|om|ama", "n/a:mernic|a|e|i|u|o|om|ama",
    "n/a:mirnic|a|e|i|u|o|om|ama", "or/anic|a|e|i|u|o|om|ama", "z^a:bav|a|e|i|u|o|om|ama", "kol/umn|a|e|i|u|o|om|ama",
    "turn/e:j|a|e|i|u|o|om|ama", "magn/e:zij|a|e|i|u|o|om|ama", "dijagn/o:z|a|e|i|u|o|om|ama",
    "z^a:lih|a|e|i|u|o|om|ama", "hrv/atic|a|e|i|u|o|om|ama", "gosti/o:n|a|e|i|u|o|om|ama",
    "kup/ovin|a|e|i|u|o|om|ama", "z^ahval|a|e|i|u|o|om|ama",
    // Masculine nouns: nápor, názor (and Názor, Názorova ulica), dátum, súsjed
    // and súsjeda, siròmah siromáha, pr̀vak prváci, bùtik butíka butíci (the long
    // i as marked; HJP has bùtik), arsènal arsenála, gènerāl generála, kòstim
    // kostíma, pìjun pijúna, bȏd with bódovi (HJP), počétaka as marked,
    // šampánjac, mlàdenac mlàdenci, ugòstitelj, debitànata
    "n/a:por||a|u|e|om|i|ima", "n/a:zor||a|u|e|om|i|ima", "n/a:zorov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d/a:tum||a|u|e|om|i|ima", "s/u:sjed||a|u|e|om|i|ima|o|ama", "s/u:sed||a|u|e|om|i|ima|o|ama", "sir/omah",
    "sirom/a:h|a|u|om|e", "sirom/a:s|i|ima", "s^iromaše", "p/rvak", "prv/a:k|a|u|om|e", "prv/a:c|i|ima", "p^rvače",
    "b/utik", "but/i:k|a|u|om|e", "but/i:c|i|ima", "b/utiče", "ars/enal", "arsen/a:l|a|u|om|e|i|ima", "gen/eral",
    "gener/a:l|a|u|om|e|i|ima", "k/ostim", "kost/i:m|a|u|om|e|i|ima", "p/ijun", "pij/u:n|a|u|om|e|i|ima",
    "b^o:d||a|u|om", "b/o:dov|i|a|e|ima", "šamp/a:nj|ac|ca|cu|cem|če|ce|ci|cima", "š/ampanjaca", "ml/adenac",
    "ml/aden|ca|cu|cem|če|ce|ci|cima", "ml/adenaca", "ug/ostitelj||a|u|em|e|i|ima", "poč/e:taka", "debit/anata",
    // Nouns in a consonant, neuter nouns and a plural: čȃst and strȃst with
    // částima, strástima (the locative části by the clause), požrtvóvnost,
    // kreatívnost, obrazovánje (HJP; Školski òbrazovānje), pȃmćenje, dȏba (HJP),
    // léđa, pȏst the fast (the short pȍst of the web by the clause)
    "č^a:st||i", "č^a:šću", "č/a:stima", "str^a:st||i", "str^a:šću", "str/a:stima", "požrtv/o:vnost",
    "požrtv/o:vnost|i", "požrtv/o:vnošću", "kreat/i:vnost", "kreat/i:vnost|i", "kreat/i:vnošću",
    "obrazov/a:nj|e|a|u|em|ima", "p^a:mćenj|e|a|u|em|ima", "d^o:b|a|u|om", "l/e:đ|a|ima", "p^o:st",
    // Adjectives and pronouns: nevjeròjatan (nevjeròvatan, neveròvatan), bȋvši,
    // iskljùčiv, pósljednji (long as marked; the dictionaries have pòsljednjī),
    // bezòbrazan, nárednī, dóslovan, prestrášan (like strášan), njȇn, mȏj mòja,
    // nȅzaobilazan (as marked, and as Rečnik Matice srpske has it; the Croatian
    // dictionaries have nezaobìlazan), ukràden, òtvoren. Of skup only the forms
    // that are not the noun skȕp or the verb skupiti
    "nevjer/ojatan", "nevjer/ojatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nevjer/ovatan",
    "nevjer/ovatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "never/ovatan",
    "never/ovatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b^i:vš|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima",
    "isklj/učiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/o:sljednj|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima",
    "p/o:slednj|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima", "bez/obrazan",
    "bez/obrazn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/a:redn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima|eg|em",
    "d/o:slovan", "d/o:slovn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "prestr/a:šan",
    "prestr/a:šn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nj^e:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m^o:j", "m/oj|a|e|i|u|eg|ega|em|emu|im|ih|ima|oj|om", "ukr/aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sk^u:p|o|og|oga|oj|ih", "n^ezaobilazan", "n^ezaobilazn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/otvoren||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Verbs whose forms the tables of verbs.rs do not build: trȇsti trésem; vȍzīm
    // beside vòziti; sȃnjām beside sánjati (Sanja the name by the clause); bíla,
    // bȋlo, bȋli, bȋle; pròveo, pròvela; predlážući beside prèdlažem
    "tr^e:st|i", "tr/e:s|em|eš|e|emo|ete|u|i|imo|ite|la|oh", "tr/e:sući", "tr^e:s|ao|lo|li|le",
    "tr/esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v^oz|im|iš|i|imo|ite|e",
    "v^ožen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^a:nj|am|aš|a|amo|ate", "b/i:la", "b^i:l|o|i|e",
    "pr/ove|sti|st|o|la|lo|li|le", "predl/a:žući", "objašnj/a:vaj||te|mo", "prilagođ/a:vaj||te|mo",
    // nȉkoliko, nȅkoliko; names: Lùkāč, Sára and Jȃn, Jána (HJP) at the head of a
    // clause too, Petko with a short e (the maintainer's answer; Petka by the
    // clause), Mercédes (HJP), Šenkòvski, Lȋdl, Dȁmir (HJP Dȁmīr), Matèja, Matèa
    // and Danijéla as marked (HJP has Dànijela and Daniéla)
    "n^ikoliko", "n^ekoliko", "merc/e:des||a|u|om|e|i|ima|ov", "šenk/ovsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l^i:dl||a|u|om|e|ov|ova|ovo|ovi|ove|ovu|ovom|ovoj|ovih|ovim",
    "d^amir||a|u|e|om|ov|ova|ovo|ovi|ove|ovu|ovom|ovoj|ovog|ovih|ovim", "mat/e|a|e|i|u|om", "mat/ej|a|e|i|u|o|om|ama",
    "danij/e:l|a|e|i|u|o|om|ama", "danij/e:lin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "mat/ejin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mat/ein||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p/etko", "p/etkov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l/ukač", "s/a:r|a|e|i|u|o|om", "j^a:n",
    "j/a:n|a|e|i|o",

    // The third accent queue of 23 December 2026 (ISSUES.md I-86; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, in every form of each word, the
    // tone and the length of Hrvatski jezični portal (HJP), Školski rječnik and
    // Wiktionary (looked up that day), without the unstressed length, which
    // the Serbian and the Bosnian copy have.
    // Nouns in -a: budàla (vocative bȕdalo; budala after a number, budálā, by the
    // clause), distànca (a short a, the maintainer's answer; HJP has dìstanca),
    // intíma, lùdara, tvórnica above, žèna, náučnica (long as marked; HJP and
    // Školski have nàučnica), vukojèbina, fantázija (HJP, Školski: fàntāzija),
    // osuđènica, máfija (long as marked and in Wiktionary; HJP and Školski have
    // màfija), mafijàšica, pirotèhnika. ženi is also the verb's and stays
    "bud/al|a|e|i|u|om|ama", "b^udalo", "dist/anc|a|e|i|u|o|om|ama", "int/i:m|a|e|i|u|o|om|ama",
    "l/udar|a|e|i|u|o|om|ama", "ž/en|a|e|u|om|ama", "ž^eno", "n/a:učnic|a|e|i|u|o|om|ama",
    "vukoj/ebin|a|e|i|u|o|om|ama", "fant/a:zij|a|e|i|u|o|om|ama", "osuđ/enic|a|e|i|u|o|om|ama",
    "m/a:fij|a|e|i|u|o|om|ama", "mafij/ašic|a|e|i|u|o|om|ama", "pirot/ehnik|a|e|u|o|om|ama", "pirot/ehnici",
    // Masculine nouns: blȗdnīk, nȍvinār, mȇdij, laboratȏrij (HJP's second form),
    // brȃk with brȁkovi, náučnik, Jugoslòven Jugoslovéna and the Croatian
    // Jugoslàven Jugoslavéna (HJP), zátvor (zatvori and zatvore by the clause),
    // osuđènik osuđeníka, mafijáš (stressed on its last syllable as marked; HJP
    // has mafìjāš, mafijáša), tígar (long as marked; HJP tìgar, Školski tȉgar),
    // sȋn with sȉnovi, lȋst with lȉstovi (lista, listu, listom by the clause),
    // ùpit (upita the verb by the clause), kȃt (long as marked; HJP and Školski
    // have kȁt) with kȁtovi, svjèdok svjedòka. braku and katu in the locative:
    // clause.rs
    "bl^u:dni|k|ka|ku|kom|ke|če|ci|cima", "n^ovinar||a|u|e|om|i|ima", "m^e:dij||a|u|e|em|i|ima",
    "laborat^o:rij||a|u|e|em|i|ima", "br^a:k||a|u|e|om", "n/a:učni|k|ka|ku|kom|ke|če|ci|cima", "jugosl/oven",
    "jugoslov/e:n|a|u|e|om|i|ima", "jugosl/aven", "jugoslav/e:n|a|u|e|om|i|ima", "z/a:tvor||a|u|om|ima", "osuđ/enik",
    "osuđen/i:|ka|ku|kom|ke|ci|cima", "^osuđeniče", "mafij/a:š||a|u|e|em|om|i|ima", "t/i:gar",
    "t/i:gr|a|u|e|om|i|ima|ov|ova|ovi|ove|ovu|ovo|ovom|ovog|ovih|ovim|ovima", "s^i:n||a|u|e|om", "l^i:st",
    "/upit||a|u|e|om|i|ima", "k^a:t||a|u|om", "svj/edok", "svjed/o|ka|ku|kom|ke|ci|cima", "sv/edok",
    "sved/o|ka|ku|kom|ke|ci|cima",
    // Their possessives
    "n^ovinarov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "svjed/okov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:učnikov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "bl^u:dnikov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Bȅograđanin and Bȅograđānka (HJP)
    "b^eograđan|in|ina|inu|inom|ine|i|a|e|ima", "b^eograđank|a|e|i|u|o|om|ama",
    // Neuter nouns: blȗdničenje, proročànstvo (Školski; HJP proročánstvo) with
    // proròčanstava, krílo (krila and krilo of kriti by the clause), and
    // sredstáva (Školski), also as it is misspelled in the queue
    "bl^u:dničenj|e|a|u|em|ima", "proroč/anstv|o|a|u|om|ima", "pror/očanstava", "kr/i:l|o|a|u|om|ima", "sredst/a:va",
    "sretst/a:va",
    // Adjectives: pròpao pròpala, stálan stȃlni and the adverb stȃlno, brȃčni,
    // mráčan mráčna mráčno mrȃčni (Školski), dòpušten. The dialectal nȃjte is in
    // no dictionary
    "pr/opao", "pr/opal|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st/a:lan", "st/a:lna",
    "st^a:ln|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "br^a:čn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mr/a:čan",
    "mr/a:čn|a|o", "mr^a:čn|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d/opušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n^a:jte",
    // The falling presents beside svíđati, víđati (HJP, Školski; verbs.rs)
    "sv^i:đ|am|aš|a|amo|ate|aj|ajmo|ajte", "v^i:đ|am|aš|a|amo|ate|aj|ajmo|ajte", "sv/i:đanj|e|a|u|em",
    "v/i:đanj|e|a|u|em",
    // The related words the maintainer named after it: ȉntīman, mȇdījskī,
    // blȗdnica (Školski; HJP blúdnica), jugoslòvēnskī and the Croatian
    // jugoslàvēnskī, pirotèhničār with the accent in every case (HJP G -a), as
    // tèhničār, zátvorskī, zatvorènīk zatvoreníka, and dòpustīm beside dopùstiti
    // (dopusti, dopustimo and dopustite, commands too, by the clause)
    "^intiman", "^intimn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "m^e:dijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bl^u:dnic|a|e|i|u|o|om|ama", "jugosl/ovensk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "jugosl/avensk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pirot/ehničar||a|u|e|om|i|ima",
    "z/a:tvorsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zatvor/enik", "zatvoren/i:|ka|ku|kom|ke|ci|cima", "z^atvoreniče",
    "d/opust|im|iš|imo|e",
    // The words formed from those of the queue, after HJP and Školski rječnik
    // (the maintainer's rule: related words follow trusted sources). Where the
    // mark departs from them the word follows its base: laboratórijski,
    // náučnički. Where the two disagree, Školski: svjedočànstvo (as
    // proročànstvo), pròricānje, ùzrokujēm. jugoslovénstvo is as
    // jugoslavénstvo, blȗdnički as blȗdnīk. zatvorenici by the clause
    "bl^u:d||a|u|om", "bl^u:dan", "bl/u:dna", "bl^u:dn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bl^u:dničin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "bl^u:dničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "brakol/o:mstv|o|a|u|om|ima", "brakor/a:zvodn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bud/alast||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "budal/a:štin|a|e|i|u|o|om|ama", "int/i:mnost||i|ima",
    "int/i:mnošću", "jedn/okatnic|a|e|i|u|o|om|ama", "viš/ekatnic|a|e|i|u|o|om|ama",
    "jedn/okatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "jugosl/ovenk|a|e|i|u|o|om|ama",
    "jugosl/avenk|a|e|i|u|o|om|ama", "jugoslov/e:nstv|o|a|u|om|ima", "jugoslav/e:nstv|o|a|u|om|ima",
    "kr/i:lc|e|a|u|em|ima", "kr^i:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "lab/orantic|a|e|i|u|o|om|ama",
    "laborat^o:rijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^i:šć|e|a|u|em", "l/i:stak", "l/i:stk|a|u|om",
    "l/i:stc|i|ima", "maf/ijašk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mafij/a:štv|o|a|u|om|ima",
    "mr^a:čnja|k|ka|ku|kom|ke|če|ci|cima", "mr^a:čnjačk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "mr^a:čnjaštv|o|a|u|om|ima", "mr/a:čnost||i|ima", "mr/a:čnošću",
    "n/a:učničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nedop/ustiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "novin/a:rstv|o|a|u|om|ima", "pirot/ehničark|a|e|i|u|o|om|ama", "pr/opadanj|e|a|u|em", "pr/oricanj|e|a|u|em|ima",
    "dop/u:štanj|e|a|u|em", "proroč/ansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s^i:novsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st/a:lež||a|u|e|i|om|em|ima", "st/a:lnost||i|ima",
    "st/a:lnošću", "svjedoč/anstv|o|a|u|om|ima", "svjed/očanstava", "svj/edočenj|e|a|u|em|ima",
    "tv/o:rničar||a|u|e|om|i|ima", "tv/o:rničark|a|e|i|u|o|om|ama", "/upitan",
    "/upitn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vj^e:sni|k|ka|ku|kom|ke|če|ci|cima",
    "b^eograđansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mr^a:č|im|iš|i|imo|e", "smr^a:č|im|iš|i|imo|e",
    "/uzrokuj||em|eš|e|emo|ete|u|ući|mo|te", "pro/uzrokuj||em|eš|e|emo|ete|u|ući|mo|te",
    "/uzrokovan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pro/uzrokovan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zatvor/enic|a|e|u|o|om|ama", "mult/imedij|a|e|i|u|o|om|ama", "fant/a:zijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zatvoren/ištv|o|a|u|om|ima",

    // The participles of ìzreći, òdreći, pòreći, zàreći, pròreći, ùreći and
    // dòreći (HJP): ìzrekao, òdrekao like ìzrekla, òdrekla; the rule for -ao
    // had put them on the second syllable (ISSUES.md I-89)
    "/izrekao", "/odrekao", "p/orekao", "z/arekao", "pr/orekao", "/urekao", "d/orekao",

    // lepéza (the maintainer, 23 December 2026, ISSUES.md I-90; HJP, Školski
    // rječnik), and from the same two: lèptīr, leptìrica, lèpezast, ljepòta,
    // mljekárstvo, bjelútak, with the ekavian spellings
    // lepr̀šav, not a form of a verb in -avati (HJP, Školski rječnik)
    "lep/ršav||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "lep/e:z|a|e|i|u|o|om|ama", "b/ilježenj|e|a|u|em|ima", "b/eleženj|e|a|u|em|ima", "l/epezast*", "l/eptir", "lept/iric|a|e|i|u|o|om|ama",
    "ljep/ot|a|e|i|u|o|om|ama", "lep/ot|a|e|i|u|o|om|ama", "mljek/a:rstv|o|a|u|om", "mlek/a:rstv|o|a|u|om",
    "bjel/u:t|ak|ka|ku|kom|ke", "bjel/u:|ci|cima", "bel/u:t|ak|ka|ku|kom|ke", "bel/u:|ci|cima",

    // The accent queue of 25 December 2026 (ISSUES.md I-171): the words the
    // maintainer marked and those formed from them, after HJP and Školski
    // rječnik, in every form. Longer than the dictionaries by the marks:
    // inteligéncija, napústiti and propústiti (verbs.rs). On another syllable
    // by the marks: milijárda, bosánaca, Jugoslávija, incidènt, eksperimènt,
    // statút. Where the two disagree on a word that is not in the queue,
    // Školski: vrȉsak, sȗdovi. What a spelling is by its neighbours (sâm, tê,
    // kôd, mȋsli, šȗma, vódā, nógū, rasúlo) is in clause.rs
    "t/o:rb|a|e|i|u|o|om|ama", "t/orbic|a|e|i|u|o|om|ama", "t/orbar",
    "ob/i:teljsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "tr^a:g||a|om", "tr/a:gu", "tr^agov|i|a|e|ima",
    "olimpij/a:d|a|e|i|u|o|om|ama", "b/a:k|a|e|i|u|o|om|ama", "b/a:kic|a|e|i|u|o|om|ama",
    "b/a:kin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^u:d", "s/u:d|a|u|om|ovi|ova|ove|ovima",
    "s/u:dnic|a|e|i|u|o|om|ama", "s/u:dničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s/udsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^udben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s/u:dac",
    "s/u:c|a|u|em|i|e|ima", "s/u:dc|a|u|em|i|e|ima", "s^u:če", "s^u:dče", "s^u:daca", "s/utkinj|a|e|i|u|o|om|ama",
    "s/u:di|ti|o|la|lo|li|le", "s^u:d|im|iš|i|imo|e", "s^u:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s/u:đenj|e|a|u|em|ima", "kaf/an|a|e|i|u|o|om|ama", "k/avansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k/afansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/učinak", "/učink|a|u|om|e", "/učinc|i|ima", "/učinaka",
    "učink/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/u:k|a|e|om|ama",
    "l^u:ku", "l/u:ci", "n/a:zivnik||a|u|om|e", "n/a:zivnic|i|ima", "n/a:zivniče", "šk^o:l|a|e|i|u|o|om|ama",
    "šk^o:lic|a|e|i|u|o|om|ama", "šk/olsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "škol/a:rac",
    "škol/a:rc|a|u|em|i|e|ima", "šk/olark|a|e|i|u|o|om|ama", "šk/olstv|o|a|u|om", "škol/arin|a|e|i|u|o|om|ama",
    "šk^olova|ti|la|li", "s/a:m|a|i|u|e|og|oga|om|ome|omu|oj|ih|im|ima", "sam/oć|a|e|i|u|o|om|ama",
    "vr/i:snu|ti|o|la|lo|li|le|vši", "vr/i:sni||te", "vr^i:sn|em|eš|e|emo|ete|u", "vr^isak", "vr^i:sk|a|u|om",
    "vr^iskov|i|a|e|ima", "vr/i:šta|ti|o|la|lo|li|le", "vr/i:št|im|iš|i|imo|ite|e|eći", "vr/i:štanj|e|a|u|em",
    "bos/a:naca", "b^osanče", "b/osank|a|e|i|u|o|om|ama", "š/i:ša|ti|o|la|lo|li|le|vši|ju",
    "š^i:š|am|aš|a|amo|ate|aj|ajmo|ajte", "š^i:šan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "š/i:šanj|e|a|u|em|ima", "milij/arder", "milijard/e:r|a|u|om|e|i|ima",
    "sp/a:si||ti|o|la|lo|li|le|vši|te", "sp^a:s|im|iš|imo|e", "sp^a:šen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sp^a:s||a|u|om", "sp/asitelj||a|u|em|i|e|ima", "sp/asilac", "sp/asioc|a|u|em|i|e|ima", "sp/asilaca",
    "spas/onosan", "spas/onosn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "sr^a:m||a|u|om",
    "sr/a:mi|ti|o|la|lo|li|le|te", "sr/a:m|im|iš|i|imo|e", "sram/ot|a|e|i|u|o|om|ama", "sr^amotan",
    "sr^amotn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "fin/a:l|e|a|u|em|om|i|ima", "polufin/a:l|e|a|u|em|om|i|ima",
    "f/inaln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "poluf/inaln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "niv/o|a|u|om|i|e|ima", "dipl/o:m|a|e|i|u|o|om|ama", "d/iplomsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "dipl/omat||a|u|om|e|i|ima", "žir/ij|a|u|em|i|e|ima",
    "št/e:d|jeti|jet|jela|jelo|jeli|jele|jevši|io|i|im|iš|imo|ite|e|eći|jeću|jećeš|jeće|jećemo|jećete",
    "št/e:d|eti|et|ela|elo|eli|ele|evši|eo|eću|ećeš|eće|ećemo|ećete", "št/e:đenj|e|a|u|em",
    "ušt/e:d|jeti|jet|jela|jelo|jeli|jele|jevši|io|ite|jeću|jećeš|jeće|jećemo|jećete",
    "ušt/e:d|eti|et|ela|elo|eli|ele|eo", "/ušted|im|iš|imo", "/ušteđen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "^ušted|a|e|u|om|ama", "/uštedi", "št/ediš|a|e|i|u|om|ama", "šted/ionic|a|e|i|u|o|om|ama",
    "št^e:dn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/atvoren||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "z/atvorenost", "z/atvorenost|i|ima", "z/atvorenošću", "invest/i:cij|a|e|i|u|o|om|ama",
    "invest/i:cijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "b/udžetsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "infrastrukt/u:r|a|e|i|u|o|om|ama", "infrastr/ukturn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "infrastr/ukturan", "strukt/u:r|a|e|i|u|o|om|ama", "str/ukturn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "str/ukturan", "k/onzum||a|u|om|e|i|ima", "k^onzumn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "instit/u:cij|a|e|i|u|o|om|ama", "instit/u:cijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "distrib/u:cij|a|e|i|u|o|om|ama", "distrib/u:cijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r^a:st||a|om",
    "r/a:stu", "r/a:st|em|eš|e|emo|ete", "r^a:st|i|ao|avši", "r/a:sla", "r^a:sl|o|i|e", "r/a:stući",
    "r/astuć|a|e|eg|em|u|oj|im|ih|ima", "/odrast|i|ao|avši", "odr/a:st|em|eš|e|emo|ete|u",
    "/odrasl|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/odraslost", "odr/a:sta|ti|la|lo|li|le|ju",
    "/odrast|am|aš|a|amo|ate", "odr/a:stanj|e|a|u|em", "n/arast|i|ao|avši", "nar/a:st|em|eš|e|emo|ete|u",
    "n/arasl|a|o|i|e", "/izrast|i|ao|avši", "izr/a:st|em|eš|e|emo|ete|u", "/izrasl|a|o|i|e", "p/orast|i|ao|avši",
    "por/a:st|em|eš|e|emo|ete", "p/orasl|a|o|i|e", "p^orast||a|u|om", "^uzrast||a|u|om|i|e|ima", "pr^irast||a|u|om",
    "/urast|i|ao|avši", "ur/a:st|em|eš|e|emo|ete|u", "/urasl|a|o|i|e", "pr/erast|i|ao|avši",
    "prer/a:st|em|eš|e|emo|ete|u", "pr/erasl|a|o|i|e", "/obrast|i|ao|avši", "obr/a:st|em|eš|e|emo|ete|u",
    "/obrasl|a|o|i|e", "z/arast|i|ao|avši", "zar/a:st|em|eš|e|emo|ete|u", "z/arasl|a|o|i|e", "d^a:j||mo|te",
    "n/apust|im|iš|imo|e", "n/apušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/opust|im|iš|imo",
    "pr/opušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/opust||a|u|om|e|i|ima", "st/a:bl|o|a|u|om|ima",
    "za/obić|i|", "za/obiđ|em|eš|e|emo|ete|u", "zaob/i:đ|i|imo|ite|oh", "za/obiš|ao|la|lo|li|le|avši",
    "za/obiđen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/obić|i|", "/obiđ|em|eš|e|emo|ete|u",
    "ob/i:đ|i|imo|ite|oh", "/obiš|ao|la|lo|li|le|avši", "/obiđen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr^i:ć|i|", "pr^i:đ|em|eš|e|emo|ete|u", "pr/i:đ|i|imo|ite|oh", "pr/iš|ao|la|lo|li|le|avši", "vl^a:s||i",
    "vl/a:sima", "kl^o:mp|a|e|i|u|o|om|ama",
    "ož/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "ož/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ož/i:vi|ti|la|lo|li|le",
    "/oživljen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zaž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "zaž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ž/i:vljenj|e|a|u|em",
    "naž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "naž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "už/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "už/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "saž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "saž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ž^ivost", "ž^ivahan",
    "ž^ivahn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vr/a:bac", "vr/a:pc|a|u|em|i|e|ima", "vr^a:pče", "vr^a:baca",
    "vr/apčić||a|u|em|i|e|ima", "svr/a:bac", "svr/a:pc|a|u|em|i|e|ima", "svr^a:baca", "svr^a:b||a|u|om", "sv/rbi",
    "sv/rbje|ti|la|lo", "sl/a:nac", "sl/a:nc|a|u|em|i|e|ima", "sl^a:naca", "incid/ent||a|u|om|e|i|ima", "incid/enata",
    "r^asu|o|la|li|le|vši", "r/asuti", "r^asut||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ras/u:l|o|u|om",
    "ras/u:ć|e|a|u|em", "t^oplomjer||a|u|om|e|i|ima", "t^oplomer||a|u|om|e|i|ima", "r^o:d", "r^od|a|om", "r/odu",
    "r^odov|i|a|e|ima", "r^odbin|a|e|i|u|o|om|ama", "r^odn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k^o:dn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "hipot/e:z|a|e|i|u|o|om|ama",
    "hip/otetsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "hipot/etičn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t/i:me", "nj/i:me", "t^i:m||a|u|om", "t^i:msk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "z/i:m|a|e|om|ama", "z^i:m|u|i", "z^i:msk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gr^ađevinsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gr^ađevn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "građevin/a:rstv|o|a|u|om", "stat/u:t||a|u|om|e|i|ima",
    "st^atutarn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st^atutaran", "z/o:n|a|e|i|u|o|om|ama",
    "z^o:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "intelig/e:ncij|a|e|i|u|o|om|ama", "m^i:sao", "m^i:šlju",
    "m/i:slima", "m^isl|im|iš|imo|e", "m^isli||ti|o|la|lo|li|le", "m^išljenj|e|a|u|em",
    "m/isaon||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "lj^u:d|i|e", "lj/u:dima",
    "lj/udsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/ovlač|im|iš|i|imo|e",
    "pr/ovlačen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "eksperim/ent||a|u|om|e|i|ima", "eksperim/enata",
    "^eksperimentaln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^eksperimentalan", "epiz/o:d|a|e|i|u|o|om|ama",
    "^epizodn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^epizodan", "neandert/a:lac", "neand/ertalaca",
    "neand/ertalsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s/elektor||a|u|om|e|i|ima",
    "s/elektorsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kć^i:", "kć^e:r",
    "kć^er|i|ju", "kć/erima", "kć/e:rk|a|e|i|u|o|om|ama", "kć/e:rci", "k/o:k|a|e|i|u|o|om|ama",
    "š^um|a|e|i|u|o|om|ama", "š^umsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "š^umar||a|u|om|e|i|ima",
    "š^umarsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "šum/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "š/u:mov|i|a|e|ima", "pr/epun||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/epuni|ti|o|la|lo|li|le",
    "pr/epun|im|iš", "v/od|a|e|om|ama", "v^odu",
    "v/oden|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v/odi|ti|o|la|lo|li|le|te", "v^od|im|iš|imo",
    "v^ođen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v^ođ|a|e|i|u|om|ama",
    "p/o:dzeman", "p/o:dzemn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/o:dzemlj|e|a|u|em|ima", "p^u:ž", "p/u:ž|a|u|em",
    "p/u:žev|i|a|e|ima", "m^u:ž||a|u|em", "m^užev|i|a|e|ima", "n^ogu", "n/ozi",
    "kontr/oliš|em|eš|e|emo|ete|u|i|ite", "provl/a:čenj|e|a|u|em",
    "d/a:vidov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/u:kin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m/u:jin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m/u:jov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "f/a:tin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The maintainer's rules for luka, šuma and kod (ISSUES.md I-172): what is
    // formed from šȗm after HJP (šúmovi above, šúmjeti, šúmēćī, zašúmjeti) and
    // Školski (šȗman, šumárak, šȕmor); šúmiti is in verbs.rs. barkod, in
    // neither, has the long o of bar kod.
    "š/u:mje|ti|la|lo|li|le|vši", "zaš/u:mje|ti|la|lo|li|le|vši", "š/u:meći", "š/u:mljenj|e|a|u|em",
    "š^u:man", "š^u:mn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "š^umor||a|u|om",
    "šum/a:rak", "šum/a:rk|a|u|om|e", "šum/a:rc|i|ima", "š/umaraka",
    "l/u:ki",

    // ---- The queue and the test results of 26 December 2026 (ISSUES.md I-200) ----
    // The maintainer's marks, the other forms from HJP and Školski rječnik. A
    // mark departs from both in prolaz, stupac and članak (short,
    // long in the other cases), građevina's kin, investitor, prevarant,
    // propust, žiri, mljekarnica, korištenje, ostavljanje, pokriven, umetanje
    "b^olestan", "b^olesn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "bol/esničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "br^o:d", "dn^e:vn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "dn^e:vni|k|ka|ku|kom|ke|če|ci|cima", "dn/e:vnic|a|e|i|u|o|om|ama",
    "sv^akodnevn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d/o:z|a|e|i|u|o|om|ama",
    // The participles in -ijen: HJP ispìjen, opìjen, napìjen; popijen and
    // upijen as they
    "pop/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "isp/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nap/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "op/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "up/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // kȕnē se, "they swear", by the clause
    "k/u:n|a|e|i|u|o|om|ama", "k^u:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k/u:pac", "k/u:pc|a|u|em|i|e|ima", "k^u:pče", "k^u:paca", "k/u:pčev||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l^u:d", "l/u:da", "l^u:d|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^udost||i|ima", "l^udošću",
    "l/udil|o|a|u|om|ima", "l/u:dnic|a|e|i|u|o|om|ama", "pol/u:d|jeti|jet|io|jela|jelo|jeli|jele|jevši",
    "pol/u:d|eti|et|eo|ela|elo|eli|ele|evši",
    "m^o:r|e|u|em|ima", "p^i:n||a|u|om", "p/i:nov|i|a|e|ima",
    // prȍlazi and prȍlaze are the verb's, but for "kroz prolaze"
    "pr/o:laz||a|u|om|ima", "pr/o:lazni|k|ka|ku|kom|ke|če|ci|cima", "pr/o:laznic|a|e|i|u|o|om|ama",
    "r/a:zred||a|u|om|i|e|ima", "r/a:zredn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/a:zredni|k|ka|ku|kom|ke|če|ci|cima",
    "r/a:zrednic|a|e|i|u|o|om|ama",
    "s/a:jam", "s/a:jm|a|u|om|e", "s/a:jmov|i|a|e|ima", "s/a:jamsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "st/upac", "st/u:pc|a|u|em|i|e|ima", "st^u:paca",
    "^u:r|a|e|i|u|o|om|ama", "v^a:n",
    "z/a:jam", "z/a:jm|a|u|om|e", "z/a:jmov|i|a|e|ima",
    "zajmod/a:vac", "zajmod/a:vc|a|u|em|i|e|ima", "zajm/odavaca",
    "zajmopr/i:mac", "zajmopr/i:mc|a|u|em|i|e|ima", "zajm/oprimaca",
    "cigar/et|a|e|i|u|o|om|ama", "cig/aretn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "des/e:tak", "des/e:tka", "des/e:tc|i|ima", "des/etaka", "d/esetk|i|u|o|om|ama", "des/e:tke",
    "iz/a:đ|i|ite|imo", "iz/i:đ|i|ite|imo", "stot/i:njak",
    "poduz/e:ć|e|a|u|em|ima", "preduz/e:ć|e|a|u|em|ima",
    "p^oduzetni|k|ka|ku|kom|ke|če|ci|cima", "p^oduzetnic|a|e|i|u|o|om|ama", "p^oduzetničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p^oduzetništv|o|a|u|om", "p^oduzetan", "p^oduzetn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "čl/anak", "čl/a:nk|a|u|om|e", "čl/a:nc|i|ima", "čl^a:naka", "člankop/i:sac", "člankop/i:sc|a|u|em|i|e|ima",
    "čl/ankopisaca",
    "š/e:ta|ti|t|o|la|lo|li|le|ju|vši|jući", "š^e:t|a|am|aš|amo|ate|aj|ajte|ajmo", "š^e:ć|e|em|eš|emo|ete|u",
    "š/e:ći|te|mo", "š/e:ći", "š/e:tnj|a|e|i|u|o|om|ama", "š/e:tanj|e|a|u|em|ima", "š/e:tališt|e|a|u|em|ima",
    "š/e:tnic|a|e|i|u|o|om|ama", "proš/e:ta|ti|t|o|la|lo|li|le|ju|vši",
    // The words of the listening test
    "/upita", "d/aljinsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/osvjež|iti|it|io|ila|ilo|ili|ile|ivši|im|iš|i|imo|ite|e", "/osvježen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gr/ađevin|a|e|i|u|o|om|ama", "st/atut", "b/udžet||a|u|om|i|e|ima",
    "invest/i:tor||a|u|om|e|i|ima", "invest/i:torsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "invest/i:toric|a|e|i|u|o|om|ama",
    "prevar/ant||a|u|om|e|i|ima", "prevar/anata", "prevar/antic|a|e|i|u|o|om|ama", "prevar/antsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // propusti and propuste are the verb's (pròpustī) but where the clause says
    "pr/o:pust||a|u|om|ima", "t/i:mov|i|a|e|ima", "žir^i:",
    "mljek/a:rnic|a|e|i|u|o|om|ama", "mlek/a:rnic|a|e|i|u|o|om|ama",
    "kr/umpir", "krump/i:r|a|u|om|i|e|ima", "kr/ompir", "kromp/i:r|a|u|om|i|e|ima", "pl/afon", "plaf/o:n|a|u|om|i|e|ima",
    "rekv/izit",
    "kor/i:štenj|e|a|u|em|ima", "kor/i:šćenj|e|a|u|em|ima", "ost/a:vljanj|e|a|u|em|ima",
    "p/okriven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/okrivenost||i|ima", "p/okrivenošću",
    "/umetanj|e|a|u|em|ima", "/umeta|ti|t|o|la|lo|li|le|vši",
    "instr/ument||a|u|om|i|e|ima", "instr/umenata",
    "pr/e:dsjedni|k|ka|ku|kom|ke|če|ci|cima", "pr/e:dsjednic|a|e|i|u|o|om|ama", "pr/e:dsjedničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/e:dsjedništv|o|a|u|om|ima", "pr/e:dsjednikov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/e:dsedni|k|ka|ku|kom|ke|če|ci|cima", "pr/e:dsednic|a|e|i|u|o|om|ama", "pr/e:dsedničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/e:dsedništv|o|a|u|om|ima", "pr/e:dsednikov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // HJP karàvān, paràvān, derìvāt: no participles in -avan and no verb
    "kar/avan", "karav/a:n|a|u|om|i|e|ima", "par/avan", "parav/a:n|a|u|om|i|e|ima",
    "der/ivat", "deriv/a:t|a|u|om|i|e|ima",
    // Ijekavian with the tones their ekavian spelling had: HJP rijȇčnī,
    // rijédak, ljȅpšī, bijéljēnje, mljèkār, mljèkārskī
    "rij^e:čn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/ije:dak", "r/ije:tk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "lj^epš|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima", "l/ije:pljenj|e|a|u|em",
    "b/ije:ljenj|e|a|u|em", "b/ije:lac", "b/ije:lc|a|u|em|i|e|ima", "mlj/ekar", "mlj/ekarsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Formed from words of the queue and the test results, as HJP has them:
    // kúpnja, prólazan, prólaznōst, šétnjica
    "k/u:pnj|a|e|i|u|o|om|ama", "pr/o:lazan", "pr/o:lazn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/o:laznost||i|ima", "pr/o:laznošću", "š/e:tnjic|a|e|i|u|o|om|ama",
    "pr/e:dsjedništava", "pr/e:dsedništava",
    // Školski rječnik and HJP: prijȇvara, and prȅvara beside it
    "pr^ije:var|a|e|i|u|o|om|ama", "pr^evar|a|e|u|o|om|ama",
    // Names of other languages as letters_of_other_languages() leaves them:
    // HJP čajkòvski, dostojèvski, valènsa (Wałęsa); Erdoğan with the stress of
    // Turkish (/ˈæɾdoɰan/) and HJP's tone of Òsman, Òrhan; Romanian Brașóv, which
    // Croatian says one syllable back, as gorbačòv is Gòrbačov
    "čajk/ovsk|ij|i|og|oga|om|ome|omu|im|a|u", "dostoj/evsk|ij|i|og|oga|om|ome|omu|im|a|u",
    "val/ens|a|e|i|u|o|om", "val/es|a|e|i|u|o|om", "/erdogan||a|u|om|e|ov|ova|ovo|ovi|ove|ovu", "br/ašov||a|u|om",
    // ---- The test results of 27 December 2026 (ISSUES.md I-200) ----
    // proizvod on the first syllable in every case, as the maintainer hears it
    // (HJP, Školski proìzvod); proìzvodi and proìzvode are the verb's, by the
    // clause (they_produce() in clause.rs)
    "pr/oizvod||a|u|om|e|i|ima",
    // Školski zàgovornīk, zàgovornica (HJP zagovòrnīk)
    "z/agovorni|k|ka|ku|kom|ke|ci|cima", "z^agovorniče", "z/agovornic|a|e|i|u|o|om|ama",
    "z/agovorničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/agovorništv|o|a|u|om",
    // HJP úvjet, predúvjet, úvjetan, úvjetovati (Školski ùvjet), but bȅzuvjetan
    "/u:vjet||a|u|om|i|e|ima", "pred/u:vjet||a|u|om|i|e|ima", "/u:vjetan", "/u:vjetn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/u:vjetnost||i|ima", "/u:vjetnošću", "/u:vjetovanost||i|ima", "/u:vjetovanošću", "/u:vjetovanj|e|a|u|em",
    "b^ezuvjetan", "b^ezuvjetn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Školski and HJP kljȗč, kljúča, kljúčevi; Školski kljȕčan
    "klj^u:č", "klj/u:č|a|u|em|i|e|ima", "klj/u:čev|i|a|e|ima", "klj^učan", "klj^učn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "klj/učić||a|u|em|i|e|ima", "klj/učar", "ključ/a:r|a|u|em|e|i|ima",
    // Školski and HJP stȏl, stòla, stòlovi; stȏlnī, stȏlnjāk; stòlac, stólca
    "st^o:l", "st/ol|a|u|om|e", "st/olov|i|e|ima", "st^olova", "st^o:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "st^o:lnja|k|ka|ku|kom|ke|ci|cima", "st/olac", "st/o:lc|a|u|em|i|e|ima", "st^olaca",
    // Školski and HJP tablèta, G pl tablétā (clause.rs). The device, in neither,
    // has the syllable of the other loans in -et (pàket, pakéta) in the forms
    // the two share
    "tabl/et|a|e|i|u|o|om|ama|ima", "t/ablet",
    // The maintainer: Košarica on the first syllable, as Školski and HJP have it
    // (kòšarica); with it kòšara, G pl kȍšārā (clause.rs), kòšārka, košàrkāškī,
    // košarkàšica, and HJP's košàrāčkī, košaráštvo. košàrkaš košarkáša is a rule
    "k/ošaric|a|e|i|u|o|om|ama", "k/ošar|a|e|i|u|o|om|ama", "k/ošark|a|e|i|u|o|om|ama", "k/ošarci",
    "koš/arkašk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "košark/ašic|a|e|i|u|o|om|ama",
    "koš/aračk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "košar/a:štv|o|a|u|om",
    // ---- Irregular verbs, from the comparison with Školski rječnik of 26 December
    // 2026 (ISSUES.md I-199; the regular ones are in verbs.rs) ----
    // Školski rječnik izvúčem, izvúkū, izvúci, izvùčen, ìzvūkao, like povúčem above
    "izv'u:č|em|eš|e|emo|ete", "izv'u:ku", "izv'u:ci||mo|te",
    "izv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/izvukao", "priv'u:č|em|eš|e|emo|ete", "priv'u:ku",
    "priv'u:ci||mo|te", "priv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/ivukao",
    "uv'u:č|em|eš|e|emo|ete", "uv'u:ku", "uv'u:ci||mo|te", "uv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/uvukao", "ob'u:č|em|eš|e|emo|ete", "ob'u:ci|mo|te", "ob'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/obukao", "nav'u:č|em|eš|e|emo|ete", "nav'u:ku", "nav'u:ci||mo|te",
    "nav'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/avukao", "odv'u:č|em|eš|e|emo|ete", "odv'u:ku",
    "odv'u:ci||mo|te", "odv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/odvukao",
    "prov'u:č|em|eš|e|emo|ete", "prov'u:ku", "prov'u:ci||mo|te",
    "prov'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/ovukao", "zav'u:č|em|eš|e|emo|ete", "zav'u:ku",
    "zav'u:ci||mo|te", "zav'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/avukao",
    "podv'u:č|em|eš|e|emo|ete", "podv'u:ku", "podv'u:ci||mo|te",
    "podv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/odvukao", "dov'u:č|em|eš|e|emo|ete", "dov'u:ku",
    "dov'u:ci||mo|te", "dov'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d/ovukao",
    "razv'u:č|em|eš|e|emo|ete", "razv'u:ku", "razv'u:ci||mo|te",
    "razv'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/azvukao", "prev'u:č|em|eš|e|emo|ete", "prev'u:ku",
    "prev'u:ci||mo|te", "prev'učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/evukao",
    "sv'u:č|em|eš|e|emo|ete", "sv'u:k|u|ao|la|lo|li|le", "sv'u:ci||mo|te",
    // Školski: zatèčem, istèkū, izrèčem, ispèčem, with zàtekao, ìspekao
    "zat'eč|em|eš|e|emo|ete", "zat'eku", "z/atekao", "zat'eci||mo|te",
    "zat'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ist'eč|em|eš|e|emo|ete", "/istekao",
    "prot'eč|em|eš|e|emo|ete", "prot'eku", "pr/otekao", "pot'eč|em|eš|e|emo|ete", "pot'eku", "p/otekao",
    "dot'eč|em|eš|e|emo|ete", "dot'eku", "d/otekao", "prit'eč|em|eš|e|emo|ete", "prit'eku", "pr/itekao",
    "ut'eč|em|eš|e|emo|ete", "ut'eku", "/utekao", "izr'eč|em|eš|e|emo|ete", "izr'eci||mo|te",
    "izr'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "por'eč|em|eš|e|emo|ete", "por'eku", "por'eci||mo|te",
    "por'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "odr'eč|em|eš|e|emo|ete", "odr'eku", "odr'eci||mo|te",
    "odr'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zar'eč|em|eš|e|emo|ete", "zar'eku", "zar'eci||mo|te",
    "zar'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "isp'eč|em|eš|e|emo|ete", "isp'eku", "isp'eci||mo|te",
    "isp'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/ispekao", "op'eč|em|eš|e|emo|ete", "op'eci||mo|te",
    "op'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/opekao", "zap'eč|em|eš|e|emo|ete", "zap'eku",
    "zap'eci||mo|te", "zap'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/apekao",
    // Školski: presijéčem, presijékū, presjèčen, prèsjekao
    "presij'e:č|em|eš|e|emo|ete", "presij'e:ku", "presij'e:ci||mo|te", "pr/esjekao",
    "presj'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "posij'e:č|em|eš|e|emo|ete", "posij'e:ku",
    "posij'e:ci||mo|te", "p/osjekao", "posj'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "odsij'e:č|em|eš|e|emo|ete", "odsij'e:ku", "odsij'e:ci||mo|te", "/odsjekao",
    "odsj'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zasij'e:č|em|eš|e|emo|ete", "zasij'e:ku",
    "zasij'e:ci||mo|te", "z/asjekao", "zasj'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "isij'e:č|em|eš|e|emo|ete", "isij'e:ku", "isij'e:ci||mo|te", "/isjekao",
    "isj'ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Školski: potrésem, isplètem, pomètem, ukrádem, povèdem, povèzem, zagrèbem, doprinèsem
    "potr'e:s|em|eš|emo|ete", "potr'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/otresao",
    "otr'e:s|em|eš|e|emo|ete|u|i|imo|ite", "otr'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/otresao",
    "pretr'e:s|em|eš|emo|ete", "pretr'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/etresao",
    "istr'e:s|em|eš|e|emo|ete|u|i|imo|ite", "istr'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/istresao",
    "rastr'e:s|em|eš|e|emo|ete|u|i|imo|ite", "rastr'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r/astresao", "ispl'et|em|eš|e|emo|ete|u|i|imo|ite", "ispl'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zapl'et|em|eš|emo|ete", "zapl'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "upl'et|em|eš|e|emo|ete|u|i|imo|ite", "upl'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "raspl'et|em|eš|e|emo|ete|u|i|imo|ite", "raspl'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pom'et|em|eš|e|emo|ete|u|i|imo|ite", "pom'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zam'et|em|eš|e|emo|ete|u|i|imo|ite", "zam'eten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ukr'a:d|em|eš|e|emo|ete|u|i|imo|ite", "ukr'aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pokr'a:d|em|eš|e|emo|ete|u|i|imo|ite", "pokr'aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "iskr'a:d|em|eš|e|emo|ete|u|i|imo|ite", "iskr'aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pov'ed|em|eš|emo|ete|u|i|imo|ite", "pov'ede", "pov'eden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "priv'ed|em|eš|emo|ete|u|i|imo|ite", "priv'ede", "priv'eden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "razv'ed|em|eš|emo|ete|u|i|imo|ite", "razv'ede", "razv'eden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sprov'ed|em|eš|e|emo|ete|u|i|imo|ite", "sprov'eden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pov'ez|em|eš|emo|ete|u|i|imo|ite", "pov'eze", "pov'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "dov'ez|em|eš|emo|ete|u|i|imo|ite", "dov'eze", "dov'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "odv'ez|em|eš|emo|ete|u|i|imo|ite", "odv'eze", "odv'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "prov'ez|em|eš|emo|ete|u|i|imo|ite", "prov'eze", "prov'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "izv'ez|em|eš|emo|ete|u|i|imo|ite", "izv'eze", "izv'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uv'ez|em|eš|emo|ete|u|i|imo|ite", "uv'eze", "uv'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "prev'ez|em|eš|emo|ete|u|i|imo|ite", "prev'eze", "prev'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "nav'ez|em|eš|emo|ete|u|i|imo|ite", "nav'eze", "nav'ezen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zagr'eb|em|eš|e|emo|ete|i|imo|ite|ao|la|lo|li|le", "zagr'eben||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "doprin'es|em|eš|e|emo|ete|u|i|imo|ite", "pridon'es|em|eš|e|emo|ete|u|i|imo|ite",
    "doprin'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pridon'esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Školski: the participles pòmogao, ìzašao, pòstigao, prȅuzēt, ȕpoznāt, odbìjen (popìjen above), and dòžīvīm, ìzvolīm, uvidjeti, závidjeti
    "p/omogao", "/izašao", "/izišao", "n/aišao", "p/ostigao", "d/ostigao", "p/odigao", "/izdigao", "n/adigao",
    "d/otakao", "/odmakao", "/izmakao", "p/omakao", "n/amakao", "/umakao", "z/amakao", "p/objegao", "p/obegao",
    "/izbjegao", "/izbegao", "p/omognut*", "p/ostignut*", "d/ostignut*", "p/odignut*", "/izdignut*",
    "s/usretnut*", "n/apadnut*", "pr^euzet||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "^oduzet||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p^oduzet||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "^obuzet||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^izuzet||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ob'uzeti", "iz'uzeti", "^upoznat||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr^epoznat||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
     "/izvol|im|iš|e", "/uvidje|ti|t|la|lo|li|le|vši", "/uvid|im|iš|i|imo|ite|e|io",
    "z'a:vidje|ti|t|la|lo|li|le|vši", "z'a:vid|im|iš|i|imo|ite|e|io",
    "odb'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zab'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "nab'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "prob'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pob'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "izb'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uv'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "sav'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zav'ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "prel'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zal'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ul'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uš'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zaš'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The commands of verbs in -uj- and -staj-, which end with their stem (Školski: òblikūj, odùstāj); zagrèbati beside Zágreb
    "/oblikuj||mo|te", "/odlikuj||mo|te", "^imenuj||mo|te", "/obiluj||mo|te", "n/a:likuj||mo|te",
    "/u:vjetuj||mo|te", "pr/osvjeduj||mo|te", "p/osreduj||mo|te", "pr/o:metuj||mo|te", "d/olikuj||mo|te",
    "p^ametuj||mo|te", "n/a:stoj||mo|te", "od'ustaj||mo|te", "za'ostaj||mo|te", "iz'ostaj||mo|te",
    "pre'ostaj||mo|te", "zagr'eb|ati|at|ala|alo|ali|ale|am|aš|amo|ate|aju|aj|ajmo|ajte",
    // Adjectives and nouns the rules for -ovan, -isan and the verbs above would take (HJP ùgovor, ìzazōvan, òdaziv, òbrazovān)
    "/ugovori", "/ugovore", "/izazovan", "/odaziva", "ne/obrazovan*", "visoko/obrazovan*", "n/eredovan",
    // Adjectives of places, and words the stems above took along (I-201). HJP:
    // zàgrepčanin, bèrlīnskī, lòndōnskī, vùkovārskī, vàraždīnskī, ljùbljānskī,
    // màšīnskī, ràketnī, rȁčunālnī, póstojān, radìkāl; the speakers of both
    // parliaments the same. Beogradski goes with Bȅograd, above
    "z'agrepčan*", "b^eogradsk*", // nòvine, the paper, and not novìna, news
    "n/ovin|a|e|i|u|o|om|ama", // video, the noun and the ekavian vidio alike
    "v^ideo",
    // vìsok, vìsoka, as nearly all speakers of both countries say (visòka in the
    // dictionaries)
    "v/isok||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // a stem written for another word had these
    "vjeroj/a:tnost*", "vjeroj/a:tnošću", "pojed/i:nost*", "pojed/i:nošću",
    "gl/avar", "glav/a:r|a|u|e|om|em|i|ima", "tr/avar", "trav/a:r|a|u|e|om|em|i|ima",
    "m/aslinar", "maslin/a:r|a|u|e|om|em|i|ima", "ves/eljak", "vesel/ja:k|a|u|e|om", "vesel/ja:c|i|ima",
    "stud/e:nac", "stud/e:nc|a|u|em|i|e|ima", "gl/avic|a|e|i|u|o|om|ama", "automob/ilist*",
    "nedj/eljiv*", "t/uđin", "tuđ/i:n|a|u|e|om|i|ima", "s/alatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b/o:lničark|a|e|i|u|o|om|ama",
    "tr^u:d|im|iš|i|imo|ite|e",
    "četrdes/e:tak", "šezdes/e:tak", "sedamdes/e:tak", "osamdes/e:tak", "devedes/e:tak",
 "b/erlinsk*", "l/ondonsk*", "m/adridsk*", "/atensk*", "v/ukovarsk*",
    "v/araždinsk*", "lj/ubljansk*", "m/ašinsk*", "r/aketn*", "r^ačunaln*", "p/o:stojan*",
    "rad/ikal", "radik/a:l|a|u|om|i|e|ima", "kontrol/o:r|a|u|om|i|e|ima", "vjer/ovnik", "c^eler*",
    // The titles that are written out (I-332): ekonòmistica, dȍktorica (Školski rječnik),
    // and the Serbian words beside them, as ekonòmist, dȍktor
    "ekon/omistic*", "ekon/omistkinj*", "d^oktoric*", "d^oktork*",
    // ---- The accent queue and the test results of 30 December 2026 (ISSUES.md I-335) ----
    // Melodija on the first syllable, as HJP mèlōdija (Školski melòdija); HJP
    // melódījskī, melòdičan, melòdičnōst, melòdika
    "m/elodij|a|e|i|u|o|om|ama", "mel/o:dijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mel/odičnost||i|ima", "mel/odičnošću", "mel/odik|a|e|u|o|om|ama",
    "mel/odici",
    // slȍvo, slȍva, short but in the genitive plural slȏvā (Koliko je slova: clause.rs)
    "sl^ova",
    // HJP póseban, pósebno, pósebnōst, pósebicē
    "p/o:seban", "p/o:sebn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/o:sebnost||i|ima", "p/o:sebnošću", "p/o:sebice",
    // Horvat's plural and possessive; the cases are in tables/persons.txt (HJP Hòrvat)
    "h/orvat|e|i|ima", "h/orvatov*",
    // HJP míca, šápica
    "m/i:c|a|e|i|u|o|om|ama", "š/a:pic|a|e|i|u|o|om|ama",
    // Školski mijaúkati, mijàūčē, mijàūk; HJP mjaúkati, mjàūčē (the verbs are in verbs.rs)
    "mij/auk||a|u|om|e", "mij/auc|i|ima", "mj/auk||a|u|om|e", "mj/auc|i|ima",
    // nježan, nežan are long, as the maintainer marked them (HJP and Školski
    // njȅžan); the rest of the adjective is above
    "nj^e:žnost||i|ima", "nj^e:žnošću", "n^e:žnost||i|ima", "n^e:žnošću",
    // HJP dírati, dȋrām, dȋrān, Školski dȋrāj; dírnuti, dȋrnēm, dȋrnūt
    "d^i:r|am|aš|a|amo|ate|aj|ajmo|ajte|an|ana|ano|ani|ane|anu|anog|anoga|anom|anoj|anih|anim|anima",
    "d^i:rn|em|eš|e|emo|ete|u|ut|uta|uto|ute|utu|utog|utoga|utom|utoj|utih|utim|utima",
    // Wikipedija on the long e, as the maintainer marked it, like HJP enciklopédija
    "vikip/e:di|a|e|u|i|om", "vikip/e:dij|a|e|i|u|o|om|ama", "vikip/e:dijin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vikip/e:dijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "enciklop/e:dij|a|e|i|u|o|om|ama", "enciklop/e:dijsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The words that titles and signs are written out with (I-275, I-336): HJP dòcent,
    // monsìnjōr monsinjóra, velečàsnī, pòkōjnī, izvànredan, vànredan, kvàdrātnī, kùbičnī,
    // kȕbnī, cȉrka; Školski akadèmkinja
    "d/ocent||a|u|om|e|i|ima", "akad/emkinj|a|e|i|u|o|om|ama", "mons/injor", "monsinj/o:r|a|u|om|e|i|ima",
    "veleč/asn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/okojn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "izv/anredan", "izv/anredn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v/anredan", "v/anredn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "kv/adratn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "k/ubičn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "k^ubn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "c^irka",
    // The accent queue of 30 December 2026, the second (I-339): HJP ȁli, krȁtko, the short a
    // of both; komp. krȁćī (HJP, Školski)
    "^ali", "kr^atko", "kr^ać|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    // HJP pȏl, N mn pólovi, G Školski póla: the pole, and the half (dva i pol). pȍla, half,
    // is the common word; of the pole it is told in clause.rs
    "p^o:l", "p/o:lom", "p^olu", "p/o:lov|i|a|e|ima", "p^ola",
    // The answers to the listening test of 30 December 2026 (I-341). kratak and every form with
    // the short a (HJP kràtak, odr. kràtkī; Školski krátak, but kràtkī). The whole family of
    // južni with a long u, which only jug and Jugoslavija have short (HJP and Školski jȕžnī,
    // jȕžnjāk, jȕžina; the maintainer hears jûžni); its compounds on their second part (HJP
    // južnoslàvēnskī, južnokòrējskī, as južnoàfričkī)
    "kr/atak", "kr/atk|a|e|i|u|og|oga|om|ome|omu|oj|ih|im|ima", "prekr/atk|a|o|e|i|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "j^u:žn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "j/u:žnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "najj/u:žnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "j^u:žnja|k|ka|ku|kom|ci|ke|cima|če", "južnj/akinj|a|e|i|u|o|om|ama",
    "j^u:žnjačk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "j^u:žin|a|e|i|u|o|om|ama",
    "južnosl/avensk*", "južnosl/ovensk*", "južnok/orejsk*",
];

/// Words that keep the length after their accent, which the voices otherwise
/// leave out (`drop_lengths_after_the_accent()` in `clause.rs`): only those
/// somebody marked with it.
#[rustfmt::skip]
pub(super) static LONG_AFTER: &[&str] = &[
    // The maintainer, 26 December 2026 (ISSUES.md I-200): Junaak (HJP jùnāk, G
    // junáka) and Nivoo (HJP nìvō), stressed on the first syllable
    "j/una:k", "n/ivo:",
    // A tester's ùpīsan (I-58) and the maintainer's barkod with the long o of
    // bar kod (I-172)
    "/upi:san||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "b^arko:d||a|u|om|i|e", "b^arko:dov|i|a|e|ima",
];

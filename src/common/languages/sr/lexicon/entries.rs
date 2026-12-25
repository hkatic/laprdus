/// The Serbian accent entries. A later entry overrides an earlier one of the
/// same spelling: the forms that are Serbian's own stand last, and correct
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
    // (in its own lexicon), the Serbian and Bosnian ordinals are dvadèsētī.
    "dv^a:deset*", "tr^i:deset*",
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
    "z^arez", "c^ije:l*", "c^e:l*",

    // ---- Very frequent words: tone and length ----
    "d^a:n", "d^obar", "d^obro", "d^obra", "hv/a:la", "m^oli:m",
    "n^o:ć", "j^utro", "v^eče:r", "zdr^avo", "b^o:g", "d^a", "n^e",
    "v/oda", "v/ode", "ž/ena", "ž/ene", "j/ezik*", "k^uć*", "gl/a:v*",
    "r/u:k*", "n/og*", "s/estr*", "z/emlj*", "gr^a:d", "s^i:n",
    "m^a:jk*", "^otac", "br^at", "lj^u:di", "d/ije:te", "sv^ije:t",
    "r^ije:č", "vr/ije:me", "l/ije:p*", "ml/ije:k*", "r/ije:k*",
    "b/ije:l*", "mj^esto", "p^osao", "r/a:di*", "r^a:d",
    "zn^a:m", "zn^a:š", "zn^a:", "zn^a:mo", "zn^a:te",
    "^ima:m", "^ima:š", "^ima:",
    "s^ada", "s^ad", "t^ada", "k^ada", "/o:vdje", "/o:vde",
    "t/a:mo", "/ovamo", "d^anas", "s^utra", "j^uče:r", "j^uče:",

    // ---- Words with non-initial stress ----
    "doviđ'e:nja", "dobrod'oš*", "izv'ol*", "izv'i:ni*", "opr'osti*",
    "zahv'a:lj*", "gosp'odin*", "gosp'odo", "međ'utim", "več'eras",
    "ov'ako", "on'ako", "kol'iko", "tol'iko", "ukol'iko", "odj'ednom",
    // ȉnāče against the rule for -ač (ináče); uòstālom, ionàkō
    "^inače", "u'ostalom", "ion'ako",
    "otpr'ilike", "zan'imljiv*", "izgl'e:da*", "post'oj*",
    "raz'umije*", "raz'ume*", "raz'umje*", "gov'orio", "gov'orila",
    "gov'orili", "gov'oril*", "poč'e:tak", "poč'e:tk*", "završ'e:tak",
    "završ'e:tk*", "dod'a:tak", "dod'a:tk*", "pod'a:tak",
    "pod'a:tk*", "zad'a:tak", "zad'a:tk*", "ost'a:tak", "ost'a:tk*",
    "izuz'e:tak", "izuz'e:tk*", "tren'u:tak", "tren'u:tk*",
    "slob'od*", "zadov'oljstv*", "nem'oguć*",
    // jȅdnostavan, jȅdnostavno, jednostàvniji, jednostávnōst
    "j^ednostav*", "j^ednostavn*", "jednost'avnij*",
    "jednost'a:vno:st", "jednost'a:vnost*", "jednost'a:vnošću",
    // lègalan, ȉlegalan (the rule for -alan gives the first syllable, these
    // set the tone) and legálnōst, ilegálnōst
    "l/egal*", "l/egaln*", "leg'a:lno:st", "leg'a:lnost*", "leg'a:lnošću",
    "^ilegal*", "^ilegaln*", "ileg'a:lno:st", "ileg'a:lnost*", "ileg'a:lnošću",
    // slobòda, but the adjective and adverb slȍbodan, slȍbodno; the name
    // Slobòdan keeps its cases (Slobòdana), the nominative goes to the
    // commoner adjective
    "sl^obodan", "sl^obodn*", "sl^obodnij*", "sl^obodn|oga|ome|ima",
    // snága, snázi, snážan, snážno
    "sn/a:g*", "sn/a:zi", "sn/a:žan", "sn/a:žn*", "sn/a:žnij*",
    "intelig'ent*",

    // ---- Abstract nouns in -ina ----
    "brz'in*", "vis'in*", "duž'in*", "šir'in*", "dub'in*", "dalj'in*",
    "topl'in*", "tiš'in*", "vruć'in*", "velič'in*", "količ'in*",
    "tež'in*", "sred'in*", "plan'in*", "dol'in*", "već'in*",
    "manj'in*", "cjel'in*", "cel'in*", "bliz'in*", "jač'in*",
    "glasn'oć*",

    // ---- Technology and screen reader vocabulary ----
    "sint'e:z*", "rač'unal*", "rač'una:r*", "kompj'u:ter*", "m/obitel*",
    "datot'e:k*", "pretraž'ivač*", "kontr'o:l*", "adr'es*", "tastat'u:r*",
    "'internet*", "^instagram*", "'auto", "'autor*", "aut'obus*", "autom'obi:l*",
    "aut'omat*", "telev'i:zor*", "kil'omet*", "cent'imet*", "mil'imet*",
    "sek'u:nd*", "min'u:t*", "r/a:dio", "L'aprdus*", "l'aprd*",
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
    // kòrisnīk, kòrisnica, kòrisnički (HJP) and the adjective kȍristan,
    // kȍrisno, the noun kȍrīst; the verb kòristiti is in VERBS, and
    // "koristi" is read as the noun
    "k/orisnik*", "k/orisnic*", "k/orisniče", "k/orisničk*",
    "k^oristan", "k^orisn|a|o|i|e|u|og|om|oj|ih|im|ima|oga|ome",
    "k^orist", "k^oristi",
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
    "S'rbij*", "s'rpsk*", "B^osn*", "b^osa:nsk*", "H/ercegovin*",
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
    "pon'edjelj*", "pon'edelj*", "^utor*", "sr/ije:d*", "sr/e:d*",
    "četv'rtak", "četv'rtk*", "p/e:tak", "p/e:tk*", "s^ubot*", "n^edjelj*", "n^edelj*",

    // ---- Exceptions to the -ina rule (see StressRules::strong) ----
    "g^odin*", "^istin*", "c^arin*", "l/avin*", "st^otin*", "lj^etin*",
    "p/okrajin*", "/otadžbin*", "p/ostojbin*", "sudb'in*", "deset'in*",
    "sv^injetin*", "g/ovedin*", "p/iletin*", "j/anjetin*", "j/agnjetin*",
    "t/eletin*", "j/unetin*", "p^aučin*", "K^utin*", "Kr^apin*",
    "j/edina", "j/edine", "j/edini", "j/edinu", "j/edino", "j/edinom",
    "j/edinog", "j/edinoj", "j/edinih", "j/edinim", "j/edinoga",
    // loans with a long i
    "maš'i:n*", "kab'i:n|a|e|i|u|om|ama", "vitr'i:n*", "medic'i:n*", "vakc'i:n*",
    "benz'i:n*", "discipl'i:n*", "rut'i:n*", "kuž'i:n*", "terr'i:n*",

    // ---- Nouns in -ica with non-initial stress ----
    "učit'eljic*", "jed'inic*", "tipk'o:vnic*", "uči'onic*", "radi'onic*",
    "lub'enic*", "gol'ubic*", "kob'asic*", "prodav'aonic*", "spav'aonic*",
    "čit'aonic*", "bolnič'a:rk*",

    // ---- Frequent words the rules get wrong ----
    "ob'i:telj*", "kal'enda:r*", "svej'edno", "bic'ikl*", "gosp'ođic*",
    "tak'o:đer", "stan'o:vni*", "stan'o:vnik*", "sveuč'ilišn*",
    "iz'u:zetn*", "pojed'in*", "pojed'inac", "pojed'inc*", "ist'ovremen*",
    "vjer'ojatn*", "ver'ovatn*", "nar'avn*",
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
    // obavještávati follows the rules for verbs in -avati; only its passive
    // participle needs an entry
    "obavješt'a:van*", "obavešt'a:van*",

    // ---- Irregular verbs whose commands are everywhere on a screen ----
    // započeti, preuzeti, oduzeti...: zapòčni, preùzmi; pronaći: pronáđi;
    // prevesti: prevèla. (The present of these is in the Croatian table.)
    "zap'oč|eti|et|ni|nimo|nite", "pre'uz|eti|et|mi|mimo|mite",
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

    // ---- Passive participles of prosljeđívati, nasljeđívati ----
    // (everything else of these verbs comes from the rules for -ivati and
    // -ujem; proslijediti, naslijediti, uslijediti from IJE_VERBS and VERBS)
    "prosljeđ'i:van*", "nasljeđ'i:van*", "prosleđ'i:van*", "nasleđ'i:van*",

    // Verbs in -ovati that keep the accent on the first syllable in the
    // present, against the rule for -ujem (nàpredujem, sùdjelujem,
    // sávjetujem), and nouns that look like such a present (olúja, kravàta)
    "n/apreduj*", "n/azaduj*", "s/udjeluj*", "s/a:vjetuj*", "p/o:sjeduj*",
    "/obraduj*", "p/ovjeruj*", "d/oručkuj*", "pr/isustvuj*",
    "ol'u:j*", "krav'at*", "samo'uprav*", "/obustav|a|e|i|u|om",
    "z/aborav|a|u|om",

    // Words that look like forms of a verb from VERBS: sprȅman (ready) is not
    // the participle of spremati (náčin, náčina, not forms of načiniti, are
    // with the Croatian words of October 2026 below)
    "spr^eman",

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
    "rest'ora:n*", "aer'odrom*", "apot'e:k*", "ljek'a:rn*", "trg'ovin*",
    "kupa'onic*", "bibliot'e:k*", "ban'a:n*", "čokol'a:d*", "sal'a:t*",
    "par'adajz*", "fak'ulte:t*", "sveuč'ilišt*", "ćev'a:p*",

    // ---- Words shaped like the loans with a long last stem syllable
    // (StressRules::long_stem) that keep their native accent ----
    // zákon, nágrada; spȍmenīk, zàmjenīk, ùdžbenīk, zlòčin next to zločínac;
    // vòjnīk but vojníka; mȅnadžer, hȁmburger
    "z/a:kon*", "n/a:grad*", "sp^omenik*", "z/amjenik*", "'udžbenik*",
    "zl/očin*", "zloč'inc*", "zloč'inac", "v/ojnik", "v/ojniče",
    "vojn'i:|ka|ku|kom|ci|cima|ke", "m^enadžer*", "h^amburger*",
    "čvrst'in*", "četvrt'in*", "pol'ovic*", "činj'enic*", "b'aterij*",
    "b'aterijsk*",
    "/ogledal*", "četvrt'i:nk*", "Dalmat'i:nk*", "b/ogat*", "pr^evar*", "s/udar*",
    "dom'aćin*", "dom'aćic*", "B/alkan", "Balk'a:n|a|u|om|e|i|ima", "balk'a:nsk*",
    // Three-syllable nouns in -ina (the rule needs four syllables, see
    // StressRules::strong): abstract nouns and loans with a long i
    "ravn'in*", "niz'in*", "treć'in*", "osm'in*", "pet'in*", "šest'in*",
    "sedm'in*", "devet'in*", "čist'in*", "led'in*", "vrl'in*", "tuđ'in*",
    "crn'in*", "bjel'in*", "bel'in*", "modr'in*", "vedr'in*", "puč'in*",
    "turb'i:n*", "doktr'i:n*", "kant'i:n*", "delf'i:n*", "dup'i:n*", "pingv'i:n*",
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
    // (nas is short, as in Croatian, and long nȃs after a preposition, at
    // the head of a clause and in "i nas": kraj_and_nas() of clause.rs, the
    // accent queue of 22 December 2026)
    "j^a:", "t^i:", "^o:n", "m^i:", "v^i:", "/oni", "/ona", "/ono", "/one",
    "mn^o:m", "nj^i:m", "nj^e:", "nj^o:j", "nj^u:", "n^as", "v^as",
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
    // dožívjeti, dožívio, dožívjela, imperative dožívi, dožívite. The
    // Croatian dictionaries move the present to the prefix (dòžīvīm),
    // Rečnik Matice srpske and the Bosnian dictionary keep it (dožívīm), and
    // so does the Croatian voice, as with the verbs in VERBS. The passive
    // participle is dòžīvljen in all of them, the noun dȍživljāj. The same
    // for preživjeti, proživjeti, nadživjeti, poživjeti, and for žívjeti.
    "dož'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "dož'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "prež'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "prež'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "prož'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "prož'i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "nadž'i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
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
    "^interesov*", "^interesovanj*", "^interesuj*", "^interesujući",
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
    // proizvòdnja in every case; proìzvod, proìzvoda (an exact paradigm: a
    // stem would take proizvòditi, proizvòdio). The adjective stays on the
    // first syllable as in HJP (prȍizvodnī). The verbs are in VERBS, except
    // proìzvesti, proìzveo and the verbal noun proìzvođēnje
    "proizv'odnj*", "pro'izvod||a|u|om|e|i|ima|eći",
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
    "ž/ivot", "živ/ot|a|u|om|i|e|ima", "ž/ivotan", "ž/ivotn*",
    "ž/ivotn|oga|ome|omu|ima", "živ/otinj*", "živ/otinjama", "živ/otinjsk*",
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
    // bòja in every case; "boji", "boje" are also forms of bòjiti and
    // bȍjati se, the noun has them
    "b/oj|a|e|i|u|om|ama",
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
    // lȁžan, lȁžno, lȁžnī, lȁžnōst, but làžna and làžnijī; lȃž, lȁži,
    // làžima
    "l^ažan", "l/ažna", "l^ažn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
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

    // ---- Serbian's own forms; they override the entries above ----
    // Numbers: the lengths after the accent (dȅvēt, dȅsēt, jedànaēst,
    // milìjārda, milìjūntī, dvjȅstōtī) and the ordinals dvadèsētī, tridèsētī,
    // dèvētī, dèsētī
    "d^eve:t", "d^ese:t",
    "jed'anae:st*", "dv'a:nae:st*", "tr'i:nae:st*", "čet'rnae:st*", "p'etnae:st*",
    "š'esnae:st*", "sed'amnae:st*", "os'amnae:st*", "dev'etnae:st*",
    "dvad'ese:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    "trid'ese:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    "dvj^esto:t*", "dv^esto:t*", "tr^isto:t*", "č^etiristo:t*", "p^e:tsto:t*",
    "š^e:ststo:t*", "s^edamsto:t*", "^osamsto:t*", "d^evetsto:t*",
    "mil/iju:nt*", "mil/io:nit*",
    "d/eve:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome", "d/ese:t|i|a|o|e|u|og|om|oj|ih|im|ima|oga|ome",
    "prof'esor*", "proc'enat", "proc'ent*", "Vojv'odin*", "Ukraj'i:n*",
    "j^anua:r*", "f^ebrua:r*", "m^art*", "/apri:l*", "m^a:j", "j^u:n",
    "j^u:l", "^avgust*", "sept'embar", "sept'embr*", "okt'o:bar",
    "okt'o:br*", "nov'embar", "nov'embr*", "dec'embar", "dec'embr*",
    "d/e:te", "vr/e:me", "r/e:k|a|e|u|o|om|ama",
    "sv^e:t", "r^e:č",
    "m^onoto:no", "r^e:da:ka:", "k/orisni:k*", "k/orisni:ci", "k/orisni:cima",
    "k/orisni:če", "k^ori:stan", "k^ori:st",
    "r^ođenda:n*", "z^auze:t*",
    // The words and names checked in October 2026 (see above) with their
    // length after the accent
    "/obrazova:nj*", "/obrazo:vn*", "/isku:sta:va:", "/ala:t",
    "progr/ame:rsk*", "/ekra:n", "mod/era:tor*", "mod/era:toric*",
    "mod/era:tork*", "razv'i:jaju:", "t^obo:m", "M/iha:jl*",
    "Crn/ogo:rc|a|u|em", "Crn/ogo:rče", "Crn/ogora:ca:", "Crn/ogo:rk*",
    "n^a:jposle:", "n^a:jpre:", "p/ona:jprije", "p/ona:jviše",
    "j/a:vno:st", "p/otpuno:st",
    "crn/ogo:rsk*", "prot/etiča:r*", "ž/eljezniča:r*", "ž/elezniča:r*", "ž/eljezni:čk*",
    "ž/elezni:čk*", "od/rživo:st", "inspir'i:raju:",
    // màslina, màslinov and rakéta are the first forms of the Serbian
    // dictionary (Rečnik Matice srpske: ма̀слина и ма̏слина, раке́та и ракѐта)
    "m/aslin*", "m/aslinov*", "rak/e:t*",
    // The third October 2026 list (see above). Rečnik Matice srpske has
    // prijatéljstvo, neprijatéljstvo (first form) and snáći, where the
    // Croatian dictionaries have prijatèljstvo and snȃći
    "prijat/e:ljstv|o|a|u|om|ima", "prijat/e:ljsta:va:",
    "neprijat/e:ljstv|o|a|u|om|ima", "neprij/ate:ljsta:va:", "sn/a:ći",
    "p^otencija:l|an|na|no|ni|ne|nu|nog|nom|noj|nih|nim|noga|nome|nomu|nima",
    "sn/alaže:nj|e|a|u|em|ima", "simul'a:ci:jsk*", "sim/ula:tor*", "sim/ula:torsk*",
    "dož'i:v|i:m|i:š|e:", "prež'i:v|i:m|i:š|e:", "prož'i:v|i:m|i:š|e:",
    "nadž'i:v|i:m|i:š|e:", "pož'i:v|i:m|i:š|e:", "ž/i:v|i:m|i:š",
    "d/oži:vljen*", "pr/eži:vljen*", "pr/oži:vljen*", "n/adži:vljen*",
    "d^oživlja:j*", "nev/idljivo:st", "nesn/alaže:nj|e|a|u|em|ima",
    "p^oštova:n*", "^interesova:n*", "^interesuj|e:m|e:š|e:|e:mo|e:te|u:",
    "z/ainteresuj|e:m|e:š|e:|e:mo|e:te|u:", "z/ainteresova:n*", "nez/ainteresova:n*",
    // The fourth list (see above): vòdīč, poluvòdīč, Ègipćānka
    "v/odi:č", "poluv'odi:č", "/egipća:nk*",
    // gòdišnjāk (see above)
    "g/odišnja:k*", "g/odišnja:c|i|ima", "g/odišnja:če",
    // The fifth October 2026 list (see above) with the length after the
    // accent: ȍdabīr, ȍdabrāno, asìstenātā, ȕčenīk, ȉzglēd, ìzglēdām,
    // spȃvām, nȇmām, krèdīt, stȁvākā, krȇćēm, krȇnēm, dokumèntārācā,
    // nȍvācā, sústāvan, dȁrōvā, vȃžīm
    "^odabi:r||a|u|om|i|e|ima", "^odabra:|la|lo|li|le",
    "^odabra:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "as/istena:ta:",
    "^učeni:|k|ka|ku|kom|ke|ci|cima|če",
    "uglj/eni:k",
    "^izgle:d||a|u|om|i|e|ima", "/izgle:d|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte",
    "izgl'e:daju:", "izgl'e:daju:ći", "sp^a:v|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "sp/a:vaju:",
    "n^e:m|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "n/e:maju:",
    "kr/edi:t", "kr/edi:tn*", "st^ava:ka:",
    "kr^e:ć|e:m|e:š|e:|e:mo|e:te|u:", "kr^e:n|e:m|e:š|e:|e:mo|e:te|u:",
    "dokum/enta:ra:ca:", "n^ova:ca:", "s/u:sta:van", "d^aro:va:",
    "v^a:ž|i:m|i:š|i:|i:mo|i:te|e:", "v/a:že:ć*",
    // The sixth October 2026 list (see above) with the length after the
    // accent: ùmjetnīk, ùmetnōst, àlbūm, jedìnstvenōst, plȃćenīk, dèbīl,
    // debìtanātā, ljúbāvnī, ljúbāvnīk, bòjōm, túgōm; and Rečnik Matice
    // srpske's bȅskompromisan, nȅzaobilāzan and tȗžan, tȗžna (Croatian
    // bèskompromisan, nezaobìlazan, túžan)
    "/umjetni:|k|ka|ku|kom|ke|ci|cima|če", "/umetni:|k|ka|ku|kom|ke|ci|cima|če",
    "/umjetno:st", "/umetno:st", "/albu:m", "jed/instveno:st",
    "pl^a:ćeni:|k|ka|ku|kom|ke|ci|cima|če", "pl^a:čeni:|k|ka|ku|kom|ke|ci|cima|če",
    "d/ebi:l", "deb/itana:ta:", "lj/u:ba:vn*", "lj/u:ba:vnic*",
    "lj/u:ba:vni:|k|ka|ku|kom|ke|ci|cima|če", "b/ojo:m", "t/u:go:m",
    "b^eskompromis*", "b^eskompromisn*", "n^ezaobila:zan", "n^ezaobilazn*",
    "t^u:žan", "t^u:žna",
    // The eighth list: kȁrātā; the ninth: rázličitōst, dokùmenātā
    "k^ara:ta:", "r/a:zličito:st", "dok/umena:ta:",
    // rázmākā, ȉpsilōn, èpsilōn
    "r/a:zma:ka:", "^ipsilo:n*", "/epsilo:n*", "c^a:rsta:va:",
    "kr/a:ljevsta:va:", "č^a:r|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte", "č/a:raju:",
    "minim'a:la:ca:", "minim'a:lno:st", "m^inima:l|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    // gùbītākā, dòbītākā ... (Rečnik Matice srpske, HJP)
    "g/ubi:ta:ka:", "d/obi:ta:ka:", "/uži:ta:ka:", "pr/imi:ta:ka:", "/odbi:ta:ka:",
    "r/azvi:ta:ka:", "b/olji:ta:ka:", "zg/odi:ta:ka:", "pr/obi:ta:ka:", "/imu:ta:ka:",
    "/osnu:ta:ka:", "pr/ivi:ta:ka:",
    // The eleventh list: pòdātākā ... trènūtākā (the -tak block above),
    // zànāt, zànātskī, pȋsāmā, dètālj, dètāljan, dȅtāljno
    "p/oda:ta:ka:", "d/oda:ta:ka:", "z/ada:ta:ka:", "/osta:ta:ka:",
    "p/oče:ta:ka:", "zav'rše:ta:ka:", "iz'uze:ta:ka:", "tr/enu:ta:ka:",
    "z/ana:t", "z/ana:tsk*", "p^i:sa:ma:", "d/eta:lj", "d/eta:ljan",
    "d/eta:ljn|a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d^eta:ljno",

    // nijedan, three syllables since the jat rule leaves ni- before jedan
    // alone (ISSUES.md I-44): nijèdan, Wiktionary's Serbo-Croatian entry
    // (нијѐдан), as HJP has it
    "nij/ed|an|na|no|nog|noga|nom|nome|nomu|noj|nu|ni|ne|nih|nim|nima|anput",

    // ---- App names the English rules stress in the middle, on the syllable
    // English has (CMUdict: N OW1 T P AE2 D, AE1 M AH0 Z AA2 N, AE1 K R AH0
    // B AE2 T; the rest are not in it), in every form: the maintainer's
    // report of 2026-12-15, ISSUES.md I-60. Amazona is left as it
    // was: it is also the river (HJP Amazòna). Telegram, a common word too,
    // is in the table of names, so only with a capital; Mastodon, which is no common word (HJP
    // mastòdont), in any case ----
    "n'otepad||a|u|om|i|e|ov|ima", "'amazon||u|om|ov|ova|ovo|ovi|ove|ovu|ovog|ovoj|ovom|ovih|ovim",
    "'acrobat||a|u|om", "d'eezer||a|u|om", "f'oobar||a|u|om", "p'atreon||a|u|om", "b'inance||a|u|om",

    // emodži, which the bundled dictionary writes for emoji in its case
    // forms (a Croatian tester, 2026-12-17, ISSUES.md I-77): on the o in
    // every form, emòdži, where English has it (the rules had the bare word
    // on its first syllable and its other forms on the second)
    "em'odži||ja|ju|jem|ji|je|jima",

    // The Croatian words of October 2026 and the Croatian tester's list of 26
    // November (ISSUES.md I-3), which the maintainer wants here too (23 December,
    // I-88; docs/formant.md): the Croatian entries, whose comments give each
    // word's source, in their order, with the unstressed length of HJP and
    // Školski rječnik (looked up 2026-12-23). The lists of December and the accent
    // queues below win over them. Not taken over: what is each language's own
    // (Beògrad, profèsor, dirèktor) and the maintainer's wishes for Croatian
    // alone (the short nas, vas, mnom)
    "n/a:čin||a|u|om|i|e|ima", "kol/i:c|a|ima", "d/ubi:nsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t^iskar|a|e|i|u|o|om|ama", "st/a:nj|e|a|u|em|ima", "raspol/oživ||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d^o:ći", "d^o:đ|e:m|e:š|e:|e:mo|e:te|u:", "d/o:đ|i|imo|ite|oh|osmo|oste|oše", "d/oš|ao|la|lo|li|le|avši",
    "^ispun|a|e|i|u|o|om|ama", "h/rva:t", "hrv/a:t|a|u|om|i|e|ima", "vatrog/a:s|ac|ca|cu|cem|ci|ce|cima",
    "vatr/oga:sa:ca:", "v^atroga:šče", "polic/a:j|ac|ca|cu|cem|ci|ce|cima", "pol/ica:ja:ca:", "p^olica:jče",
    "n/i:|sam|si|je|smo|ste|su", "kafan/i:c|a|e|i|u|o|om|ama", "lagan/i:c|a|e|i|u|o|om|ama", "p^i:v|o|a|u|om|ima",
    "p^i:v|e|i|ama", "v/i:n|o|a|u|om|ima", "s^o:k", "s^ok|a|u|om", "s^oče", "s^okov|i|a|e|ima",
    "p/eli:nkov|ac|ca|cu|cem|ci|ce|cima|a:ca:|če", "m/edic|a|e|i|u|o|om|ama", "ć/eva:p",
    "ćev/apčić||a|u|em|i|e|ima", "sv/e:tac", "sv/e:c|a|u|em|i|e|ima", "sv/e:tc|a|u|em|i|e|ima", "sv^e:če",
    "sv^e:tče", "sv^e:ta:ca:", "n^a:d|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte", "n/a:d|a|e|i|u|o|om|ama",
    "v^išedne:vn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/a:zlikuj|e:m|e:š|e:|e:mo|e:te|u:|u:ći",
    "r/a:zliku:j||mo|te", "/apsurdan", "/apsurdn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "spos/o:bno:st",
    "spos/o:bnost|i|ima", "spos/o:bnošću", "p^ojedi:n|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/ostarje*",
    "vješt/in|a|e|i|u|o|om|ama", "prv/enstveno", "jugosl/a:vij|a|e|i|u|o|om", "ž^a:l||a|u|om", "ž/a:lov|i|a|e|ima",
    "ul/a:ga:nj|e|a|u|em|ima", "vr^a:g||a|u|om", "vr^a:že", "vr^agov|i|a|e|ima", "vr^a:zi", "mr^akov|i|a|e|ima",
    "mr^a:ci", "zr^a:k||a|u|om", "zr^ak|e|o|ama", "zr^aci", "poš/iljatelj||a|u|em|i|e|ima", "zv^u:čan", "zv/u:čna",
    "zv^u:čn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zv/učnij*", "kr^i:v", "kr/i:va",
    "kr^i:v|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kr^ivlj|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "ank/et|a|e|i|u|o|om|ama", "z/ate:g|ao|la|lo|li|le", "krimin/a:l|ac|ca|cu|cem|ci|ce|cima", "kr^imina:lče",
    "krim/ina:la:ca:", "dos/ije:", "dosij/e|a|u|om|i|e|ima", "^oča:jničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bud/u:ćno:st", "bud/u:ćnost|i|ima", "bud/u:ćnošću", "razočar/a:nj|e|a|u|em|ima",
    "p/o:stoj|ati|at|i:m|i:š|i:|i:mo|i:te|e:|ao|ala|alo|ali|ale|ah|asmo|aste|aše", "p/o:sto:j||mo|te",
    "p/o:stoje:ći", "p/o:stoja:nj|e|a|u|em|ima", "v/i:re:ći", "v/i:re:nj|e|a|u|em|ima", "v^i:r||a|u|om",
    "v^irov|i|a|e|ima", "s^u:nc|e|a|u|em|ima", "s^una:ca:", "n^oć|i|u", "n/oćima", "tr^u:d", "tr/u:d|a|u|om",
    "tr/u:dov|i|a|e|ima", "tr/u:dima", "p/ovu:ći", "p/ovu:k|ao|la|lo|li|le|a:vši", "pov/u:č|e:m|e:š|e:|e:mo|e:te",
    "pov/u:ku:", "pov/u:c|i|imo|ite", "pov/u:k|oh|osmo|oste|oše",
    "pov/učen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pac/ijena:ta:", "v^eseo",
    "v^esel|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "posjek/otin|a|e|i|u|o|om|ama", "neprav/i:lno:st",
    "neprav/i:lnost|i|ima", "neprav/i:lnošću", "nj^ežan", "nj/ežna",
    "nj^ežn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nj/ežnij*", "polikl/inik|a|e|u|o|om|ama", "polikl/inici",
    "cedev'it|a|e|i|u|o|om|ama", "dostoj/anstv|o|a|u|om|ima", "gl^a:dan", "gl/a:dna",
    "gl^a:dn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gl/adnij*", "gl^a:d", "gl^a:di", "gl^a:đu",
    "d^a:n||a|u|om|i|e|ima", "b/i:ć|e|a|u|em|ima", "dij/e:t|a|i|u|o|om|ama", "d/u:š|a|om|ama", "d^u:š|i|u|o|e",
    "d^ijeta:lan", "d^ijeta:ln*", "d^ije:tn*", "dijet/etiča:r*", "dijet/etiča:rk*", "dij/etetsk*",
    "test/amena:ta:", "b/ogatstv|o|a|u|om|ima", "b/ogatsta:va:", "saž/e:t|ak|ka|ku|kom|ke|ci|cima", "saž/e:c|i|ima",
    "s/aže:ta:ka:", "s/alo:n", "sal/o:n|a|u|om|i|e|ima", "s/alo:nsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ped/ike:rsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^obzi:r||a|u|om|i|e|ima",
    "med/ici:nsk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n^ogome:t||a|u|om|i|e|ima",
    "n^ogometn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nogomet/ašic|a|e|i|u|o|om|ama",
    "nogom/eta:šk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st/a:bl|o|a|u|om|ima", "stab/a:la:",
    "zel/eni:l|o|a|u|om|ima", "t^oboga:n||a|u|e|om|i|ima", "stan/ovni:k", "stanovn/i:k|a|u|om|e",
    "stanovn/i:c|i|ima", "st^anovni:če", "stan/ovnic|a|e|u|o|om|ama", "stanovn/i:štv|o|a|u|om|ima", "st/ana:r",
    "t^u:", "č^e:sto", "č^ešće", "m^agazi:n||a|u|e|om|i|ima", "n^eb|o|a|u|om", "neb/es|a|ima",
    "d^ogađa:j||a|em|i|e|ima", "p^a:d||u|om|e", "p^adov|i|a|e|ima", "r^a:dni:k||a|u|om|e", "r^a:dni:če",
    "r^a:dnic|a|e|i|u|o|om|ama|ima", "z/a:vod||a|u|e|om|i|ima", "im/ovin|a|e|i|u|o|om|ama",
    "mir/ovin|a|e|i|u|o|om|ama", "minist/a:rstv|o|a|u|om|ima", "min/ista:rsta:va:",
    "godišnj/akinj|a|e|i|u|o|om|ama", "^osjeća:j||a|em|i|e|ima", "presvl/a:če:nj|e|a|u|em|ima", "pozit/i:vac",
    "pozit/i:vc|a|u|em|i|e|ima", "poz/iti:va:ca:", "negat/i:vac", "negat/i:vc|a|u|em|i|e|ima", "neg/ati:va:ca:",
    "depres/i:vac", "depres/i:vc|a|u|em|i|e|ima", "depr/esi:va:ca:", "emot/i:vac", "emot/i:vc|a|u|em|i|e|ima",
    "em/oti:va:ca:", "agres/i:vac", "agres/i:vc|a|u|em|i|e|ima", "agr/esi:va:ca:", "kreat/i:vac",
    "kreat/i:vc|a|u|em|i|e|ima", "kre/ati:va:ca:", "primit/i:vac", "primit/i:vc|a|u|em|i|e|ima", "prim/iti:va:ca:",
    "operat/i:vac", "operat/i:vc|a|u|em|i|e|ima", "oper/ati:va:ca:", "konzervat/i:vac",
    "konzervat/i:vc|a|u|em|i|e|ima", "konzerv/ati:va:ca:", "rekreat/i:vac", "rekreat/i:vc|a|u|em|i|e|ima",
    "rekre/ati:va:ca:", "na/i:vac", "na/i:vc|a|u|em|i|e|ima", "n/ai:va:ca:", "pozit/i:vče", "d^epresi:vče",
    "kre/ati:vče", "pr^imiti:vče", "k^onzervati:vče", "n^ai:vče", "kr/i:vac", "kr/i:vc|a|u|em|i|e|ima",
    "kr^i:va:ca:", "kr^i:vče", "s/i:vac", "s/i:vc|a|u|em|i|e|ima", "s^i:va:ca:", "s/i:vče", "ž/i:vac",
    "ž/i:vc|a|u|em|i|e|ima", "ž^i:va:ca:", "s/umnjiv|ac|a:ca:", "s/umnji:v|ca|cu|cem|ci|ce|cima|če",
    "pl/ašljiv|ac|a:ca:", "pl/ašlji:v|ca|cu|cem|ci|ce|cima|če", "š/utljiv|ac|a:ca:",
    "š/utlji:v|ca|cu|cem|ci|ce|cima|če", "st/idljiv|ac|a:ca:", "st/idlji:v|ca|cu|cem|ci|ce|cima|če",
    "sram/ežljiv|ac|a:ca:", "sram/ežlji:v|ca|cu|cem|ci|ce|cima|če", "zav/idljiv|ac|a:ca:",
    "zav/idlji:v|ca|cu|cem|ci|ce|cima|če", "kont/ejner||a|u|om|i|e|ima", "kom/od|a|e|i|u|o|om|ama",
    "st^a:n||a|u|om", "st^anov|i|a|e|ima", "/ispust||a|u|om|i|e|ima", "s/a:stav||a|u|om|i|e|ima",
    "r/astav|a|e|i|u|o|om|ama", "t^a:jn|a|e|i|u|o|om|ama|og|oga|ome|omu|oj|ih|im|ima", "sj/a:jan",
    "sj/a:jn|a|e|u|o|oj", "sj^a:jn|i|og|oga|om|ome|omu|ih|im|ima", "sj/ajnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima",
    "tr^a:jan", "tr/a:jn|a|e|u|oj", "tr^a:jn|o|i|og|oga|om|ome|omu|ih|im|ima",
    "tr/ajnij|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima", "b^a:jan", "b^a:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "j^a:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "j/a:j|e|a|u|em|ima", "j/ajet|a|u|om", "s^igu:ran",
    "s^igu:rn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "dir/ektan",
    "dir/ektn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kom/a:rac", "kom/a:rc|a|u|em|i|e|ima", "k^oma:rče",
    "k/oma:ra:ca:", "ž^alac", "ž/a:lc|a|u|em|i|e|ima", "ž^ala:ca:", "s/a:mac", "s/a:mc|a|u|em|i|e|ima",
    "s^a:ma:ca:", "š/a:rac", "š/a:rc|a|u|em|i|e|ima", "š^a:ra:ca:", "s/oka:k", "sok/a:k|a|u|om|e", "sok/a:c|i|ima",
    "planin/a:re:nj|e|a|u|em|ima", "opć/enit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "medijat/e:k|a|e|i|u|o|om|ama", "medijat/e:ci", "r^o:tor||a|u|e|om|i|ima", "akt/i:vno:st", "akt/i:vnost|i|ima",
    "akt/i:vnošću", "sn^imk|a|e|i|u|o|om|ama", "sn^imci", "sn^ima:ka:", "d^odi:r||a|u|e|om|i|ima", "zv^u:k||a|u|om",
    "zv/u:če:", "zv^u:c|i|ima", "zv^ukov|i|a|e|ima", "gl/avn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sl^a:vlj|e|a|u|em|ima", "ev/ena:ta:", "r/a:zlog||a|u|om|e", "r/a:zlo|zi|zima|že", "zahv/a:lno:st",
    "zahv/a:lnost|i|ima", "zahv/a:lnošću", "putov/a:nj|e|a|u|em|ima", "kr/a:fn|a|e|i|u|o|om|ama",
    "n/abav|a|e|i|u|o|om|ama", "k/onoba:r||a|u|om|i|ima", "k^onoba:re", "dr/u:štv|o|a|u|om|ima", "dr^u:šta:va:",
    "gl^a:s||a|u|e|om|i", "gl^asov|i|a|e|ima", "strplj/e:nj|e|a|u|em|ima", "hr/a:bro:st", "hr/a:brost|i|ima",
    "hr/a:brošću", "samopouzd/a:nj|e|a|u|em|ima", "samod/opadan",
    "samod/opadn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "samod/opadno:st", "samod/opadnost|i|ima",
    "samod/opadnošću", "/izv|eo|ela|elo|eli|ele", "/odvesti", "/odv|eo|ela|elo|eli|ele", "z/avesti",
    "z/av|eo|ela|elo|eli|ele", "d/ovesti", "d/ov|eo|ela|elo|eli|ele",
    "ob/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ub/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "razb/ijen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/ečen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "poč/initelj||a|u|e|em|i|ima", "šp/a:nsk|o|og|oga|om|ome|omu|im", "pr/oble:m", "probl/e:m|a|u|e|om|i|ima",
    "tr^a:vnja:|k|ka|ku|kom|če|ci|cima|ke", "t/ere:n", "ter/e:n|a|u|e|om|i|ima", "tr/e:ner||a|u|e|om|i|ima",
    "sm^i:sao", "sm^i:sl|a|u|om|e", "sm/islov|i|a|e|ima", "st^a:nk|a|e|i|u|o|om|ama", "st^a:nci", "stv^a:r||i|ju",
    "stv/a:rima", "n/e:ću", "n^e:ć|eš|e|emo|ete", "pr/i:lik|a|e|u|o|om|ama", "pr/i:lici",
    "kompon/ent|a|e|u|o|om|ama", "komp/onena:ta:", "kol/ačić||a|u|e|em|i|ima", "r^e:p||a|u|e|om",
    "r^epov|i|a|e|ima", "krok/odil||a|u|e|om|i|ima", "z^ecov|i|a|e|ima", "v^u:k||a|u|om", "v/u:če:", "v^u:ci",
    "v^ukov|i|a|e|ima", "žir/af|a|e|i|u|o|om|ama", "pant/e:r|a|e|i|u|o|om|ama", "t/ehnik|a|e|i|u|o|om|ama",
    "t/ehnici", "pom/a:ga:l|o|a|u|om|ima", "k/ontakt||a|u|e|om|i|ima", "k/ontaka:ta:", "odgov/o:rno:st",
    "odgov/o:rnost|i|ima", "odgov/o:rnošću", "str^učnja:|k|ka|ku|kom|če|ci|cima|ke", "r/ije:čanin||a|u|e|om",
    "r/ije:čan|i|a|ima|e", "r/ije:ča:nk|a|e|i|u|o|om|ama", "r/ije:čana:ka:", "log/ope:d",
    "logop/e:d|a|u|om|i|ima|e", "ped/ija:tar", "ped/ija:tr|a|u|e|om|i|ima", "ped/ija:ta:ra:",
    "prib/ad|ača|ače|ači|aču|ačo|ačom|ačama", "tum/a:če:nj|e|a|u|em|ima",
    "nastr/a:dal|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/ona:ći", "pr/ona:đ|e:m|e:š|e:|e:mo|e:te|u:",
    "pr/onaš|ao|la|lo|li|le|avši", "svijetlopl/a:v|a|o|e|u|om", "sv/ije:tlopla:v||i|og|oga|ome|omu|oj|ih|im|ima",
    "kompl/ici:ra:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kompl/ici:ra:no:st", "kompl/ici:ra:nost|i|ima",
    "kompl/ici:ra:nošću", "p/objedni:|k|ka|ku|kom|če|ci|cima|ke",
    "p/objedničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "dv/a:dese:t||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "dv/a:desetero", "dvades/e:tak", "id/e:j|a|e|i|u|o|om|ama", "b/esplatan",
    "b/esplatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s/u:če:lj|e|a|u|em|ima", "/oti:ći",
    "/otiš|ao|la|lo|li|le|avši", "s^a:t||a|u|e|om|i", "s/a:tima", "s^atov|i|a|e|ima", "r^a:d||a|u|e|om", "d^ola:r*",
    "^eur|o|a|u|om|i|ima|e", "n/a:ravan", "n/a:ravn*", "pr^i:č|a|e|i|u|o|om|ama|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte",
    "pr^i:ča:n*", "dj^elomičan", "dj^elomičn*", "č^injenic*", "n^emogu:ć*", "pop/o:dne*", "pop/o:dnevima",
    "pop/o:dne:vn*", "pop/o:dnevan", "/europsk*", "osigur/a:nj*", "k/afi:ć", "kaf/i:ć*", "pom/oćni:k",
    "pomoćn/i:k*", "pomoćn/i:c|i|ima", "p^omoćni:če", "pom/oćnic*", "pom/oćni:čk*", "t^amo", "progn/o:z*",
    "kab/anic*", "k^išobra:n||a|u|e|om|i|ima", "sloj/evit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sloj/evito:st", "sloj/evitost|i|ima", "sloj/evitošću", "pr^oslav|a|e|i|u|o|om|ama", "ves/e:lj*",
    "z/ašti:ćeno:st", "z/ašti:ćenost|i|ima", "z/ašti:ćenošću", "bat/erij|a|e|i|u|o|om|ama", "bat/eri:jsk*",
    // The months' Croatian names (HJP, Školski rječnik), and tráva, which the
    // Croatian stem of travanj covers
    "tr^a:v|anj|nja|nju|njem|nji|nje|njima", "sv^i:b|anj|nja|nju|njem|nji|nje|njima",
    "l^i:p|anj|nja|nju|njem|nji|nje|njima", "r^u:j|an|na|nu|nom|ni|ne|nima", "v/eljač|a|e|i|u|o|om|ama",
    "/ožuj|ak|ka|ku|kom|ci|ke|cima", "k^olovo:z||a|u|om|i|e|ima", "st^uden|i|og|oga|om|ome|omu|im",
    "pr^osin|ac|ca|cu|cem|ci|ce|cima", "tr/a:v|a|e|i|u|o|om|ama",
    // The list of 26 November
    "n^amješta:j||a|em|i|e|ima", "pr^eci:zan", "pr^eci:zn*", "pr^eci:znosti", "z/a:rez||a|u|om|i|e|ima",
    "zn^a:k||a|u|om|e", "zn^a:c|i|ima", "zn^akov|i|a|e|ima", "n/a:glasak", "n/a:glask|a|u|om|e", "n/a:glasc|i|ima",
    "n/a:glasa:ka:", "dulj'in*", "okt'a:v|a|e|i|u|om|ama", "met'o:d|a|e|i|u|om|ama", "/u:vod||a|u|om|ima",
    "instrum'ent||a|u|om|i|e|ima", "k/orište:nj|e|a|u|em|ima", "z/a:seban",
    "z/a:sebn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pauz'i:ra:", "t^a:j", "t^a:", "n/a:stavak",
    "n/a:sta:vk|a|u|om|e", "n/a:sta:vc|i|ima", "n/a:stava:ka:", "n^a:stav|a|u|om|ama", "n/astao",
    "n/astal|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "m^a:l||i|a|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s/a:vjet||a|u|om|i|e|ima", "pr/o:stor||a|u|om|i|e|ima", "r^e:gij|a|e|i|u|om|ama", "r^e:d||a|u", "pr/a:zan",
    "pr/a:zna", "pr^a:zn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "poz'i:cij|a|e|i|u|om|ama", "š^u:m",
    "prazn'in|a|e|i|u|om|ama", "pokr'iven||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "um'e:ta:nj|e|a|u|em|ima",
    "d^i:š|e:m|e:š|e:|e:mo|e:te|u:", "sp^a:j|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "c^ontrol||a|u|om",
    // The ekavian spellings, evropski and korišćenje
    "/ostare|ti|t|o|la|lo|li|le|vši|ću|ćeš|će|ćemo|ćete", "vešt/in|a|e|i|u|o|om|ama", "posek/otin|a|e|i|u|o|om|ama",
    "n^ežan", "n/ežna", "n^ežn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/ežnij*", "^oseća:j||a|em|i|e|ima",
    "svetlopl/a:v|a|o|e|u|om", "sv/e:tlopla:v||i|og|oga|ome|omu|oj|ih|im|ima",
    "p/obedni:|k|ka|ku|kom|če|ci|cima|ke", "p/obedničk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d^elomičan",
    "d^elomičn*", "/evropsk*", "n^amešta:j||a|em|i|e|ima", "k/orišće:nj|e|a|u|em|ima", "s/a:vet||a|u|om|i|e|ima",

    // The Croatian tester's lists of 8 to 17 December 2026 (ISSUES.md I-35 to
    // I-76; docs/formant.md), which the maintainer wants here too (23 December):
    // the Croatian entries, whose comments give each word's source and where the
    // tester departs from the dictionaries, with the unstressed length of HJP and
    // Školski rječnik (looked up 2026-12-23) and the ekavian spellings. The
    // accent queues below win over them
    // I-35, the list of 8 December
    "z^apoč|eo|ela|elo|eli|ele", "z^apoče:t||a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "^otključa:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z^aključa:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "h/ero:j", "her/o:j|a|u|em|i|e|ima", "h/ero:jsk*", "her/o:jstv*", "z^ečev||o|u|om|og|oga|oj|ome|omu|ih|im",
    // I-43, the second list, 10 December
    "dr/u:že:nj|e|a|u|em|ima", "st/a:tus||a|u|om|i|e|ima", "vj^e:rni:|k|ka|ku|kom|ke|ci|cima|če",
    "v^e:rni:|k|ka|ku|kom|ke|ci|cima|če", "vj^e:rnic|a|e|u|o|om|ama", "v^e:rnic|a|e|u|o|om|ama",
    "š/u:t|jeti|i:m|i:š|i:|i:mo|i:te|e:|io|jela|jelo|jeli|jele|eći", "š/u:tnj|a|e|i|u|o|om|ama", "n^a:prav|a|u|om|ama",
    "z^a:mjen|a|e|i|u|o|om|ama", "z^a:men|a|e|i|u|o|om|ama", "str^a:nk|a|e|u|om|ama", "str^a:na:ka:",
    "vl^a:sni:štv|o|a|u|om|ima", "s/a:vjest||i|ima", "s/a:vest||i|ima", "s/a:vješću", "s/a:vešću",
    "pr/a:v|o|a|u|om|ima", "z^a:stav|a|e|i|u|o|om|ama", "sm/e:t|ati|ao|ala|alo|ali|ale|aju:ći",
    "sm/e:ta:nj|e|a|u|em|ima", "sm^e:t|a:m|a:š|a:|a:mo|a:te", "sm/e:taju:",
    "j^a:k||a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/a:pad||a|u|om|i|e|ima", "pr^a:vd*", "pr^a:vda:nj|e|a|u|em|ima",
    "sp^o:l||a|u|om", "sp/o:lov|i|a|e|ima", "b/u:đe:nj|e|a|u|em|ima", "m/r:žnj|a|e|i|u|o|om|ama", "m^i:r||a|u|om",
    "n/a:lik", "hr/a:bar", "hr^a:br|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "j/u:h|a|e|i|u|o|om|ama", "j/u:si",
    "p^u:st||a|o|u|og|oga|om|ome|omu|oj|ih|im|ima", "r/e:van", "r^e:vn|o|a|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "dr^a:g|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "d^a:van", "d^a:vn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:rod||a|u|om|e|i|ima", "l/o:pov||a|u|om|e|i|ima|če", "kr^i:ž", "kr/i:ž|a|u|em|evi|eva|eve|evima",
    "kr/i:ža|ti|o|la|lo|li|le|ju:|ju:ći", "kr/i:ža:nj|e|a|u|em|ima", "kr^i:ž|a:m|a:š|a:mo|a:te", "r/u:ci",
    "č^i:n||a|u|om", "č^inov|i|a|e|ima", "k^r:vn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gl^e:žanj",
    "gl^e:žnj|a|u|em|evi|eva|eve|evima", "pl/a:ća:nj|e|a|u|em|ima", "št/e:dnj|a|e|i|u|o|om|ama", "c^i:lj||a|u|em",
    "c^iljev|i|a|e|ima", "r/a:zvoj||a|u|em|i|e|ima", "r/a:zlik|a|e|u|om|ama", "r/a:zlici",
    "rj^e:čni:|k|ka|ku|kom|ke|ci|cima|če", "r^e:čni:|k|ka|ku|kom|ke|ci|cima|če",
    "pr/i:rod|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "f/a:z|a|e|i|u|om|ama", "k^o:d|a|u|om",
    "k/o:dov|i|a|e|ima", "gr^a:d|a|u|om", "op/a:sno:st", "op/a:snost|i|ima", "op/a:snošću", "krit/e:rij*",
    "svjeton/a:zor||a|u|om|i|e|ima", "pr/i:mjer|ak|a:ka:", "pr/i:mje:r|ka|ku|kom|ci|ke|cima",
    "pr/i:mer|ak|a:ka:", "pr/i:me:r|ka|ku|kom|ci|ke|cima", "pojed/i:n|ac|ca|cu|cem|ci|ce|cima", "pojed/inačan",
    "pojed/inačn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kom/unjar|a|e|i|u|o|om|ama", "ust/aštv|o|a|u|om",
    "vjerod/osto:jan", "verod/osto:jan", "vjerod/osto:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "vjerod/osto:jno:st", "vjerod/osto:jnost|i|ima", "vjerod/osto:jnošću",
    "verod/osto:jn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "verod/osto:jno:st", "verod/osto:jnost|i|ima",
    "verod/osto:jnošću", "sirom/a:štv|o|a|u|om", "raspol/a:ga:nj|e|a|u|em|ima", "simb/olik|a|e|u|om|ama", "simb/olici",
    "rekviz/i:t||a|u|om|i|e|ima", "prep/ozna:j|e:m|e:š|e:|e:mo|e:te|u:|u:ći", "j/una:k", "jun/a:k|a|u|om|e",
    "jun/a:c|i|ima", "jun/a:štv|o|a|u|om", "nost/algiča:r||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama",
    "jugonost/algiča:r||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama", "etik/e:t|a|e|i|u|om|ama", "reč/enic|a|e|i|u|o|om|ama",
    "ev/anđe:lj|e|a|u|em|ima", "jev/anđe:lj|e|a|u|em|ima", "r/uka:v", "ruk/a:v|a|u|om|i|e|ima",
    "dobr/ot|a|e|i|u|o|om|ama", "koment/ariš|e:m|e:š|e:|e:mo|e:te|u:|u:ći", "koment/arisa|ti|o|la|lo|li|le",
    "koment/arisa:nj|e|a|u|em|ima", "kav/an|a|e|i|u|o|om|ama", "kaf/an|a|e|i|u|o|om|ama", "ud/o:bno:st",
    "ud/o:bnost|i|ima", "ud/o:bnošću", "pjev/ačic|a|e|i|u|o|om|ama", "pev/ačic|a|e|i|u|o|om|ama",
    "pol/itiča:r||a|u|em|i|e|ima|ka|ke|ki|ku|kom|kama", "mjenj/ačnic|a|e|i|u|om|ama", "menj/ačnic|a|e|i|u|om|ama",
    "varij/ant|a|e|i|u|om|ama", "varij/ana:ta:", "in/ačic|a|e|i|u|om|ama", "nedost/a:t|ak|ka|ku|kom|ke|a:ka:",
    "nedost/a:c|i|ima", "kar/akte:r", "kar/akter|a|u|om|i|e|ima", "potr/o:šnj|a|e|i|u|om|ama", "f/one:m", "fon/e:m|a|u|om|i|e|ima",
    "sl/oga:n", "slog/a:n|a|u|om|i|e|ima", "pre/uzima:nj|e|a|u|em|ima", "nestab/i:lno:st", "nestab/i:lnost|i|ima",
    "nestab/i:lnošću", "bož/ansk|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "samopr/ogla:šen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "anksi/o:zno:st", "anksi/o:znost|i|ima",
    "anksi/o:znošću", "^anksio:z|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "g^ospodo",
    "vj^erojat|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "vj^erova:t|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "v^erova:t|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "n/atjeca:nj|e|a|u|em|ima",
    "tr/age:dij|a|e|i|u|o|om|ama", "b^ezgranič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "p^održa:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p^aramet|ar|ra|ru|rom|ri|re|rima|a:ra:",
    "c/entimet|ar|ra|ru|rom|ri|re|rima|a:ra:", "pr/očita:j||te|mo",
    "pok/uša:v|a:m|a:š|a:|a:mo|a:te",
    "pokuš/a:vaju:", "zam/i:šlja|ti|o|la|lo|li|le", "zam/i:šlja:nj|e|a|u|em|ima", "z/ami:šlj|a:m|a:š|a:|a:mo|a:te",
    "zam/i:šljaju:", "n/avir|ati|ao|ala|alo|ali|ale|e:m|e:š|e:|e:mo|e:te|u:", "n/avira:nj|e|a|u|em|ima",
    "k^amenov|ati|ao|ala|alo|ali|ale", "k^amenova:nj|e|a|u|em|ima", "k^amenuj|e:m|e:š|e:|e:mo|e:te|u:|u:ći",
    "k^amenj|uju:|uje:m|uje:š|uje:|uje:mo|uje:te|evati|evao|evala|evali", "pr/ikov|ao|ala|alo|ali|ale",
    "pr/ikuj|e:m|e:š|e:|e:mo|e:te|u:", "pr^ikova:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sever/i:nin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // I-48, ljubímac and nárudžba, 10 December
    "ljub/i:m|ac|ca|cu|cem|ci|ce|cima|a:ca:", "ljub/i:mče", "ljub/imic|a|e|i|u|o|om|ama", "n/a:rudžb|a|e|i|u|o|om|ama",
    "n/a:rudža:ba:", "narudžb/enic|a|e|i|u|o|om|ama",
    // I-49, pozórnōst, the maintainer's of 10 December
    "poz/o:rno:st", "poz/o:rnost|i|ima", "poz/o:rnošću", "nepoz/o:rno:st", "nepoz/o:rnost|i|ima", "nepoz/o:rnošću",
    "poz/o:rnic|a|e|i|u|o|om|ama",
    // I-51, the fourth list, 11 December
    "gr^o:z|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima",
    "zgr^o:žen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima", "el/ips|a|e|i|u|o|om|ama", "n/a:slov||a|u|om|i|e|ima",
    "n/a:si:lj|e|a|u|em|ima", "t/e:m|a|e|i|u|o|om|ama", "p^o:vije:st||i|ima", "p^o:vije:šću",
    "stv^a:r|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima", "t^u:g|a|e|u|om|ama", "t^u:zi",
    "kr/istijan||a|u|om|e|i|ima", "kr/istijanov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p/o:zo:r|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima", "pr/i:djev||a|u|om|i|e|ima",
    "pr/i:dev||a|u|om|i|e|ima", "p/a:dež||a|u|em|i|e|ima", "n/a:ziv||a|u|om|i|e|ima", "d/a:ti:v||a|u|om|i|e|ima",
    "n/agla:šen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima", "/ugra:đen||a|o|i|e|og|oga|om|ome|omu|oj|u|ih|im|ima",
    "obl/i:c|i|ima", "obl/i:ke", "nijed/anpu:t", "d^opun|a|e|i|u|o|om|ama", "p/o:pis||a|u|om|i|e|ima",
    "/o:pis||a|u|om|i|e|ima", "pr/i:mjer||a|u|om|i|e|ima", "pr/i:mer||a|u|om|i|e|ima", "množ/in|a|e|i|u|o|om|ama",
    "^elementa:r|an|na|no|ni|ne|nog|noga|nom|nome|nomu|noj|nu|nih|nim|nima", "str/a:n|ac|ca|cu|cem|ci|ce|cima",
    "str^a:na:ca:", "g^eniti:v||a|u|om|i|e|ima", "^akuzati:v||a|u|om|i|e|ima", "l^okati:v||a|u|om|i|e|ima",
    "v^okati:v||a|u|om|i|e|ima", "n^ominati:v||a|u|om|i|e|ima", "instrum/enta:l||a|u|om|i|e|ima",
    // I-52, vrȅmena and ȉmena in the singular; the plural by the clause
    "vr^emen|a|u|om", "vrem/enima", "^imen|a|u|om", "im/enima",
    // I-53, the adjective prȃvī; prava, pravo, pravu, pravom by the clause
    "pr^a:v|og|oga|ome|omu|oj|ih",
    // I-57, nápredak and pakéta, 11 December
    "n/a:pred|ak|a:ka:", "n/a:pretk|a|u|om|e", "n/a:pretc|i|ima", "n/a:prec|i|ima", "n/apredov*", "n/apredova:nj*",
    "n/apredov|asmo|aste|aćeš|aćemo|aćete|avši", "pak/e:t|a|u|om|i|e|ima", "pak/etić||a|u|em|i|e|ima",
    // I-58, the fifth list, 15 December
    "f/o:kus||a|u|om|i|e|ima", "j^a:ko", "j/a:vlja:nj|e|a|u|em|ima", "n/a:redb|a|e|i|u|o|om|ama", "n/a:reda:ba:",
    "n/a:redben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nen/a:redben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:stup||a|u|om|i|e|ima", "p/o:ziv||a|u|om|i|e|ima", "pr/e:gled||a|u|om|i|e|ima",
    "pr/e:gledni:|k|ka|ku|kom|ke|ci|cima|če", "pr/e:kid||a|u|om|i|e|ima", "pr/i:ručni:|k|ka|ku|kom|ke|ci|cima|če",
    "pr/i:stup||a|u|om|i|e|ima", "pr/o:red||a|u|om|i|e|ima", "sv/o:jstv|o|a|u|om|ima", "sv^o:jsta:va:",
    "tv/o:rnic|a|e|i|u|o|om|ama", "tv/o:rničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/u:nos||a|u|om|ima",
    "vl/a:d|a|e|i|u|o|om|ama", "z^a:bran|a|e|i|u|o|om|ama", "z/a:gla:vlj|e|a|u|em|ima", "z/a:pis||a|u|om|i|e|ima",
    "z/a:pisni:|k|ka|ku|kom|ke|ci|cima|če", "r^a:sprav|a|e|i|u|o|om|ama", "n^i:z||a|u|om", "n/i:zov|i|a|e|ima",
    "pl^a:n||a|u|om", "pl^anov|i|a|e|ima", "m^a:lj", "m/a:lj|a|u|em|evi|eva|eve|evima", "p^u:t",
    "p/u:t|a|u|em|om|i|ima|evi|eva|eve|evima|ovi|ova|ove|ovima", "gl^u:h||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gl/u:ha", "gl^u:p||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gl/u:pa", "sv^o:|m|me|mu|g|ga", "m^o:|m|me|mu|g|ga",
    "tv^o:|m|me|mu|g|ga", "pl/a:ć|a|e|i|u|o|om|ama", "pl^a:ć|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte",
    "pr^ovjer|a|e|u|o|om|ama", "pr^over|a|e|u|o|om|ama", "j^a:vlj|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte",
    "pr^i:m|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "gnj^a:v|i:m|i:š|i:mo|i:te|e:", "gnj/a:vlje:nj|e|a|u|em",
    "vl^a:d|a:m|a:š|a:mo|a:te|a:j|a:jmo|a:jte", "vl/a:daju:ć|i|a|e|eg|ega|em|emu|oj|om|u|ih|im|ima",
    "t^i:č|e:m|e:š|e:|e:mo|e:te|u:", "pr^o:ći", "pr^o:đ|e:m|e:š|e:|e:mo|e:te|u:", "pr/o:đi||te|mo",
    "b/o:j|a|e|i|u|o|om|ama", "d/a:lji:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^a:žan", "l/a:žna",
    "l^a:žn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:pred|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "p/o:dru:čj|e|a|u|em|ima", "pr/e:zime",
    "pr/e:zimen|a|u|om|ima", "r^u:kuj|e:m|e:š|e:|e:mo|e:te|u:|u:ći", "r^u:ku:j||mo|te",
    "dj^elimič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "d^elimič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "n^epravi:l|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "n^esebič|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima",
    "/osta:l|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/izgra:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/upi:sa:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l/ivad|a|e|i|u|o|om|ama", "/unutar", "k/oliko",
    "t/alent||a|u|om|i|e|ima", "t/alenat", "t/alena:ta:", "s^udbin|a|e|i|u|o|om|ama",
    "s^udbi:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "k/ine:z", "kin/e:z|a|u|om|i|e|ima",
    "algor/it|am|ma|mu|mom|mi|me|mima|a:ma:", "algor/itamsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "logar/it|am|ma|mu|mom|mi|me|mima|a:ma:", "logar/itamsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "c/ita:t",
    "cit/a:t|a|u|om|i|e|ima", "defin/i:cij|a|e|i|u|o|om|ama", "dobrod/ošlic|a|e|i|u|o|om|ama", "funkcion/a:lno:st",
    "funkcion/a:lnost|i|ima", "funkcion/a:lnošću", "jedn/adžb|a|e|i|u|o|om|ama", "jedn/adža:ba:", "kand/ida:t",
    "kandid/a:t|a|u|e|om|i|ima", "katastr/o:f|a|e|i|u|o|om|ama", "koordin/a:t|a|e|i|u|o|om|ama",
    "perform/ans|a|e|i|u|o|om|ama", "perform/anc|a|e|i|u|o|om|ama", "pog/otov|o|u", "posl/užitelj||a|u|em|i|e|ima",
    "upr/avitelj||a|u|em|i|e|ima", "podraz/umije:v|a:m|a:š|a:|a:mo|a:te|a:j|a:jte",
    "podraz/ume:v|a:m|a:š|a:|a:mo|a:te|a:j|a:jte", "podrazum/ije:vaju:", "podrazum/e:vaju:",
    "podraz/umije:va:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "podraz/ume:va:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "podraz/umje:v|a:m|a:š|a:|a:mo|a:te|a:j|a:jte",
    "podraz/umje:va:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "poravn/a:nj|e|a|u|em|ima", "porin/u:ć|e|a|u|em|ima",
    "nedef/inisan*", "potešk/oć|a|e|i|u|o|om|ama", "pr/ečac", "preč/ac|a|u|em|i|e|ima", "pr/omi:l",
    "prom/i:l|a|u|om|i|e|ima", "pr/ofi:l", "prof/i:l|a|u|om|i|e|ima",
    "razl/učiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "razl/uči:vo:st", "razl/uči:vost|i|ima", "razl/uči:vošću",
    "rač/una:r", "račun/a:r|a|u|om|em|i|e|ima", "s/imbo:l", "simb/o:l|a|u|om|i|e|ima", "slabov/i:dno:st",
    "slabov/i:dnost|i|ima", "slabov/i:dnošću", "sljep/oć|a|e|i|u|o|om|ama", "slep/oć|a|e|i|u|o|om|ama",
    "svjetl/in|a|e|i|u|o|om|ama", "svetl/in|a|e|i|u|o|om|ama", "tipk/o:vničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uređ/iva:čk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "uvl/a:če:nj|e|a|u|em|ima",
    "zem/a:lja:", "direkt/o:rij||a|u|em|i|e|ima", "direkt/o:rijum||a|u|om|i|e|ima",
    "pril/agođen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "dokum/ent||a|u|om|i|e|ima", "dokum/ena:ta:",
    "ekspon/ent||a|u|om|i|e|ima", "ekspon/ena:ta:", "elem/ent|a|u|om|i|e|ima", "elem/ena:ta:", "dod/a:ta:ka:",
    "gluhosl/ije:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gluvosl/ije:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "gluvosl/e:p||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "konkr/et|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "milisek/u:nd|a|e|i|u|o|om|ama", "obl/i:ka",
    "oblikov/a:nj|e|a|u|em|ima", "kontrol/i:ra:",
    // I-76, the sixth list, 17 December
    "pl^a:v||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pl/a:va", "ž^u:t||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "ž/u:ta", "c^r:n||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "c/r:na",
    "sl^a:n||o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "sl/a:na", "ž^i:v||o|u|og|oga|om|ome|omu|oj|ih|ima",
    "ž/i:v|a|i|e", "zl/a:tna", "zl^a:tn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zl^a:t|o|a|u|om", "r/a:van",
    "r/a:vna", "r^a:vn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kv/a:ran", "kv/a:rna",
    "kv^a:rn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kv^a:r||a|u|om",
    "r^a:dn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/a:rodn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r/a:zvo:jn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr/e:thod|an|na|no|ni|ne|nu|nog|noga|nom|nome|nomu|noj|nih|nim|nima", "r/o:z|a|e|i|u|om",
    "ž^e:nk|a|e|i|u|o|om|ama", "pl/a:ž|a|e|i|u|o|om|ama", "m^e:s|o|a|u|om", "k^r:v", "n^o:ž",
    "n/o:ž|a|u|em|evi|eva|eve|evima", "z^i:d||a|u|om", "pr/o:zor||a|u|om|i|e|ima", "vr/a:t|a|ima", "p/o:dne:",
    "p/o:dne:v|a|u|om|ima", "pr/i:kaz||a|u|om|i|e|ima", "p/o:te:z||a|u|om|i|e|ima", "dv/a:put", "tr/i:put",
    "zv^u:čni:|k|ka|ku|kom|ke|ci|cima|če", "z/a:štitn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "z/a:štitni:|k|ka|ku|kom|ke|ci|cima|če", "d^a:j|e:m|e:š|e:|e:mo|e:te|u:", "sk^a:č|e:m|e:š|e:|e:mo|e:te|u:",
    "skr^e:ć|e:m|e:š|e:|e:mo|e:te|u:", "pr^u:ž|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "s^a:d|i:m|i:š|i:|i:mo|e:",
    "kv^a:r|i:m|i:š|i:|i:mo|e:", "r^a:d|i:m|i:š|i:|i:mo", "pr/eska:č|e:m|e:š|e:|e:mo|e:te|u:", "s/adrži:",
    "izgov/a:ra:j||mo|te",
    "sm^e:đ||a|e|i|u|eg|ega|em|emu|oj|om|ih|im|ima", "s/u:nčan||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t/a:blic|a|e|i|u|o|om|ama", "mot/orik|a|e|u|o|om", "mot/orici",
    "vjetr/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vetr/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "povjet/a:r|ac|ca|cu|cem|ci|ce|cima", "povet/a:r|ac|ca|cu|cem|ci|ce|cima", "povj/eta:ra:ca:", "pov/eta:ra:ca:",
    "palač/i:nk|a|e|i|u|o|om|ama", "pal/ači:na:ka:", "smanj/e:nj|e|a|u|em|ima", "jed/anpu:t", "sist/e:m|a|u|om|i|e|ima",
    "raz/in|a|e|i|u|o|om|ama", "k/uhač|a|e|i|u|o|om|ama", "pr/evođe:nj|e|a|u|em|ima", "n/avođe:nj|e|a|u|em|ima",
    "l/imu:n||a|u|om|i|e|ima", "/inseka:ta:", "/aspeka:ta:", "/efeka:ta:", "d/efeka:ta:", "dij/aleka:ta:",
    "k/onflika:ta:", "arh/iteka:ta:", "int/eleka:ta:", "kr/umpi:r||a|u|om|i|e|ima", "kr/ompi:r||a|u|om|i|e|ima",
    "pl/afo:n||a|u|om|i|e|ima", "n/ivo:", "n/ivo|a|u|om|i|e|ima", "pokr/e:ta:nj|e|a|u|em|ima", "okr/e:ta:nj|e|a|u|em|ima",
    "skr/e:ta:nj|e|a|u|em|ima", "zakr/e:ta:nj|e|a|u|em|ima", "preokr/e:ta:nj|e|a|u|em|ima", "n'eda:van",
    // I-35, I-43, I-58, I-76: words the Croatian lexicon has among its older
    // entries; nijedan stays nijèdan here (the maintainer, 10 December, I-44)
    "z^e:c||a|u|om", "z^e:če", "z^ečev|i|a|e|ima", "t^u:go:m", "b/o:jo:m", "prodava/onic|a|e|i|u|o|om|ama", "r^a:de:",
    "mušk/a:r|ac|ca|cu|cem|ci|ce|cima|aca", "m^uška:rče", "z^a:štit|a|e|i|u|o|om|ama", "/element",

    // The accent queue of 21 December 2026 (ISSUES.md I-78; docs/formant.md,
    // "Stress"), the maintainer's Croatian list, which is to hold here too:
    // the syllable as marked, the tone and the lengths of the dictionaries.
    // restòrān restorána, bankárstvo, náslōvnī, sȑdāčan, rȅdōvan, smȃtrām
    // beside smátrati (VERBS), návod beside nàvodī (homographs() of
    // clause.rs). Against the dictionaries, as marked: međuvrèmena,
    // međuvrèmenu (they have međùvremena, and međuvremèna in the plural).
    // uobìčājen as they have it, the maintainer's correction of 23 December;
    // the queue had it on the long a
    "rest/ora:n", "restor/a:n|a|u|om|e|i|ima",
    "bank/a:rstv|o|a|u|om|ima", "bank/a:rsta:va:",
    "n/a:slo:vn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s^rda:čan", "s^rda:čn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "r^edo:van", "r^edo:vn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uob/iča:jen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "neuob/iča:jen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "uob/iča:jeno:st", "uob/iča:jenosti", "uob/iča:jenošću",
    "neuob/iča:jeno:st", "neuob/iča:jenosti", "neuob/iča:jenošću",
    "međuvr/ije:me", "međuvr/e:me", "međuvr/emen|a|u|om|ima",
    // the pie pȉta in its other cases (pita itself: pita_is_a_pie() of clause.rs;
    // piti and pitom are also to drink and tame)
    "p^it|e|u|ama",
    "sm^a:tr|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "sm^a:tra:n", "sm^a:tra:n|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "n/a:vod||a|u|e|om|i|ima",

    // The accent queue of 22 December 2026 (ISSUES.md I-79; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, the tone and the
    // lengths of Školski rječnik (looked up that day), the maintainer's
    // Croatian list, which is to hold here too. opravdánje, ravnoprávnōst,
    // táma, dáma, hidraùlika (and the queue's spelling hidroulika), velikòdušnost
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
    "ravnopr/a:vno:st", "ravnopr/a:vnosti", "ravnopr/a:vnošću",
    "t/a:m|a|e|i|u|om|ama", "d/a:m|a|e|i|u|om|ama",
    "domj/e:n|ak|ka|ku|kom|ci|ke|cima", "domj/e:na:ka:",
    "ambij'ent", "ambij/ent|a|u|om|i|e|ima", "ambij/ena:ta:",
    "hidra/ulik|a|e|u|om", "hidra/ulici", "hidro/ulik|a|e|u|om", "hidro/ulici",
    "velik/odušno:st", "velik/odušnosti", "velik/odušnošću",
    "gostopr/i:mstv|o|a|u|om",
    "gostolj/ubiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p/a:žnj|a|e|i|u|o|om|ama",
    "pr/oveli",
    "spr/o:vod||a|u|om|ima",
    "snj/e:žilo", "sn/e:žilo",
    "n/azdravlja:nj|e|a|u|em|ima", "n/azdravlja:m",
    "svjež/in|a|e|i|u|om|ama", "svež/in|a|e|i|u|om|ama",
    "blješt/avil|o|a|u|om|ima", "blešt/avil|o|a|u|om|ima",
    // posjeti, posjete, poseti, posete are also the noun's plural and the
    // Serbian poseta's cases (pȍsjet, pȍsēta), the commoner words there: they
    // stay on their first syllable as they were, beside pòsjetiti in VERBS
    "p'osjet|i|e", "p'oset|i|e",
    // the passive ùskrāćen of Školski rječnik, beside uskrátim in VERBS
    "/uskra:ćen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // festìvāl with festivála in its other cases, as Croatian has it (the
    // rules had festívala), and the noun krȃj long, the other cases short
    // (Školski rječnik krȃj, krȁja); the preposition krȁj by the clause
    "festiv/a:l|a|u|e|om|i|ima",
    "kr^a:j",

    // The second accent queue of 23 December 2026 (ISSUES.md I-85; docs/formant.md,
    // "Stress"): the syllable the maintainer marks, in every form of each word,
    // the tone and the length of Hrvatski jezični portal, Školski rječnik and
    // Wiktionary (looked up that day), with the unstressed length, which Croatian leaves out. The
    // maintainer's Croatian list, which is to hold here too.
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
    "n/a:slo:vnic|a|e|i|u|o|om|ama", "s^e:rij|a|e|i|u|o|om|ama", "av/e:nij|a|e|i|u|o|om|ama",
    "em/o:cij|a|e|i|u|o|om|ama", "n/a:mje:rnic|a|e|i|u|o|om|ama", "n/a:me:rnic|a|e|i|u|o|om|ama",
    "n/a:mi:rnic|a|e|i|u|o|om|ama", "or/anic|a|e|i|u|o|om|ama", "z^a:bav|a|e|i|u|o|om|ama",
    "kol/umn|a|e|i|u|o|om|ama", "turn/e:j|a|e|i|u|o|om|ama", "magn/e:zij|a|e|i|u|o|om|ama",
    "dijagn/o:z|a|e|i|u|o|om|ama", "z^a:lih|a|e|i|u|o|om|ama", "hrv/atic|a|e|i|u|o|om|ama",
    "gosti/o:n|a|e|i|u|o|om|ama", "kup/ovin|a|e|i|u|o|om|ama", "z^ahval|a|e|i|u|o|om|ama",
    // Masculine nouns: nápor, názor (and Názor, Názorova ulica), dátum, súsjed
    // and súsjeda, siròmah siromáha, pr̀vak prváci, bùtik butíka butíci (the long
    // i as marked; HJP has bùtik), arsènal arsenála, gènerāl generála, kòstim
    // kostíma, pìjun pijúna, bȏd with bódovi (HJP), počétaka as marked,
    // šampánjac, mlàdenac mlàdenci, ugòstitelj, debitànata
    "n/a:por||a|u|e|om|i|ima", "n/a:zor||a|u|e|om|i|ima", "n/a:zorov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d/a:tum||a|u|e|om|i|ima", "s/u:sjed||a|u|e|om|i|ima|o|ama", "s/u:sed||a|u|e|om|i|ima|o|ama", "sir/oma:h",
    "sirom/a:h|a|u|om|e", "sirom/a:s|i|ima", "s^iromaše", "p/rva:k", "prv/a:k|a|u|om|e", "prv/a:c|i|ima", "p^rva:če",
    "b/utik", "but/i:k|a|u|om|e", "but/i:c|i|ima", "b/utiče", "ars/ena:l", "arsen/a:l|a|u|om|e|i|ima", "gen/era:l",
    "gener/a:l|a|u|om|e|i|ima", "k/osti:m", "kost/i:m|a|u|om|e|i|ima", "p/iju:n", "pij/u:n|a|u|om|e|i|ima",
    "b^o:d||a|u|om", "b/o:dov|i|a|e|ima", "šamp/a:nj|ac|ca|cu|cem|če|ce|ci|cima", "š/ampa:nja:ca:", "ml/adenac",
    "ml/ade:n|ca|cu|cem|če|ce|ci|cima", "ml/adena:ca:", "ug/ostitelj||a|u|em|e|i|ima", "debit/ana:ta:",
    "poč/e:ta:ka:",
    // Nouns in a consonant, neuter nouns and a plural: čȃst and strȃst with
    // částima, strástima (the locative části by the clause), požrtvóvnost,
    // kreatívnost, obrazovánje (HJP; Školski òbrazovānje), pȃmćenje, dȏba (HJP),
    // léđa, pȏst the fast (the short pȍst of the web by the clause)
    "č^a:st||i", "č^a:šću", "č/a:stima", "str^a:st||i", "str^a:šću", "str/a:stima", "požrtv/o:vno:st",
    "požrtv/o:vnost|i", "požrtv/o:vnošću", "kreat/i:vno:st", "kreat/i:vnost|i", "kreat/i:vnošću",
    "obrazov/a:nj|e|a|u|em|ima", "p^a:mće:nj|e|a|u|em|ima", "d^o:b|a|u|om", "l/e:đ|a|ima", "p^o:st",
    // Adjectives and pronouns: nevjeròjatan (nevjeròvatan, neveròvatan), bȋvši,
    // iskljùčiv, pósljednji (long as marked; the dictionaries have pòsljednjī),
    // bezòbrazan, nárednī, dóslovan, prestrášan (like strášan), njȇn, mȏj mòja,
    // nȅzaobilazan (as marked, and as Rečnik Matice srpske has it; the Croatian
    // dictionaries have nezaobìlazan), ukràden, òtvoren. Of skup only the forms
    // that are not the noun skȕp or the verb skupiti
    "nevjer/ojatan", "nevjer/ojatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nevjer/ovatan",
    "nevjer/ovatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "never/ovatan",
    "never/ovatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b^i:vš|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima",
    "isklj/učiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/o:slje:dnj|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima",
    "p/o:sle:dnj|i|a|e|eg|ega|em|emu|u|oj|om|ih|im|ima", "bez/obrazan",
    "bez/obrazn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/a:redn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima|eg|em",
    "d/o:slo:van", "d/o:slo:vn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "prestr/a:šan",
    "prestr/a:šn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nj^e:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m^o:j", "m/oj|a|e|i|u|eg|ega|em|emu|im|ih|ima|oj|om", "ukr/aden||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sk^u:p|o|og|oga|oj|ih", "/otvoren||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // Verbs whose forms the tables of verbs.rs do not build: trȇsti trésem; vȍzīm
    // beside vòziti; sȃnjām beside sánjati (Sanja the name by the clause); bíla,
    // bȋlo, bȋli, bȋle; pròveo, pròvela; predlážući beside prèdlažem
    "tr^e:st|i", "tr/e:s|e:m|e:š|e:|e:mo|e:te|u:|i|imo|ite|la|oh", "tr/e:su:ći", "tr^e:s|ao|lo|li|le",
    "tr/esen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v^oz|i:m|i:š|i:|i:mo|i:te|e:",
    "v^ožen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^a:nj|a:m|a:š|a:|a:mo|a:te", "b/i:la", "b^i:l|o|i|e",
    "pr/ove|sti|st|o|la|lo|li|le", "predl/a:žu:ći", "objašnj/a:vaj||te|mo", "prilagođ/a:vaj||te|mo",
    "prilagođ/a:v|a:m|a:š|a:|a:mo|a:te",
    // nȉkoliko, nȅkoliko; names: Lùkāč, Sára and Jȃn, Jána (HJP) at the head of a
    // clause too, Petko with a short e (the maintainer's answer; Petka by the
    // clause), Mercédes (HJP), Šenkòvski, Lȋdl, Dȁmir (HJP Dȁmīr), Matèja, Matèa
    // and Danijéla as marked (HJP has Dànijela and Daniéla)
    "n^ikoliko", "n^ekoliko", "merc/e:des||a|u|om|e|i|ima|ov", "šenk/ovsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l^i:dl||a|u|om|e|ov|ova|ovo|ovi|ove|ovu|ovom|ovoj|ovih|ovim",
    "d^ami:r||a|u|e|om|ov|ova|ovo|ovi|ove|ovu|ovom|ovoj|ovog|ovih|ovim", "mat/e|a|e|i|u|om",
    "mat/ej|a|e|i|u|o|om|ama", "danij/e:l|a|e|i|u|o|om|ama", "danij/e:lin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "mat/ejin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mat/ein||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "p/etko", "p/etkov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l/uka:č", "s/a:r|a|e|i|u|o|om", "j^a:n",
    "j/a:n|a|e|i|o",

    // The accent queue of 23 December 2026 (ISSUES.md I-81, I-86; docs/formant.md,
    // "Stress"): the metres and grams on their first syllable, which the
    // maintainer's rule of that day brings here too (a Croatian accent holds in
    // Serbian and Bosnian unless it is written for one language alone)
    "m^eta:ra:", "k^ilomet|ar|ra|ru|rom|ri|re|rima", "k^ilometa:ra:", "m/ilimet|ar|ra|ru|rom|ri|re|rima",
    "m/ilimeta:ra:", "d/ecimet|ar|ra|ru|rom|ri|re|rima", "d/ecimeta:ra:", "d/ekamet|ar|ra|ru|rom|ri|re|rima",
    "d/ekameta:ra:", "k^ilogram||a|u|om|i|e|ima", "d/ekagram||a|u|om|i|e|ima", "m/iligram||a|u|om|i|e|ima",

    // The third accent queue of 23 December 2026 and the words formed from its
    // words (ISSUES.md I-86; docs/formant.md, "The third accent queue"): the
    // Croatian entries, whose comments give their sources, with the unstressed
    // length, and the ekavian vȇsnīk, svedočànstvo, svèdočēnje. upita, krila,
    // zatvori, lista, Kata, osuđenici and the genitives plural by the clause
    "bud/al|a|e|i|u|om|ama", "b^udalo", "dist/anc|a|e|i|u|o|om|ama", "int/i:m|a|e|i|u|o|om|ama",
    "l/udar|a|e|i|u|o|om|ama", "ž/en|a|e|u|om|ama", "ž^eno", "n/a:učnic|a|e|i|u|o|om|ama",
    "vukoj/ebin|a|e|i|u|o|om|ama", "fant/a:zij|a|e|i|u|o|om|ama", "osuđ/enic|a|e|i|u|o|om|ama",
    "m/a:fij|a|e|i|u|o|om|ama", "mafij/ašic|a|e|i|u|o|om|ama", "pirot/ehnik|a|e|u|o|om|ama", "pirot/ehnici",
    "bl^u:dni:|k|ka|ku|kom|ke|če|ci|cima", "n^ovina:r||a|u|e|om|i|ima", "m^e:dij||a|u|e|em|i|ima",
    "laborat^o:rij||a|u|e|em|i|ima", "br^a:k||a|u|e|om", "n/a:učni:|k|ka|ku|kom|ke|če|ci|cima", "jugosl/ove:n",
    "jugoslov/e:n|a|u|e|om|i|ima", "jugosl/ave:n", "jugoslav/e:n|a|u|e|om|i|ima", "z/a:tvor||a|u|om|ima", "osuđ/eni:k",
    "osuđen/i:|ka|ku|kom|ke|ci|cima", "^osuđeni:če", "mafij/a:š||a|u|e|em|om|i|ima", "t/i:gar",
    "t/i:gr|a|u|e|om|i|ima|ov|ova|ovi|ove|ovu|ovo|ovom|ovog|ovih|ovim|ovima", "s^i:n||a|u|e|om", "l^i:st",
    "/upit||a|u|e|om|i|ima", "k^a:t||a|u|om", "svj/edok", "svjed/o|ka|ku|kom|ke|ci|cima", "sv/edok",
    "sved/o|ka|ku|kom|ke|ci|cima", "n^ovina:rov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "svjed/okov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n/a:učni:kov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bl^u:dni:kov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b^eograđan|in|ina|inu|inom|ine|i|a|e|ima",
    "b^eograđa:nk|a|e|i|u|o|om|ama", "bl^u:dniče:nj|e|a|u|em|ima", "proroč/anstv|o|a|u|om|ima", "pror/očansta:va:",
    "kr/i:l|o|a|u|om|ima", "sredst/a:va:", "sretst/a:va:", "pr/opao",
    "pr/opal|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st/a:lan", "st/a:lna",
    "st^a:ln|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "br^a:čn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mr/a:čan",
    "mr/a:čn|a|o", "mr^a:čn|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "d/opušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "n^a:jte", "sv^i:đ|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte",
    "v^i:đ|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte", "sv/i:đa:nj|e|a|u|em", "v/i:đa:nj|e|a|u|em", "^inti:man",
    "^inti:mn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "m^e:di:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bl^u:dnic|a|e|i|u|o|om|ama", "jugosl/ove:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "jugosl/ave:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pirot/ehniča:r||a|u|e|om|i|ima",
    "z/a:tvorsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zatvor/eni:k", "zatvoren/i:|ka|ku|kom|ke|ci|cima",
    "z^atvoreni:če", "d/opust|i:m|i:š|i:mo|e:", "bl^u:d||a|u|om", "bl^u:dan", "bl/u:dna",
    "bl^u:dn|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "bl^u:dničin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "bl^u:dničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "brakol/o:mstv|o|a|u|om|ima",
    "brakor/a:zvodn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "bud/alast||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "budal/a:štin|a|e|i|u|o|om|ama", "int/i:mno:st", "int/i:mnost|i|ima", "int/i:mnošću",
    "jedn/okatnic|a|e|i|u|o|om|ama", "viš/ekatnic|a|e|i|u|o|om|ama",
    "jedn/okatn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "jugosl/ove:nk|a|e|i|u|o|om|ama",
    "jugosl/ave:nk|a|e|i|u|o|om|ama", "jugoslov/e:nstv|o|a|u|om|ima", "jugoslav/e:nstv|o|a|u|om|ima",
    "kr/i:lc|e|a|u|em|ima", "kr^i:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "lab/orantic|a|e|i|u|o|om|ama",
    "laborat^o:ri:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^i:šć|e|a|u|em", "l/i:stak", "l/i:stk|a|u|om",
    "l/i:stc|i|ima", "maf/ija:šk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mafij/a:štv|o|a|u|om|ima",
    "mr^a:čnja:|k|ka|ku|kom|ke|če|ci|cima", "mr^a:čnjačk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "mr^a:čnja:štv|o|a|u|om|ima", "mr/a:čno:st", "mr/a:čnost|i|ima", "mr/a:čnošću",
    "n/a:učničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "nedop/ustiv||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "novin/a:rstv|o|a|u|om|ima", "pirot/ehniča:rk|a|e|i|u|o|om|ama", "pr/opada:nj|e|a|u|em", "pr/orica:nj|e|a|u|em|ima",
    "dop/u:šta:nj|e|a|u|em", "proroč/ansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s^i:novsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st/a:lež||a|u|e|i|om|em|ima", "st/a:lno:st",
    "st/a:lnost|i|ima", "st/a:lnošću", "svjedoč/anstv|o|a|u|om|ima", "svjed/očansta:va:", "svj/edoče:nj|e|a|u|em|ima",
    "tv/o:rniča:r||a|u|e|om|i|ima", "tv/o:rniča:rk|a|e|i|u|o|om|ama", "/upitan",
    "/upitn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vj^e:sni:|k|ka|ku|kom|ke|če|ci|cima",
    "b^eograđansk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mr^a:č|i:m|i:š|i:|i:mo|e:", "smr^a:č|i:m|i:š|i:|i:mo|e:",
    "/uzrokuj|e:m|e:š|e:|e:mo|e:te|u:|u:ći", "/uzroku:j||mo|te", "pro/uzrokuj|e:m|e:š|e:|e:mo|e:te|u:|u:ći",
    "pro/uzroku:j||mo|te", "/uzrokova:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pro/uzrokova:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "zatvor/enic|a|e|u|o|om|ama",
    "mult/ime:dij|a|e|i|u|o|om|ama", "fant/a:zi:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zatvoren/ištv|o|a|u|om|ima", "v^e:sni:|k|ka|ku|kom|ke|če|ci|cima", "svedoč/anstv|o|a|u|om|ima", "sved/očansta:va:",
    "sv/edoče:nj|e|a|u|em|ima",
    // ... and the words of the families that Croatian had right already
    "tv/o:rnic|a|e|i|u|o|om|ama", "tv/o:rničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "mr^a:k||a|u|om", "ž^e:nk|a|e|i|u|o|om|ama",
    "l^istopa:d||a|u|om|e|i|ima",

    // The participles of ìzreći, òdreći, pòreći, zàreći, pròreći, ùreći and
    // dòreći (HJP): ìzrekao, òdrekao like ìzrekla, òdrekla; the rule for -ao
    // had put them on the second syllable (ISSUES.md I-89)
    "/izrekao", "/odrekao", "p/orekao", "z/arekao", "pr/orekao", "/urekao", "d/orekao",

    // rȅkao, rèkla, rȅklo, rȅkli, rèkoh, rȅče, rȅknēm (Školski rječnik, HJP),
    // which the stem of réka (river) above had taken; and rȇčnī, the ekavian
    // rijȇčnī (ISSUES.md I-89)
    "r^eći", "r^ekao", "r/ekla", "r^ekl|o|i|e", "r^eka:vši", "r/eko|h|smo|ste|še", "r^eče", "r/ecite",
    "r^ekn|e:m|e:š|e:|e:mo|e:te|u:", "r^e:čn|i|a|o|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // lepéza (the maintainer, 23 December 2026, ISSUES.md I-90; HJP, Školski
    // rječnik), and from the same two: lèptīr, leptìrica, lèpezast, ljepòta,
    // mljekárstvo, mljèkārnica, bjelútak, with the ekavian spellings
    // lepr̀šav, not a form of a verb in -avati (HJP, Školski rječnik)
    "lep/ršav||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "lep/e:z|a|e|i|u|o|om|ama", "b/ilježe:nj|e|a|u|em|ima", "b/eleže:nj|e|a|u|em|ima", "l/epezast*", "l/epti:r", "lept/iric|a|e|i|u|o|om|ama",
    "ljep/ot|a|e|i|u|o|om|ama", "lep/ot|a|e|i|u|o|om|ama", "mljek/a:rstv|o|a|u|om", "mlek/a:rstv|o|a|u|om",
    "mlj/eka:rnic|a|e|i|u|o|om|ama", "ml/eka:rnic|a|e|i|u|o|om|ama",
    "bjel/u:t|ak|ka|ku|kom|ke", "bjel/u:|ci|cima", "bel/u:t|ak|ka|ku|kom|ke", "bel/u:|ci|cima",

    // The ekavian forms of lijep, bijel, mlijeko and lijepak with their long
    // vowel, one by one: a stem for them had also taken leptir, lepeza,
    // beležiti, beleg and mlekar (ISSUES.md I-90). lȅpšī, lȅpēt, bèleg,
    // bèlica, mlèkār, mlèkārskī are short
    "l/e:p|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "l^e:p", "b^e:l", "l/e:pak", "l/e:plje:nj|e|a|u|em|ima", "b/e:lje:nj|e|a|u|em|ima", "l/e:pk|a|u|om|ovi|ove|ova|ovima", "b/e:l|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "b/e:lac",
    "b/e:lc|a|u|em|i|e|ima", "b/e:lk|a|e|i|u|o|om|ama", "ml/e:k|o|a|u|om|ima",
    "l^epš|i|a|e|u|eg|ega|em|emu|oj|om|ih|im|ima", "l^epe:t||a|u|om|i|e|ima", "b/eleg||a|u|om|i|e|ima",
    "b/elic|a|e|i|u|o|om|ama", "ml/eka:r", "ml/eka:rsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",

    // The Croatian accent queue of 25 December 2026 (ISSUES.md I-171) in this
    // language too: the words the maintainer marked and those formed from
    // them, with the lengths after the accent and the ekavian spellings. The
    // departures from the dictionaries and the readings by the clause are the
    // Croatian ones (hr/lexicon/entries.rs, clause.rs)
    "t/o:rb|a|e|i|u|o|om|ama", "t/orbic|a|e|i|u|o|om|ama", "t/orba:r",
    "ob/i:teljsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "tr^a:g||a|om", "tr/a:gu", "tr^agov|i|a|e|ima",
    "olimpij/a:d|a|e|i|u|o|om|ama", "b/a:k|a|e|i|u|o|om|ama", "b/a:kic|a|e|i|u|o|om|ama",
    "b/a:kin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^u:d", "s/u:d|a|u|om|ovi|ova|ove|ovima",
    "s/u:dnic|a|e|i|u|o|om|ama", "s/u:dničk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s/udsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s^udben|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s/u:dac",
    "s/u:c|a|u|em|i|e|ima", "s/u:dc|a|u|em|i|e|ima", "s^u:če", "s^u:dče", "s^u:da:ca:", "s/utkinj|a|e|i|u|o|om|ama",
    "s/u:di|ti|o|la|lo|li|le", "s^u:d|i:m|i:š|i:|i:mo|e:", "s^u:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "s/u:đe:nj|e|a|u|em|ima", "kaf/an|a|e|i|u|o|om|ama", "k/ava:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k/afa:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/učinak", "/uči:nk|a|u|om|e", "/uči:nc|i|ima",
    "/učina:ka:", "učink/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "prev/arant||a|u|om|e|i|ima",
    "prev/arana:ta:", "prev/arantic|a|e|i|u|o|om|ama", "prev/arantsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/u:k|a|e|om|ama", "l^u:ku", "l/u:ci", "n/a:zi:vni:k||a|u|om|e", "n/a:zi:vni:c|i|ima", "n/a:zi:vni:če",
    "šk^o:l|a|e|i|u|o|om|ama", "šk^o:lic|a|e|i|u|o|om|ama", "šk/olsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "škol/a:rac", "škol/a:rc|a|u|em|i|e|ima", "šk/ola:rk|a|e|i|u|o|om|ama", "šk/olstv|o|a|u|om",
    "škol/arin|a|e|i|u|o|om|ama", "šk^olova|ti|la|li", "s/a:m|a|i|u|e|og|oga|om|ome|omu|oj|ih|im|ima",
    "sam/oć|a|e|i|u|o|om|ama", "vr/i:snu|ti|o|la|lo|li|le|vši", "vr/i:sni||te", "vr^i:sn|e:m|e:š|e:|e:mo|e:te|u:",
    "vr^isak", "vr^i:sk|a|u|om", "vr^iskov|i|a|e|ima", "vr/i:šta|ti|o|la|lo|li|le",
    "vr/i:št|i:m|i:š|i:|i:mo|i:te|e:|e:ći", "vr/i:šta:nj|e|a|u|em", "bos/a:na:ca:", "b^osa:nče",
    "b/osa:nk|a|e|i|u|o|om|ama", "š/i:ša|ti|o|la|lo|li|le|vši|ju:", "š^i:š|a:m|a:š|a:|a:mo|a:te|a:j|a:jmo|a:jte",
    "š^i:ša:n||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "š/i:ša:nj|e|a|u|em|ima", "milij/a:rd|a|e|i|u|o|om|ama",
    "milij/arde:r", "milijard/e:r|a|u|om|e|i|ima", "sp/a:si||ti|o|la|lo|li|le|vši|te", "sp^a:s|i:m|i:š|i:mo|e:",
    "sp^a:šen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "sp^a:s||a|u|om", "sp/asitelj||a|u|em|i|e|ima", "sp/asilac",
    "sp/asioc|a|u|em|i|e|ima", "sp/asila:ca:", "spas/onosan", "spas/onosn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "sr^a:m||a|u|om", "sr/a:mi|ti|o|la|lo|li|le|te", "sr/a:m|i:m|i:š|i:|i:mo|e:", "sram/ot|a|e|i|u|o|om|ama",
    "sr^amotan", "sr^amotn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "fin/a:l|e|a|u|em|om|i|ima",
    "polufin/a:l|e|a|u|em|om|i|ima", "f/ina:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "poluf/ina:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "niv/o|a|u|om|i|e|ima", "dipl/o:m|a|e|i|u|o|om|ama",
    "d/iplo:msk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "dipl/omat||a|u|om|e|i|ima", "ž/iri:",
    "žir/ij|a|u|em|i|e|ima",
    "št/e:d|jeti|jet|jela|jelo|jeli|jele|jevši|io|i:|i:m|i:š|i:mo|i:te|e:|e:ći|jeću|jećeš|jeće|jećemo|jećete",
    "št/e:d|eti|et|ela|elo|eli|ele|evši|eo|eću|ećeš|eće|ećemo|ećete", "št/e:đe:nj|e|a|u|em",
    "ušt/e:d|jeti|jet|jela|jelo|jeli|jele|jevši|io|ite|jeću|jećeš|jeće|jećemo|jećete",
    "ušt/e:d|eti|et|ela|elo|eli|ele|eo", "/ušte:d|i:m|i:š|i:mo",
    "/ušte:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^ušted|a|e|u|om|ama", "/ušte:di:",
    "št/ediš|a|e|i|u|om|ama", "šted/ionic|a|e|i|u|o|om|ama", "št^e:dn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "z/atvoren||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "z/atvoreno:st", "z/atvorenost|i|ima", "z/atvorenošću",
    "invest/i:cij|a|e|i|u|o|om|ama", "invest/i:ci:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "inv/esti:tor||a|u|om|e|i|ima", "b/udžet", "budž/et|a|u|om|i|e|ima",
    "b/udžetsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "infrastrukt/u:r|a|e|i|u|o|om|ama",
    "infrastr/uktu:rn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "infrastr/uktu:ran", "strukt/u:r|a|e|i|u|o|om|ama",
    "str/uktu:rn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "str/uktu:ran", "k/onzum||a|u|om|e|i|ima",
    "k^onzu:mn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "instit/u:cij|a|e|i|u|o|om|ama",
    "instit/u:ci:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "distrib/u:cij|a|e|i|u|o|om|ama",
    "distrib/u:ci:jsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "r^a:st||a|om", "r/a:stu", "r/a:st|em|eš|e|emo|ete",
    "r^a:st|i|ao|avši", "r/a:sla", "r^a:sl|o|i|e", "r/a:stu:ći", "r/astu:ć|a|e|eg|em|u|oj|im|ih|ima",
    "/odra:st|i|ao|avši", "odr/a:st|em|eš|e|emo|ete|u:", "/odra:sl|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "/odra:slo:st", "odr/a:sta|ti|la|lo|li|le|ju:", "/odra:st|a:m|a:š|a:|a:mo|a:te", "odr/a:sta:nj|e|a|u|em",
    "n/ara:st|i|ao|avši", "nar/a:st|em|eš|e|emo|ete|u:", "n/ara:sl|a|o|i|e", "/izra:st|i|ao|avši",
    "izr/a:st|em|eš|e|emo|ete|u:", "/izra:sl|a|o|i|e", "p/ora:st|i|ao|avši", "por/a:st|em|eš|e|emo|ete",
    "p/ora:sl|a|o|i|e", "p^ora:st||a|u|om", "^uzra:st||a|u|om|i|e|ima", "pr^ira:st||a|u|om", "/ura:st|i|ao|avši",
    "ur/a:st|em|eš|e|emo|ete|u:", "/ura:sl|a|o|i|e", "pr/era:st|i|ao|avši", "prer/a:st|em|eš|e|emo|ete|u:",
    "pr/era:sl|a|o|i|e", "/obra:st|i|ao|avši", "obr/a:st|em|eš|e|emo|ete|u:", "/obra:sl|a|o|i|e",
    "z/ara:st|i|ao|avši", "zar/a:st|em|eš|e|emo|ete|u:", "z/ara:sl|a|o|i|e", "d^a:j||mo|te",
    "n/apust|i:m|i:š|i:mo|e:", "n/apušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/opust|i:m|i:š|i:mo",
    "pr/opušten||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/opust||a|u|om|e|i|ima", "st/a:bl|o|a|u|om|ima",
    "za/obi:ć|i|", "za/obi:đ|e:m|e:š|e:|e:mo|e:te|u:", "zaob/i:đ|i|imo|ite|oh", "za/obiš|ao|la|lo|li|le|avši",
    "za/obi:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "/obi:ć|i|", "/obi:đ|e:m|e:š|e:|e:mo|e:te|u:",
    "ob/i:đ|i|imo|ite|oh", "/obiš|ao|la|lo|li|le|avši", "/obi:đen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "pr^i:ć|i|", "pr^i:đ|e:m|e:š|e:|e:mo|e:te|u:", "pr/i:đ|i|imo|ite|oh", "pr/iš|ao|la|lo|li|le|avši", "vl^a:s||i",
    "vl/a:sima", "kl^o:mp|a|e|i|u|o|om|ama",
    "ož/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "ož/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ož/i:vi|ti|la|lo|li|le",
    "/oži:vljen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "zaž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "zaž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ž/i:vlje:nj|e|a|u|em",
    "naž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "naž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "už/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "už/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete",
    "saž/i:v|jeti|jet|jela|jelo|jeli|jele|jeh|je|jesmo|jeste|ješe|jevši|io|i|imo|ite|im|iš|e|jeću|jećeš|jeće|jećemo|jećete",
    "saž/i:v|eti|et|ela|elo|eli|ele|eh|esmo|este|eše|evši|eo|eću|ećeš|eće|ećemo|ećete", "ž^ivo:st", "ž^iva:han",
    "ž^iva:hn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "vr/a:bac", "vr/a:pc|a|u|em|i|e|ima", "vr^a:pče",
    "vr^a:ba:ca:", "vr/apčić||a|u|em|i|e|ima", "svr/a:bac", "svr/a:pc|a|u|em|i|e|ima", "svr^a:ba:ca:",
    "svr^a:b||a|u|om", "sv/rbi:", "sv/rbje|ti|la|lo", "sl/a:nac", "sl/a:nc|a|u|em|i|e|ima", "sl^a:na:ca:",
    "incid/ent||a|u|om|e|i|ima", "incid/ena:ta:", "r^asu|o|la|li|le|vši", "r/asu:ti",
    "r^asu:t||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "ras/u:l|o|u|om", "ras/u:ć|e|a|u|em",
    "t^oplomje:r||a|u|om|e|i|ima", "t^oplome:r||a|u|om|e|i|ima", "r^o:d", "r^od|a|om", "r/odu", "r^odov|i|a|e|ima",
    "r^odbin|a|e|i|u|o|om|ama", "r^odn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "k^o:dn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "hipot/e:z|a|e|i|u|o|om|ama",
    "hip/otetsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "hipot/etičn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "t/i:me", "nj/i:me", "t^i:m||a|u|om", "t/imov|i|a|e|ima", "t^i:msk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "z/i:m|a|e|om|ama", "z^i:m|u|i", "z^i:msk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "građev/i:n|a|e|i|u|o|om|ama", "gr^ađevi:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "gr^ađe:vn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "građevin/a:rstv|o|a|u|om", "stat/u:t||a|u|om|e|i|ima",
    "st^atuta:rn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "st^atuta:ran", "z/o:n|a|e|i|u|o|om|ama",
    "z^o:nsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "intelig/e:ncij|a|e|i|u|o|om|ama", "m^i:sao", "m^i:šlju",
    "m/i:slima", "m^isl|i:m|i:š|i:mo|e:", "m^isli||ti|o|la|lo|li|le", "m^išlje:nj|e|a|u|em",
    "m/isaon||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "lj^u:d|i|e", "lj/u:dima",
    "lj/udsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/ovla:č|i:m|i:š|i:|i:mo|e:",
    "pr/ovla:čen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "eksperim/ent||a|u|om|e|i|ima", "eksperim/ena:ta:",
    "^eksperimenta:ln|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^eksperimenta:lan", "epiz/o:d|a|e|i|u|o|om|ama",
    "^epizo:dn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "^epizo:dan", "neandert/a:lac", "neand/erta:la:ca:",
    "neand/erta:lsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "s/elektor||a|u|om|e|i|ima",
    "s/elektorsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "kć^i:", "kć^e:r",
    "kć^er|i|ju", "kć/erima", "kć/e:rk|a|e|i|u|o|om|ama", "kć/e:rci", "ć/e:rk|a|e|i|u|o|om|ama", "ć/e:rci", "ć^e:r",
    "ć^er|i|ju", "ć/erima", "k/o:k|a|e|i|u|o|om|ama", "š^um|a|e|i|u|o|om|ama",
    "š^umsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "š^uma:r||a|u|om|e|i|ima",
    "š^uma:rsk|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "šum/ovit||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "š/u:mov|i|a|e|ima", "pr/epun||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "pr/epuni|ti|o|la|lo|li|le",
    "pr/epun|i:m|i:š", "v/od|a|e|om|ama", "v^odu",
    "v/oden|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v/odi|ti|o|la|lo|li|le|te", "v^od|i:m|i:š|i:mo",
    "v^ođen||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "v^ođ|a|e|i|u|om|ama",
    "p/o:dzeman", "p/o:dze:mn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "p/o:dze:mlj|e|a|u|em|ima", "p^u:ž", "p/u:ž|a|u|em",
    "p/u:žev|i|a|e|ima", "m^u:ž||a|u|em", "m^užev|i|a|e|ima", "n^ogu", "n/ozi",
    "kontr/oliš|e:m|e:š|e:|e:mo|e:te|u:|i|ite", "provl/a:če:nj|e|a|u|em",
    "d/a:vidov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "l/u:kin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m/u:jin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "m/u:jov||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    "f/a:tin||a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima",
    // The maintainer's rules for luka, šuma and kod (ISSUES.md I-172): what is
    // formed from šȗm after HJP (šúmovi above, šúmjeti, šúmēćī, zašúmjeti) and
    // Školski (šȗman, šumárak, šȕmor); šúmiti is in verbs.rs. barkod, in
    // neither, has the long o of bar kod.
    "š/u:mje|ti|la|lo|li|le|vši", "zaš/u:mje|ti|la|lo|li|le|vši", "š/u:me:ći", "š/u:mlje:nj|e|a|u|em",
    "š/u:me|ti|o|la|lo|li|le", "zaš/u:me|ti|o|la|lo|li|le",
    "š^u:man", "š^u:mn|a|o|i|e|u|og|oga|om|ome|omu|oj|ih|im|ima", "š^umo:r", "š^umor|a|u|om",
    "šum/a:rak", "šum/a:rk|a|u|om|e", "šum/a:rc|i|ima", "š/uma:ra:ka:",
    "b^arko:d||a|u|om|i|e", "b^arko:dov|i|a|e|ima",
    "l/u:ki",
];

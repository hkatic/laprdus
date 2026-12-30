/// Verbs whose root has the long "ije" (podijéliti, promijéniti, zalijévati).
/// After a prefix the spelling "ije" marks the verb: the nouns beside it have
/// the short "je" (podjela, promjena, zamjena). The front end puts the accent
/// on the "ije", or shifts it in the present and passive participle
/// (StressRules::verb_form); nothing else tells it that "podijeli", "podijelio"
/// and "podijeljen" belong to "podijeliti".
///
///   root:classes[:prefixes]
///   i  verb in -iti (podijeliti, podijelim, podijeli, podijelio, podijeljen)
///   a  verb in -ati (pomiješati, pomiješam, pomiješaj, pomiješao, pomiješan)
///   t  verb in -ati whose present has another root (dolijetati)
///   e  that present root (dolijećem, podliježem)
///   prefixes: the only ones the root takes, where any prefix would also
///   match nouns (povijest, pripovijest, zapovijed)
#[rustfmt::skip] // the entries stand in rows under the comments that give their sources
pub(crate) static IJE_VERBS: &[&str] = &[
    // HJP podijéliti, prez. pòdijēlīm, prid. trp. pòdijēljen; proslijéditi,
    // pròslijēdīm, pròslijēđen; namijéniti, nàmijēnīm, nàmijēnjen.
    "dijel:i", "mijen:i", "lijep:i", "cijen:i", "bijed:i", "slijed:i",
    "vrijed:i", "zlijed:i", "trijeb:i", "riješ:i", "liječ:i", "slijep:i",
    "bijel:i", "cijel:i", "mijet:i", "svijetl:i", "rijed:i", "prijet:i",
    "cijed:i", "korijen:i", "plijen:i", "lijen:i", "smiješ:i", "tijesn:i",
    "strijel:i", "nijem:i", "bijesn:i", "griješ:i", "mijes:i", "cijep:ia",
    "prijed:i:una", "vijest:i:iz na nago", "svijest:i:o po",
    "miješ:a", "lijev:a", "grijev:a", "spijev:a", "dijev:a", "zrijev:a",
    "gorijev:a", "pijev:a", "sijec:a", "drijem:a", "mijer:a",
    "htijev:a:za", "umijev:a:raz sporaz", "olijev:a:od", "starijev:a:za",
    "povijed:a:pri za is pro",
    "lijet:t", "lijeć:e", "lijeg:t", "lijež:e",
];

/// Other verbs, as whole stems with the accent of the infinitive marked as in
/// the lexicon above: uréditi, otvòriti, pročìtati, pokrénuti. Their forms
/// keep that accent on the root (urédi, urédio, otvòri, pročìtaj, pokréni) but
/// for the shifts below; StressRules::verb_form() builds the forms. One text in
/// `hr`, `sr` and `bs`, with the ekavian verbs (ISSUES.md I-199).
///
///   st'e:m=class and flags (' automatic tone, / rising, ^ falling)
///   i  -iti, -im      (urediti, uredim, uredi, uredio, uređen)
///   a  -ati, -am      (pročitati, pročitam, pročitaj, pročitao, pročitan)
///   u  -nuti, -nem    (pokrenuti, pokrenem, pokreni, pokrenuo, pokrenut)
///   t  -ati, where the present has another stem (pokazati, pokazao, pokazan)
///   e  that stem, or any present in -em (pokažem, pokaži; unesem, unesi)
///   <  the dictionaries move the accent one syllable back in the present
///      (ùrēdīm, òtvorīm, pòkāžēm), and so do the voices (the maintainer,
///      26 December 2026; the Croatian ones did for single verbs before)
///   p  ... and in the passive participle (ùrēđen);  P: to the first syllable
///   n  the imperative is spelled like a form of a noun or adjective (potvrdi,
///      uredi, otvori, načini, napomeni; for classes a and u the third
///      person: oprema, proba, napomene, napomenu).
///      It is read as the verb only at the head of a clause ("Potvrdi",
///      "Ne zaboravi"); elsewhere the other word has priority.
///
/// The accents are those of Hrvatski jezični portal (October 2026); the
/// stems were generated from its entries, the noun twins from its answers
/// for the imperative forms. A verb that is not here gets the accent of the
/// syllable before its ending (prefixed_verb() in stress.rs), which is wrong for
/// many: compare it with Školski rječnik, whose paradigms decide where the two
/// differ (the 1,600 commonest verbs were, on 26 December 2026).
#[rustfmt::skip] // the entries stand in rows under the comments that give their sources
pub(crate) static VERBS: &[&str] = &[
    // ŠR/HJP perfective pògledati, pògledām, pògledāj, pògledao.
    // The less common imperfective poglédati needs a written accent or
    // a user entry; the ordinary perfective is the unmarked default.
    "p/ogled=a",
    // pòdizati / pòdižēm / pòdiži / pòdizao / pòdizān.
    "p/odiz=t", "p/odiž=e",
    // ŠR/Mrežnik nádati/nádao/nádajū. Croatian falling present and
    // imperative forms are exact entries; náda (noun) wins over nada.
    "n/a:d=an",
    // ŠR/HJP ponádati/ponádao, but pònādām/pònādāj;
    // third-person plural ponádajū keeps the infinitive's long rising a.
    "pon/a:d=a<",
    // ŠR/HJP rázlikovati / rázlikovao; ŠR rázlikovān.
    // -ov- + the existing -ati class; Croatian -uj- forms are above.
    "r/a:zlikov=t",
    // ŠR/HJP: zatégnuti, rastégnuti, protégnuti; long rising e in
    // infinitives/imperatives/active forms, but zàtēgnēm / zàtēgnūt,
    // ràstēgnēm / ràstēgnūt, pròtēgnēm / pròtēgnūt.
    "zat/e:g=u<p", "rast/e:g=u<p", "prot/e:g=u<p",
    // ŠR/HJP: ìspraviti / ìspravio / ìspravljen, pòmisliti / pòmislio,
    // víriti / vírīm / víri / vírio. Whole stems avoid other derivatives.
    "/isprav=i", "p/omisl=i", "v/i:r=i",
    // ŠR/HJP òstarīm, òstarē, òstari, òstario: short rising o, short a.
    // Also covers òstariti; Croatian -jeti forms are in the lexicon's entries.
    "/ostar=i",
    // ŠR/HJP pòklanjati, pòklanjām, pòklanjajū, pòklanjāj,
    // pòklanjao, pòklanjān, pòklanjānje: one regular -ati paradigm.
    "p/oklanj=a",
    // ŠR/HJP: explicit short rising accents also matter on the first
    // syllable; generic suffix rules had moved these active forms.
    "pretp/ostav=i", "/osjeć=a", "/ostav=i", "p/okuš=a",
    "s/usret=t", "s/usreć=e", "p^ad=a",
    // dogáđati / dogáđajū, but dògāđām.
    "dog/a:đ=a<",
    // ŠR/HJP nàmignuti, nàmignēm, nàmigni, nàmignuo.
    "n/amig=u",
    "ur'e:d=i<pn", "odr'e:d=i<pn", "nar'e:d=i<p", "sr'e:d=i", "preur'e:d=i<p",
    "uklj'u:č=i<p", "isklj'u:č=i<p", "zaklj'u:č=i<p", "priklj'u:č=i<p",
    "odl'u:č=i<p", "na'uč=i<p", "pro'uč=i<p", "po'uč=i<p", "ur'u:č=i<p",
    "nar'u:č=i<p", "por'u:č=i<p", "prepor'u:č=i<p", "ispor'u:č=i<p",
    "potv'r:d=i<pn", "utv'r:d=i<pn", "tv'r:d=i", "ob'uhvat=i", "pretr'a:ž=i<p",
    "istr'a:ž=i<p", "potr'a:ž=i<p", "tr'a:ž=i", "ozn'a:č=i<p", "zn'a:č=i",
    "spr'e:m=i", "pripr'e:m=i<pn", "opr'e:m=i<pn", "otv'or=i<pn",
    "zatv'or=i<pn", "pretv'or=i<p", "ostv'a:r=i<p", "ukl'on=i<p",
    "pokl'on=i<pn", "pon'ov=i<p", "obn'ov=i<pn", "odgov'o:r=i<pn",
    "dogov'or=i<pn", "izgov'or=i<pn", "progov'or=i<", "gov'or=i<pn",
    "dozv'ol=i<pn", "omog'u:ć=i<p", "onemog'u:ć=i<p", "za'ustav=i",
    "usp'ostav=in", "zab'orav=i", "obj'a:v=i<pn", "prij'a:v=i<pn",
    "odj'a:v=i<pn", "naj'a:v=i<pn", "izj'a:v=i<pn", "j'a:v=i", "poj'a:v=i<n",
    "ispr'a:zn=i<pn", "uč'in=i<p", "nač'in=i<pn", "za'ustavlj=a",
    "pr'esluš=a", "p/osluš=a", "pr'egled=a", "vr'a:t=i", "povr'a:t=i<p",
    "svr'a:t=i", "navr'a:t=i<n", "odvr'a:t=i<p", "obr'a:t=i<p", "pl'a:t=i",
    "upl'a:t=i<pn", "ispl'a:t=i<pn", "napl'a:t=i<pn", "dopl'a:t=i<pn",
    "k'u:p=i", "otk'u:p=i<pn", "proš'i:r=i<p", "raš'i:r=i<p",
    "sm'a:nj=i", "um'a:nj=i<p", "pov'eć=ap", "uv'eć=ap", "poj'ač=ap",
    "oj'ač=ap", "ut'iš=ap", "pribl'i:ž=i<p", "ud'a:lj=i<p", "dop'ust=i<pn",
    // ŠR/HJP ìspustīm, ìspušten; ispùsti/ispùstio stay.
    "isp'ust=i<pn", "prop'u:st=i<pn", "nap'u:st=i<p", "otp'ust=i<pn",
    // sàstavi at clause head versus the noun plural sástavi.
    "s/astav=in",
    "zabr'a:n=i<pn", "obr'a:n=i<pn", "br'a:n=i", "od'obr=i<p", "izb'a:c=i<p",
    "ub'a:c=i<p", "preb'a:c=i<p", "odb'a:c=i<p", "nab'a:c=i<p", "zab'a:c=i<p",
    "b'a:c=i", "izv'r:š=i<p", "zav'r:š=i<p", "dov'r:š=i<p", "izr'a:d=i<pn",
    "obr'a:d=i<pn", "ur'a:d=i<p", "zar'a:d=i<pn", "odr'a:d=i<p",
    "prer'a:d=i<pn", "nagr'a:d=i<pn", "ugr'a:d=i<p", "izgr'a:d=i<p",
    "sagr'a:d=i<p", "gr'a:d=i", "pohr'a:n=i<pn", "sahr'a:n=i<pn", "hr'a:n=i",
    // HJP: zaštítiti, but zàštītīm and zàštīćen.
    "nahr'a:n=i<p", "zašt'i:t=i<pn", "odg'od=i<pn", "dog'od=i<", "pog'od=i<p",
    "ug'od=i<pn", "prilag'od=i<p", "pohv'a:l=i<pn", "hv'a:l=i", "zahv'a:l=i<n",
    "up'a:l=i<pn", "zap'a:l=i<p", "ug'a:s=i<p", "g'a:s=i", "ispr'o:b=a<p",
    "p'odes=i", "k'orist=in", "ub'rz=a<",
    "pr'o:b=a", "proč'it=ap", "oč'it=ap", "izrač'un=aPn", "rač'un=an",
    "obrač'un=aPn", "zaklj'uč=ap", "otklj'uč=ap", "p'i:t=a", "up'i:t=a<p",
    "zap'i:t=a<p", "pr/i:č=a", "ispr'i:č=a<p", "sv'i:r=a", "m'o:r=a",
    "up'ozn=ap", "prep'ozn=ap", "prid'od=aP", "k'a:z=t", "k'a:ž=e",
    "pok'a:z=tp", "pok'a:ž=e<", "prik'a:z=tp", "prik'a:ž=e<", "dok'a:z=tp",
    "dok'a:ž=e<", "otk'a:z=tp", "otk'a:ž=e<", "zak'a:z=tp", "zak'a:ž=e<",
    "isk'a:z=tp", "isk'a:ž=e<", "uk'a:z=tp", "uk'a:ž=e<", "p'i:s=t",
    "p'i:š=e", "nap'i:s=tp", "nap'i:š=e<", "up'i:s=tp", "up'i:š=e<",
    "isp'i:s=tp", "isp'i:š=e<", "op'i:s=tp", "op'i:š=e<", "zap'i:s=tp",
    "zap'i:š=e<", "potp'i:s=tp", "potp'i:š=e<", "prep'i:s=tp", "prep'i:š=e<",
    "otp'i:s=tp", "otp'i:š=e<", "pop'i:s=tp", "pop'i:š=e<", "dop'i:s=tp",
    "dop'i:š=e<", "prop'i:s=tp", "prop'i:š=e<", "v'e:z=t", "v'e:ž=e",
    "pov'e:z=tp", "pov'e:ž=e<", "zav'e:z=tp", "zav'e:ž=e<", "priv'e:z=tp",
    "priv'e:ž=e<", "odv'e:z=tp", "odv'e:ž=e<", "sv'e:z=t", "sv'e:ž=e",
    "obv'e:z=tp", "obv'e:ž=e<", "pokr'e:=u<p", "okr'e:=u<p", "zakr'e:=u<p",
    "skr'e:=u", "preokr'e:=u<p", "pom'ak=u<p", "odm'ak=u<p", "prim'ak=u<p",
    "razm'ak=u<p", "dod'i:r=u<p", "dot'ak=u<p", "spom'e:=u<p", "napom'e:=u<pn",
    "iz'ostav=i", "up'u:t=i<pn", "stv'a:r=a", "otv'a:r=a<", "zatv'a:r=a<",
    "pretv'a:r=a<", "odgov'a:r=a<", "razgov'a:r=a<", "dogov'a:r=a<",
    "izgov'a:r=a<", "pon'a:vlj=a<", "obn'a:vlj=a<", "pripr'e:m=a<n",
    "spr'e:m=a", "opr'e:m=a<n", "premj'e:št=a<", "namj'e:št=a<", "pre'usmjer=i",
    "z'a:mjer=i", "iskor'ist=i<p", "sl'u:ž=i", "posl'u:ž=i<p", "zasl'u:ž=i<p",
    "zam'ol=i<p", "don'os=i<pn", "odn'os=i<pn", "pren'os=i<p", "un'os=i<pn",
    "izn'os=i<pn", "podn'os=i<p", "uv'od=i<pn", "izv'od=i<pn", "prev'od=i<p",
    "prov'od=i<pn", "dov'od=i<pn", "nav'od=i<pn", "h'o:d=a", "pron'alaz=i",
    "sn'i:m=i", "sn'i:m=a", "presn'i:m=i<p", "izg'ub=i<p", "prob'u:d=i<p",
    "razl'ož=i<p", "ul'ož=i<p", "pol'ož=i<p", "predl'ož=i<p", "izl'ož=i<p",
    "zal'ož=i<p", "odl'ož=i<p", "pril'ož=i<p", "nal'ož=i<p", "upoz'or=i<p",
    "pom'i:r=i<p", "sm'i:r=i", "/umir=te", "um'i:r=i<p", "pož'u:r=i<p", "prov'a:l=i<pn",
    "nav'a:l=i<pn", "pres'el=i<p", "dos'el=i<p", "us'el=i<p", "nas'el=i<p",
    "razves'el=i<p", "pozv'on=i<", "zar'on=i<p", "ur'on=i<p", "pob'u:n=i<pn",
    "zb'u:n=i", "nast'u:p=i<n", "prist'u:p=i<n", "ist'u:p=i<pn",
    "odst'u:p=i<pn", "post'u:p=i<", "zast'u:p=i<p", "ust'u:p=i<pn", "st'u:p=i",
    "ut'op=i<p", "rast'op=i<p", "pot'op=i<pn", "polj'u:b=i<p", "lj'u:b=i",
    "prel'om=i<p", "p'a:mt=i", "skr'a:t=i", "poč'ast=i<pn", "opr'ost=i<pn",
    "uv'r:st=i<p", "razv'rst=ap", "prem'ost=i<p", "izab'er=e<", "odab'er=e<",
    "od'ust=t", "od'ustan=e", "poš'alj=e<", "poz'ov=e", "naz'ov=e",
    "sač'u:v=a<p", "č'u:v=a", "oč'u:v=a<", "udr'u:ž=i<p", "pridr'u:ž=i<p",
    "zdr'u:ž=i", "dr'u:ž=i", "zatr'a:ž=i<p", "razm'otr=i<p", "prom'otr=i<p",
    "nasl'on=ipn", "osl'on=i<p", "prisl'on=i<p", "označ'a:v=a<", "ob'iljež=i", "ob'elež=i",
    "zab'iljež=i", "ub'iljež=i", "prib'iljež=i", "zab'elež=i", "ub'elež=i",
    "prib'elež=i", "nagl'a:s=i<p", "gl'a:s=i",
    // HJP, Školski rječnik: bìlježiti, bìlježīm, bìlježen, bìlježēnje, ekavian
    // bèležiti (ISSUES.md I-90)
    "b/iljež=i", "b/elež=i",
    // lepr̀šati, lepr̀šām, lepr̀šao, zalepr̀šati (Školski rječnik; I-90)
    "lep/rš=a", "zalep/rš=a",
    "ogl'a:s=i<pn", "progl'a:s=i<pn", "prod'u:ž=i<p", "prod'u:lj=i<p",
    "od'u:ž=i<p", "zad'u:ž=i<p", "razd'u:ž=i<p", "ubl'a:ž=i<p", "ol'akš=ap",
    "ot'ež=ap", "pojednost'a:v=i<p", "pob'oljš=ap", "pog'orš=ap", "usp'or=i<p",
    "ub'rz=ap", "zak'asn=i<", "zat'a:j=i<pn", "t'a:j=i", "ut'a:j=i<pn",
    "ob'eć=ap", "/oper=e", "/isper=e", "s/aper=e", "up'r:lj=a<p",
    // Short verbs in -avati and -ivati, whose third person the rule for
    // -avam leaves alone (rješava, uživa)
    "rješ'a:v=a<", "deš'a:v=a<", "už'i:v=a<", "dob'i:v=a<", "zadob'i:v=a<",
    "pokr'i:v=a<", "otkr'i:v=a<", "sakr'i:v=a<", "prekr'i:v=a<", "poč'i:v=a<",
    "um'i:v=a<", "izaz'i:v=a<",
    // držati and its family: -ati with a present in -im (zadr̀žati, zàdržīm,
    // zȁdržān), as a Croatian tester's zàdrže and sàdrži
    // (2026-12-17, ISSUES.md I-76)
    "zad'rž=ti<p", "od'rž=ti<p", "sad'rž=ti<p", "pod'rž=ti<p", "izd'rž=ti<p",
    "prid'rž=ti<p",
    // -nijeti and -vesti: unèsem, unèsi; prevèdem, prevèdi
    "un'es=e", "don'es=e", "pren'es=e", "izn'es=e", "odn'es=e", "podn'es=e",
    "pon'es=e", "nan'es=e", "zan'es=e", "prev'ed=e", "dov'ed=e", "uv'ed=e",
    "izv'ed=e", "prov'ed=e", "odv'ed=e", "nav'ed=e", "zav'ed=e",
    // Ekavian: the counterparts of IJE_VERBS have no spelling to know them
    // by, so the common ones are listed (podéliti, proméniti, poméšati)
    "prosl'e:d=i<p", "zal'e:p=i<p", "nal'e:p=i<p", "pril'e:p=i<p",
    "odl'e:p=i<p", "prec'e:n=i<p", "potc'e:n=i<p", "ub'e:d=i<p", "istr'e:b=i<p",
    "izl'e:č=i<p", "zal'e:č=i<p", "prim'e:t=i<p", "osv'e:tl=i<p",
    "rasv'e:tl=i<p", "prosv'e:tl=i<p", "razr'e:š=i<p", "odr'e:š=i<p",
    "unapr'e:d=i<p", "iskor'e:n=i<p", "nagov'e:st=i<p", "nasl'e:d=i<pn",
    "usl'e:d=i<pn", "pod'e:l=i<pn", "razd'e:l=i<pn", "dod'e:l=i<pn",
    "ud'e:l=i<pn", "raspod'e:l=i<pn", "prom'e:n=i<pn", "izm'e:n=i<pn",
    "zam'e:n=i<pn", "prim'e:n=i<pn", "razm'e:n=i<pn", "nam'e:n=i<pn",
    "oc'e:n=i<pn", "proc'e:n=i<pn", "uc'e:n=i<pn", "pob'e:d=i<pn",
    "uvr'e:d=i<pn", "povr'e:d=i<pn", "upotr'e:b=i<pn", "izv'e:st=i<pn",
    "pom'e:š=a<p", "um'e:š=a<p", "izm'e:š=a<p", "zam'e:š=a<p", "prom'e:š=a<p",
    "l/e:p=i", "b/e:l=i",
    "zaht'e:v=a<p", "usp'e:v=a<p", "dosp'e:v=a<p", "razum'e:v=a<p",
    "zal'e:v=a<p", "prel'e:v=a<p",
    // Verbs whose forms are spelled like the case forms of the nouns with
    // a long last stem syllable (StressRules::long_stem): ùdara is not
    // udára, ìspune not račúne, ìskače not koláče, spȁda not čokoláda;
    // odmárati, zamárati follow their accent. (The present of umrijeti,
    // ùmire, is in the lexicon: as a stem it would take umíri, umíriti.)
    // HJP ìspuniti; ìspuni is also the D/L of Croatian ȉspuna, and dopuni
    // of dȍpuna (I-51).
    "'udar=a", "/ispun=in", "n'apun=i", "d'opun=in", "p'opun=i",
    "'iskak=t", "'iskač=e", "'uskak=t", "'uskač=e",
    "z'aplak=t", "z'aplač=e", "sp'ad=a", "odm'a:r=a<", "zam'a:r=a<",
    "um'a:r=a<", "raz'a:r=a<",
    // Checked against Školski rječnik hrvatskoga jezika, Hrvatski mrežni
    // rječnik and HJP in October 2026: rasporéditi, raspòrēdīm, raspòrēđen;
    // osnážiti, òsnāžīm, òsnāžen; potàknuti, pòtaknēm, potàkni, pòtaknūt
    // (Serbian and Bosnian podstàknuti); razvíjati, ràzvījām (razvíjajū is
    // in the lexicon); prèdstaviti, nàstaviti and their imperfectives keep
    // the accent on the prefix.
    "raspor'e:d=i<p", "osn'a:ž=i<p", "pot'ak=u<p", "podst'ak=u<p",
    "razv'i:j=a<", "pr'edstav=i", "pr'edstavlj=a", "n'astav=i", "n'astavlj=a",
    "p'otic=t", "p'otič=e", "p'odstic=t", "p'odstič=e",
    "inspir'i:r=a<p", "insp'iris=t", "insp'iriš=e",
    // ŠR and HJP: pròslaviti/pròslavīm/pròslavljen; vesèliti/vesèlīm.
    "pr/oslav=i", "ves'el=i",
    // Školski rječnik, HJP and Rečnik Matice srpske: čestítati, čèstītām,
    // čestítajū, čèstītāj, čestítao, čèstītān (the noun
    // čèstitka is in the lexicon)
    "čest'i:t=a<p",
    // ŠR and HJP: sprijatèljiti, sprijàteljīm, sprijàteljen (Rečnik Matice
    // srpske also sprijatèljīm)
    "sprijat'elj=i<p",
    // HJP, Školski rječnik: napòminjati, napòminjēm, napòminji, napòminjao;
    // proizvòditi, proìzvodīm, proizvòdio, proìzvođen (proìzvodi is the
    // noun's in the lexicon); proizvèdēm, proizvèdi, proizvèden
    "nap'ominj=te", "proizv'od=i<p", "proizv'ed=e",
    // The fifth October 2026 list (Školski rječnik, HJP, Hrvatski mrežni
    // rječnik; Rečnik Matice srpske): prèkinuti, prèkinēm, prèkini,
    // prèkinūt; prekídati, prèkīdām, prèkīdān; odàbirati,
    // odàbirēm, izàbirati; prìkvačiti, zàkvačiti, òtkvačiti and prìkačiti,
    // zàkačiti, òtkačiti, against the rule for -ač; the rising accent of
    // spávati, némati, krétati, kréći, krénuti, kréni, vážiti (their
    // falling present is in the lexicon). odàbrati, odàberēm, odabèri
    "pr/eki=u", "prek'i:d=a<pn", "od'abir=t", "od'abir=e", "iz'abir=t",
    "iz'abir=e", "pr/ikvač=i", "z/akvač=i", "/otkvač=i", "pr/ikač=i",
    "z/akač=i", "/otkač=i", "sp/a:v=a", "n/e:m=a", "kr/e:t=t", "kr/e:ć=e",
    "kr/e:=u", "v/a:ž=i",
    // The sixth October 2026 list, as the dictionaries
    // have them (Školski rječnik, HJP, Rečnik Matice srpske): zanímati,
    // zànīmām, zànīmā, zanímajū, zànīmāj, zanímao, zànīmān, zanímānje;
    // odmòriti, òdmorīm, odmòri, odmòrio, òdmoren ("odmori" is the noun's
    // plural òdmori except at the head of a clause)
    "zan'i:m=a<p", "odm'or=i<pn",
    // HJP: reproducírati, reprodùcīrām, reproducírānje, and the passive
    // reprodùcīrān like inspìrīrān
    "reproduc'i:r=a<p",
    // HJP, Školski rječnik: razmàknuti, razmàkni, razmàknuo, but ràzmaknēm,
    // ràzmaknūt; ràzmicati,
    // ràzmičēm
    "r/azmic=t", "r/azmič=e",
    // A Croatian tester's list of 2026-11-26, with HJP's accents: nàpraviti
    // nàpravīm nàpravljen (the prefixed-verb rule had napràviti), pòmicati
    // pòmičēm pòmicānje, spájati spájānje, dísati dísānje (their falling
    // presents are exact entries), òstavljati òstavljānje
    "n/aprav=i", "p/omic=t", "p/omič=e", "sp/a:j=a", "d/i:s=t", "d/i:š=e",
    "/ostavlj=a",
    // The Croatian tester, 2026-12-11 (ISSUES.md I-51): HJP pòstaviti,
    // prid. trp. pòstavljen; pòstavljati; zabòravljati, zabòravljām;
    // promátrati, prez. pròmātrām
    "p/ostav=i", "p/ostavlj=a", "zab/oravlj=a", "prom'a:tr=a<",
    // The tenth list, as the dictionaries have them:
    // prìtisnuti, prìtisnēm, prìtisni, prìtisnuo, prìtisnūt; pritískati,
    // pritískao, but prìtiskām and prìtīšćēm; ujedíniti, ujedíni,
    // ujedínio, but ujèdīnīm, ujèdīnjen; čárati (its falling present is in
    // the lexicon); očárati, začárati, but òčārām, òčārān, zàčārām
    "pr/itis=u", "prit'i:sk=a<", "pr/itišć=e", "ujed'i:n=i<p",
    "č/a:r=a", "oč'a:r=a<p", "zač'a:r=a<p",
    // The eleventh list (nezapaženo): zàpaziti, zàpazīm, zàpazio, zàpažen
    // (so nezàpažen), and òpaziti the same; zapážati, zapážao, zapážānje,
    // but zàpāžām, zàpāžān, and opážati, òpāžām the same
    "z/apaz=i", "/opaz=i", "zap'a:ž=a<p", "op'a:ž=a<p",
    // HJP / Školski rječnik: nastrádati, nastrádao, nastrádajū, but
    // nàstrādām and imperative nàstrādāj; pròstirati, pròstirēm,
    // pròstiri. The adjectival cases of nastrádao are in the lexicon's entries.
    // https://rjecnik.hr/search/?q=nastradati&strict=yes
    // https://rjecnik.hr/search/?q=prostirati&strict=yes
    "nastr/a:d=a<", "pr/ostir=te",
    // A Croatian tester's second list, 2026-12-10 (ISSUES.md I-43), with
    // HJP. Of the verbs above are of it too: zàvršīm and
    // zàvršen, ìzgubīm and ìzgubljen, izgòvoren, gòvorīm, òdrēdīm and
    // òdređen, pòmaknēm, razgòvārām. HJP iznenáditi, iznènādīm, iznènāđen;
    // razočárati, razòčārām, razòčārān; frustrírati, frùstrīrām, frùstrīrān
    "iznen'a:d=i<p", "razoč'a:r=a<p", "frustr'i:r=a<p",
    // HJP òbaviti, pòginuti, pòdsjetiti, nàkupiti, supròtstaviti in every
    // form; nàtjerati and ràspravljati, which the tester wants long
    "/obav=i", "p/ogi=u", "p/odsjet=i", "p/odset=i", "n/akup=i", "supr/otstav=i",
    "n/a:tjer=a", "n/a:ter=a", "r/a:spravlj=a",
    // HJP zagovárati (zagòvārām), ogovárati (ogòvārām), protíviti se
    // (pròtīvīm), zavíriti (zàvīrīm), usúditi se (ùsūdīm): the tester had
    // zagovárām, protívīm; the maintainer marks zagòvaram and pròtivim as the
    // dictionaries do (26 December 2026)
    "zagov'a:r=a<", "ogov'a:r=a<", "prot'i:v=i<", "zav'i:r=i<", "us'u:d=i<",
    // The Croatian tester's fifth list, 2026-12-15 (ISSUES.md I-58). With
    // HJP's accents: gnjáviti, jávljati, prímati, vládati, tícati, pláćati
    // (their falling presents are exact entries), ìspravljati, ìsticati
    // ìstičēm, nàdzirati nàdzirēm, pòkupiti, pòzdravljati, rȕkovati (Školski
    // also rukòvati), istàknuti but ìstaknēm ìstaknūt; ponášati se but
    // pònāšām, which the tester writes out, as nàpišeš and pònavljaš
    "gnj/a:v=i", "j/a:vlj=a", "pr/i:m=a", "vl/a:d=a", "t/i:c=t", "pl/a:ć=a",
    "/ispravlj=a", "/istic=t", "/istič=e", "n/adzir=te", "p/okup=i",
    "p/ozdravlj=a", "r^ukov=t", "ist'ak=u<p", "pon'a:š=a<",
    // HJP poráditi, nastúpati, pristúpati, razmíšljati, usvájati, uvláčiti,
    // uporéditi, whose present moves in the dictionaries (pòrādīm,
    // nàstūpām, ràzmīšljām). The tester had usvájamo; the maintainer's
    // nàstupa and the decision for every verb (26 December 2026) follow the
    // dictionaries
    "por'a:d=i<", "nast'u:p=a<", "prist'u:p=a<", "razm'i:šlj=a<",
    "usv'a:j=a<", "uvl'a:č=i<p", "upor'e:d=i<p",
    // HJP pròvjeriti, short in every form (the maintainer, 26 December 2026,
    // who wants no long o in proveri either; a tester had it long). HJP
    // òsvježiti; the tester: osvjèži.
    // Serbian defìnisati, dèfinišēm, which HJP lacks; the tester: defìnisati
    "pr/ovjer=i", "pr/over=i", "osvj/ež=i", "osv/ež=i", "def/inis=t", "def/iniš=e",
    // The Croatian tester's sixth list, 2026-12-17 (ISSUES.md I-76), with
    // the accents of HJP and Školski rječnik. The tester marks dòvršena,
    // pòtvrđeno, pònovljenih, zàdrže, sàdrži, izgòvara, nàvodi, prèvođenje:
    // each has the dictionaries' shift, so dovršiti, potvrditi, ponoviti,
    // izgovarati, navoditi, prevoditi and the family of držati follow them
    // above. New here: pòpraviti and pòpravljati in every
    // form; skákati, preskákati, dávati, skrétati, whose presents skȃčēm,
    // prèskāčēm, dȃjēm, skrȇćēm are exact entries; prúžati (prȗžām, an
    // exact entry; prȕžiti stays short), sáditi and kváriti (sȃdīm, kvȃrīm,
    // exact entries), posáditi pòsādīm (posadi and posade are also the
    // crew's, pòsada), pokváriti pòkvārīm
    "p/oprav=i", "p/opravlj=a", "sk/a:k=t", "sk/a:č=e", "presk'a:k=tp",
    "presk'a:č=e<", "d/a:v=t", "d/a:j=e", "skr/e:t=t", "skr/e:ć=e", "pr/u:ž=a",
    "s/a:d=i", "kv/a:r=i", "pos'a:d=i<pn", "pokv'a:r=i<p",
    // The accent queue of 21 December 2026 (ISSUES.md I-78): smátrati, whose
    // falling present smȃtrām is in the lexicon; blagoslòviti, blagòslovīm,
    // blagòslovljen (blagoslovi is also the plural of blȁgoslov)
    "sm/a:tr=a", "blagosl'ov=i<pn",
    // The accent queue of 22 December 2026 (ISSUES.md I-79): ùništiti,
    // pòsjetiti and pòsetiti, nàzdraviti, and nedòstajati in every form
    // (Školski rječnik); uskrátiti with its present on the long a (uskrátīm,
    // uskrátē), as the maintainer marks uskrate, where Školski has ùskrātīm
    "/uništ=i", "p/osjet=i", "p/oset=i", "n/azdrav=i", "ned'ostaj=te", "uskr/a:t=i",
    // The second accent queue of 23 December 2026 (ISSUES.md I-85): zàpjevati,
    // zàpevati; sánjati and vòziti, whose falling presents sȃnjām, vȍzīm are
    // in the lexicon (vozi at the head of a clause is the command); isúšiti
    // ìsūšīm; objašnjávati objàšnjāvām and predlágati prèdlāžēm, as marked
    // (HJP, Školski rječnik)
    "z/apjev=a", "z/apev=a", "s/a:nj=a", "v/oz=in", "is'u:š=i<p", "objašnj'a:v=a<p",
    "predl'a:g=t<p", "predl'a:ž=e<p",
    // The third accent queue of 23 December 2026 (ISSUES.md I-86): svíđati and
    // víđati, whose falling presents svȋđām, vȋđām are in the lexicon;
    // priupítati priùpītām, as marked (HJP, Školski rječnik); proùzročiti
    // (Školski; HJP proúzročiti); blȗdničiti
    "sv/i:đ=a", "v/i:đ=a", "priup'i:t=a<p", "pro/uzroč=i", "bl^u:dnič=i",
    // and the verbs beside its words (HJP, Školski): dopúštati dòpūštām,
    // mráčiti mrȃčīm, zamráčiti zàmrāčīm, osúditi òsūdīm, ustáliti ùstālīm,
    // pròpadati, pròricati (HJP prorícati), ùzrokovati (HJP úzrokovati)
    "dop'u:št=a<p", "mr/a:č=i", "smr/a:č=i", "pomr'a:č=i<p", "zamr'a:č=i<p", "os'u:d=i<pn", "ust'a:l=i<p",
    "pr/opad=a", "pr/oric=t", "/uzrokov=t", "pro/uzrokov=t", "uzr'oč=i<p",
    // The accent queue of 25 December 2026 (ISSUES.md I-171). napústiti and
    // propústiti are long by the maintainer's marks (HJP, Školski: short), as
    // napúštati and propúštati are; their presents nàpustīm, pròpustīm and
    // participles are in entries.rs. kontròlisati, kontròlišem (HJP)
    "nap'u:št=a<", "prop'u:št=a<", "konzum'i:r=a<p", "provl'a:č=i<p",
    "posr'a:m=i<p", "zasr'a:m=i<p", "osram'ot=i<p", "oš'i:š=a<p",
    "kontr/olis=t", "kontr/oliš=e",
    // Voda šúmī (ISSUES.md I-172; HJP, Školski), zašúmiti (HJP), šumòriti šùmorī
    // (Školski); šumi and šume are told from the forest in clause.rs
    "š/u:m=i", "zaš/u:m=i", "proš/u:m=i", "šum/or=i<",
    // Common verbs whose accent the rules had one syllable off or kept in the
    // present (postàjati for pòstajati, uzìmati for ùzimati, ubìjam for
    // ùbijam), found by comparing the 1,600 commonest with the dictionaries, 26
    // December 2026 (ISSUES.md I-199). From the paradigms of Školski rječnik (infinitive, present,
    // imperative and both participles):
    "dož'i:v=i<p", "prež'i:v=i<p", "prož'i:v=i<p", "nadž'i:v=i<p", // -jeti, -im
    "/ostaj=te", "p/očinj=te", "dj^elov=t", "dj^eluj=e", "p/ostaj=te", "sp/ominj=te", "pom'a:g=tp",
    "pom'a:ž=e<", "/ovis=i", "pr/ipad=a", "/uzim=a", "/obavlj=a", "p/odsjeć=a", "pretp'ostavlj=a",
    "/utjec=t", "p/o:sjedov=t", "n/a:stoj=ti", "n/astaj=te", "zahvalj'u:j=e<", "ob'uhvać=a",
    "zap'očinj=te", "odv'i:j=a<p", "tem'elj=i<pn", "pr/ihvać=a", "/osjet=i", "p/ostiz=t", "/upravlj=a",
    "predv'i:đ=a<p", "/ispad=a", "pr/ihvat=i", "odb'i:j=a<p", "ub'i:j=a<p", "s/a:vjetov=t",
    "pr/estaj=te", "za'uzim=a", "p/okret=t", "n/amet=t", "n/apad=an", "raspol'a:g=t", "raspol'a:ž=e<",
    "privl'a:č=i<p", "ok'u:plj=a<p", "pre'uzim=a", "ul'a:g=tp", "ul'a:ž=e<", "izdv'a:j=a<p",
    "z/amisl=i", "tum'a:č=i<pn", "/uhvat=i", "p/otjec=t", "pog'a:đ=a<p", "r/azmisl=i", "doprin'os=i<n",
    "n/estaj=te", "povl'a:č=i<p", "pridon'os=i<", "pod'upir=te", "osig'ur=aP", "osv'a:j=a<p",
    "pr/istaj=te", "pre'ostaj=te", "zal'a:g=tp", "zal'a:ž=e<", "/obrać=a", "p/onud=i", "b/orav=i",
    "od'ustaj=te", "nav'i:j=a<p", "ukl'a:p=a<p", "nj^egov=t", "nj^eguj=e", "t/eret=i", "z/abavlj=a",
    "razm'a:tr=a<p", "izvl'a:č=i<p", "oslob'a:đ=a<p", "pol'a:g=tp", "pol'a:ž=e<", "z/avis=i",
    "oslob'od=i<p", "sprječ'a:v=a<p", "za'ostaj=te", "upozn'a:j=e<", "/otpad=a", "izl'a:g=tp",
    "izl'a:ž=e<", "od'uzim=a", "pod'uzim=a", "d/ostavlj=a", "prot'e:z=tp", "zab'i:j=a<p", "/oblikov=t",
    "/oblikuj=e", "ubr'a:j=a<p", "/odlikov=t", "/odlikuj=e", "pr/omic=t", "/izvad=i", "^imenov=t",
    "^imenuj=e", "poh'a:đ=a<p", "nal'a:g=tp", "nal'a:ž=e<", "uspor'e:d=i<p", "odv'a:j=a<p", "/ugled=a",
    "prik'u:plj=a<p", "/uklanj=a", "izr'a:z=i<pn", "/upad=a", "nabr'a:j=a<p", "uzg'a:j=a<p",
    "od'igr=a<p", "prep'u:št=a<p", "/obilov=t", "/obiluj=e", "pregov'a:r=a<", "/uvjer=i", "n/abav=i",
    "mir'is=tp", "om'e:t=a<p", "opr'a:št=a<p", "odg'a:j=a<p", "ob'ilaz=i", "p/ogodov=t", "ohl'a:d=i<p",
    "/očist=i", "uk'i:d=a<p", "nag'a:đ=a<", "zadov'olj=i<p", "n/azir=te", "/uki=u", "posv'e:t=i<pn",
    "d/oček=a", "usp'ostavlj=a", "razb'i:j=a<p", "d/ostav=i", "nad'ilaz=i", "n/a:likov=t",
    "n/a:likuj=e", "s/umnjič=i", "progov'a:r=a<", "obl'a:č=i<p", "gl^asov=t", "gl^asuj=e",
    "pokl'a:p=a<p", "izm'i:šlj=a<p", "dos'e:z=tp", "/uzdiz=t", "up'i:j=a<p", "p/ozdrav=i",
    "prob'i:j=a<p", "zanem'a:r=i<p", "/izvir=te", "/istjec=t", "popr'i:m=a<p", "izb'i:j=a<p",
    "prednj'a:č=i<", "/okup=i", "/opad=a", "isp'u:št=a<p", "/ustaj=te", "obn'a:š=a<", "odg'a:đ=a<p",
    "prigov'a:r=a<", "n/abavlj=a", "d/otic=t", "zagr'eb=apn", "s/astavlj=a", "zaob'ilaz=i",
    "op'u:št=a<p", "/u:vjetov=t", "/u:vjetuj=e", "za'igr=a<p", "pr/ezir=te", "d/opir=te", "isp'i:t=a<p",
    "z/ahvać=a", "pr/odir=te", "/otim=a", "/ustraj=te", "gr/anič=i", "uv'i:đ=a<p", "/uzvrać=a",
    "pr/osvjedov=t", "pr/osvjeduj=e", "dos'e:g=u<p", "os'u:š=i<p", "razdv'a:j=a<p", "vel'ič=ap",
    "ustan'ov=i<pn", "pr/iček=a", "šk^olov=t", "šk^oluj=e", "pr/i:lič=i", "pr/omisl=i", "p/ovjerov=t",
    "z/abav=i", "ž^rtvov=t", "ž^rtvuj=e", "r^atov=t", "r^atuj=e", "supr'otstavlj=a", "pop'u:št=a<p",
    "odr'a:st=a<", "otp'u:št=a<p", "n/aginj=te", "pr^isustvov=t", "pr^isustvuj=e", "z/agrij=te",
    "pos'e:z=t", "z/apamt=i", "vr^ednov=t", "vr^ednuj=e", "pr/ikup=i", "d/opad=a", "/obris=t",
    "sagl'e:d=a<p", "d/ostiz=t", "dos'a:d=i<n", "/izbris=t", "z/agrl=i", "nab'i:j=a<p", "pril'a:g=tp",
    "pril'a:ž=e<", "ugov'or=i<p", "/izric=t", "pr/ožim=a", "z/adir=te", "n/amet=u", "pror'a:d=i<",
    "pom'i:šlj=a<", "prom'i:šlj=a<p", "/otklanj=a", "r/emet=i", "/ubir=te", "/ispir=te", "odl'a:g=tp",
    "odl'a:ž=e<", "/odmic=t", "p/otraj=te", "sram'ot=ip", "pr/ipaz=i", "om'ekš=ap", "sak'u:plj=a<p",
    "zl/ostavlj=a", "prog'ut=ap", "nagov'a:r=a<p", "pos'u:d=i<pn", "gom'il=apn", "p/oric=t",
    "pr/istiz=t", "op'a:l=i<p", "iz'ostaj=te", "/opravd=a", "zap'ovjed=i", "pob'i:j=a<p", "p/odmet=t",
    "/usklad=i", "p/ovrać=a", "odsk'a:k=t", "odsk'a:č=e<", "/izmic=t", "obrazl'a:g=tp", "obrazl'a:ž=e<",
    "/udis=t", "/ozdrav=i", "navl'a:č=i<p", "/opstaj=te", "/odstaj=t", "prog'a:nj=a<p", "nad'oknad=in",
    "gospod'a:r=i<", "uzvr'a:t=i<p", "preisp'i:t=a<p", "su'osjeć=a", "ispr'eplit=t", "ispr'eplić=e",
    "opon'a:š=a<p", "zav'od=i<pn", "od'ašilj=te", "um'i:šlj=a<p", "prevl'a:d=a<p", "potr'e:s=a<pn",
    "nadgl'e:d=a<p", "kor'ač=a", "ogr'anič=i", "n/amjest=i", "nap'a:j=a<p", "odzv'a:nj=a", "krv'a:r=i<",
    "p/oništ=i", "nalj'u:t=i<p", "savl'a:d=a<p", "/upir=te", "potpom'a:g=tp", "potpom'a:ž=e<",
    "ugr'o:z=i<p", "opt'u:ž=i<p", "isp'i:j=a<p", "/oštet=i", "kom'ad=apn", "pot'e:g=u<p", "z/ahvat=i",
    "popr'i:č=a<", "pot'e:z=tp", "d/ohvat=i", "prekl'a:p=a<p", "/osmisl=i", "ob'a:r=a<p", "pr/isil=i",
    "odvl'a:č=i<p", "n/acrt=an", "isp'ostav=in", "/izmisl=i", "/uprav=in", "ob'ogat=i", "c^arev=t",
    "c^aruj=e", "nak'u:plj=a<p", "p/osredov=t", "p/osreduj=e", "zar'a:z=i<p", "zaok'u:plj=a<p",
    "z/apinj=te", "n/arez=t", "p/ovjer=i", "razvl'a:č=i<p", "d/olikov=t", "d/olikuj=e", "/objes=i",
    "izjedn'a:č=i<p", "pr/emjest=i", "pr/o:metov=t", "pr/o:metuj=e", "ok'onč=ap", "z/aklinj=te",
    "pos'e:g=u<", "ugov'a:r=a<p", "p^ametov=t", "p^ametuj=e", "ud'ah=u<p", "zavl'a:d=a<", "n/amaz=t",
    "n/amaž=e", "pod'a:r=i<p", "pr/otjec=t", "podm'i:r=i<p", "/utic=t", "/ugrij=te", "navij'e:št=a<P",
    "zaokr'u:ž=i<p", "predsj'e:d=a<", "odstr'a:n=i<p", "z/astaj=te", "ot'a:p=a<p", "pr/oslavlj=a",
    "učv'r:st=i<p", "p/očist=i", "pr/osip=a", "porazgov'a:r=a<", "isp'a:l=i<p", "zagl'e:d=a<",
    "p/r:kos=i", "s/asluš=a", "pos'u:mnj=a<", "nasj'e:d=a<", "op'ominj=te", "r/asip=a", "nagov'or=i<pn",
    "r/astav=i", "por'emet=i", "s/akup=i", "raspr'od=ap", "op'i:j=a<p", "isp'u:nj=a<p", "pros'u:d=i<p",
    "/izrez=t", "/odrez=t", "r/aščist=i", "isk'u:s=i<p", "iz'umir=te", "nat'e:z=tp", "pr/okuh=a",
    "pres'u:d=i<pn", "pr/ivik=u", "/izdiz=t", "/odvrać=a", "/uhit=i", "zal'u:t=a<", "sav'i:j=a<p",
    "izr'a:nj=a<", "s/ažim=a", "ob'uzim=a", "/otjer=a", "/izmjer=in", "r^obov=t", "r^obuj=e",
    "zast'u:p=a<p", "zamj'e:r=a<p", "post'u:p=a<", "odst'u:p=a<", "ust'u:p=a<p", "/udar=i",
    "r/a:sprav=i", "pr/etjer=a",
    // ... and of HJP, for those Školski rječnik does not have:
    "s/a:stoj=ti", "okr'e:t=t", "okr'e:ć=e<", "/očitov=t", "/očituj=e", "n/atjec=t", "n/atječ=e",
    "/oslanj=a", "pr/isjeć=a", "s/astaj=te", "odr'i:c=t", "odr'i:č=e<", "pr/e:dstoj=ti", "pr/isjet=i",
    "potr'u:d=i<", "op'oravlj=a", "z/atreb=a", "bar'at=a", "r/aspad=an", "ogl'e:d=a<", "/odis=t",
    "/odiš=e", "d/oim=a", "d/oimlj=e", "zalj'u:b=i<p", "up'u:št=a<", "op'orav=i", "/usmjer=i",
    "prehr'a:n=i<pn", "pod'udar=a", "/osvrt=t", "/osvrć=e", "osv'r:=u<", "s^ilov=t", "s^iluj=e",
    "od'azv=t", "uv'a:l=i<p", "ob'azir=te", "odaz'i:v=a<", "odaz'i:vlj=e<", "poz'abav=i", "rukov'od=i<",
    "/opir=te",
    // The accent queue of 30 December 2026 (ISSUES.md I-335): HJP preskòčiti,
    // prèskočīm, preskòči and its kin; mijaúkati, mijàūčēm (Školski), jaúkati,
    // jàūčēm; dírati and dírnuti, whose falling present stands in entries.rs
    "presk'oč=i<p", "usk'oč=i<p", "posk'oč=i<p", "dosk'oč=i<p", "odsk'oč=i<p", "zask'oč=i<p", "prisk'oč=i<p",
    "nask'oč=i<p", "mija'u:k=t", "mija'u:č=e<", "mja'u:k=t", "mja'u:č=e<", "ja'u:k=t", "ja'u:č=e<",
    "d/i:r=a", "d/i:r=u",
];

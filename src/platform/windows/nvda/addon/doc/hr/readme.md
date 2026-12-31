# Laprdus - Korisnički priručnik

Inačica 2.0

---

## Sadržaj

1. [Uvod](#1-uvod)
    - [1.1 Što je Laprdus?](#11-što-je-laprdus)
    - [1.2 Kome je Laprdus namijenjen?](#12-kome-je-laprdus-namijenjen)
    - [1.3 Podržane platforme](#13-podržane-platforme)
    - [1.4 Mogućnosti](#14-mogućnosti)
2. [Instalacija](#2-instalacija)
    - [2.1 Windows SAPI5](#21-windows-sapi5)
    - [2.2 NVDA dodatak](#22-nvda-dodatak)
    - [2.3 Linux](#23-linux)
    - [2.4 Android](#24-android)
3. [Uporaba](#3-uporaba)
    - [3.1 Osnovna uporaba](#31-osnovna-uporaba)
    - [3.2 Naredbena linija (Linux i Windows)](#32-naredbena-linija-linux-i-windows)
    - [3.3 NVDA postavke](#33-nvda-postavke)
    - [3.4 Android aplikacija](#34-android-aplikacija)
4. [Postavke](#4-postavke)
    - [4.1 Brzina govora](#41-brzina-govora)
    - [4.2 Visina glasa](#42-visina-glasa)
    - [4.3 Glasnoća](#43-glasnoća)
    - [4.4 Pauze](#44-pauze)
    - [4.5 Način čitanja brojeva](#45-način-čitanja-brojeva)
    - [4.6 Infleksija](#46-infleksija)
    - [4.7 Slovkanje](#47-slovkanje)
    - [4.8 Laprdus Konfigurator (Windows)](#48-laprdus-konfigurator-windows)
    - [4.9 Kvaliteta glasa](#49-kvaliteta-glasa)
    - [4.10 Glasovne oznake](#410-glasovne-oznake)
    - [4.11 SSML](#411-ssml)
5. [Rječnici](#5-rječnici)
    - [5.1 Vrste rječnika](#51-vrste-rječnika)
    - [5.2 Lokacije datoteka rječnika](#52-lokacije-datoteka-rječnika)
    - [5.3 Glavni rječnik (user.json)](#53-glavni-rječnik-userjson)
    - [5.4 Rječnik slovkanja (spelling.json)](#54-rječnik-slovkanja-spellingjson)
    - [5.5 Rječnik emodžija (emoji.json)](#55-rječnik-emodžija-emojijson)
    - [5.6 Uređivanje rječnika na Windowsu](#56-uređivanje-rječnika-na-windowsu-laprdus-konfigurator)
    - [5.7 Uređivanje rječnika na Androidu](#57-uređivanje-rječnika-na-androidu)
    - [5.8 Ručno uređivanje JSON datoteka](#58-ručno-uređivanje-json-datoteka-napredno)
    - [5.9 Primjeri praktične uporabe](#59-primjeri-praktične-uporabe)
    - [5.10 Rješavanje problema s rječnicima](#510-rješavanje-problema-s-rječnicima)
    - [5.11 Naglasni rječnik (accents.json)](#511-naglasni-rječnik-accentsjson)
6. [Glasovi](#6-glasovi)
    - [6.1 Dostupni glasovi](#61-dostupni-glasovi)
    - [6.2 Osnovni i izvedeni glasovi](#62-osnovni-i-izvedeni-glasovi)
    - [6.3 Odabir glasa](#63-odabir-glasa)
7. [Rješavanje problema](#7-rješavanje-problema)
    - [7.1 Česti problemi](#71-česti-problemi)
    - [7.2 Dijagnostički zapisnici](#72-dijagnostički-zapisnici)
    - [7.3 Kontakt i podrška](#73-kontakt-i-podrška)

---

## 1. Uvod

### 1.1 Što je Laprdus?

Laprdus je sintetizator govora (TTS - Text-to-Speech) za hrvatski, srpski, bosanski, slovenski, poljski, latinoamerički španjolski i engleski jezik. Njegovi izvorni glasovi koriste tehnologiju konkatenativne sinteze, spajajući unaprijed snimljene fonemske jedinice za proizvodnju govora, a formantni glasovi govor u cijelosti računaju pravilima, bez snimaka. Formantni glasovi govore svih sedam jezika, svaki pod svojim imenom u svakom jeziku, a izvorni glasovi hrvatski, srpski i bosanski. Engleski govore u tri referentna izgovora, svaki s vlastitim pravilima izgovora, glasovima i intonacijom: američkom (General American), britanskom (Standard Southern British) i australskom (General Australian). Iako ne doseže kvalitetu modernih neuronskih TTS sustava, Laprdus nudi visoke performanse i minimalnu potrošnju memorije.

Laprdus je razvijen kako bi korisnicima čitača ekrana pružio jednostavan i brz pristup računalima i mobilnim uređajima na njihovom materinjem jeziku, besplatno.

Laprdus, započet kao moj osobni hobi projekt, također je zamišljen kao eksperimentalan, što mi omogućuje da vidim dokle mogu dogurati s njim.

### 1.2 Kome je Laprdus namijenjen?

Laprdus nije namijenjen svima. Dobar je izbor za one koji uživaju u nostalgičnom zvuku retro sintetizatora govora iz 1980-ih i 1990-ih godina.

Možda neće odgovarati korisnicima naviklim na visoku kvalitetu glasa modernih sintetizatora koji koriste umjetnu inteligenciju i neuronske mreže. Međutim, Laprdus bi mogao biti idealan za one kojima su performanse i minimalna potrošnja resursa važniji od kvalitete glasa.

Ukratko: moderni sintetizatori nude kvalitetu po cijenu resursa; Laprdus nudi performanse po cijenu kvalitete.

### 1.3 Podržane platforme

Laprdus je dostupan na sljedećim platformama:

- **Windows 7 (sa servisnim paketom SP1), 8, 8.1, 10 i 11** - putem Microsoft SAPI5 standarda, što omogućuje korištenje Laprdusa u svim programima koji podržavaju Windows govor, što uključuje i čitače ekrana poput Narrator-a, NVDA-a i JAWS-a
- **Direktna integracija sa NVDA čitačem ekrana** - dostupan i kao poseban dodatak za besplatan Windows čitač ekrana NVDA; posljednji NVDA za Windows 7 i 8 je 2023.3, a za Windows 8.1 2025.3, i dodatak radi s oba
- **Linux** - putem Speech Dispatcher sustava za Orca čitač ekrana, kao dodatak za čitač ekrana Linda, te kao naredbeni program
- **Android** - kao ugrađen sintetizator govora za Android uređaje

### 1.4 Mogućnosti

Laprdus nudi sljedeće mogućnosti:

- Govor na hrvatskom, srpskom, bosanskom, slovenskom, poljskom, latinoameričkom španjolskom i engleskom jeziku (podržano latinično i ćirilično pismo; engleski u američkom, britanskom i australskom izgovoru)
- Sedamnaest glasova (jedan osnovni, tri izvedena, tri formantna i deset pjevajućih): formantni glasovi govore svih sedam jezika (hrvatski, srpski, bosanski, slovenski, poljski, španjolski i engleski), pod svojim imenom u svakom, pjevajući sve osim španjolskog i engleskog, a osnovni i izvedeni glasovi hrvatski, srpski i bosanski; jezik se bira odvojeno od glasa
- Podešavanje brzine govora
- Podešavanje visine glasa
- Podešavanje glasnoće
- Kvaliteta glasa (veličina glave, dah, hrapavost, svjetlina) te niski, srednji i visoki tonovi
- Klizači u postocima: 50 % je normalna vrijednost, a čitač ekrana izgovara isti postotak koji vidite
- Prirodna intonacija koja prati interpunkciju
- Čitanje punih brojeva ili znamenku po znamenku
- Podešavanje trajanja pauza za različite interpunkcijske znakove i između riječi
- Glasovne oznake u tekstu koje mijenjaju brzinu, visinu ili glas te podrška za SSML
- Korisničke rječnike za prilagodbu izgovora riječi, fraza, simbola i emodžija

---

## 2. Instalacija

### 2.1 Windows SAPI5

Da biste instalirali Laprdus na Windows sustavu, slijedite ove korake:

#### Korak 1: Preuzimanje

1. Posjetite službenu stranicu Laprdusa: https://hrvojekatic.com/laprdus
2. Pronađite odjeljak za preuzimanje i kliknite na poveznicu za Windows SAPI5
3. Preuzmite instalacijski program (datoteka s nazivom `Laprdus_SAPI5_Setup.exe`)
4. Datoteka će se spremiti u vašu mapu Preuzimanja (Downloads)

#### Korak 2: Pokretanje instalacije

1. Otvorite Windows Explorer (tipka Windows+E)
2. Strelicom dolje pronađite mapu Preuzimanja i otvorite ju tipkom Enter
3. Pronađite preuzeti instalacijski program Laprdusa (datoteka s nazivom `Laprdus_SAPI5_Setup.exe`)
4. **Preporučeno:** Aplikacijska tipka ili Shift+F10 na datoteku, zatim odaberite "Pokreni kao administrator"
    - Alternativno: Pritisnite Enter za normalno pokretanje
5. Ako se pojavi prozor Kontrole korisničkog računa (UAC), odaberite "Da"

#### Korak 3: Proces instalacije

1. Odaberite jezik instalacije strelicom dolje i pritisnite Enter
2. Odaberite lokaciju instalacije (zadano: `C:\Program Files\Laprdus`) i tipkom Tab odaberite "Sljedeće" pa zatim Enter
3. Označite razmaknicom ako želite da vam se na radnoj površini kreira ikona za Laprdus konfigurator, a zatim tipkom Tab pronađite "Sljedeće" i pritisnite Enter.
4. Tipkom Tab pronađite "Instaliraj", pritisnite Enter i pričekajte završetak instalacije
5. Na kraju instalacije, pritisnite Enter na "Završi" za zatvaranje instalacijskog programa

#### Korak 4: Provjera instalacije

1. Otvorite Upravljačku ploču (Control Panel):
    - Pritisnite tipku Windows
    - Upišite "Upravljačka ploča" i pritisnite Enter
2. Odaberite "Olakšani pristup" > "Prepoznavanje govora"
3. Tipkom Tab pronađite "Tekst u govor" i pritisnite Enter
4. U padajućem izborniku "Odabir glasa" trebali biste vidjeti Laprdus glasove, po jedan za svaki glas na svakom jeziku kojim govori, na primjer:
    - Laprdus Zvonko - Croatian
    - Laprdus Krešimir - Croatian
    - Laprdus Milorad - Serbian
    - Laprdus Boštjan - Slovenian
    - Laprdus Janusz - Polish
    - Laprdus Mateo - Spanish
    - Laprdus Michael - English (United Kingdom)

    Ukupno ih je 89: Zvonko, Stojan i Mirsad na hrvatskom, srpskom, bosanskom, slovenskom, poljskom, španjolskom i na svakom od tri engleska, deset pjevajućih glasova na svima osim španjolskog i engleskog, a Josip, Detence, Baba i Đedo na hrvatskom, srpskom i bosanskom. Zvonko, Stojan i Mirsad u svakom jeziku imaju svoje ime, pa je Krešimir Stojan koji govori hrvatski, Boštjan Zvonko koji govori slovenski, Janusz Zvonko koji govori poljski, a Michael, John i Chris Zvonko, Stojan i Mirsad koji govore engleski (vidi [6.1](#61-dostupni-glasovi)). SAPI5 glas koji odaberete određuje i glas i jezik. Instalacijski program pri instalaciji, nadogradnji i popravku uklanja glasove koje su registrirale prijašnje inačice (po jedan za svaki jezik, a prije toga po jedan za svaki Laprdusov glas); ako je jedan od njih bio zadani glas Windowsa, to postaje Zvonko na istom jeziku.

### 2.2 NVDA dodatak

Za korištenje Laprdusa s NVDA čitačem ekrana:

#### Korak 1: Preuzimanje

1. Posjetite službenu stranicu Laprdusa: https://hrvojekatic.com/laprdus
2. Pronađite odjeljak za preuzimanje i kliknite na poveznicu za NVDA dodatak
3. Preuzmite NVDA dodatak (datoteka s nastavkom `.nvda-addon`)
4. Datoteka će se spremiti u vašu mapu Preuzimanja

#### Korak 2: Instalacija dodatka

1. Otvorite Windows Explorer (tipka Windows+E)
2. Pronađite mapu Preuzimanja
3. Pronađite preuzetu datoteku Laprdus NVDA dodatka (datoteka s nastavkom `.nvda-addon`)
4. Pritisnite Enter na datoteci
    - **Alternativno:** Pritisnite aplikacijsku tipku (ili Shift+F10) za kontekstni izbornik, zatim odaberite "Otvori"
5. NVDA će prikazati dijalog s pitanjem "Želite li instalirati ovaj dodatak?"
6. Tipkom Tab pronađite gumb "Da" i pritisnite Enter, ili jednostavno pritisnite D za DA
7. Pričekajte završetak instalacije

#### Korak 3: Ponovno pokretanje NVDA

1. NVDA će zatražiti ponovno pokretanje
2. Odaberite "Da" za trenutačno ponovno pokretanje
3. Pričekajte da se NVDA ponovno pokrene

#### Korak 4: Odabir Laprdusa kao sintetizatora

**Metoda 1: Putem NVDA izbornika**

1. Otvorite NVDA izbornik: pritisnite NVDA tipku + N (Napomena: NVDA tipka na vašem sustavu može biti Insert ili Caps Lock, zavisno o tome kako ste ju konfigurirali. Ako je NVDA tipka postavljena na Insert, možete pritisnuti Insert + N.)
2. Strelicom dolje pronađite "Opcije" i pritisnite Enter
3. Strelicom dolje pronađite "Postavke" i pritisnite Enter
4. U dijaloškom okviru Postavke, strelicom dolje pronađite kategoriju "Govor"
5. Tipkom Tab pronađite gumb "Promijeni..." koji se nalazi odmah pored opcije "Govorna jedinica"
6. Pritisnite Enter na gumbu "Promijeni..."
7. U popisu sintetizatora strelicom dolje pronađite "Laprdus" i pritisnite Enter
8. Pritisnite Escape za zatvaranje postavki

**Metoda 2: Brza prečica (preporučeno)**

1. Pritisnite prečicu Control + NVDA tipka + S (Napomena: NVDA tipka na vašem sustavu može biti Insert ili Caps Lock, zavisno o tome kako ste ju konfigurirali. Ako je NVDA tipka postavljena na Insert, možete pritisnuti Control + Insert + S.)
2. Otvorit će se dijalog za odabir sintetizatora
3. Strelicom dolje pronađite "Laprdus" i pritisnite Enter

### 2.3 Linux

#### Debian i Ubuntu

Otvorite terminal i pokrenite sljedeću naredbu (zamijenite naziv datoteke s nazivom preuzete .deb datoteke):

```bash
sudo dpkg -i laprdus_amd64.deb
```

#### Fedora

Pokrenite sljedeću naredbu (zamijenite naziv datoteke s nazivom preuzete .rpm datoteke):

```bash
sudo rpm -i laprdus.x86_64.rpm
```

#### Arch Linux

1. Preuzmite PKGBUILD datoteku s web stranice
2. U terminalu se pozicionirajte u direktorij s PKGBUILD datotekom
3. Pokrenite:

```bash
makepkg -si
```

#### Ručna instalacija (iz tarball arhive)

1. Raspakirajte arhivu (zamijenite naziv datoteke s nazivom preuzete arhive):

        tar xf laprdus-linux-x86_64.tar.xz
        cd laprdus-linux-x86_64

2. Pokrenite instalacijski skript:

        sudo ./install.sh

#### Konfiguracija za Orca čitač ekrana

Nakon instalacije, Laprdus se automatski konfigurira za Speech Dispatcher. Za korištenje s Orca čitačem ekrana:

1. Za svaki slučaj, preporuča se da ponovno pokrenete Speech Dispatcher:

        systemctl --user restart speech-dispatcher

2. Otvorite Orca postavke:
    - Pritisnite Insert+Razmaknica za otvaranje postavki (ili Caps Lock + Razmaknica ukoliko je Orca modifikator namješten na Caps Lock ili Laptop layout)
    - Ili u Gnome ili Mate desktop okruženju: Alt+F2, upišite orca -s pa zatim Enter

3. Tipkom Tab ili Shift + Tab pozicionirajte se na kartice postavki, strelicom desno pronađite karticu "Voice" (Glas), a zatim ponavljanjem pritiska na tipku Tab odaberite:
    - Speech system: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite Speech Dispatcher ukoliko već nije tako namješteno i pritisnite Enter
    - Speech synthesizer: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite Laprdus pa zatim Enter
    - Voice: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite željeni glas (Zvonko, Josip, Đedo itd.; svaki je glas naveden za jezike kojima govori, pod imenom koje u svakom ima, pa je Stojan pod hrvatskim naveden kao Krešimir, a jezik koji Orca traži određuje kojim će jezikom govoriti) i pritisnite Enter

4. Tipkom Tab pronađite "Apply" (Primijeni) i zatvorite postavke

#### Dodatak za čitač ekrana Linda

Linda je čitač ekrana za Linux nastao iz NVDA-a i za nju postoji poseban Laprdusov dodatak. Dodatku ne treba nijedan drugi Laprdusov paket i ne koristi Speech Dispatcher. NVDA dodatak za Windows ne radi u Lindi, a dodatak za Lindu ne radi u NVDA-u.

1. Preuzmite dodatak za Lindu (datoteka čiji naziv počinje s `linda-laprdus`, a završava s `.nvda-addon`)
2. Otvorite Lindin izbornik: pritisnite Linda tipku + N (Linda tipka je Insert, ili Caps Lock ako ste je tako podesili)
3. Odaberite Alati, a zatim „Upravitelj dodataka...”
4. Tipkom Tab pronađite gumb „Instaliraj iz vanjskog izvora” i pritisnite Enter
5. Odaberite preuzetu datoteku i potvrdite da želite instalirati dodatak
6. Zatvorite upravitelj dodataka i potvrdite kad Linda zatraži ponovno pokretanje
7. Pritisnite Control + Linda tipka + S, strelicom dolje u popisu pronađite „Laprdus” i pritisnite Enter

Ako Linda nakon nadogradnje dodatka progovori drugom govornom jedinicom, ponovno je pokrenite još jednom: Laprdus se tada vraća, s vašim postavkama.

Postavke glasa u Lindi opisane su u [3.3](#33-nvda-postavke).

### 2.4 Android

#### Korak 1: Preuzimanje APK datoteke

1. Na svom Android uređaju otvorite web preglednik
2. Posjetite: https://hrvojekatic.com/laprdus
3. Preuzmite APK datoteku (datoteka s nastavkom `.apk`)

#### Korak 2: Omogućavanje instalacije iz nepoznatih izvora

Ovo je potrebno samo ako instalirate aplikaciju izvan Google Play trgovine.

**Za Android 8.0 i novije verzije:**

1. Otvorite Postavke na svom uređaju
2. Idite na: Aplikacije > Posebni pristup aplikacijama > Instaliranje nepoznatih aplikacija
    - Ili: Postavke > Sigurnost > Instaliraj nepoznate aplikacije
3. Pronađite web preglednik koji koristite (npr. Chrome)
4. Uključite opciju "Dopusti iz ovog izvora"

**Za starije verzije Androida:**

1. Otvorite Postavke
2. Idite na: Sigurnost
3. Uključite opciju "Nepoznati izvori"

#### Korak 3: Instalacija aplikacije

1. Otvorite upravitelj datoteka na svom uređaju
2. Pronađite preuzetu APK datoteku (obično u mapi "Download" ili "Preuzimanja")
3. Dodirnite APK datoteku
4. Kada se pojavi upit, dodirnite "Instaliraj"
5. Pričekajte završetak instalacije
6. Dodirnite "Otvori" za pokretanje aplikacije ili "Gotovo" za zatvaranje

#### Korak 4: Postavljanje Laprdusa kao zadanog TTS-a

1. Otvorite Postavke na svom uređaju
2. Idite na: Pristupačnost > Tekst u govor (Text-to-speech)
    - Na nekim uređajima: Postavke > Sustav > Jezik i unos > Tekst u govor
    - Na Samsung uređajima: Postavke > Opće upravljanje > Jezik i unos > Tekst u govor
3. Dodirnite "Preferirani mehanizam" ili ikonu zupčanika
4. Odaberite "Laprdus TTS" iz popisa
5. Vratite se na prethodni zaslon i dodirnite "Slušaj primjer" za testiranje

#### Napomena za korisnike TalkBack čitača ekrana

Ako koristite TalkBack, sva sučelja Laprdus aplikacije su potpuno pristupačna:

- Koristite standardne TalkBack geste za navigaciju
- Dvostruki dodir za aktivaciju gumba i opcija
- Povlačenje s dva prsta za pomicanje kroz popise

---

## 3. Uporaba

### 3.1 Osnovna uporaba

Nakon instalacije, Laprdus je automatski dostupan svim programima koji koriste govornu sintezu na vašem sustavu. To uključuje:

- Čitače ekrana (NVDA, Orca, Narrator)
- Web preglednike s mogućnošću čitanja
- Programe za čitanje dokumenata
- Bilo koji program koji koristi Windows SAPI5 ili Android TTS

### 3.2 Naredbena linija (Linux i Windows)

Laprdus uključuje naredbeni program koji možete koristiti za pretvaranje teksta u govor direktno iz terminala.

#### Osnovni primjeri

```bash
# Izgovor teksta
laprdus "Dobar dan!"

# Korištenje drugog glasa (bez -L glas govori svoj izvorni jezik, Đedo srpski)
laprdus -v djedo "Zdravo svete!"

# Svaki glas na svakom jeziku: Zvonko govori srpski, Đedo hrvatski
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# Engleski u jednom od svojih izgovora: en-US (američki), en-GB (britanski), en-AU (australski)
laprdus -L en-GB "Good morning, everyone!"

# Podešavanje brzine govora
laprdus -r 1.5 "Brži govor"

# Spremanje u WAV datoteku
laprdus -o govor.wav "Tekst za snimanje"

# Čitanje iz datoteke
laprdus -i dokument.txt

# Čitanje iz standardnog ulaza
echo "Tekst" | laprdus
```

#### Opcije naredbenog programa

| Opcija | Opis |
|--------|------|
| `-v, --voice` | Odabir glasa (zvonko (zadano), stojan, mirsad, josip, detence, baba, djedo ili pjevajući glas: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Jezik: `hr`, `sr`, `bs`, `sl`, `pl`, `es`, `en-US`, `en-GB` ili `en-AU`, jedan od onih kojima glas govori (`laprdus -l` ih navodi; Josip i glasovi izvedeni iz njega ne govore slovenski, poljski, španjolski ni engleski, a pjevajući glasovi španjolski ni engleski); sam `en` je engleski postavljen kao `english` pod `voice` u `settings.json`, inače onaj regije sustava (`LC_ALL`, `LC_MESSAGES` ili `LANG`) kad je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače američki; engleski druge regije najbliži je od tri izgovora (`en-NZ` australski, `en-IE` britanski, `en-CA` američki); bez ove opcije glas govori svoj izvorni jezik |
| `-r, --speech-rate` | Brzina govora (0.5-2.0, zadano: 1.0; formantni glasovi 0.25-4.0) |
| `-p, --speech-pitch` | Visina glasa (0.5-2.0, zadano: 1.0; formantni glasovi 0.25-4.0) |
| `-I, --inflection` | Razina infleksije, 0-100 (zadano: 50; 0 je monotono) |
| `-a, --acceleration` | Ubrzanje, množitelj brzine 0.5-3.0 (zadano: 1.0) |
| `--head-size PERCENT` | Kvaliteta glasa: duljina govornog trakta, 0-100 (zadano: 50 = glas kakav jest) |
| `--breathiness PERCENT` | Dah, 0-100: 0 napet glas, 100 šapat (zadano: 50; formantni glasovi) |
| `--roughness PERCENT` | Hrapavost, 0-100: 0 potpuno miran glas, iznad 50 promuklost (zadano: 50; formantni glasovi) |
| `--brightness PERCENT` | Boja tona, 0-100 (zadano: 50; 0 tamno, s blažim s i š, 100 oštro) |
| `--bass PERCENT` | Niski tonovi, 0-100: ispod 200 Hz, -12 dB na 0, +12 dB na 100 (zadano: 50 = zvuk kakav jest) |
| `--mid PERCENT` | Srednji tonovi, 0-100: oko 1 kHz (od 500 Hz do 2 kHz), -12 dB na 0, +12 dB na 100 (zadano: 50 = zvuk kakav jest) |
| `--treble PERCENT` | Visoki tonovi, 0-100: iznad 4 kHz, -12 dB na 0, +12 dB na 100 (zadano: 50 = zvuk kakav jest) |
| `-V, --speech-volume` | Glasnoća (0.0-1.0, zadano: 1.0) |
| `-B, --volume-boost PERCENT` | Pojačanje glasnoće, 0-100: 0 tiše, 75 najglasnije bez izobličenja, 100 najglasnije, uz izobličen zvuk (zadano: 50 = glasnoća kakva jest) |
| `-d, --numbers-digits` | Čitaj brojeve znamenka po znamenka |
| `--voice-tags` | Izvršavaj glasovne oznake u tekstu (vidi [4.10](#410-glasovne-oznake)); bez ove opcije se čitaju |
| `--plain` | SSML dokument pročitaj onako kako je napisan (vidi [4.11](#411-ssml)) |
| `-s, --spell` | Slovkaj tekst znak po znak |
| `-S, --spelling-speed` | Brzina slovkanja, 0-100; niže vrijednosti produljuju pauze (zadano: 50) |
| `-m, --spelling-mode` | Slovkanje: `sounds` (glasovi slova: b, c, d; zadano) ili `names` (nazivi slova: be, ce, de) |
| `-c, --comma-pauses` | Trajanje pauze za zarez u ms (zadano: 100) |
| `-e, --period-pauses` | Trajanje pauze iza rečenice (točka, uskličnik, upitnik) u ms (zadano: 100) |
| `-x, --exclamationmark-pauses` | Prihvaća se, ali ništa ne mijenja: za uskličnik vrijedi pauza `-e` |
| `-q, --questionmark-pauses` | Prihvaća se, ali ništa ne mijenja: za upitnik vrijedi pauza `-e` |
| `-n, --newline-pauses` | Trajanje pauze za novi red u ms (zadano: 100) |
| `--word-pauses MS` | Trajanje pauze između riječi u ms (zadano: 0 = nema je) |
| `-D, --data-dir` | Direktorij s glasovnim podacima |
| `-o, --output-file` | Spremi govor u WAV datoteku |
| `-i, --input-file` | Učitaj tekst iz datoteke |
| `-l, --list-voices` | Prikaži popis dostupnih glasova s njihovim izvornim jezikom |
| `-w, --verbose` | Opširniji ispis (za dijagnostiku) |
| `-h, --help` | Prikaži pomoć |

### 3.3 NVDA postavke

Kada koristite Laprdus s NVDA čitačem ekrana, postavke glasa možete promijeniti na sljedeći način:

1. Otvorite NVDA izbornik (NVDA tipka + N)
2. Odaberite Opcije podizbornik pa zatim Postavke > kategorija Govor
3. U dijalogu možete podesiti:
    - Jezik (hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski: SAD, Ujedinjeno Kraljevstvo ili Australija)
    - Glas (glasovi odabranog jezika, pod imenima koja u njemu imaju: 17 na hrvatskom, srpskom i bosanskom, 13 na slovenskom i na poljskom, 3 na španjolskom, 3 na svakom engleskom (Michael, John i Chris), kao u [6.1](#61-dostupni-glasovi); zadani je Zvonko)
    - Brzinu govora
    - Visinu glasa
    - Infleksiju (razinu rečenične melodije, vidi [4.6](#46-infleksija))
    - Glasnoću
    - Dodatnu brzinu ili Rate Boost (svaki položaj klizača brzine čini tri puta bržim)
    - Pojačanje glasnoće (glasniji govor, vidi [4.3](#43-glasnoća))
    - Veličinu glave, Dah, Hrapavost, Svjetlinu, Niske tonove, Srednje tonove i Visoke tonove (vidi [4.9](#49-kvaliteta-glasa))
    - Slovkanje slova glasovima, izgovor brojeva znamenku po znamenku, pauze kod rečenice, kod zareza, kod novog reda i između riječi te brzinu slovkanja (vidi [4.4](#44-pauze), [4.5](#45-način-čitanja-brojeva) i [4.7](#47-slovkanje))
    - Glasovne oznake s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake))

**Postavke koje se jednom preuzimaju iz Laprdus Konfiguratora.** Pojačanje glasnoće, slovkanje slova glasovima, izgovor brojeva znamenku po znamenku, tri pauze i brzina slovkanja NVDA-ove su vlastite postavke, koje NVDA pamti kao i ostale postavke glasa (i u konfiguracijskim profilima). Ima ih i Laprdus Konfigurator, a do ove inačice dodatak je koristio njegove vrijednosti. Da se ništa što ste ondje podesili ne izgubi, dodatak svaku od tih postavki jednom preuzima iz Konfiguratora (`settings.json`): prvi put kad NVDA za nju nema spremljenu vrijednost, na primjer nakon instalacije ove inačice. Nakon toga mijenjajte ih u NVDA-ovim postavkama glasa: vrijednosti tih postavki iz Konfiguratora vrijede samo za programe koji koriste SAPI5. Ako NVDA-ovu konfiguraciju vratite na tvorničke postavke, dodatak ih iz Konfiguratora preuzima još jednom. Kvaliteta glasa te niski, srednji i visoki tonovi oduvijek su NVDA-ove vlastite postavke i ne preuzimaju se iz Konfiguratora. Čitanje emodžija, prekidači za prisilno korištenje Laprdusove brzine, visine i glasnoće te korisnički rječnici i dalje se podešavaju u Konfiguratoru, jednako za NVDA i za SAPI5. Pauza između riječi i glasovne oznake ne preuzimaju se: u NVDA-u je pauza između riječi 0, a oznake su isključene, dok ih ondje ne promijenite.

**Jezik je odvojen od glasa.** Jezik birate u zasebnom padajućem izborniku „Jezik”, koji dolazi prije glasa, kao kod drugih sintetizatora, a popis „Glas” pokazuje glasove tog jezika, pod imenima koja u njemu imaju. Zvonko, Stojan i Mirsad govore svih sedam jezika i u svakom imaju svoje ime: Stojan je na hrvatskom Krešimir, a Zvonko na slovenskom Boštjan, na poljskom Janusz, na španjolskom Mateo i na engleskom Michael. Pjevajući glasovi govore hrvatski, srpski, bosanski, slovenski i poljski pod istim imenima, a Josip, Detence, Baba i Đedo hrvatski, srpski i bosanski. Kad odaberete drugi jezik, popis glasova odmah se mijenja; ako vaš glas ne govori novi jezik (Josip i slovenski, poljski, španjolski ili engleski), glas postaje Zvonko. Jezik određuje pravila izgovora, rječnik naglasaka, nazive slova pri slovkanju i riječi za brojeve (*tisuća*, *milijun* na hrvatskom; *hiljada*, *milion* na srpskom i bosanskom; *tisoč*, *milijon* na slovenskom; *tysiąc*, *milion* na poljskom, gdje se brojevi slažu s imenicom u padežu i rodu; *thousand*, *million* na engleskom): Josip tako može govoriti srpski, a Stojan hrvatski, slovenski ili poljski. Nova instalacija počinje na jeziku NVDA-a ako ga Laprdus govori (engleski u izgovoru regije regionalnog formata Windowsa kad je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače u američkom), inače na hrvatskom; jezik koji sami odaberete NVDA pamti kao i ostale postavke. Jezik se nalazi i u prstenu postavki sintetizatora (Control + NVDA tipka + strelice). NVDA rječnike glasa imenuje po imenu glasa, pa Stojanov rječnik glasa na srpskom nije Krešimirov na hrvatskom.

**Automatska promjena jezika.** Kad je u NVDA postavkama govora uključena opcija „Automatski mijenjaj jezik”, tekst označen kao hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski Laprdus izgovara na tom jeziku, istim glasom; ako taj glas ne govori taj jezik (slovenski, poljski ili engleski tekst uz Josipa), taj tekst izgovara Zvonko. Tekst označen kao engleski SAD-a, Ujedinjenog Kraljevstva ili Australije izgovara u tom izgovoru, a engleski druge regije u najbližem od tri (Novi Zeland: australski; Irska, Indija, Južnoafrička Republika: britanski; Kanada: američki); engleski bez regije izgovara na engleskom koji ste odabrali u popisu „Jezik”, a ako ste odabrali drugi jezik, u izgovoru regije regionalnog formata Windowsa (inače u američkom). Tekst na bilo kojem drugom jeziku izgovara na jeziku koji ste odabrali. Glas koji ste odabrali pritom se nikad ne mijenja.

**Datumi i brojevi u slovenskom.** NVDA-ova slovenska tablica simbola točku među znamenkama pri nižim razinama interpunkcije pretvara u razmak, a pri višima u riječ „pika”, a crticu i dugu crticu pri nižim razinama izostavlja, dok ih hrvatska, srpska i bosanska tablica čuvaju. U svakoj inačici NVDA-a s kojom dodatak radi (od 2019.3, i u NVDA-u 2023.3.4 na sustavima Windows 7 i 8) dodatak Laprdusu predaje datume („18.11.2026”, „18/11/2026”), vrijeme („ob 8.30”), decimalne brojeve („3.14”) i riječi s crticom („2-krat”) onako kako su napisani, i kad NVDA govori Laprdusovim SAPI5 glasovima. Crticu i dugu crticu u slovenskom dodatak čuva i za druge sintetizatore.

**Datumi i telefonski brojevi na engleskom.** NVDA-ova engleska tablica simbola kosu crtu i plus izgovara na svakoj razini interpunkcije osim najniže, na kojoj umjesto njih piše razmak, pa bi 03/04/2027 Laprdusu stiglo kao tri broja, a telefonski broj bez plusa. Na toj razini dodatak zato kose crte datuma s četveroznamenkastom godinom piše kao crtice, a plus telefonskog broja kao riječ „plus”, pa ih Laprdus čita kao datum i telefonski broj; dijelove datuma u engleskom tekstu ne razdvaja razmacima kao u ostalim jezicima. Laprdus datum čita redoslijedom engleskog kojim govori: u američkom prvo mjesec, u britanskom i australskom prvo dan, pa je 03/04/2027 na američkom 4. ožujka, a na druga dva 3. travnja.

#### Postavke glasa u čitaču ekrana Linda

Dodatak za Lindu ima iste postavke glasa na istom mjestu: Lindin izbornik (Linda tipka + N) > Opcije > Postavke > kategorija Govor. Linda ima i prsten postavki sintetizatora (Control + Linda tipka + strelice). Sve što gore piše o jeziku, glasovima i automatskoj promjeni jezika vrijedi i za Lindu. Razlike su ove:

- Nema podizbornika Laprdus ni Laprdus Konfiguratora. Sve su postavke glasa Lindine vlastite i počinju od zadanih vrijednosti; nijedna se ne preuzima iz drugog programa
- Korisničke rječnike uređujete ručno, u mapi `~/.config/Laprdus/` (vidi [5.2](#52-lokacije-datoteka-rječnika) i [5.8](#58-ručno-uređivanje-json-datoteka-napredno)). Linda promjenu koristi od sljedećeg teksta koji izgovori, bez ponovnog pokretanja
- Čitanje emodžija, pauza nakon slovkanog znaka i prekidači za prisilno korištenje Laprdusove brzine, visine i glasnoće uzimaju se iz datoteke `settings.json` u istoj mapi (vidi [5.5](#55-rječnik-emodžija-emojijson)). Dodatak tu datoteku samo čita i nikad je ne mijenja
- Ako u rječniku ima pogrešaka, poruka o njima nalazi se u Lindinu zapisniku
- Engleski tekst bez navedene regije, dok je u postavci Jezik odabran drugi jezik, čita se izgovorom regije iz jezika sustava (`LC_ALL`, `LC_MESSAGES` ili `LANG`) ako je to SAD, Ujedinjeno Kraljevstvo ili Australija, a inače američkim

### 3.4 Android aplikacija

Laprdus Android aplikacija uključuje zaslon s postavkama gdje možete:

1. Odabrati glas (popis pokazuje glasove jezika kojim se govori, pod imenima koja u njemu imaju)
2. Odabrati jezik (hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski: SAD, Ujedinjeno Kraljevstvo ili Australija) za govor u samoj aplikaciji; govor koji traže druge aplikacije i TalkBack ide na jeziku koji one zatraže, osim uz uključeno prisilno korištenje jezika
3. Podesiti brzinu govora
4. Podesiti visinu glasa
5. Podesiti glasnoću
6. Podesiti mogućnost čitanja emodžija
7. Podesiti način čitanja brojeva
8. Podesiti trajanje pauza i brzinu slovkanja
9. Odabrati slovkanje nazivima slova ili glasovima
10. Uključiti ili isključiti glasovne oznake (vidi [4.10](#410-glasovne-oznake))

Za pristup postavkama:

1. Otvorite Laprdus aplikaciju iz ladice aplikacija
2. Pritisnite na gumb "Laprdus postavke"
3. Promijenite postavke po želji (Promjene se automatski spremaju)

---

## 4. Postavke

### 4.1 Brzina govora

Brzina govora određuje koliko brzo Laprdus izgovara tekst. 1,0 je normalna brzina glasa. Zvonko, Stojan, Mirsad i pjevajući glasovi govore od četiri puta sporije (0,25) do četiri puta brže (4,0), a Josip i glasovi izvedeni iz njega od upola sporije (0,5) do dvostruko brže (2,0).

**Klizači u postocima.** U postavkama Laprdusa (Laprdus Konfigurator na Windowsu, aplikacija za Android i aplikacija za Apple uređaje) svaki klizač pokazuje postotak, a čitač ekrana izgovara taj isti postotak, nikad unutarnju vrijednost; samo pauze ostaju u milisekundama. Za brzinu, visinu glasa i ubrzanje 50 % je normalna vrijednost (1,0), 0 % najmanja, a 100 % najveća. Svaki korak klizača mijenja vrijednost za isti omjer, pa je na Zvonku 75 % dvostruko brže, a 25 % upola sporije:

| Klizač | Zvonko, Stojan, Mirsad i pjevajući glasovi | Josip i glasovi izvedeni iz njega | Ubrzanje |
|--------|--------------------------------------------|-----------------------------------|----------|
| 0 % | 0,25 (četiri puta sporije) | 0,5 (upola sporije) | 0,5 |
| 25 % | 0,5 (upola sporije) | 0,71 | 0,71 |
| 50 % | 1,0 (normalno) | 1,0 (normalno) | 1,0 (bez ubrzanja) |
| 75 % | 2,0 (dvostruko brže) | 1,41 | 1,73 |
| 100 % | 4,0 (četiri puta brže) | 2,0 (dvostruko brže) | 3,0 |

Konfigurator ne zna koji će glas odabrati program koji koristi SAPI5, pa njegovi klizači brzine i visine uvijek imaju Zvonkov raspon: za Josipa i glasove izvedene iz njega položaji ispod 25 % daju upola sporiji, a položaji iznad 75 % dvostruko brži govor, jer sporije i brže ne govore. Spremljene postavke ostaju kakve su bile: u datoteci `settings.json` brzina je i dalje zapisana kao broj (na primjer 1.5, što klizač pokazuje kao 65 %), pa se ništa podešeno ne gubi, a naredbeni program brzinu, visinu i ubrzanje i dalje prima kao broj (vidi [3.2](#32-naredbena-linija-linux-i-windows)).

Napomena: U NVDA dodatku, opcija "Dodatna brzina" ili "Rate Boost" svaki položaj klizača brzine čini tri puta bržim, kao kod drugih sintetizatora; Josip i glasovi izvedeni iz njega zaustavljaju se na četverostrukoj brzini.

**Brzina u Laprdusu i brzina čitača ekrana.** Brzina iz postavki Laprdusa normalna je brzina glasa, a čitač ekrana ili aplikacija (TalkBack, VoiceOver, NVDA, programi koji koriste SAPI5, Speech Dispatcher) svoju brzinu zadaje u odnosu na nju. Dok čitač ekrana govori svojom normalnom brzinom, Laprdus govori upravo brzinom iz svojih postavki; dvostruko brži čitač ekrana daje dvostruko tu brzinu. Zato govor ubrzavaju i usporavaju i klizač brzine u Laprdusu i klizač u čitaču ekrana. Prekidač „Prisilno koristi Laprdus brzinu” (u Windows Konfiguratoru „Prisili Laprdusovu brzinu govora za sve aplikacije”) zanemaruje brzinu koju traži čitač ekrana ili aplikacija, pa Laprdus govori samo brzinom iz svojih postavki. [Ubrzanje](#46-infleksija) na kraju množi tu brzinu.

### 4.2 Visina glasa

Visina glasa omogućuje podešavanje osnovne frekvencije glasa. 1,0 je prirodna visina glasa. Zvonko, Stojan, Mirsad i pjevajući glasovi idu od 0,25 (dvije oktave niže) do 4,0 (dvije oktave više), a Josip i glasovi izvedeni iz njega od 0,5 (oktavu niže) do 2,0 (oktavu više). Klizač visine pokazuje postotak kao i klizač brzine (vidi tablicu u [4.1](#41-brzina-govora)): 50 % je prirodna visina, a na Zvonku je 75 % oktavu više, a 25 % oktavu niže. Kao i brzina, visina iz postavki Laprdusa normalna je visina glasa koju čitač ekrana podiže ili spušta, osim kad je uključen prekidač „Prisilno koristi Laprdus visinu”.

Napomena: Podešavanje visine glasa ne utječe na karakter glasa (ne dolazi do "efekta crtića").

### 4.3 Glasnoća

Glasnoća određuje koliko će govor biti glasan. Klizač glasnoće ide od 0 % (tiho, nema zvuka) do 100 % (najveća glasnoća); u naredbenom programu i u datoteci `settings.json` to je od 0.0 do 1.0.

#### Pojačanje glasnoće

Klizač **Pojačanje glasnoće** u Laprdus Konfiguratoru čini govor glasnijim nego što to dopušta klizač glasnoće na 100 %, ili tišim. Ide od 0 % do 100 %. Na 50 %, što je zadano, glasnoća je točno onakva kakva je bez pojačanja. Vrijedi za sve glasove, a NVDA-ov klizač glasnoće i dalje mijenja pojačani govor.

- **Iznad 50 %** govor je glasniji. To je namijenjeno bučnim mjestima (promet, ulica) i slušalici telefona kad je zvučnik isključen: na primjer da čujete koga zovete dok se poziv uspostavlja ili da pronađete tipku za uključenje zvučnika tijekom poziva.
- **Do 75 %** zvuk ostaje čist. Ograničivač vrhova mijenja pojačanje samo između slogova, suglasnici zadržavaju razmak prema samoglasnicima, a visine iznad 4 kHz malo su stišane, jer zvučnik telefona na najvećoj glasnoći ondje ima vlastiti vrh. Na 75 % Zvonko, Stojan i Mirsad glasniji su za oko 6 dB. Josip i glasovi nastali od njegovih snimaka dobivaju samo oko 1 dB, jer su snimke već na punoj glasnoći.
- **Od 75 % do 100 %** govor je sve glasniji, ali je zvuk izobličen, to više što idete dalje. Odaberite najveću vrijednost koju još rado slušate. Na 100 % Zvonko je glasniji za oko 13 dB, a Josip za oko 8 dB.
- **Ispod 50 %** govor je tiši, na 0 % za 12 dB.

U NVDA-u pojačanje je klizač „Pojačanje glasnoće” u NVDA-ovim postavkama glasa, odmah iza glasnoće, a nalazi se i u prstenu postavki sintetizatora; klizač Konfiguratora tada vrijedi za programe koji koriste SAPI5 (vidi [3.3](#33-nvda-postavke)).

### 4.4 Pauze

Laprdus automatski ubacuje pauze nakon interpunkcijskih znakova kako bi govor zvučao prirodnije. Možete podesiti trajanje pauza za:

- **Kraj rečenice** - Pauza nakon točke, uskličnika i upitnika (zadano: 100 ms)
- **Zarez** - Kratka pauza unutar rečenice (zadano: 100 ms)
- **Novi red** - Pauza za prijelom retka (zadano: 100 ms)
- **Između riječi** - Pauza između svake dvije riječi (zadano: 0 ms, nema je)

Vrijednosti se izražavaju u milisekundama (ms). Raspon je od 0 do 2000 ms. U NVDA-u su pauza kod rečenice (točka, uskličnik, upitnik), pauza kod zareza, pauza kod novog reda i pauza između riječi klizači u NVDA-ovim postavkama glasa, u koracima od 10 ms, a pauza između riječi od 5 ms (vidi [3.3](#33-nvda-postavke)).

**Pauza između riječi** služi polaganom i razgovijetnom čitanju, na primjer kad po diktatu nešto zapisujete. Jednako je duga pri svakoj brzini govora. Nema je iza prijedloga bez samoglasnika (s, k, u slovenskom i v, z, h), koji se izgovaraju zajedno sa sljedećom riječi, ni unutar kratice kao što je USB. Broj koji se čita s više riječi ima je i između njih. Pjevajući glasovi je ne koriste. U aplikacijama za Android i Apple uređaje klizač se do 200 ms pomiče za 5 ms, a dalje za 50 ms; u NVDA-u i Konfiguratoru za 5 ms, a tipkama Page Up i Page Down za 50 ms.

**Napomena:** Točka, uskličnik i upitnik imaju jednu zajedničku pauzu, u postavkama i u naredbenom programu (`-e`).

U istom odjeljku postavki nalazi se i **brzina slovkanja** (0–100%, zadano 50%): niža vrijednost produljuje pauzu nakon svakog slovkanog ili tipkanog znaka, a sam se znak uvijek izgovara uobičajenom brzinom govora. Na 100% nema dodatne pauze; na 50% dodaje se oko 41% trajanja izgovora znaka, na 20% oko 74%, a na 0% cijelo trajanje. Ta se tišina pribraja osnovnoj pauzi slovkanja (zadano 200 ms, `pauses.spelling` u `settings.json`). Pauza slijedi i nakon posljednjeg znaka, pa je razmak jednak šalje li čitač ekrana cijelu riječ ili znak po znak. U NVDA-u to je klizač „Brzina slovkanja” u NVDA-ovim postavkama glasa.

U NVDA-u ima prednost NVDA-ova opcija „Odgođeni opis znakova poslije pomicanja kursora” (postavke govora): kad je uključena, NVDA nakon slova na koje ste se pomaknuli čeka jednu sekundu i zatim izgovara njegov opis (npr. „Alan” za A). Laprdus tada pauzu brzine slovkanja nakon tog slova ne dodaje, pa opis dolazi točno nakon NVDA-ove sekunde, bez obzira na brzinu slovkanja. Slovkanje riječi i tipkanje zadržavaju ritam brzine slovkanja.

### 4.5 Način čitanja brojeva

Laprdus može čitati brojeve na dva načina:

1. **Riječima** (zadano) - Brojevi se čitaju kao pune riječi
    - Primjer: "123" se čita kao "sto dvadeset tri"

2. **Znamenkama** - Brojevi se čitaju znamenka po znamenka
    - Primjer: "123" se čita kao "jedan dva tri"

Način čitanja riječima podržava brojeve do centiljuna (10^303) i koristi ispravne gramatičke oblike odabranog jezika.

**Engleski** brojeve, datume, vrijeme, novčane iznose i telefonske brojeve čita na način izgovora kojim govori: *one hundred and five* u britanskom i australskom, a *one hundred five* u američkom engleskom, datume s mjesecom na prvom mjestu u američkom, a s danom na prvom mjestu u britanskom i australskom, telefonske brojeve znamenku po znamenku u njihovim skupinama (*double oh seven* u britanskom i australskom).

U NVDA-u čitanje znamenkama uključuje potvrdni okvir „Izgovaraj brojeve znamenku po znamenku” u NVDA-ovim postavkama glasa (vidi [3.3](#33-nvda-postavke)).

### 4.6 Infleksija

Infleksija je prirodna promjena visine glasa koja prati interpunkciju:

- Točka na kraju rečenice uzrokuje pad visine glasa
- Upitnik uzrokuje porast visine glasa na kraju
- Uskličnik daje naglasak
- Zarez uzrokuje blagi porast visine glasa

Veličinu infleksije određuje klizač, a prekidača za uključivanje i isključivanje iz inačice 1.0 više nema: monoton govor dobiva se klizačem na 0%. Za sve glasove vrijede dvije postavke:

- **Razina infleksije** (0-100%) određuje veličinu svih pomaka visine: 0% je monoton govor, 50% prirodna melodija, 100% udvostručuje svaki pomak.
- **Ubrzanje** (0,5-3) množi brzinu govora, pa klizač brzine u čitaču ekrana ili sustavu dosegne veću (ili manju) najveću brzinu. Josip i glasovi izvedeni iz njega zaustavljaju se na četverostrukoj brzini; Zvonko, Stojan i Mirsad idu do osmerostruke. Klizač ubrzanja pokazuje postotak kao i klizač brzine (vidi tablicu u [4.1](#41-brzina-govora)): 50 % je bez ubrzanja, 0 % upola sporije, a 100 % tri puta brže. Iza postotka piše najveća brzina koju tada doseže klizač brzine čitača ekrana, u riječima u minuti, na primjer „50 % (do 350 riječi/min)”.

U NVDA-u razinu infleksije određuje NVDA-ov klizač Infleksija u postavkama glasa: 50 je prirodna melodija, 0 monoton govor, a na 100 svaki je pomak dvostruk. Infleksija iz Konfiguratora tada se ne koristi. Ubrzanje se u NVDA-u ne koristi; veće brzine dosežu se NVDA-ovim pojačanjem brzine (Rate boost).

### 4.7 Slovkanje

Kad čitač ekrana slovka tekst ili izgovara znakove dok tipkate, Laprdus svako slovo čita na jedan od dva načina:

- **Nazivima slova**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; strana slova *ku, duplo ve, iks, ipsilon*. To su nazivi iz hrvatskog pravopisa, a vrijede i na bosanskom. Na srpskom svaki glas slijedi odluku Odbora za standardizaciju srpskog jezika: *lje, nje* i *ša* umjesto *elj, enj* i *eš*, ostala slova jednako, ćirilična kao i latinična (*Љ* je *lje*, *Ш* je *ša*). Na slovenskom vrijede nazivi iz Slovenskog pravopisa: isti nazivi za njegovih 25 slova, *dvojni ve* za W te *mehki če* i *mehki dže* za Ć i Đ. Na poljskom vrijede nazivi Vijeća za poljski jezik (Rada Języka Polskiego) i rječnika SGJP: *a, ą, be, ce, cie, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, er, es, eś, te, u, wu, igrek* (y)*, zet, ziet* (ź)*, żet* (ż); strana slova *ku* (q), *fau* (v), *iks* (x); *ó* je *u kreska*, kako ga naziva RHVoice. Nazive određuje odabrani jezik, ne glas: Josip na srpskom kaže *lje*, Stojan na hrvatskom *elj*.
- **Glasovima slova** (zadano): umjesto naziva izgovara se glas koji slovo označava, kao kad dijete uči čitati i kao što ih slovkaju neki sintetizatori: suglasnik i za njim kratak neutralni samoglasnik (*bə, cə, čə, fə, sə, mə*), samoglasnici kao samoglasnici. Strana slova *q, x* i *y* nisu slova naše abecede, pa se i ovdje čitaju nazivima (*ku, iks, ipsilon*), a *w* je *duplo v* (na slovenskom *dvojni v*), s *v* izgovorenim kao glas. Poljski se uvijek slovka nazivima slova (vidi niže). Slovenska abeceda nema slova *ć* i *đ*, pa je na slovenskom slovkano ili tipkano *ć* *mehki ć*, a *đ* *mehki đ*, sa slovom izgovorenim kao glas; u riječima (*Katić*, *Đurić*) čitaju se kao i dosad. Engleski nazivi i engleski izgovor ne koriste se. Na španjolskom se slova uvijek čitaju nazivima (*be, ce, uve, ye, zeta*), kakva god bila ova postavka.

Način slovkanja prekidač je „Slovkaj slova glasovima”, uključen pri novoj instalaciji, u naprednim postavkama (Windows: skupina Opcije u Konfiguratoru; Android i Apple: odjeljak Napredno; NVDA: NVDA-ove postavke glasa; naredbeni program: `-m`). Odnosi se na slovkanje, tipkanje i na slovo koje u poruci stoji samo; riječi se i dalje izgovaraju normalno. Brojevi, interpunkcija i simboli u oba se načina čitaju imenom iz rječnika slovkanja. Brzina slovkanja opisana je u [4.4](#44-pauze). Iznimke su poljski i španjolski (a i engleski, vidi niže): u poljskom slovo ne označava uvijek jedan glas (*cz, sz, rz, ch*, *ó* i *u*), pa se slova obaju jezika uvijek slovkaju nazivima, kako god prekidač stajao. Dok je jedan od njih odabrani jezik, prekidača nema u NVDA-ovim postavkama glasa ni u postavkama na Androidu i Appleu, kao ni u Konfiguratoru sa sučeljem na poljskom; za ostale jezike prekidač zadržava svoju vrijednost.

**Engleski** se uvijek slovka nazivima slova, što god prekidač kaže: glas engleskog slova ovisi o riječi u kojoj stoji. NVDA-ove postavke glasa te aplikacije za Android i Apple ne prikazuju prekidač dok je engleski odabrani jezik. *z* je *zee* u američkom, a *zed* u britanskom i australskom engleskom.

**Velika slova.** Ako je čitač ekrana podešen da najavljuje velika slova riječju („veliko N” u NVDA-u, „veliko slovo N” u TalkBacku, „veliko početno slovo N” u VoiceOveru, „cap N” na engleskom), Laprdus riječ izgovara normalno, a slovo slovka kao i svako drugo: nazivom ili glasom, prema odabranom načinu, i brzinom slovkanja. NVDA velika slova najčešće označava povišenim glasom: postavka „Postotak promjene visine glasa za velika slova” u postavkama glasa (zadano 30) podiže visinu slovkanog velikog slova, a sljedeći znak ili riječ vraća se na visinu klizača. To vrijedi i uz uključeno prisilno korištenje Laprdusove visine: promjena se tada računa od sredine NVDA-ova klizača visine.

**Slovo samo u poruci.** Čitač ekrana često javlja znak unutar poruke: „Obrisano B”, „B odabrano”, „veliko slovo B” kad dijelove najave pošalje odvojeno. Suglasnik koji tako stoji sam, kao riječ za sebe, Laprdus čita na odabrani način kao i slovkano slovo: glasom (*bə*) kad su uključeni glasovi slova, nazivom (*be*) kad nisu. Isto vrijedi za takvo slovo u običnom tekstu (*Plan B*, *tipka F 5*). Prijedlozi *s* i *k* (na slovenskom i *v, z, h*, na poljskom *w, z*) ispred riječi ostaju prijedlozi, kratice (*USB*, *s.a.r.s.*) i slova u složenicama (*S-klasa*) čitaju se nazivima, a strana slova *q, x, y* uvijek nazivima, kao i svako slovo na poljskom; *w* je *duplo v* ili *duplo ve*, kao pri slovkanju.

**Rječnik slovkanja i glasovi slova.** Vaši unosi u rječniku slovkanja (odjeljak [5.4](#54-rječnik-slovkanja-spellingjson)) vrijede u oba načina, s jednom iznimkom: kad se slova slovkaju glasovima, unos koji je samo naziv slova (*be*, *jot*, *lje*) također je naziv i ustupa mjesto glasu, dok se unos koji kaže nešto drugo (na primjer *B* → *bum*) izgovara kako ste ga napisali. Tako stari unosi kojima ste ispravljali nazive ne isključuju glasove.

### 4.8 Laprdus Konfigurator (Windows)

Na Windows sustavu, dodatne postavke možete podesiti putem Laprdus Konfiguratora:

1. Otvorite Windows Start izbornik, a zatim pronađite Laprdus konfigurator u programskoj mapi Laprdus i otvorite ga tipkom Enter.
2. Ili ako vam je Laprdus instaliran kao NVDA dodatak, otvorite NVDA izbornik > Laprdus podizbornik > Laprdus Konfigurator

Na zaslonu za prijavu u Windows i na ostalim sigurnim zaslonima u NVDA izborniku nema Laprdus podizbornika, kako se s njih ne bi mogao pokrenuti nijedan program.

Konfigurator je na hrvatskom, srpskom, slovenskom, poljskom i engleskom jeziku. Prati jezik prikaza Windowsa, a kad ga otvorite iz NVDA izbornika, prati jezik NVDA-a. Bosanski jezik prikaza daje hrvatski tekst, a svaki drugi jezik engleski. Instalacijski program također nudi tih pet jezika, a NVDA dodatak i ovaj priručnik, također na engleskom, hrvatskom, srpskom, slovenskom i poljskom, prate jezik NVDA-a.

Konfigurator omogućuje podešavanje:

- Brzine, visine i glasnoće govora (brzinu i visinu NVDA klizači ubrzavaju, usporavaju, podižu i spuštaju, osim kad je uključeno prisilno korištenje Laprdusovih vrijednosti; vidi [4.1](#41-brzina-govora))
- Intonacije i ubrzanja, za sve glasove: intonacija od 0% (monotono) preko 50% (zadano, prirodni pokreti) do 100% (dvostruko veći pokreti), u SAPI5 programima (u NVDA-u je određuje NVDA-ov klizač Infleksija); ubrzanje množi brzinu govora u SAPI5 programima (od 0,5x na 0 % do 3,0x na 100 %, zadano 50 %, bez ubrzanja), a u NVDA-u se ne koristi jer veće brzine daje NVDA-ovo pojačanje brzine. Klizači brzine i visine idu od 0,25x na 0 % do 4,0x na 100 %, a normalna brzina i visina, 1,0x, na 50 % (vidi [4.1](#41-brzina-govora)).
- Kvalitete glasa: veličine glave, daha, hrapavosti i svjetline te niskih, srednjih i visokih tonova, gumbom „Kvaliteta glasa...” ispod pojačanja glasnoće (vidi [4.9](#49-kvaliteta-glasa))
- Načina čitanja brojeva
- Trajanja pauza, i one između riječi, te brzine slovkanja
- Slovkanja slova glasovima umjesto nazivima
- Glasovnih oznaka s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake))
- Prilagodbu korisničkih rječnika

Svi klizači Konfiguratora osim pauza pokazuju postotak, a čitač ekrana izgovara isti taj postotak (vidi [4.1](#41-brzina-govora)); pauze pokazuju milisekunde. Strelice pomiču klizač za 1 % (pauze za 10 ms, onu između riječi za 5 ms), a tipke Page Up i Page Down za 10 % (pauze za 200 ms, onu između riječi za 50 ms).

Postavke se spremaju u korisničkoj mapi `%APPDATA%\Laprdus`. Programi koji koriste SAPI5 koriste ih sve. NVDA dodatak iz njih uzima brzinu, visinu i glasnoću s prekidačima za njihovo prisilno korištenje, čitanje emodžija i korisničke rječnike; kvaliteta glasa, niski, srednji i visoki tonovi, pojačanje glasnoće, čitanje brojeva, pauze, brzina slovkanja, slovkanje glasovima i glasovne oznake NVDA-ove su vlastite postavke glasa (vidi [3.3](#33-nvda-postavke)).

### 4.9 Kvaliteta glasa

Četiri postavke kvalitete glasa slijede model glasovnih parametara klasičnih formantnih sintetizatora: veličina glave, dah, hrapavost i svjetlina. U NVDA-u to su NVDA-ove vlastite postavke glasa: klizači Veličina glave, Dah, Hrapavost i Svjetlina u NVDA-ovim postavkama glasa, iza glasnoće, i u prstenu postavki sintetizatora (Control + NVDA tipka + strelice), svaki od 0 do 100, a 50 je glas kakav jest; NVDA ih pamti kao i ostale svoje postavke. Laprdus Konfigurator ima ista četiri iza gumba „Kvaliteta glasa...”, ali te vrijednosti vrijede samo za SAPI5 (u datoteci `settings.json` zapisane su kao `speech.head_size`, `speech.breathiness`, `speech.roughness` i `speech.brightness`), kao i njegove postavke infleksije. Iza njih, jednako u NVDA-ovim postavkama glasa, u prstenu i u dijalogu Konfiguratora, dolaze još tri postavke: Niski tonovi, Srednji tonovi i Visoki tonovi (`speech.bass`, `speech.mid` i `speech.treble`), također od 0 do 100, a 50 je zvuk kakav jest.

- **Veličina glave** – duljina govornog trakta: 0 je 40 % dulji (svaki formant ×0,7, glas diva), 100 je 30 % kraći (×1,4, dječji glas). Djeluje na sve glasove.
- **Dah** – dah u glasu: 0 je napet, tvrd glas bez daha, 50 glas kakav jest; iznad 50 u glasu je sve više daha, a 100 je šapat, samo dah bez zvučnosti. Djeluje na formantne glasove (Zvonko, Stojan, Mirsad i pjevajući glasovi).
- **Hrapavost** – nepravilnosti visine i glasnoće od titraja do titraja (jitter i shimmer): 0 ih nema, a ni visina ne koleba (potpuno miran glas), 50 je glas kakav jest; iznad 50 svaki drugi titraj glasa dolazi ranije i slabiji je, promuklost koja raste do 100. Djeluje na formantne glasove.
- **Svjetlina** – boja tona: 0 je tamno i prigušeno, 100 oštro i svijetlo. Djeluje na sve glasove kroz nagib cijelog zvuka oko 1,5 kHz (na formantne i kroz izvor glasa), pa niže vrijednosti ublažavaju i glasove poput s i š.
- **Niski tonovi** – niske frekvencije, ispod 200 Hz: 0 ih stišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk točno onakvim kakav jest. Djeluju na sve glasove.
- **Srednji tonovi** – srednje frekvencije, oko 1 kHz (od 500 Hz do 2 kHz): 0 ih stišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk točno onakvim kakav jest. Djeluju na sve glasove.
- **Visoki tonovi** – visoke frekvencije, iznad 4 kHz: 0 ih stišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk točno onakvim kakav jest. Djeluju na sve glasove.

Ono što niski, srednji i visoki tonovi pojačaju ograničivač drži ispod pune glasnoće, pa se ništa ne odrezuje. Zato se na punoj glasnoći pojačani tonovi čuju slabije nego na nižoj glasnoći, najviše srednji, u kojima je najglasniji dio govora: Zvonkovi srednji tonovi na 100 na punoj glasnoći glasniji su za oko 4 dB, a na glasnoći od 25 % za 9 do 12 dB. Josipovi s i š već u snimkama dosežu punu glasnoću, pa ih visoki tonovi pojačavaju manje od ostalih njegovih glasova.

### 4.10 Glasovne oznake

Glasovna oznaka je kratka naredba u samom tekstu: obrnuti apostrof (znak `` ` ``) i odmah iza njega kôd. Njome se dio teksta može izgovoriti drugom brzinom, visinom ili drugim glasom. Oznake su isključene dok ih ne uključite, i tada se čitaju kao svaki drugi tekst.

Uključuje ih postavka „Glasovne oznake s obrnutim apostrofom”: u NVDA-ovim i Lindinim postavkama glasa, u Laprdus Konfiguratoru (skupina Opcije), na Androidu u odjeljku Čitanje, a na Appleovim uređajima u odjeljku Napredno. U naredbenom programu to je opcija `--voice-tags`. Postavka iz Konfiguratora vrijedi za programe koji koriste SAPI5, pa i za NVDA kad govori SAPI5 glasom Laprdusa.

U ostalim programima na Linuxu uključuje ih `"voice_tags": true` u odjeljku `speech` datoteke `settings.json`. Za Speech Dispatcher to nije dovoljno: uz svoje uobičajene postavke on obrnuti apostrof ukloni iz teksta ili ga pročita imenom prije nego što tekst dođe do Laprdusa. Da bi oznake stigle, u datoteku `speechd.conf` (u mapi `/etc/speech-dispatcher` ili `~/.config/speech-dispatcher`) dodajte redak `SymbolsPreproc "none"` i ponovno pokrenite Speech Dispatcher. On tada više ne imenuje interpunkciju i simbole, pa to učinite samo ako vam oznake trebaju.

**Prije čitanja tablice isključite oznake.** Ako tablicu slušate Laprdusom dok su uključene, Laprdus će ih izvršiti umjesto da ih pročita.

| Oznaka | Značenje |
|---|---|
| `` `vs0 `` – `` `vs100 `` | Brzina: 50 je normalna, 0 najmanja, 100 najveća |
| `` `vb0 `` – `` `vb100 `` | Visina: 50 je normalna, 0 najniža, 100 najviša |
| `` `vf0 `` – `` `vf100 `` | Infleksija: 0 je monotono, 50 prirodna melodija |
| `` `vh0 `` – `` `vh100 `` | Veličina glave (vidi [4.9](#49-kvaliteta-glasa)); 50 je glas kakav jest |
| `` `vr0 `` – `` `vr100 `` | Hrapavost (vidi [4.9](#49-kvaliteta-glasa)); 50 je glas kakav jest |
| `` `vy0 `` – `` `vy100 `` | Dah (vidi [4.9](#49-kvaliteta-glasa)); 50 je glas kakav jest |
| `` `vv0 `` – `` `vv100 `` | Glasnoća kao dio one koju ste podesili: 100 je vaša glasnoća, 50 njezina polovica |
| `` `v0 `` – `` `v8 `` | Glas: 1 Zvonko, 2 Stojan, 3 Detence, 4 Mirsad, 5 Josip, 7 Baba, 8 Đedo; 0 i 6 su glas koji ste odabrali. Oznaka glasa poništava i brzinu, visinu, infleksiju, glasnoću i kvalitetu glasa koje su postavile oznake prije nje |
| `` `p500 `` | Pauza u milisekundama (ovdje 500), najviše 10000 |
| `` `ts0 ``, `` `ts1 ``, `` `ts2 `` | Slovkanje: 0 ga isključuje, 1 slovka slova i znamenke, 2 slovka svaki znak |
| `` `lhr ``, `` `lsr ``, `` `lbs ``, `` `lsl `` | Jezik: hrvatski, srpski, bosanski, slovenski |
| `` `00 ``, `` `0 ``, `` `1 ``, `` `2 ``, `` `3 ``, `` `4 `` | Naglašenost sljedeće riječi: 00 oslabljena, 0 bez isticanja, 1 obična, od 2 do 4 sve jača |

Primjer:

```
`vs70 Ovo je brže. `vs50 `vb70 Ovo je više. `v5 Ovo govori Josip. `p500 Ovo dolazi nakon pola sekunde.
```

- Oznaka se piše malim slovima. Stoji na početku teksta, iza razmaka, iza otvorene zagrade ili navodnika ili odmah iza druge oznake, a iza nje dolazi razmak ili interpunkcija. Obrnuti apostrof koji ne počinje takvu oznaku, primjerice u programskom kodu, ostaje dio teksta.
- Broj veći od 100 kod klizača vrijedi kao 100.
- Oznaka vrijedi do kraja teksta koji je Laprdus dobio odjednom, a sljedeći počinje vašim postavkama. Zato nijedna web-stranica ne može trajno promijeniti vaš glas. Kad NVDA čita cijeli dokument, šalje ga redak po redak, pa oznaka vrijedi samo do kraja retka.
- Pri slovkanju se oznake čitaju znak po znak.

### 4.11 SSML

SSML je norma organizacije W3C kojom programi u tekstu označavaju kako ga treba izgovoriti. Laprdus ga podržava uvijek, bez ikakve postavke. Kao SSML tumači samo tekst koji je u cijelosti takav dokument, od `<speak>` do `</speak>`. Tekst koji SSML samo spominje, primjerice članak ili izvorni kôd, čita se kao svaki drugi. NVDA dodatak SSML nikad ne traži u tekstu koji čitate, jer mu NVDA promjene glasa šalje na drugi način.

| Element | Što radi |
|---|---|
| `<prosody>` | Brzina (`rate`), visina (`pitch`), raspon melodije (`range`) i glasnoća (`volume`) |
| `<break>` | Pauza, zadana trajanjem (`time`) ili jačinom (`strength`), najviše 10 sekundi |
| `<p>`, `<s>` | Odlomak i rečenica: kratka pauza između njih |
| `<voice>` | Glas, prema imenu (`name`), jeziku, spolu ili dobi |
| `<lang>` | Jezik: svaki koji Laprdus govori (hrvatski, srpski, bosanski, slovenski, poljski, španjolski i engleski); uz svaki drugi ostaje dotadašnji |
| `<say-as>` | Slovkanje (`characters`), znamenka po znamenka (`digits`) ili datum (`date`) |
| `<emphasis>` | Naglašenost riječi |
| `<sub>` | Umjesto teksta izgovara se zamjena (`alias`) |

Primjer:

```
<speak>Ovo je <emphasis>važno</emphasis>. <break time="500ms"/> <prosody rate="slow">Ovo je sporije.</prosody></speak>
```

Od ostalih se elemenata izgovara njihov tekst. Brzina, visina, glasnoća i jezik iz SSML-a ne vrijede dok je uključeno prisilno korištenje Laprdusovih vrijednosti. Naredbenom programu možete opcijom `--plain` reći da SSML dokument pročita onako kako je napisan.

---

## 5. Rječnici

Rječnici omogućuju prilagodbu načina na koji Laprdus izgovara određene riječi, kratice, simbole i emodžije. Pomoću rječnika možete ispraviti izgovor stranih riječi, dodati izgovor za kratice ili prilagoditi čitanje posebnih znakova.

### 5.1 Vrste rječnika

Laprdus koristi tri vrste rječnika, od kojih svaki ima posebnu namjenu, i uz njih naglasni rječnik:

| Vrsta rječnika | Datoteka | Namjena |
|----------------|----------|---------|
| **Glavni rječnik** | `user.json` | Zamjena riječi i fraza prilagođenim izgovorom |
| **Rječnik slovkanja** | `spelling.json` | Izgovor pojedinačnih znakova (slova, brojeva, simbola) |
| **Rječnik emodžija** | `emoji.json` | Pretvaranje emodžija u tekstualni opis |
| **Naglasni rječnik** | `accents.json` | Naglasak, dužina i ton riječi (vidi [5.11](#511-naglasni-rječnik-accentsjson)) |

**Rječnici za jedan jezik.** Svaki od ovih rječnika može imati i datoteku samo za jedan jezik, s oznakom jezika u imenu: `user_hr.json`, `user_sr.json`, `user_bs.json`, `user_sl.json` i `user_pl.json`, a jednako tako `spelling_sl.json`, `emoji_sr.json` ili `accents_bs.json`. Engleski ima jedan skup za sva tri izgovora: `user_en.json`, `emoji_en.json`, `accents_en.json` i tako dalje. Datoteka bez oznake vrijedi za sve jezike. Dok Laprdus govori nekim jezikom, prvo dolaze unosi iz datoteke tog jezika, zatim oni iz datoteke za sve jezike, a vaši unosi uvijek dolaze prije ugrađenih, pa vaš unos za neku riječ ima prednost pred Laprdusovim vlastitim izgovorom te riječi. U Laprdus Konfiguratoru datoteku birate popisom Jezik pokraj vrste rječnika (vidi [5.6](#56-uređivanje-rječnika-na-windowsu-laprdus-konfigurator)); Android aplikacija i aplikacija za iPhone, iPad i Mac nude isti izbor u svojim uređivačima rječnika.

### 5.2 Lokacije datoteka rječnika

Lokacija datoteka rječnika ovisi o platformi koju koristite:

#### Windows (SAPI5 i NVDA)

Sve datoteke rječnika nalaze se u korisničkom direktoriju Laprdusa:

```
%APPDATA%\Laprdus\
```

Puna putanja je obično: `C:\Users\VašeKorisničkoIme\AppData\Roaming\Laprdus\`

**Kako otvoriti ovaj direktorij:**

1. Pritisnite tipke Windows+R za otvaranje dijaloga "Pokreni"
2. Upišite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

Datoteke u ovom direktoriju:

| Datoteka | Opis |
|----------|------|
| `settings.json` | Glavne postavke Laprdusa |
| `user.json` | Vaš korisnički rječnik izgovora |
| `spelling.json` | Rječnik slovkanja (izgovor znakova) |
| `emoji.json` | Rječnik emodžija |
| `accents.json` | Naglasni rječnik |
| `user_sl.json`, `accents_hr.json` ... | Isti rječnici za samo jedan jezik (vidi [5.1](#51-vrste-rječnika)) |

**Napomena:** Ove datoteke se stvaraju automatski kada prvi put dodate unos putem Laprdus Konfiguratora. Također ih možete stvoriti ručno.

#### Linux

Datoteke rječnika nalaze se u:

```
~/.config/Laprdus/
```

Koristite iste nazive datoteka kao na Windowsu (`user.json`, `spelling.json`, `emoji.json`, `accents.json` i one za jedan jezik).

#### Android

Na Androidu, rječnici se uređuju isključivo putem sučelja Laprdus aplikacije. Datoteke se pohranjuju u internoj memoriji aplikacije i nisu izravno dostupne korisniku.

### 5.3 Glavni rječnik (user.json)

Glavni rječnik služi za zamjenu riječi ili fraza prilagođenim izgovorom. Koristan je za:

- **Strane riječi i brandove** - npr. "Facebook" izgovarati kao "Fejzbuk"
- **Kratice** - npr. "TV" izgovarati kao "Te Ve"
- **Tehnički pojmovi** - npr. "ChatGPT" izgovarati kao "ČetDžipiti"
- **Imena s neuobičajenim izgovorom** - npr. "Sean" izgovarati kao "Šon"

#### Format datoteke

Datoteka `user.json` koristi JSON format. Evo primjera:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "Facebook",
            "phoneme": "Fejzbuk",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Društvena mreža"
        },
        {
            "grapheme": "TV",
            "phoneme": "Te Ve",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Kratica za televiziju"
        },
        {
            "grapheme": "ChatGPT",
            "phoneme": "ČetDžipiti",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "AI chatbot"
        }
    ]
}
```

#### Opis polja

| Polje | Obavezno | Opis | Zadana vrijednost |
|-------|----------|------|-------------------|
| `grapheme` | Da | Izvorni tekst koji se zamjenjuje | - |
| `phoneme` | Da | Zamjenski izgovor | - |
| `caseSensitive` | Ne | Razlikuje li se velika i mala slova | `false` |
| `wholeWord` | Ne | Zamjenjuje samo cijelu riječ | `true` |
| `comment` | Ne | Komentar za referencu (ne utječe na izgovor) | - |

#### Objašnjenje opcija

**caseSensitive (razlikovanje velikih i malih slova):**

- `false` (zadano): "Facebook", "facebook", "FACEBOOK" će svi biti zamijenjeni
- `true`: Samo točno podudaranje će biti zamijenjeno

**wholeWord (samo cijela riječ):**

- `true` (zadano): Zamjenjuje samo kada je tekst cijela riječ
    - "TV" u "TV program" će biti zamijenjeno
    - "TV" u "Latvija" neće biti zamijenjeno (jer je dio veće riječi)
- `false`: Zamjenjuje i unutar drugih riječi
    - Korisno za sufikse i prefikse

### 5.4 Rječnik slovkanja (spelling.json)

Rječnik slovkanja definira kako se izgovaraju pojedinačni znakovi kada čitač ekrana slovka tekst (čitanje znak po znak). Koristan je za:

- **Brojeve** - npr. "5" izgovarati kao "pet"
- **Interpunkciju** - npr. "." izgovarati kao "točka"
- **Posebne znakove** - npr. "@" izgovarati kao "at"
- **Slova abecede** - ako želite da se neko slovo zove drukčije nego što ga Laprdus zove sam, npr. "W" kao "dvostruko ve"

Slova abecede Laprdus imenuje sam, na odabranom jeziku (vidi [4.7](#47-slovkanje)), pa ih ugrađeni rječnik ne sadrži; vaš unos za slovo ima prednost pred ugrađenim nazivom. Kad je uključeno slovkanje glasovima, unos koji je samo naziv slova zanemaruje se, a svaki drugi unos vrijedi.

#### Format datoteke

```json
{
    "version": "1.0",
    "entries": [
        { "character": "A", "pronunciation": "A" },
        { "character": "B", "pronunciation": "Be" },
        { "character": "Č", "pronunciation": "Če" },
        { "character": "1", "pronunciation": "jedan" },
        { "character": ".", "pronunciation": "točka" },
        { "character": "@", "pronunciation": "at" }
    ]
}
```

#### Ugrađeni izgovori znakova

Laprdus dolazi s ugrađenim rječnikom slovkanja brojeva, interpunkcije i simbola (nazivi su hrvatski). Slova se imenuju ovako:

**Slova abecede** (ugrađeno u Laprdus, ne u rječnik):

| Slovo | Hrvatski i bosanski | Srpski | Slovo | Hrvatski i bosanski | Srpski |
|-------|---------------------|--------|-------|---------------------|--------|
| A | a | a | N | en | en |
| B | be | be | NJ, Њ | enj | nje |
| C | ce | ce | O | o | o |
| Č | če | če | P | pe | pe |
| Ć | će | će | R | er | er |
| D | de | de | S | es | es |
| DŽ, Џ | dže | dže | Š | eš | ša |
| Đ | đe | đe | T | te | te |
| E | e | e | U | u | u |
| F | ef | ef | V | ve | ve |
| G | ge | ge | Z | ze | ze |
| H | ha | ha | Ž | že | že |
| I | i | i | Q | ku | ku |
| J | je | je | W | duplo ve | duplo ve |
| K | ka | ka | X | iks | iks |
| L | el | el | Y | ipsilon | ipsilon |
| LJ, Љ | elj | lje | | | |

Ćirilična slova imenuju se kao njihovi latinični parnjaci, a velika i mala slova jednako.

**Brojevi:**

| Znak | Izgovor |
|------|---------|
| 0 | nula |
| 1 | jedan |
| 2 | dva |
| 3 | tri |
| 4 | četiri |
| 5 | pet |
| 6 | šest |
| 7 | sedam |
| 8 | osam |
| 9 | devet |

**Uobičajena interpunkcija:**

| Znak | Izgovor |
|------|---------|
| . | točka |
| , | zarez |
| ! | uskličnik |
| ? | upitnik |
| : | dvotočka |
| ; | točka zarez |
| - | crtica |
| _ | donja crtica |
| ( | otvorena zagrada |
| ) | zatvorena zagrada |
| " | navodnik |
| ' | apostrof |

**Posebni znakovi:**

| Znak | Izgovor |
|------|---------|
| @ | at |
| # | ljestve |
| $ | dolar |
| % | posto |
| & | i |
| * | zvjezdica |
| + | plus |
| = | jednako |
| / | kosa crta |
| \ | obrnuta kosa crta |

### 5.5 Rječnik emodžija (emoji.json)

Rječnik emodžija pretvara emoji simbole u govorni tekst.

#### Uključivanje čitanja emodžija

**Windows (Laprdus Konfigurator):**

1. Otvorite Laprdus Konfigurator (Start > Laprdus > Laprdus Konfigurator)
2. Tipkom Tab pronađite opciju "Izgovori emoji znakove"
3. Označite potvrdni okvir
4. Tipkom Tab odaberite "U redu" i pritisnite Enter

**NVDA:**

1. Otvorite NVDA izbornik (NVDA tipka + N) > Laprdus podizbornik > Laprdus Konfigurator
2. Tipkom Tab pronađite opciju "Izgovori emoji znakove"
3. Označite potvrdni okvir
4. Tipkom Tab odaberite "U redu" i pritisnite Enter

**Linux (Linda, Speech Dispatcher):**

1. Otvorite datoteku `~/.config/Laprdus/settings.json` u uređivaču teksta. Ako je nema, stvorite je s ovim sadržajem:

        {
            "speech": {
                "emoji": true
            }
        }

2. Ako datoteka postoji, u njezinu odjeljku `speech` postavite `"emoji"` na `true` i spremite je
3. Ako koristite Speech Dispatcher, ponovno ga pokrenite; Linda promjenu koristi od sljedećeg teksta koji izgovori

**Android:**

1. Otvorite Laprdus aplikaciju
2. Dodirnite "Laprdus postavke"
3. Pronađite prekidač "Omogući čitanje emojija" i uključite ga

#### Format datoteke

```json
{
    "version": "1.0",
    "entries": [
        { "emoji": "😀", "text": "nasmijano lice" },
        { "emoji": "👍", "text": "palac gore" },
        { "emoji": "❤️", "text": "crveno srce" },
        { "emoji": "🎉", "text": "konfeti" }
    ]
}
```

#### Ugrađeni emodžiji

Laprdus dolazi s opsežnim ugrađenim rječnikom emodžija koji sadrži preko 1100 emodžija s hrvatskim opisima. Evo nekoliko primjera:

| Emodži | Opis |
|--------|------|
| 😀 | nasmijano lice |
| 😂 | lice sa suzama radosnicama |
| 😍 | nasmiješeno lice s očima u obliku srca |
| 🤔 | zamišljeno lice |
| 👍 | palac gore |
| 👎 | palac dolje |
| ❤️ | crveno srce |
| 🔥 | vatra |
| ⭐ | zvijezda |
| ✅ | kvačica |

### 5.6 Uređivanje rječnika na Windowsu (Laprdus Konfigurator)

Laprdus Konfigurator pruža grafičko sučelje za jednostavno upravljanje rječnicima. Ovo je **preporučena metoda** za korisnike koji preferiraju grafičko sučelje.

**Kako otvoriti Konfigurator:**

- **Iz Start izbornika:** Start > Laprdus > Laprdus Konfigurator
- **Iz NVDA izbornika:** NVDA tipka + N > Laprdus podizbornik > Laprdus Konfigurator

**Uređivanje rječnika:**

1. U Laprdus Konfiguratoru tipkom Tab ili Shift+Tab pronađite gumb **"Rječnici..."** i pritisnite Enter
2. Otvorit će se prozor Upravljanje rječnicima
3. Na vrhu prozora nalazi se padajući izbornik za odabir vrste rječnika koji želite prilagoditi:
    - **Glavni rječnik** - za zamjenu riječi i fraza
    - **Rječnik slovkanja** - za izgovor pojedinačnih znakova
    - **Rječnik emodžija** - za pretvaranje emodžija u tekst
    - **Naglasni rječnik** - za naglasak, dužinu i ton riječi, za sve njezine oblike odjednom (zapis u [5.11](#511-naglasni-rječnik-accentsjson))
4. Odaberite željenu vrstu rječnika strelicom dolje
5. Pokraj njega popis **Jezik** bira datoteku: *Svi jezici* uređuje rječnik za sve jezike, a Hrvatski, Srpski, Bosanski, Slovenski, Poljski, Španjolski ili Engleski rječnik samo tog jezika, engleski jedan za sva tri izgovora (vidi [5.1](#51-vrste-rječnika)). Kad promijenite vrstu ili jezik, Konfigurator najprije sprema rječnik koji ste uređivali

**Dodavanje novog unosa:**

1. Kliknite gumb **"Dodaj..."**
2. Otvorit će se dijalog za unos:
    - **Originalan (izvorni) niz:** Upišite tekst koji želite zamijeniti
    - **Zamjenski niz:** Upišite kako želite da se tekst izgovara
    - **Razlikuj velika/mala slova:** Označite ako je bitno točno podudaranje
    - **Samo cijela riječ:** Označite ako ne želite zamjenu unutar drugih riječi
    - **Komentar:** Opcionalni opis unosa
3. Pritisnite Enter ili tipkom Tab pronađite gumb **"U redu"** pa zatim potvrdite tipkom Enter za spremanje unosa

**Uređivanje postojećeg unosa:**

1. Odaberite unos u popisu krećući se strelicama dolje ili gore
2. Tipkom Tab locirajte gumb **"Uredi..."**, a za korisnike miša moguć je i dvoklik na unos
3. Izmijenite željene vrijednosti
4. Pritisnite Enter, ili tipkom Tab pronađite gumb **"U redu"** i pritisnite Enter

**Brisanje unosa:**

1. Odaberite unos u popisu strelicama gore ili dolje
2. Tipkom Tab locirajte gumb **"Izbriši"** i pritisnite Enter

**Dupliciranje unosa:**

1. Odaberite unos koji želite duplicirati
2. Tipkom Tab locirajte gumb **"Dupliciraj"** i pritisnite Enter
3. Novi unos s kopiranim vrijednostima bit će dodan u popis
4. Uredite duplicirani unos prema potrebi

**Unos u naglasni rječnik:**

Kad je odabran naglasni rječnik, dijalog za unos ima druga polja:

- **Unos:** riječ, osnova, popis oblika ili glagol s naglasnim znakovima, u zapisu iz [5.11](#511-naglasni-rječnik-accentsjson), npr. `kontr'o:l*` ili `ur'e:d=i<p`
- **Vrsta unosa:** *Riječ* (riječ, osnova sa `*` ili oblici s `|`) ili *Glagol* (cijela osnova sa znakom `=` i vrstom, ili korijen s dugim *ije*)
- **Jezik:** *Svi jezici*, ili hrvatski, srpski, bosanski, slovenski, poljski, španjolski odnosno engleski ako unos vrijedi samo za jedan jezik; u naglasnom rječniku jednog jezika polje pokazuje taj jezik i ne može se promijeniti
- **Komentar:** opcionalna bilješka, npr. oblici koje unos pokriva

Ispod polja stoji kratki podsjetnik na znakove. Unos se provjerava istim pravilima kojima ga Laprdus čita: unos bez naglasnog znaka, s dva naglaska ili s nepoznatom vrstom glagola Konfigurator odbija i kaže što je krivo, pa u datoteku ne može dospjeti unos koji bi se pri učitavanju preskočio. Dupliciranje ne mijenja tekst unosa.

### 5.7 Uređivanje rječnika na Androidu

Android aplikacija pruža ugrađeno sučelje za upravljanje rječnicima.

**Korak 1: Otvorite rječnike**

1. Otvorite Laprdus aplikaciju iz ladice aplikacija
2. Dodirnite gumb **"Laprdus postavke"**
3. Dodirnite gumb **"Upravljanje rječnicima"**

**Korak 2: Odaberite vrstu rječnika**

Na vrhu zaslona nalazi se padajući izbornik za odabir vrste rječnika:

- **Glavni rječnik** - za zamjenu riječi i fraza
- **Rječnik slovkanja** - za izgovor znakova
- **Rječnik emodžija** - za pretvaranje emodžija
- **Naglasni rječnik** - za naglasak riječi (zapis u [5.11](#511-naglasni-rječnik-accentsjson))

Dodirnite padajući izbornik i odaberite željenu vrstu.

**Korak 3: Dodavanje novog unosa**

1. Dodirnite gumb **"+"** (plus) u donjem desnom kutu zaslona
2. Otvorit će se zaslon za unos:
    - **Izvorni tekst:** Upišite riječ ili frazu koju želite zamijeniti
    - **Zamjenski izgovor:** Upišite kako želite da se izgovara
    - **Razlikuj velika i mala slova:** Uključite ako je bitno točno podudaranje
    - **Samo cijela riječ:** Uključite ako ne želite zamjenu unutar drugih riječi
    - **Komentar:** Opcionalni opis (npr. "Društvena mreža")
3. Dodirnite gumb **"Spremi"** na dnu zaslona

Za naglasni rječnik zaslon za unos ima polja **Unos** (riječ, osnova, oblici ili glagol s naglaskom, npr. `kontr'o:l*`), **Vrsta unosa** (riječ ili glagol), **Jezik** (svi jezici ili jedan od sedam) i **Komentar**, s podsjetnikom na znakove ispod njih. Unos koji nije ispravan aplikacija odbija i ispisuje razlog ispod polja.

**Korak 4: Uređivanje postojećeg unosa**

1. Pronađite unos u popisu
2. Dodirnite ga i odaberite **"Uredi"**
3. Izmijenite željene vrijednosti
4. Dodirnite **"Spremi"**

**Korak 5: Brisanje unosa**

1. Pronađite unos u popisu
2. Dodirnite ga i odaberite **"Izbriši"**
3. Potvrdite brisanje

U istom je izborniku i **"Dupliciraj"**, koji od unosa načini još jedan jednak.

**Napomena za TalkBack korisnike:**

- Koristite standardne TalkBack geste za navigaciju
- Dvostruki dodir za aktivaciju gumba
- Dvostruki dodir na unosu otvara izbornik s "Uredi", "Dupliciraj" i "Izbriši"

### 5.8 Ručno uređivanje JSON datoteka (napredno)

Ova metoda je namijenjena **naprednim korisnicima** koji žele izravno uređivati JSON datoteke rječnika. Za većinu korisnika preporučujemo korištenje Laprdus Konfiguratora (Windows) ili sučelja Android aplikacije.

**Prednosti ručnog uređivanja:**

- Brže masovno dodavanje/uređivanje velikog broja unosa
- Mogućnost dijeljenja rječnika s drugim korisnicima
- Stvaranje sigurnosnih kopija rječnika

**Korak 1: Otvorite direktorij s rječnicima**

**Windows:**

1. Pritisnite Windows+R
2. Upišite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

**Linux:**

1. Otvorite upravitelj datoteka
2. Otvorite skrivenu mapu `.config` u vašem osobnom direktoriju
3. Otvorite mapu `Laprdus`
    - Ili u terminalu: `cd ~/.config/Laprdus`

**Korak 2: Otvorite ili stvorite datoteku**

- Ako datoteka već postoji, otvorite je u tekstualnom editoru (Windows: Notepad, Linux: gedit, nano, vim)
- Ako datoteka ne postoji, stvorite novu tekstualnu datoteku s odgovarajućim imenom:
    - `user.json` za glavni rječnik
    - `spelling.json` za rječnik slovkanja
    - `emoji.json` za rječnik emodžija
    - `accents.json` za naglasni rječnik (zapis u [5.11](#511-naglasni-rječnik-accentsjson))
    - ista imena s oznakom jezika za rječnik jednog jezika, na primjer `user_sl.json` ili `accents_hr.json` (vidi [5.1](#51-vrste-rječnika))

**Korak 3: Uredite sadržaj**

Koristite JSON format opisan u prethodnim odjeljcima (5.3, 5.4, 5.5). Primjer za `user.json`:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "YouTube",
            "phoneme": "Jutjub",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Video platforma"
        },
        {
            "grapheme": "Google",
            "phoneme": "Gugl",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Tražilica"
        }
    ]
}
```

**VAŽNO - Pravila JSON sintakse:**

- Svi ključevi i tekstualne vrijednosti moraju biti unutar dvostrukih navodnika `"`
- Zarezi `,` između unosa, ALI NE nakon zadnjeg unosa
- Vitičaste zagrade `{}` za svaki unos
- Uglate zagrade `[]` za listu unosa

**Korak 4: Spremite datoteku**

- **Obavezno** spremite datoteku s **UTF-8 kodiranjem** (za podršku hrvatskih znakova)
- **Windows Notepad:** Datoteka > Spremi kao > Encoding: UTF-8
- **Linux:** Većina editora automatski koristi UTF-8

**Korak 5: Primijenite promjene**

- **Windows SAPI5:** Ništa ne trebate učiniti: Laprdus promijenjeni, novi ili obrisani rječnik primijeti prije sljedeće rečenice programa
- **NVDA:** Ništa ne trebate učiniti: dodatak promijenjeni, novi ili obrisani rječnik primijeti prije nego što NVDA ponovno progovori; ako promjenu ne čujete, prijeđite na drugi sintetizator pa se vratite na Laprdus
- **Linux:** Ponovno pokrenite aplikaciju ili Speech Dispatcher: `systemctl --user restart speech-dispatcher`

**Napomena:** Ako uredite rječnik dok je Android aplikacija pokrenuta, promjene neće biti vidljive sve dok ne osvježite popis ili ponovno ne otvorite aplikaciju.

### 5.9 Primjeri praktične uporabe

#### Primjer 1: Strane tvrtke i brandovi

Mnoge strane tvrtke i brandovi imaju izgovor koji se razlikuje od pisanog oblika:

```json
{
    "grapheme": "Microsoft",
    "phoneme": "Majkrosoft",
    "caseSensitive": false,
    "wholeWord": true
}
```

```json
{
    "grapheme": "Google",
    "phoneme": "Gugl",
    "caseSensitive": false,
    "wholeWord": true
}
```

```json
{
    "grapheme": "WhatsApp",
    "phoneme": "Watsap",
    "caseSensitive": false,
    "wholeWord": true
}
```

#### Primjer 2: Kratice

Kratice koje želite da se čitaju slovo po slovo:

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "caseSensitive": false,
    "wholeWord": true
}
```

```json
{
    "grapheme": "HR",
    "phoneme": "Ha Er",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Kratica za Hrvatsku"
}
```

```json
{
    "grapheme": "EU",
    "phoneme": "E U",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Europska unija"
}
```

#### Primjer 3: Tehnički pojmovi

```json
{
    "grapheme": "ChatGPT",
    "phoneme": "ČetDžipiti",
    "caseSensitive": false,
    "wholeWord": true
}
```

```json
{
    "grapheme": "WiFi",
    "phoneme": "Vajfaj",
    "caseSensitive": false,
    "wholeWord": true
}
```

```json
{
    "grapheme": "USB",
    "phoneme": "U Es Be",
    "caseSensitive": false,
    "wholeWord": true
}
```

#### Primjer 4: Imena s neuobičajenim izgovorom

```json
{
    "grapheme": "Sean",
    "phoneme": "Šon",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Irsko ime"
}
```

```json
{
    "grapheme": "Elon",
    "phoneme": "Ilon",
    "caseSensitive": false,
    "wholeWord": true
}
```

#### Primjer 5: Zamjena unutar riječi (wholeWord: false)

Za zamjenu sufiksa ili prefiksa, postavite `wholeWord` na `false`:

```json
{
    "grapheme": "tion",
    "phoneme": "šen",
    "caseSensitive": false,
    "wholeWord": false,
    "comment": "Engleski sufiks -tion"
}
```

S ovim unosom, riječi poput "information" će sadržavati izgovor "šen" umjesto "tion".

### 5.10 Rješavanje problema s rječnicima

#### Problem: Promjene u rječniku se ne primjenjuju

**Mogući uzroci i rješenja:**

1. **Primjena korisničkih rječnika je isključena**
    - Uključite opciju **"Primjena korisničkih rječnika"** u Laprdus konfiguratoru (Windows) ili u Laprdus postavkama (Android)

2. **Sintaksna greška u JSON datoteci**
    - Provjerite jesu li svi navodnici ispravno zatvoreni
    - Provjerite jesu li zarezi na pravim mjestima
    - Koristite online JSON validator za provjeru sintakse

3. **Datoteka nije spremljena s UTF-8 kodiranjem**
    - U Notepadu: Datoteka > Spremi kao > Encoding: UTF-8
    - U drugim editorima: provjerite postavke kodiranja

4. **Sintetizator nije ponovno pokrenut** (Linux; SAPI5 i NVDA promijenjeni rječnik čitaju sami)
    - Zatvorite i ponovno otvorite aplikaciju
    - Ili ponovno pokrenite Speech Dispatcher: `systemctl --user restart speech-dispatcher`

5. **Datoteka je na krivoj lokaciji**
    - Windows: `%APPDATA%\Laprdus\`
    - Linux: `~/.config/Laprdus/`

6. **Unos je u datoteci drugog jezika**
    - Unos u `user_sl.json` vrijedi samo dok Laprdus govori slovenski, a unos u `user_en.json` dok govori engleski u bilo kojem od tri izgovora; unosi za sve jezike idu u `user.json`
    - U Konfiguratoru provjerite popis Jezik pokraj vrste rječnika

#### Problem: Riječ se zamjenjuje na krivim mjestima

**Rješenje:** Uključite opciju **"Samo cijela riječ"** za problematični unos, ili ručno promijenite vrijednost za taj unos u konfiguracijskoj datoteci, `wholeWord: true`

Primjer problema: Unos za "TV" zamjenjuje i dio riječi "Latvija" jer sadrži "TV".

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "wholeWord": true
}
```

#### Problem: Zamjena ne radi za velika/mala slova

**Rješenje:** Provjerite opciju **"Osjetljivost na velika i mala slova"** za problematičan unos, ili provjerite upis u konfiguracijskoj datoteci za taj unos, `caseSensitive`

- Za zamjenu neovisno o veličini slova: `caseSensitive: false` odnosno Isključeno
- Za točno podudaranje: `caseSensitive: true` odnosno Uključeno

#### Problem: JSON sintaksna greška

Česte greške u JSON formatu:

**Zaboravljeni zarez:**

```json
// POGREŠNO:
{
    "grapheme": "test"
    "phoneme": "test"
}

// ISPRAVNO:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

**Zarez na kraju:**

```json
// POGREŠNO:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" },
    ]
}

// ISPRAVNO:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" }
    ]
}
```

**Nedostaju vitičaste zagrade:**

```json
// POGREŠNO:
"grapheme": "test",
"phoneme": "test"

// ISPRAVNO:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

#### Problem: Emodžiji se ne čitaju

**Rješenje:** Provjerite je li čitanje emodžija uključeno

1. Otvorite Laprdus Konfigurator ili Android postavke
2. Pronađite opciju "Izgovori emoji znakove" (na Androidu "Omogući čitanje emojija")
3. Uključite opciju
4. Spremite postavke

---

### 5.11 Naglasni rječnik (accents.json)

Formantni glasovi (Zvonko, Stojan, Mirsad i pjevački glasovi) sami određuju mjesto naglaska, dužinu i ton svake riječi: prvo iz naglasnih znakova u tekstu, zatim iz ugrađenog leksikona, pa po pravilima za nastavke i vrste riječi (posuđenice i izvedenice s dugim zadnjim slogom osnove, glagoli s prefiksom, glagoli na -ovati), a ako ništa ne pogodi, naglasak ide na prvi slog. Riječ koja tako ispadne krivo može se ispraviti u naglasnom rječniku, i to ne samo jedan njezin oblik: unos može pokriti cijelu osnovu, popis oblika ili cijeli glagol sa svim licima i vremenima. Snimljeni glasovi (Josip i izvedeni) naglasak određuju na isti način i koriste isti rječnik; rječnik vrijedi za odabrani jezik, kojim god glasom se govori.

Datoteka `accents.json` stoji uz ostale rječnike (`%APPDATA%\Laprdus` na Windowsu, `~/.config/Laprdus` na Linuxu) i učitava se zajedno s njima kad su korisnički rječnici uključeni. Učitava se jednom, pri pokretanju i pri promjeni datoteke; govor zbog nje nije ništa sporiji. Naglasni rječnik jednog jezika (`accents_sl.json`, `accents_hr.json` ...) sadrži unose tog jezika bez polja `language`; unos u njemu koji navodi drugi jezik preskače se. Za istu riječ ili glagol unos iz datoteke jezika ima prednost pred onim iz `accents.json`.

#### Zapis

Unosi se pišu u zapisu ugrađenog leksikona:

| Znak | Značenje |
|------|----------|
| `'` | ispred naglašenog samoglasnika (ili slogotvornog r); ton se bira sam |
| `^` | ispred naglašenog samoglasnika: silazni naglasak |
| `/` | ispred naglašenog samoglasnika: uzlazni naglasak |
| `:` | iza dugog samoglasnika |
| `*` | na kraju: osnova, koja vrijedi i za oblike s do tri slova više (kontróla, kontróle, kontrólom) |
| `\|` | `osnova\|nastavak\|nastavak`: po jedan točan oblik za svaki nastavak; prazan nastavak je sama osnova |

Primjer datoteke:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "kontr'o:l*", "comment": "kontróla, kontróle, kontrólom" },
        { "word": "sign'a:l|a|u|om|e|i|ima", "comment": "signála, signálu...; sìgnal ostaje kako jest" },
        { "word": "p^oruk*", "comment": "pȍruka: silazni naglasak na prvom slogu" },
        { "word": "dir'ektor*", "language": "sr", "comment": "samo na srpskom, kojim god glasom" },
        { "verb": "ur'e:d=i<p", "comment": "uréditi, urédim, urédio, uređen" },
        { "verb": "dijel:i", "comment": "podijeliti, raspodijeliti, podijelim, podijeljen" }
    ]
}
```

- `word`: riječ, osnova (`*`) ili popis oblika (`|`).
- `verb`: glagol. Piše se cijela osnova s naglaskom infinitiva, znak `=` i vrsta: `i` za glagole na -iti/-im, `a` na -ati/-am, `u` na -nuti/-nem, `t` na -ati s drugom osnovom u prezentu i `e` za tu osnovu (`pok'a:z=t` i `pok'a:ž=e`). Iza vrste mogu stajati oznake: `<` pomiče naglasak jedan slog unatrag u prezentu, `p` i u trpnom pridjevu (*ùključim, ùključen*), na hrvatskom, srpskom i bosanskom jednako, `n` kad je imperativ jednak obliku neke imenice (potvrdi, uredi), pa se čita kao glagol samo na početku rečenice. Glagol s dugim *ije* u korijenu piše se kao `korijen:vrsta` i vrijedi sa svakim prefiksom.
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` ili `en` ograničava unos na taj jezik (`en` je engleski u sva tri izgovora, `en_us`, `en_gb` i `en_au` samo jedan izgovor), kojim god glasom se govori; bez toga vrijedi za sve jezike osim španjolskog i engleskog (za slovenski i poljski kad se može pročitati u njihovu zapisu), koji koriste samo unose u kojima su navedeni (španjolski samo riječi, s jednim apostrofom ispred naglašenog samoglasnika: `v'ideo`). Slovenski unos piše se u zapisu slovenskih rječnika (`mésto`, `člôvek`, `p'əs`, `d'é:la*`): ostrivec za dugi naglašeni samoglasnik (é, ó uski), strešica za dugi široki ê, ô, krativec za kratki naglašeni, `ə` za polglasnik i `w` za l koji se izgovara kao u (bíw). Poljski unos uvijek je riječ (glagolskih unosa na poljskom nema) i piše se u svom zapisu: `'` ispred naglašenog samoglasnika (`matem'atyka`, `men'u`); `-` između dva slova koja su dva glasa ondje gdje bi ih pravila pročitala kao jedan (`mar-znąć`: r i z, a ne rz; `pod-ziemny`; `s-inus`: tvrdo s; `ne-utralny`: dva samoglasnika, a ne dvoglas); pisanje, znak jednakosti i izgovor kad se slova čitaju drukčije nego što su napisana (`jury=ż'iri`); `*` na kraju čini unos osnovom za svaku riječ koja počinje tim slovima (`mar-zn*`: marznąć, marzniesz). Engleski unosi opisani su niže.
- `comment`: bilješka za vas, Laprdus je ne čita.

Točan oblik ima prednost pred osnovom, dulja osnova pred kraćom, a vaš unos pred ugrađenim. Naglasni znakovi napisani u samom tekstu, ili u zamjeni glavnog rječnika (`telèfon`), imaju prednost pred svime.

Neispravan unos (bez naglasnog znaka, s dva naglaska, s nepoznatim slovom ili nepoznatom vrstom glagola) preskače se, a ostali vrijede. Na naredbenoj liniji `laprdus -w` ispisuje koliko je unosa prihvaćeno i što je bilo krivo s prvim odbijenim; NVDA dodatak to upisuje u svoj dnevnik. Rezultat možete odmah čuti:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**Engleski.** Engleski se ispravlja unosima za cijele riječi, u `accents_en.json` ili s poljem `language`; glagoli, osnove i popisi oblika za engleski ne postoje. Engleski unos je riječ, znak `=` i njezin izgovor, po jedan znak za svaki glas, s `'` ispred naglašenog samoglasnika i `%` ispred samoglasnika sa sporednim naglaskom. Samoglasnici se zovu po riječima leksičkih skupova J. C. Wellsa (*Accents of English*, 1982), pa jedan unos vrijedi za sva tri izgovora: Laprdus iz njega tvori samoglasnike svakog izgovora, a `r` napisan ondje gdje ga ima američki engleski u britanskom i australskom se ne izgovara kad iza njega nema samoglasnika. START se piše `Ar`, NORTH i FORCE `Or`, NURSE `3r`, završetak riječi *letter* `@r`. Unos bez `'` ili sa znakom kojeg zapis nema preskače se; unos možete poslušati s `laprdus -L en-US "tomato"`. Riječ čiji se izgovori razlikuju na način koji skupovi ne obuhvaćaju dobiva unos za jedan izgovor:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "tomato=t@m'Ato", "language": "en", "comment": "PALM, kao u britanskom i australskom engleskom" },
        { "word": "tomato=t@m'eto", "language": "en_us", "comment": "FACE u američkom engleskom" }
    ]
}
```

```text
I KIT      E DRESS    a TRAP     Q LOT      V STRUT    U FOOT     @ commA
i FLEECE   u GOOSE    A PALM     O THOUGHT  3 NURSE    y happY
e FACE     o GOAT     Y PRICE    W MOUTH    X CHOICE
B BATH     C CLOTH    7 NEAR     8 SQUARE   9 CURE
p b t d k g   c (tʃ)  J (dʒ)   f v T (θ) D (ð) s z S (ʃ) Z (ʒ) h
m n N (ŋ) l r j w
```

**Uređivanje:** naglasni rječnik uređuje se kao i ostali rječnici: u Laprdus Konfiguratoru na Windowsu (gumb **Rječnici...**, vrsta rječnika *Naglasni rječnik*, vidi [5.6](#56-uređivanje-rječnika-na-windowsu-laprdus-konfigurator)), u Android aplikaciji ([5.7](#57-uređivanje-rječnika-na-androidu)) i u aplikaciji za iPhone, iPad i Mac (kartica Rječnici, vrsta *Naglasni rječnik*). Svaki unos ima polja Unos, Vrsta unosa (riječ ili glagol), Jezik i Komentar, a uređivač ga provjerava istim pravilima kojima ga Laprdus čita, pa neispravan unos ne može biti spremljen. Datoteku možete i dalje uređivati ručno ([5.8](#58-ručno-uređivanje-json-datoteka-napredno)); aplikacije na Androidu i Appleu čitaju je iz istog direktorija kao ostale rječnike kad su korisnički rječnici uključeni.

## 6. Glasovi

### 6.1 Dostupni glasovi

Laprdus uključuje sedamnaest glasova - jedan osnovni, tri izvedena, tri formantna i deset pjevajućih. **Glas govori jezike u kojima ima ime.** Formantni glasovi Zvonko, Stojan i Mirsad govore svih sedam jezika, engleski u svakom od tri izgovora, i u svakom imaju svoje ime (stupac „Jezici i imena”), pjevajući glasovi govore sve osim španjolskog i engleskog pod istim imenima, a osnovni i izvedeni glasovi hrvatski, srpski i bosanski; kad se od glasa zatraži jezik koji ne govori (slovenski, poljski ili engleski tekst uz Josipa), taj tekst izgovara Zvonko. Glas određuje samo zvuk; jezik (hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski) određuje pravila izgovora, naglasni rječnik, brojevne riječi (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) i nazive slova pri slovkanju, a bira se odvojeno od glasa, na svakoj platformi na svoj način (vidi [6.3](#63-odabir-glasa)). *Izvorni jezik* u tablici jezik je kojim glas govori kad se ništa drugo ne zatraži. Španjolski je latinoamerički španjolski u prvoj inačici, koju izvorni govornici još nisu provjerili. **Zadani glas je Zvonko**, na svim platformama i za sve jezike. Oznaka glasa (u stupcu Oznaka) ista je u svakom jeziku i piše se bez dijakritičkih znakova namjerno, da se glasovi sigurno registriraju na svakoj platformi; oznake iz prijašnjih inačica (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) i dalje vrijede u spremljenim postavkama i skriptama. Glas Vlado iz prijašnjih inačica uklonjen je: gdje je bio odabran (`vlado`), govori Josip.

| Glas | Oznaka | Vrsta | Izvorni jezik | Jezici i imena | Opis |
|------|--------|-------|---------------|------|------|
| **Josip** | `josip` | Osnovni | Hrvatski | hrvatski, srpski, bosanski | Muški glas normalne visine. |
| **Detence** | `detence` | Izvedeni | Hrvatski | hrvatski, srpski, bosanski | Dječji glas. Izveden iz glasa Josip s povišenom visinom. |
| **Baba** | `baba` | Izvedeni | Hrvatski | hrvatski, srpski, bosanski | Stariji ženski glas. Izveden iz glasa Josip s blago povišenom visinom. |
| **Đedo** | `djedo` | Izvedeni | Srpski | hrvatski, srpski, bosanski | Stariji muški glas. Izveden iz glasa Josip sa sniženom visinom. |
| **Zvonko** | `zvonko` | Formantni | Hrvatski | hrvatski *Zvonko*, srpski *Milorad*, bosanski *Senad*, slovenski *Boštjan*, poljski *Janusz*, španjolski *Mateo*, engleski *Michael* | Muški glas. Govor nastaje pravilima, bez snimaka. Zadani glas. |
| **Stojan** | `stojan` | Formantni | Srpski | hrvatski *Krešimir*, srpski *Stojan*, bosanski *Enes*, slovenski *Matjaž*, poljski *Franciszek*, španjolski *Gabriel*, engleski *John* | Muški glas, dublji i tamniji. Govor nastaje pravilima, bez snimaka. |
| **Mirsad** | `mirsad` | Formantni | Bosanski | hrvatski *Ante*, srpski *Aleksandar*, bosanski *Mirsad*, slovenski *Jernej*, poljski *Piotr*, španjolski *Rafael*, engleski *Chris* | Muški glas, viši i melodičniji. Govor nastaje pravilima, bez snimaka. |
| **Orguljaš - Vila Velebita** | `orguljas` | Pjevajući | Hrvatski | svi osim španjolskog i engleskog, isto ime | Zvonko za orguljama: pjeva *Vilu Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Pjevajući | Hrvatski | svi osim španjolskog i engleskog, isto ime | Zvonko kao cijela klapa: pjeva *Vilu Velebita*. |
| **Lika Velebit** | `lika_velebit` | Pjevajući | Hrvatski | svi osim španjolskog i engleskog, isto ime | Zvonko pjeva svojim glasom, u svojoj visini: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Pjevajući | Srpski | svi osim španjolskog i engleskog, isto ime | Stojan kao truba: pjeva *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Pjevajući | Srpski | svi osim španjolskog i engleskog, isto ime | Stojan kao harmonika: pjeva *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Pjevajući | Srpski | svi osim španjolskog i engleskog, isto ime | Stojan pjeva svojim glasom: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Pjevajući | Bosanski | svi osim španjolskog i engleskog, isto ime | Mirsad pjeva sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Pjevajući | Bosanski | svi osim španjolskog i engleskog, isto ime | Mirsad kao saz: pjeva *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Pjevajući | Bosanski | svi osim španjolskog i engleskog, isto ime | Mirsad pjeva svojim glasom: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Pjevajući | Hrvatski | svi osim španjolskog i engleskog, isto ime | Zvonko svojim glasom pjeva bećarac: svaki deseterački dvostih sjeda na napjev. |

### 6.2 Osnovni i izvedeni glasovi

**Osnovni glas** (Josip) koristi fizičke snimke fonema - stvarne zvučne zapise govornika.

**Izvedeni glasovi** (Detence, Baba, Đedo) koriste iste zvučne zapise kao osnovni glas, ali s prilagođenom visinom glasa:

- **Detence** koristi Josipove foneme s visinom 1.5x (viši glas)
- **Baba** koristi Josipove foneme s visinom 1.2x (blago viši glas)
- **Đedo** koristi Josipove foneme s visinom 0.75x (niži glas)

Osnovni i izvedeni glasovi govore hrvatski, srpski i bosanski: Josip na srpskom kaže *hiljada* i slovka *lje*, Đedo na hrvatskom *tisuća* i *elj*. Nisu namijenjeni slovenskom, poljskom, španjolskom ni engleskom: kad je odabran jedan od njih, umjesto njih govori Zvonko (na slovenskom Boštjan, na poljskom Janusz, na španjolskom Mateo, na engleskom Michael).

**Formantni glasovi** (Zvonko, Stojan, Mirsad) ne koriste snimke. Govor se u cijelosti računa pravilima, kao kod klasičnih formantnih sintetizatora: iz teksta se određuju glasovi, naglasak i rečenična intonacija, a zatim se zvuk stvara formantnim sintetizatorom. Zato ovi glasovi:

- ne trebaju datoteke s glasovnim podacima
- ostaju čisti i razumljivi pri vrlo velikim brzinama, jer se brzina i visina ne dobivaju naknadnom obradom zvuka
- imaju rečeničnu intonaciju (izjava, pitanje, zarez, usklik)
- brojeve izgovaraju, kao i svi glasovi, prema odabranom jeziku (hrvatski: *tisuća*, *milijun*; srpski: *hiljada*, *milion*, *dvesta*; bosanski: *hiljada*, *milion*, *dvjesto*; slovenski: *tisoč*, *milijon*, *enaindvajset*; poljski: *tysiąc*, *milion*, *dwadzieścia jeden*; španjolski: *mil*, *millón*, *veintiuno*; engleski: *thousand*, *million*, a u britanskom i australskom *one hundred and five*)

Ako formantni glas neku riječ naglasi na pogrešnom slogu, naglasak možete zadati u rječniku izgovora uobičajenim naglasnim znakovima, na primjer `telèfon`, `gláva`, `kȕća` ili `grȃd`.

**Pjevajući glasovi** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit i Bećarac Zvonkovim glasom, Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska i Solunac Stojanovim, Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu i Sarajevo Bembaša Mirsadovim) su formantni glasovi koji tekst ne govore nego pjevaju, kao što su to činili pjevajući glasovi klasičnih sintetizatora i stolnih računala. Svaki slog dobiva jednu notu narodne pjesme (Zvonkovi glasovi pjevaju *Vilu Velebita*, Stojanovi *Kreće se lađa francuska*, Mirsadovi *Kad ja pođoh na Bembašu*), na onom od svojih pet jezika (hrvatski, srpski, bosanski, slovenski, poljski) koji je odabran; prva kitica pjesme točno sjeda na melodiju, a svaki drugi tekst pjeva se na istu melodiju, slog po slog, iz početka sa svakom novom rečenicom koju program pošalje. Brzina govora određuje tempo, visina transponira pjesmu, a intonacija određuje dubinu vibrata (0% ga isključuje). Umjesto grkljana svaki glas ima svoj "instrument": orgulje s odjekom crkve, klapu od nekoliko glasova s basom oktavu niže, trubu, dvije harmonikaške piskove ugođene za nekoliko centa različito, sevdalijski glas sa širokim vibratom i saz s tremolom. Lika Velebit, Solunac i Sarajevo Bembaša pjevaju običnim glasom Zvonka, Stojana i Mirsada, bez instrumenta i odjeka, a pjesma im je prenesena u visinu u kojoj inače govore.

### 6.3 Odabir glasa

#### Windows SAPI5

SAPI5 nudi svaki Laprdus glas jednom za svaki jezik kojim govori, ukupno 89 glasova, a svaki se zove Laprdus, pa ime glasa na tom jeziku i jezik: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Janusz - Polish (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian i tako dalje. SAPI5 glas bira i glas i jezik; Laprdus Konfigurator nema odabir glasa, a njegove postavke vrijede za sve njih. Zadani glas je Zvonko.

1. Otvorite Upravljačku ploču
2. Odaberite "Olakšani pristup" > "Prepoznavanje govora" > "Tekst u govor"
3. U padajućem izborniku "Odabir glasa" odaberite željeni glas i jezik, na primjer Laprdus Krešimir - Croatian ili Laprdus Boštjan - Slovenian
4. Kliknite "Primijeni"

#### NVDA

U NVDA-u se jezik i glas biraju odvojeno (vidi [3.3](#33-nvda-postavke)); popis glasova pokazuje glasove odabranog jezika, pod imenima koja u njemu imaju. Zadani glas je Zvonko.

**Metoda 1: Postavke govora**

1. Otvorite NVDA izbornik (NVDA tipka + N)
2. Odaberite Opcije > Postavke > Govor
3. U padajućem izborniku "Jezik" odaberite hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili jedan od tri engleska (English (United States), English (United Kingdom), English (Australia))
4. U padajućem izborniku "Glas" odaberite željeni glas (glasovi tog jezika: 17 na hrvatskom, srpskom i bosanskom, 13 na slovenskom i na poljskom, 3 na španjolskom, 3 na svakom engleskom)
5. Pritisnite "U redu" ili "Primijeni"

**Metoda 2: Brzi prsten postavki**

1. Pritisnite Control + NVDA tipka + strelica lijevo/desno dok ne dođete do postavke "Glas" ili "Jezik", pa strelicom gore/dolje promijenite vrijednost
2. Ili koristite Control + NVDA tipka + V za otvaranje dijaloga za odabir glasa

Ako je uključena NVDA opcija „Automatski mijenjaj jezik”, Laprdus među hrvatskim, srpskim, bosanskim, slovenskim, poljskim, španjolskim i tri engleska prelazi sam prema jeziku teksta, ne mijenjajući glas; ako glas ne govori taj jezik, taj tekst izgovara Zvonko.

#### Linux (Speech Dispatcher)

Speech Dispatcher svaki glas navodi za svaki jezik kojim govori, pod imenom koje u njemu ima (Stojan je pod hrvatskim naveden kao Krešimir), a glas se može odabrati bilo kojim od svojih imena. Jezik zahtjeva (`-l`) određuje jezik, a glas (`-y`) ostaje onaj koji ste odabrali; bez odabranog glasa govori Zvonko, na svakom jeziku. Engleski su tri jezika, `en-US`, `en-GB` i `en-AU`; sam `-l en` je engleski postavljen kao `english` pod `voice` u `settings.json`, inače izgovor regije sustava kad je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače američki. Simbolički glasovi isti su za sve jezike: MALE1 je Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; na slovenskom, poljskom, španjolskom i engleskom, kojima snimljeni glasovi ne govore, umjesto njih govori Zvonko.

```bash
# Lista dostupnih glasova
spd-say -o laprdus -L

# Korištenje određenog glasa (govori svoj izvorni jezik)
spd-say -o laprdus -y Josip "Tekst na hrvatskom"
spd-say -o laprdus -y Đedo "Tekst na srpskom"

# Glas na drugom jeziku kojim govori
spd-say -o laprdus -l sr -y Zvonko "Zvonko govori srpski"
spd-say -o laprdus -l hr -y Đedo "Đedo govori hrvatski"
spd-say -o laprdus -l bs "Zvonko govori bosanski"
spd-say -o laprdus -l sl "Zvonko govori slovensko"
spd-say -o laprdus -l pl "Zvonko mówi po polsku"
spd-say -o laprdus -l en-GB -y John "John speaks British English"
```

Za trajnu promjenu u Orca čitaču ekrana:

1. Otvorite Orca postavke (Insert+Razmaknica)
2. Na kartici "Voice" odaberite željeni glas iz padajućeg izbornika; jezik kojim govori određuje jezik koji Orca traži

#### Android

Laprdus sustavu nudi svaki glas pod svakim jezikom kojim govori (89 glasova sustava: Josip i glasovi izvedeni iz njega nisu ponuđeni pod slovenskim, poljskim, španjolskim i engleskim, a pjevajući pod španjolskim i engleskim). Jezik koji zatraži TalkBack ili druga aplikacija određuje jezik, a glas ostaje onaj odabran u aplikaciji (ako ne govori taj jezik, govori Zvonko); zadani je Zvonko.

1. Otvorite Laprdus aplikaciju
2. Dodirnite "Laprdus postavke"
3. U odjeljku "Glas" dodirnite **"Glas"** padajući izbornik
4. Odaberite željeni glas iz popisa (pokazuje glasove jezika kojim se govori, pod imenima koja u njemu imaju; odabir jezika koji glas ne govori mijenja glas u Zvonka)
5. U izborniku **"Jezik"** odaberite jezik za govor u samoj aplikaciji; uz uključeno "Prisilno koristi jezik" tim se jezikom govori i kad aplikacije zatraže drugi

Za promjenu zadanog glasa u sustavu:

1. Otvorite Postavke > Pristupačnost > Tekst u govor
2. Dodirnite ikonu zupčanika pored "Laprdus TTS"
3. Odaberite željeni glas

#### Apple (iPhone, iPad i Mac)

U Izgovorenom sadržaju (iOS: Postavke > Pristupačnost > Izgovoreni sadržaj > Glasovi; macOS: Postavke sustava > Pristupačnost > Izgovoreni sadržaj > Glas sustava > Upravljaj glasovima) i u VoiceOverovim postavkama glasa svaki je Laprdusov glas naveden pod svakim jezikom kojim govori, pod imenom koje u njemu ima; stavka koju odaberete bira i glas i jezik. U aplikaciji Laprdus izbornik "Jezik" bira jezik za govor u samoj aplikaciji, a izbornik "Glas" glas, među glasovima tog jezika. Zadani glas je Zvonko.

---

## 7. Rješavanje problema

### 7.1 Česti problemi

#### Nema zvuka

1. Provjerite je li Laprdus odabran kao aktivni sintetizator
2. Provjerite da glasnoća nije postavljena na 0
3. Provjerite sistemsku glasnoću računala
4. Ponovno pokrenite program koji koristite

#### Govor je prebrz ili prespor

Podesite brzinu govora:

- U NVDA: NVDA tipka + N > Opcije > Postavke > Govor > Brzina
- Na Androidu: Otvorite Laprdus aplikaciju i podesite klizač brzine u Laprdus postavkama
- U naredbenom programu: koristite opciju `-r`

#### NVDA ne pronalazi Laprdus

1. Provjerite je li dodatak ispravno instaliran (NVDA izbornik > Alati > Upravitelj dodataka)
2. Ponovno pokrenite NVDA
3. Provjerite da dodatak nije onemogućen

#### Speech Dispatcher ne radi na Linuxu

1. Provjerite je li Laprdus modul instaliran:

        spd-say -O

2. Provjerite konfiguraciju:

        grep laprdus /etc/speech-dispatcher/speechd.conf

3. Ponovno pokrenite Speech Dispatcher:

        systemctl --user restart speech-dispatcher

### 7.2 Dijagnostički zapisnici

#### NVDA dodatak

Za uključivanje dijagnostičkih zapisnika za NVDA dodatak:

1. Stvorite praznu datoteku `laprdus_debug` u privremenom direktoriju
    - Windows: `%TEMP%\laprdus_debug`
2. Ponovno pokrenite NVDA
3. Zapisnici će se spremati u `%TEMP%\laprdus_debug.log`

Zapisnik sadrži početak svakog teksta koji NVDA izgovori i svaki znak koji slovka, pa u njemu mogu biti osobni podaci: poruke, imena, adrese. Pročitajte ga prije nego što ga ikome pošaljete, uklonite ono što je privatno i pošaljite ga e-poštom umjesto da ga priložite javnoj prijavi. Kad završite, izbrišite datoteke `laprdus_debug` i `laprdus_debug.log` i ponovno pokrenite NVDA.

#### Linux

Koristite opciju `-w` za opširniji ispis:

```bash
laprdus -w "Test"
```

### 7.3 Kontakt i podrška

Za pomoć i podršku:

- **E-mail:** hrvojekatic@gmail.com
- **Web stranica:** https://hrvojekatic.com/laprdus
- **Izvorni kod:** https://github.com/hkatic/laprdus

Pri prijavi problema, molimo navedite:

- Verziju Laprdusa
- Operativni sustav
- Korišteni čitač ekrana (ako je primjenjivo)
- Opis problema
- Korake za reprodukciju problema

U javnu prijavu nemojte stavljati osobne podatke, ni svoje ni tuđe.

---

Zadnja izmjena: studeni 2026.

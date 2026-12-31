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
   - [3.5 Aplikacija za iPhone, iPad i Mac](#35-aplikacija-za-iphone-ipad-i-mac)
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
7. [Uklanjanje (deinstalacija)](#7-uklanjanje-deinstalacija)
   - [7.1 Windows SAPI5](#71-windows-sapi5-1)
   - [7.2 NVDA dodatak](#72-nvda-dodatak-1)
   - [7.3 Linux](#73-linux)
   - [7.4 Android](#74-android)
   - [7.5 Brisanje korisničkih postavki i rječnika](#75-brisanje-korisničkih-postavki-i-rječnika)
8. [Rješavanje problema](#8-rješavanje-problema)
   - [8.1 Česti problemi](#81-česti-problemi)
   - [8.2 Dijagnostički zapisnici](#82-dijagnostički-zapisnici)
   - [8.3 Kontakt i podrška](#83-kontakt-i-podrška)
   - [8.4 Podaci drugih autora](#84-podaci-drugih-autora)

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
- **Linux** - putem Speech Dispatcher sustava za Orca čitač ekrana, te kao naredbeni program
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
   - Laprdus Michael - English (United Kingdom)

   Ukupno ih je 89: Zvonko, Stojan i Mirsad na hrvatskom, srpskom, bosanskom, slovenskom, poljskom, španjolskom i na svakom od tri engleska, deset pjevajućih glasova na svima osim španjolskog i engleskog, a Josip, Detence, Baba i Đedo na hrvatskom, srpskom i bosanskom. Zvonko, Stojan i Mirsad u svakom jeziku imaju svoje ime, pa je Krešimir Stojan koji govori hrvatski, Boštjan Zvonko koji govori slovenski, a Michael, John i Chris Zvonko, Stojan i Mirsad koji govore engleski (vidi [6.1](#61-dostupni-glasovi)). SAPI5 glas koji odaberete određuje i glas i jezik. Instalacijski program pri instalaciji, nadogradnji i popravku uklanja glasove koje su registrirale prijašnje inačice; ako je jedan od njih bio zadani glas Windowsa, to postaje Zvonko na istom jeziku.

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
   ```bash
   tar xf laprdus-linux-x86_64.tar.xz
   cd laprdus-linux-x86_64
   ```

2. Pokrenite instalacijski skript:
   ```bash
   sudo ./install.sh
   ```

#### Konfiguracija za Orca čitač ekrana

Nakon instalacije, Laprdus se automatski konfigurira za Speech Dispatcher. Za korištenje s Orca čitačem ekrana:

1. Za svaki slučaj, preporuča se da ponovno pokrenete Speech Dispatcher:
   ```bash
   systemctl --user restart speech-dispatcher
   ```

2. Otvorite Orca postavke:
   - Pritisnite Insert+Razmaknica za otvaranje postavki (ili Caps Lock + Razmaknica ukoliko je Orca modifikator namješten na Caps Lock ili Laptop layout)
   - Ili u Gnome ili Mate desktop okruženju: Alt+F2, upišite orca -s pa zatim Enter

3. Tipkom Tab ili Shift + Tab pozicionirajte se na kartice postavki, strelicom desno pronađite karticu "Voice" (Glas), a zatim ponavljanjem pritiska na tipku Tab odaberite:
   - Speech system: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite Speech Dispatcher ukoliko već nije tako namješteno i pritisnite Enter
   - Speech synthesizer: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite Laprdus pa zatim Enter
   - Voice: Pritisnite Razmaknicu za proširenje padajućeg izbornika, Strelicom dolje odaberite željeni glas (Zvonko, Josip, Đedo itd.; svaki je glas naveden za svaki jezik kojim govori: hrvatski, srpski, bosanski, slovenski, poljski, španjolski i tri engleska (en-US, en-GB, en-AU), a jezik koji Orca traži određuje kojim će jezikom govoriti) i pritisnite Enter

4. Tipkom Tab pronađite "Apply" (Primijeni) i zatvorite postavke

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

#### Govor na zaključanom zaslonu

Nakon ponovnog pokretanja uređaja Laprdus govori uz TalkBack već na zaključanom zaslonu, prije unosa PIN-a, uzorka ili lozinke, i to spremljenim glasom, brzinom, visinom i rječnicima. Da bi to radilo, Laprdus mora biti postavljen kao preferirani mehanizam za pretvaranje teksta u govor (vidi Korak 4). Postavke i rječnici iz starijih verzija aplikacije automatski se prenose pri prvom pokretanju nakon nadogradnje, bez ikakve dodatne radnje.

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
| `-r, --speech-rate` | Brzina govora (0.5-2.0, zadano: 1.0) |
| `-p, --speech-pitch` | Visina glasa (0.5-2.0, zadano: 1.0) |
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
   - Glas (glasovi odabranog jezika, pod imenima koja u njemu imaju: 17 na hrvatskom, srpskom i bosanskom, 13 na slovenskom i na poljskom, 3 na španjolskom, 3 na svakom engleskom (Michael, John i Chris); zadani je Zvonko; ako glas ne govori jezik koji odaberete, postaje Zvonko)
   - Brzinu govora
   - Visinu glasa
   - Glasnoću
   - Dodatnu brzinu ili Rate Boost (svaki položaj klizača brzine čini tri puta bržim)
   - Pojačanje glasnoće (glasniji govor, vidi [4.3](#43-glasnoća))
   - Veličinu glave, Dah, Hrapavost, Svjetlinu, Niske tonove, Srednje tonove i Visoke tonove (vidi [4.9](#49-kvaliteta-glasa))
   - Slovkanje slova glasovima, izgovor brojeva znamenku po znamenku, pauze kod rečenice, kod zareza, kod novog reda i između riječi te brzinu slovkanja (vidi [4.4](#44-pauze), [4.5](#45-način-čitanja-brojeva) i [4.7](#47-slovkanje))
   - Glasovne oznake s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake))

**Postavke koje se jednom preuzimaju iz Laprdus Konfiguratora.** Pojačanje glasnoće, slovkanje slova glasovima, izgovor brojeva znamenku po znamenku, tri pauze i brzina slovkanja NVDA-ove su vlastite postavke, koje NVDA pamti kao i ostale postavke glasa (i u konfiguracijskim profilima). Ima ih i Laprdus Konfigurator, a do ove inačice dodatak je koristio njegove vrijednosti. Da se ništa što ste ondje podesili ne izgubi, dodatak svaku od tih postavki jednom preuzima iz Konfiguratora (`settings.json`): prvi put kad NVDA za nju nema spremljenu vrijednost, na primjer nakon instalacije ove inačice. Nakon toga mijenjajte ih u NVDA-ovim postavkama glasa: vrijednosti tih postavki iz Konfiguratora vrijede samo za programe koji koriste SAPI5. Ako NVDA-ovu konfiguraciju vratite na tvorničke postavke, dodatak ih iz Konfiguratora preuzima još jednom. Kvaliteta glasa te niski, srednji i visoki tonovi oduvijek su NVDA-ove vlastite postavke i ne preuzimaju se iz Konfiguratora. Čitanje emodžija, prekidači za prisilno korištenje Laprdusove brzine, visine i glasnoće te korisnički rječnici i dalje se podešavaju u Konfiguratoru, jednako za NVDA i za SAPI5. Pauza između riječi i glasovne oznake ne preuzimaju se: u NVDA-u je pauza između riječi 0, a oznake su isključene, dok ih ondje ne promijenite.

**Engleski u NVDA-u.** Engleski je u popisu „Jezik” tri puta, kao English (United States), English (United Kingdom) i English (Australia), s glasovima Michael, John i Chris (Zvonko, Stojan i Mirsad). Nova instalacija počinje na jeziku NVDA-a ako ga Laprdus govori, engleski u izgovoru regije regionalnog formata Windowsa kad je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače u američkom; jezik koji ste već odabrali ostaje. Uz NVDA-ovu automatsku promjenu jezika tekst označen kao engleski SAD-a, Ujedinjenog Kraljevstva ili Australije izgovara se u tom izgovoru, engleski druge regije u najbližem od tri (Novi Zeland: australski; Irska, Indija, Južnoafrička Republika: britanski; Kanada: američki), a engleski bez regije na engleskom koji ste odabrali u popisu „Jezik”, a ako ste odabrali drugi jezik, u izgovoru regije regionalnog formata Windowsa (inače u američkom); ako glas ne govori engleski (Josip), taj tekst izgovara Zvonko (Michael). NVDA-ova engleska tablica simbola kosu crtu i plus na najnižoj razini interpunkcije zamjenjuje razmakom; na toj razini dodatak zato kose crte datuma s četveroznamenkastom godinom piše kao crtice, a plus telefonskog broja kao riječ „plus”, pa ih Laprdus čita kao datum i telefonski broj (03/04/2027 na američkom je 4. ožujka, na britanskom i australskom 3. travnja).

### 3.4 Android aplikacija

Laprdus Android aplikacija uključuje zaslon s postavkama, složen kao Androidove postavke: odjeljci s naslovima (TalkBackovom navigacijom po naslovima prelazite s odjeljka na odjeljak), u svakom skupina postavki:

1. **Glas**: glas; jezik (hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski: SAD, Ujedinjeno Kraljevstvo ili Australija) za govor u samoj aplikaciji, dok govor koji traže druge aplikacije i TalkBack ide na jeziku koji one zatraže, osim uz uključeno prisilno korištenje jezika; brzina, visina i glasnoća govora; te **Više postavki glasa**, sažeto dok ga ne otvorite: ubrzanje, intonacija, pojačanje glasnoće govora, veličina glave, dah, hrapavost, svjetlina te niski, srednji i visoki tonovi
2. **Aplikacije i čitači zaslona**: prisilno korištenje jezika, brzine, visine i glasnoće Laprdusa, bez obzira na ono što aplikacija ili TalkBack zatraže
3. **Čitanje**: *Slova kao glasovi* (slovkanje glasovima slova, vidi [4.7](#47-slovkanje)), brzina slovkanja, čitanje brojeva znamenku po znamenku, čitanje emodžija, glasovne oznake s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake))
4. **Pauze prilikom čitanja**: pauze nakon rečenice, nakon zareza, kod novog retka i između riječi
5. **Rječnici** i **O Laprdusu**

Glas i jezik birate s popisa u kojem je označen trenutačni odabir. Svaki klizač TalkBack čita imenom, opisom i vrijednošću, a vrijednost je postotak, isti onaj koji je napisan uz klizač (pauze su u milisekundama; za brzinu, visinu i ubrzanje vidi [4.1](#41-brzina-govora)); pokretom prsta prema gore ili dolje pomiče se za jedan korak (5 %, a pauze 50 ms), a zadanu vrijednost vraća gumb odmah iza klizača, nazvan po postavci („Vrati zadanu brzinu”), na kojem se TalkBack zaustavlja nakon klizača i koji je onemogućen dok je klizač na zadanoj vrijednosti, ili radnja „Vrati zadano” u TalkBackovu izborniku radnji (dodir s tri prsta).

Za pristup postavkama:

1. Otvorite Laprdus aplikaciju iz ladice aplikacija
2. Pritisnite na gumb "Laprdus postavke"
3. Promijenite postavke po želji (Promjene se automatski spremaju)

### 3.5 Aplikacija za iPhone, iPad i Mac

Postavke su na kartici **Postavke**, u odjeljcima s naslovima:

1. **Glas**: glas i jezik za govor u samoj aplikaciji
2. **Govor**: brzina, visina i glasnoća govora te dva retka koji otvaraju vlastite zaslone:
   - **Više postavki glasa**: ubrzanje, intonacija, pojačanje glasnoće govora, veličina glave, dah, hrapavost, svjetlina te niski, srednji i visoki tonovi
   - **Pauze prilikom čitanja**: pauze nakon rečenice, nakon zareza, kod novog retka i između riječi te brzina slovkanja
3. **Nadjačavanje postavki aplikacije**: prisilno korištenje brzine, visine i glasnoće Laprdusa, bez obzira na ono što aplikacija ili VoiceOver zatraže
4. **Napredno**: čitanje emodžija, glasovne oznake s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake)), čitanje brojeva znamenku po znamenku i slovkanje glasovima slova (vidi [4.7](#47-slovkanje))
5. **Rječnici**: primjena korisničkih rječnika; unose uređujete na kartici **Rječnici**

Ispod skupine postavki stoji kratka napomena, a VoiceOver uz svaku kontrolu kao savjet pročita što ona radi. Zadanu vrijednost klizača vraća gumb odmah iza njega.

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

**Vraćanje zadane vrijednosti.** U aplikaciji za Android i u aplikaciji za Apple uređaje odmah iza svakog klizača stoji gumb koji vraća njegovu zadanu vrijednost, nazvan po postavci („Vrati zadanu brzinu”, „Vrati zadanu pauzu nakon rečenice”). TalkBack i VoiceOver zaustavljaju se na njemu odmah nakon klizača. Dok je klizač na zadanoj vrijednosti, gumb je onemogućen (zatamnjen). Ista je naredba i među radnjama samog klizača (TalkBack: izbornik radnji, dodir s tri prsta; VoiceOver: rotor Radnje).

Napomena: U NVDA dodatku, opcija "Dodatna brzina" ili "Rate Boost" svaki položaj klizača brzine čini tri puta bržim, kao kod drugih sintetizatora; Josip i glasovi izvedeni iz njega zaustavljaju se na četverostrukoj brzini.

**Brzina u Laprdusu i brzina čitača ekrana.** Brzina iz postavki Laprdusa normalna je brzina glasa, a čitač ekrana ili aplikacija (TalkBack, VoiceOver, NVDA, programi koji koriste SAPI5, Speech Dispatcher) svoju brzinu zadaje u odnosu na nju. Dok čitač ekrana govori svojom normalnom brzinom, Laprdus govori upravo brzinom iz svojih postavki; dvostruko brži čitač ekrana daje dvostruko tu brzinu. Zato govor ubrzavaju i usporavaju i klizač brzine u Laprdusu i klizač u čitaču ekrana. Prekidač „Prisilno koristi Laprdus brzinu” (u Windows Konfiguratoru „Prisili Laprdusovu brzinu govora za sve aplikacije”) zanemaruje brzinu koju traži čitač ekrana ili aplikacija, pa Laprdus govori samo brzinom iz svojih postavki. [Ubrzanje](#46-infleksija) na kraju množi tu brzinu.

### 4.2 Visina glasa

Visina glasa omogućuje podešavanje osnovne frekvencije glasa. 1,0 je prirodna visina glasa. Zvonko, Stojan, Mirsad i pjevajući glasovi idu od 0,25 (dvije oktave niže) do 4,0 (dvije oktave više), a Josip i glasovi izvedeni iz njega od 0,5 (oktavu niže) do 2,0 (oktavu više). Klizač visine pokazuje postotak kao i klizač brzine (vidi tablicu u [4.1](#41-brzina-govora)): 50 % je prirodna visina, a na Zvonku je 75 % oktavu više, a 25 % oktavu niže. Kao i brzina, visina iz postavki Laprdusa normalna je visina glasa koju čitač ekrana podiže ili spušta, osim kad je uključen prekidač „Prisilno koristi Laprdus visinu”.

Napomena: Podešavanje visine glasa ne utječe na karakter glasa (ne dolazi do "efekta crtića").

### 4.3 Glasnoća

Glasnoća određuje koliko će govor biti glasan. Klizač glasnoće ide od 0 % (tiho, nema zvuka) do 100 % (najveća glasnoća); u naredbenom programu i u datoteci `settings.json` to je od 0.0 do 1.0.

#### Pojačanje glasnoće

Klizač **Pojačanje glasnoće** čini govor glasnijim nego što to dopušta klizač glasnoće na 100 %, ili tišim. Ide od 0 % do 100 %. Na 50 %, što je zadano, glasnoća je točno onakva kakva je bez pojačanja. Vrijedi za sve glasove, a glasnoća, bilo Laprdusova bilo ona čitača zaslona ili aplikacije, i dalje mijenja pojačani govor.

- **Iznad 50 %** govor je glasniji. To je namijenjeno bučnim mjestima (promet, ulica) i slušalici telefona kad je zvučnik isključen: na primjer da čujete koga zovete dok se poziv uspostavlja ili da pronađete tipku za uključenje zvučnika tijekom poziva.
- **Do 75 %** zvuk ostaje čist. Ograničivač vrhova mijenja pojačanje samo između slogova, suglasnici zadržavaju razmak prema samoglasnicima, a visine iznad 4 kHz malo su stišane, jer zvučnik telefona na najvećoj glasnoći ondje ima vlastiti vrh. Na 75 % Zvonko, Stojan i Mirsad glasniji su za oko 6 dB. Josip i glasovi nastali od njegovih snimaka dobivaju samo oko 1 dB, jer su snimke već na punoj glasnoći.
- **Od 75 % do 100 %** govor je sve glasniji, ali je zvuk izobličen, to više što idete dalje. Odaberite najveću vrijednost koju još rado slušate. Na 100 % Zvonko je glasniji za oko 13 dB, a Josip za oko 8 dB.
- **Ispod 50 %** govor je tiši, na 0 % za 12 dB.

U NVDA-u pojačanje je klizač „Pojačanje glasnoće” u NVDA-ovim postavkama glasa, odmah iza glasnoće, a nalazi se i u prstenu postavki sintetizatora; klizač Konfiguratora tada vrijedi za programe koji koriste SAPI5 (vidi [3.3](#33-nvda-postavke)).

### 4.4 Pauze

Laprdus automatski ubacuje pauze nakon interpunkcijskih znakova kako bi govor zvučao prirodnije. Možete podesiti trajanje pauza za:

- **Kraj rečenice** - Pauza nakon točke, uskličnika i upitnika (zadano: 100 ms)
- **Zarez** - Kratka pauza unutar rečenice (zadano: 100 ms); prema njoj se ravna i upola kraća stanka između dijelova vremena i datuma, a jednako duga stanka stoji ispred adrese ćelije tablice (vidi „Vrijeme i datum” i „Ćelije tablice” niže)
- **Novi red** - Pauza za prijelom retka (zadano: 100 ms)
- **Između riječi** - Pauza između svake dvije riječi (zadano: 0 ms, nema je)

Vrijednosti se izražavaju u milisekundama (ms). Raspon je od 0 do 2000 ms.

Pauze iz postavki vrijede na svakoj platformi: na Androidu, na Appleovim uređajima, u naredbenom programu, za SAPI5 glasove i za Speech Dispatcher. U NVDA-u su pauza kod rečenice (točka, uskličnik, upitnik), pauza kod zareza, pauza kod novog reda i pauza između riječi klizači u NVDA-ovim postavkama glasa, u koracima od 10 ms, a pauza između riječi od 5 ms; prve tri dodatak iz Konfiguratora preuzima samo jednom (vidi [3.3](#33-nvda-postavke)). SAPI5 glasovi i Speech Dispatcher do studenoga 2026. su pauze točke, zareza i novog retka iz Konfiguratora zanemarivali i govorili sa zadanima.

**Pauza između riječi** služi polaganom i razgovijetnom čitanju, na primjer kad po diktatu nešto zapisujete. Jednako je duga pri svakoj brzini govora. Nema je iza prijedloga bez samoglasnika (s, k, u slovenskom i v, z, h), koji se izgovaraju zajedno sa sljedećom riječi, ni unutar kratice kao što je USB. Broj koji se čita s više riječi ima je i između njih. Pjevajući glasovi je ne koriste. U aplikacijama za Android i Apple uređaje klizač se do 200 ms pomiče za 5 ms, a dalje za 50 ms; u NVDA-u i Konfiguratoru za 5 ms, a tipkama Page Up i Page Down za 50 ms.

**Napomena:** Točka, uskličnik i upitnik imaju jednu zajedničku pauzu, u postavkama i u naredbenom programu (`-e`).

U istom odjeljku postavki nalazi se i **brzina slovkanja** (0–100%, zadano 50%): niža vrijednost produljuje pauzu nakon svakog slovkanog ili tipkanog znaka, a sam se znak uvijek izgovara uobičajenom brzinom govora. Na 100% nema dodatne pauze; na 50% dodaje se oko 41% trajanja izgovora znaka, na 20% oko 74%, a na 0% cijelo trajanje. Ta se tišina pribraja osnovnoj pauzi slovkanja (zadano 200 ms, `pauses.spelling` u `settings.json`). Pauza slijedi i nakon posljednjeg znaka, pa je razmak jednak šalje li čitač ekrana cijelu riječ ili znak po znak. U NVDA-u to je klizač „Brzina slovkanja” u NVDA-ovim postavkama glasa.

U NVDA-u ima prednost NVDA-ova opcija „Odgođeni opis znakova poslije pomicanja kursora” (postavke govora): kad je uključena, NVDA nakon slova na koje ste se pomaknuli čeka jednu sekundu i zatim izgovara njegov opis (npr. „Alan” za A). Laprdus tada pauzu brzine slovkanja nakon tog slova ne dodaje, pa opis dolazi točno nakon NVDA-ove sekunde, bez obzira na brzinu slovkanja. Slovkanje riječi i tipkanje zadržavaju ritam brzine slovkanja.

#### Interpunkcija unutar riječi

Čitanje interpunkcije inače određuje čitač ekrana: on zamjenjuje znakove njihovim imenima prema odabranoj razini interpunkcije, a Laprdus dobiva već pripremljen tekst. Iznimka su znakovi koji nisu kraj rečenice nego dio riječi ili broja, jer bi bez njih tekst izgubio smisao. Kao i drugi sintetizatori, Laprdus ih čita uvijek, bez obzira na razinu interpunkcije:

- **Točka u riječi** - čita se imenom u internetskoj adresi i adresi e-pošte ("www.index.hr" je *ve ve ve točka index točka ha er*, "ivan.horvat@gmail.com" *ivan točka horvat*...), ispred nastavka datoteke (do pet slova ili znamenki: "datoteka.txt" čita se *datoteka točka te iks te*) i na početku naziva (".gitignore"). Na srpskom i bosanskom to je *tačka*, na slovenskom *pika*, kojim god glasom se govori. Svaka druga točka slijepljena uz sljedeću riječ završava rečenicu bez čitanja: "Preslušano.Nestajuća poruka" dvije su rečenice. Ne čita se ni točka kratice ispred sljedeće riječi ili broja: "dr.sc.", "br.5". Broj slijepljen uz slova odvaja se od njih ("u20:03" je *u dvadeset nula tri*), a točka koja riječ spaja s takvim slovima ne čita se: "7.listopada.u20:03" (oznaka čitača ekrana) je *sedmog listopada u dvadeset nula tri*.
- **Internetske adrese** - dvotočka iza oznake protokola ne čita se, kao ni kose crte iza nje: "https://www.index.hr" čita se *ha te te pe es ve ve ve točka index točka ha er*. Oznake *www*, *http*, *https* i *ftp* uvijek se čitaju slovo po slovo, na svakom jeziku.
- **Kratice s točkama** - točka iza jednog slova točka je kratice: ne čita se, a slova se čitaju imenom, kao kod drugih sintetizatora. "s.a.r.s." čita se *es a er es*, "U.S.A." *u es a*, "t.j." *te je*.
- **Kratice koje se čitaju cijelom riječju** - na hrvatskom, srpskom i bosanskom "br." ispred broja čita se *broj*, u padežu koji traži prijedlog ("u br. 5" je *u broju pet*), "str." uz broj *stranica*, u padežu i broju koje traže riječi oko nje ("Otvori str. 7" je *Otvori stranicu sedam*, "na str. 5-7" *na stranicama pet do sedam*, "240 str." *dvjesto četrdeset stranica*, "na 7. str." *na sedmoj stranici*; na srpskom je to *strana*: *otvori stranu sedam*), "st." iza broja stoljeća *stoljeće* ("iz 18. st." je *iz osamnaestog stoljeća*; na slovenskom "iz 18. st." *iz osemnajstega stoletja*), a akademski naslovi punim nazivom: "dr. sc." *doktor znanosti*, "mr. sc." *magistar znanosti*, "dr. med." *doktor medicine*, "dipl. ing." *diplomirani inženjer*, "dipl. oec." *diplomirani ekonomist*, "dipl. iur." *diplomirani pravnik* (na srpskom i bosanskom *nauka* umjesto *znanosti*). Uz žensko ime naslov je u ženskom rodu: "dr. sc. Ana Horvat" je *doktorica znanosti Ana Horvat*. Titula i oslovljavanje ispred imena isto se čitaju cijelom riječju, u rodu i padežu koji traže ime i riječ ispred njih: "dr. Horvat" je *doktor Horvat*, "s dr. Anom Kos" *s doktoricom Anom Kos*, "prof. Kos" *profesor Kos*, "gđa Horvat" *gospođa Horvat*, "g. Horvat" *gospodin Horvat*, "crkva sv. Marka" *crkva svetog Marka* (tako i "doc.", "akad.", "ing.", "mr.", "mons.", "vlč.", "pok."). Gdje iza kratice nema imena ("akad. god."), ona ostaje kako je napisana. Uvijek se čitaju cijelom riječju i "npr." (*na primjer*), "itd." (*i tako dalje*), "tj." (*to jest*), "odn." (*odnosno*), "i sl." (*i slično*), "i dr." (*i drugo*, iza imena *i drugi*) i "cca" (*cirka*). Na slovenskom je isto s titulom i oslovljavanjem ispred imena ("dr.", "mag.", "prof.", "doc.", "akad.", "inž.", "g.", "ga.", "gdč.", "msgr.", "pok.", "sv."): "z dr. Novakom" je *z doktorjem Novakom*, a "z dr. Novak" *z doktorico Novak*, jer se žensko prezime ne sklanja. Uvijek se čitaju i "npr." (*na primer*), "itd." (*in tako dalje*), "itn." (*in tako naprej*), "ipd." (*in podobno*), "idr." (*in drugi*), "tj." (*to je*), "oz." (*oziroma*) i "t. i." (*tako imenovani*, u obliku koji traži riječ iza njega). Na slovenskom se i "št." i "str." uz broj čitaju cijelom riječju, u padežu: "Glej št. 5 na str. 7" je *Glej številko pet na strani sedem*, "240 str." *dvesto štirideset strani*.
- **Ostale se kratice ne proširuju** - Laprdus ih čita onako kako su napisane, ne kao pune riječi: "km" nije *kilometara*, "ul." nije *ulica*. Kratica bez samoglasnika čita se slovo po slovo (*ka em*, *es te er*); to vrijedi i za kraticu kojoj bi jedini slog bio r na kraju ("dr" bez imena, "str" bez broja), dok riječi sa slogotvornim r (*prst*, *vrt*, *rt*) ostaju riječi. Želite li da se neka kratica čita kao riječ, dodajte je u korisnički rječnik.
- **Točka i zarez među znamenkama** - točka među znamenkama čita se imenom, a svaka skupina znamenki kao cijeli broj, kao kod drugih sintetizatora: "3.14" je *tri točka četrnaest*, a početne nule svaka kao *nula* ("3.05" je *tri točka nula pet*). Točka između skupina od tri znamenke odvaja tisuće: "1.317" je *tisuću tristo sedamnaest*, "1.000.000" *milijun*. Inačica programa ili IP adresa čita se tako skupinu po skupinu: "192.168.1.1" je *sto devedeset dva točka sto šezdeset osam točka jedan točka jedan*. Zarez među znamenkama decimalni je zarez: "3,14" je *tri zarez četrnaest*; do dvije znamenke iza njega čitaju se kao broj, više njih znamenka po znamenka (*tri zarez jedan četiri jedan pet devet*).
- **Telefonski brojevi** - čitači ekrana telefonski broj često šalju znamenku po znamenku, sa zarezom između skupina: "+ 1 2 3,5 6,7 8 9,8 7 6". Takav zarez nije decimalni nego stanka između skupina, kao kad čovjek čita broj: *plus jedan dva tri*, stanka, *pet šest*, stanka... Laprdus ga prepoznaje u nizu od barem šest pojedinačnih znamenki odvojenih razmacima ili zarezima, od kojih barem dvije ne dodiruju zarez; popis decimalnih brojeva ("4,5 3,5 5,0") i dalje se čita sa *zarez*. Broj napisan u komadu ili u skupinama ("+385 91 123 4567", "+385911234567", "091 123 4567") čita se sa stankom iza pozivnog broja države, iza mrežnog ili područnog broja i iza treće znamenke pretplatničkog broja. Čitač ekrana znak plus često ne pošalje glasu (NVDA ga uz razinu interpunkcije „ništa” izostavlja, a uz više razine šalje riječ *plus*), pa Laprdus broj prepoznaje i bez njega: iza riječi *plus* broj bilo koje države, a bez ičega broj koji počinje pozivnim brojem 385, 386, 387 ili 381 i nastavlja se valjanim brojem te države ("385 91 123 4567", "385911234567"). Obični brojevi koji tako počinju ("385 kuna", "385 912 345 678") ostaju brojevi.
- **Redni brojevi** - broj do četiri znamenke s točkom ispred riječi pisane malim slovom čita se kao redni broj u padežu koji pokazuju imenica i prijedlog: "7. listopada 2026." čita se *sedmog listopada dvije tisuće dvadeset šeste*, "u 19. stoljeću" *u devetnaestom stoljeću*, "1990. godine" *tisuću devetsto devedesete godine*, "1. mjesto" *prvo mjesto*. Točka se ne čita i ne prekida rečenicu. Ispred riječi pisane velikim slovom točka je, kao i inače, kraj rečenice: "Ima ih 7. Sutra idemo." čita se *ima ih sedam*, stanka, *sutra idemo*.
- **Vrijeme i datum** - sat i datum čitaju se bez znakova, s kratkom stankom između dijelova, da se sati, minute i sekunde, odnosno dan, mjesec i godina jasno razlikuju: "12:30" je *dvanaest*, stanka, *trideset*, "9:05" *devet*, stanka, *nula pet*, a "12:30:45" *dvanaest*, stanka, *trideset*, stanka, *četrdeset pet*. Datum se čita kako se izgovara, dan i mjesec kao redni brojevi: "7.10.2026." je *sedmog*, stanka, *desetog*, stanka, *dvije tisuće dvadeset šeste*, "7.10." *sedmog desetog*, a iza *danas je* i sličnog *sedmi deseti*. Stanka je upola kraća od pauze iza zareza (50 ms uz zadanih 100 ms, prema postavci pauze „Zarez”), a pri bržem govoru još se skraćuje (35 ms pri dvostrukoj brzini); rečenica se preko nje ne prekida: melodija teče dalje, kao kad čovjek čita vrijeme ili datum. Vrijeme je sat od 0 do 23, dvotočka i dvije znamenke minuta, po želji još dvotočka i dvije znamenke sekundi; datum je dan od 1 do 31, mjesec od 1 do 12 i godina od dvije ili četiri znamenke. Datum se čita jednako pisan s razmakom iza točaka ("7. 10. 2026.", kako propisuje pravopis) ili bez njega ("7.10.2026."), s početnim nulama ili bez njih ("07.10.2026.", "05.03."). Točka iza godine ispred riječi pisane malim slovom ne završava rečenicu: "10.11.2026. godine", "od 1.12.2026. do 5.12.2026.". Raspon datuma čita se s *do*: "10.-15.11.2026." je *desetog do petnaestog jedanaestog dvije tisuće dvadeset šeste*. Vrijeme i datum čitaju se ovako i u načinu čitanja znamenkama. Datum se prepoznaje u svakom uobičajenom obliku i čita jednako kao onaj s točkama: s kosim crtama ("18/11/2026", "18/11/26"), s crticama ("18-11-2026"), s godinom na početku ("2026-11-18", "2026/11/18", i s vremenom "2026-11-18T10:30"), s mjesecom na početku kad drugi broj ne može biti mjesec ("11/18/2026"), s mjesecom pisanim rimskim brojem ("18. XI. 2026.", "18.XI.2026.") i s nerastavljivim razmacima iza točaka. Dan i mjesec bez godine pisani kosom crtom ili crticom ("1/2", "24/7", "10-15") nisu datum. U NVDA-u (u svakoj inačici s kojom dodatak radi: od 2019.3, i u NVDA-u 2023.3.4 na sustavima Windows 7 i 8) Laprdus sam čuva razdjelnike datuma koje bi NVDA uklonio pri razini interpunkcije na kojoj ih ne izgovara, i to s vlastitim NVDA dodatkom i sa SAPI5 glasovima Laprdus kad ih NVDA koristi preko svog SAPI5 upravljačkog programa (potreban je instaliran Laprdus dodatak za NVDA). NVDA-ova slovenska tablica znakova točku među znamenkama pretvara u razmak (ili u riječ *pika*), a crticu i dugu crticu ispod razine „većina” izostavlja, dok ih hrvatska, srpska i bosanska tablica čuvaju; Laprdus zato i u slovenskom dobiva datum, vrijeme ("ob 8.30"), decimalni broj ("3.14") i riječi s crticom ("2-krat", "10-letnica") onako kako su napisani, kao u hrvatskom.
- **Ćelije tablice i oznake sa slovom i brojem** - čitač ekrana u tablici (Excel i drugi programi) izgovara sadržaj ćelije pa njezinu adresu, na primjer "Marjan A17". Laprdus ispred adrese radi kratku stanku, a slovo adrese čita kao slovo, ne kao riječ: *Marjan*, stanka, *a sedamnaest* (prije se slovo A čitalo kao veznik *a* i stapalo s brojem, pa se čulo *Marjana sedamnaest*). Isto vrijedi za svaku oznaku od jednog ili dva velika slova slijepljena uz broj: "F5", "A4", "S22", "U21", "AB12". Jedno slovo čita se prema postavci slovkanja (glasom ili imenom), dva slova imenima (*a be dvanaest*). Stanke nema na početku rečenice, iza zareza ni iza prijedloga i veznika ("u A1", "od A1 do B5", "A1 i B2"). Broj koji slijedi iza adrese također je odvojen stankom: "A20 5" je ćelija A20 sa sadržajem 5, a ne A25. Stanka ispred adrese i iza nje duga je kao pauza iza zareza (100 ms uz zadanu postavku pauze „Zarez”) pri svakoj brzini govora, jer se upola kraća stanka uz čitač ekrana nije čula; rečenica se ni preko nje ne prekida.
- **Dvotočka i uskličnik u riječi** - koji nisu dio vremena čitaju se imenom: "3:1" je *tri dvotočka jedan*.

Znak je kraj rečenice samo kad iza njega slijedi razmak, zagrada, navodnik ili kraj teksta; tada se izgovara pauza i rečenična melodija, a sam znak ne čita se (osim ako ga je čitač ekrana zamijenio imenom). Niz znakova, kao "..." ili "?!", jedna je granica: tri točke čitaju se kao trotočje, a "?!" kao upitnik.

### 4.5 Način čitanja brojeva

Laprdus može čitati brojeve na dva načina:

1. **Riječima** (zadano) - Brojevi se čitaju kao pune riječi
   - Primjer: "123" se čita kao "sto dvadeset tri"

2. **Znamenkama** - Brojevi se čitaju znamenka po znamenka
   - Primjer: "123" se čita kao "jedan dva tri"

Način čitanja riječima podržava brojeve do centiljuna (10^303) i koristi ispravne gramatičke oblike odabranog jezika. Na hrvatskom, srpskom i bosanskom *jedan, jedna, jedno* i *dva, dvije* (srpski *dve*) slažu se s imenicom iza broja (*1 kuća* je *jedna kuća*, *2 kuće* *dvije kuće*, *1 selo* *jedno selo*, *1 stvar* *jedna stvar*, *1 minute* *jedne minute*, *1 minutom* *jednom minutom*, *21 kuća* *dvadeset jedna kuća*), a *jedan* se sklanja iza prijedloga (*s 1 prijateljem* je *s jednim prijateljem*, *u 1 satu* *u jednom satu*, *do 1 godine* *do jedne godine*); redni brojevi s točkom čitaju se u padežu koji pokazuju imenica i prijedlog (*1. mjesto* je *prvo mjesto*, *na 1. mjestu* *na prvom mjestu*, *u 21. stoljeću* *u dvadeset prvom stoljeću*, *3. članak* *treći članak*, *7. listopada* *sedmog listopada*, *1990. godine* *tisuću devetsto devedesete godine*, *u 90. godinama* *u devedesetim godinama*), datum u genitivu s godinom kao rednim brojem (*7. 10. 2026.* je *sedmog desetog dvije tisuće dvadeset šeste*, a *Danas je 7. 10.* *sedmi deseti*); znakovi jedinica čitaju se kao imenice koje se slažu s brojem (*1 €* je *jedan euro*, *2 €* *dva eura*, *5 €* *pet eura*, *1 °C* *jedan stupanj Celzija*, *5 °C* *pet stupnjeva Celzija*, *1 %* *jedan posto*); znak minus uz broj je *minus* (*-5 °C*); točka ili razmak između skupina od tri znamenke razdjelnik je tisućica (*1.000* je *tisuću*, *1.317* *tisuću tristo sedamnaest*, *1 000 000* *milijun*, *1.000,50* *tisuću zarez pedeset*; *3.14* ostaje *tri točka četrnaest*); raspon se čita s *do* (*1991.–2000.* je *tisuću devetsto devedeset prve do dvije tisućite*, *2-3 dana* *dva do tri dana*, *15.–20. ožujka* *petnaestog do dvadesetog ožujka*); *2x* je *dva puta*, *2-godišnji* *dvogodišnji*, *10-godišnjica* *desetogodišnjica*; *u 8.30* i *od 8.30 do 16.00* vremena su (*u osam trideset*). Na slovenskom brojevi se čitaju po slovenskom pravopisu: *nič, ena, dve, tri*; brojevi od 1 do 4 slažu se s onim što broje (*1 koš* je *en koš*, *2 uri* je *dve uri*, *3 koši* je *trije koši*, *z 2 žličkama* je *z dvema žličkama*, *102 leti* je *sto dve leti*), a gdje ništa ne broje ostaju *ena, dve, tri, štiri* (*2*, *1, 2, 3*, *stran 2*, *2 plus 2*), dok je *dva* u nazivu i iza imenice muškog roda (*T2*, *Pentium 2*, *monitor 2*); *dve* je i za sate i minute (*Ura je 2*); jedinice ispred desetica u jednoj riječi (*enaindvajset*), nepromjenjivo *tisoč* (*dva tisoč*), dvojina i množina (*dva milijona, trije milijoni, pet milijonov; dve milijardi*), decimalni zarez kao *cela* (*tri cele štirinajst*), točka između skupina od tri znamenke kao razdjelnik tisućica (*132.457* je *sto dvaintrideset tisoč štiristo sedeminpetdeset*), a datum u genitivu (*7. 10. 2026* je *sedmega desetega dva tisoč šestindvajset*, *7. oktobra* *sedmega oktobra*, *7. 10.* *sedmega desetega*). Redni brojevi čitaju se u padežu koji rečenica traži (*1. mesto* je *prvo mesto*, *na 1. mestu* *na prvem mestu*, *v 21. stoletju* *v enaindvajsetem stoletju*, *3. člen* *tretji člen*, *7. oktober* *sedmi oktober*), brojevi od pet naviše u svojim padežima (*v 5 urah* je *v petih urah*, *pred 21 leti* *pred enaindvajsetimi leti*), znakovi jedinica kao riječi koje se slažu s brojem (*1 %* je *en odstotek*, *2 €* *dva evra*, *3 %* *trije odstotki*, *5 °C* *pet stopinj Celzija*), znak minus kao *minus*, tisućice s razmacima kao jedan broj (*1 000 000*), rasponi s *do* (*1991–2000*, *15.–20. 3.*), *2-krat* i *2-letni* kao *dvakrat* i *dvoletni*, a sati iza *ob* u lokativu (*ob 5* je *ob petih*, *ob 8.30* *ob osmih trideset*), iza *do, od, pred, med, po* puni sat kao redni broj (*do 17:00* je *do sedemnajste*, *pred 10:00* *pred deseto*), raspon iza *od* s oba sata na -ih (*od 8:00 do 16:00* *od osmih do šestnajstih*), minute manje od deset iza *do* kao na satu (*do 17:05* *do sedemnajste nič pet*), a ispred *ura* redni broj (*ob 10:00 uri* je *ob deseti uri*).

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
- **Ubrzanje** (0,5-3) množi brzinu govora, pa klizač brzine u čitaču ekrana ili sustavu dosegne veću (ili manju) najveću brzinu. Klizač ubrzanja pokazuje postotak kao i klizač brzine (vidi tablicu u [4.1](#41-brzina-govora)): 50 % je bez ubrzanja, 0 % upola sporije, a 100 % tri puta brže. Iza postotka piše najveća brzina koju tada doseže klizač brzine čitača ekrana, u riječima u minuti, na primjer „50 % (do 350 riječi/min)”. Josip i glasovi izvedeni iz njega zaustavljaju se na četverostrukoj brzini; Zvonko, Stojan i Mirsad idu do osmerostruke.

U NVDA-u razinu infleksije određuje NVDA-ov klizač Infleksija u postavkama glasa: 50 je prirodna melodija, 0 monoton govor, a na 100 svaki je pomak dvostruk. Infleksija iz Konfiguratora tada se ne koristi. Ubrzanje se u NVDA-u ne koristi; veće brzine dosežu se NVDA-ovim pojačanjem brzine (Rate boost).

### 4.7 Slovkanje

Kad čitač ekrana slovka tekst ili izgovara znakove dok tipkate, Laprdus svako slovo čita na jedan od dva načina:

- **Nazivima slova**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; strana slova *ku, duplo ve, iks, ipsilon*. To su nazivi iz hrvatskog pravopisa, a vrijede i na bosanskom. Na srpskom svaki glas slijedi odluku Odbora za standardizaciju srpskog jezika: *lje, nje* i *ša* umjesto *elj, enj* i *eš*, ostala slova jednako, ćirilična kao i latinična (*Љ* je *lje*, *Ш* je *ša*). Na slovenskom nazivi su oni Slovenskog pravopisa: *a, be, ce, če, de, e, ef, ge, ha, i, je, ka, el, em, en, o, pe, er, es, eš, te, u, ve, ze, že*, strana slova *ku, dvojni ve, iks, ipsilon*, a ć i đ *mehki če* i *mehki dže*. Nazive određuje odabrani jezik, ne glas: Josip na srpskom kaže *lje*, Stojan na hrvatskom *elj*.
- **Glasovima slova** (zadano): umjesto naziva izgovara se glas koji slovo označava, kao kad dijete uči čitati i kao što ih slovkaju neki sintetizatori: suglasnik i za njim kratak neutralni samoglasnik (*bə, cə, čə, fə, sə, mə*), samoglasnici kao samoglasnici. Strana slova *q, x* i *y* nisu slova naše abecede, pa se i ovdje čitaju nazivima (*ku, iks, ipsilon*), a *w* je *duplo v* (na slovenskom *dvojni v*), s *v* izgovorenim kao glas. Slovenska abeceda nema slova *ć* i *đ*, pa je na slovenskom slovkano ili tipkano *ć* *mehki ć*, a *đ* *mehki đ*, sa slovom izgovorenim kao glas; u riječima (*Katić*, *Đurić*) čitaju se kao i dosad. Engleski nazivi i engleski izgovor ne koriste se. Na poljskom i španjolskom slova se uvijek čitaju nazivima (španjolski *be, ce, uve, ye, zeta*), kakva god bila ova postavka; isto vrijedi za engleski (vidi niže).

Način slovkanja prekidač je „Slovkaj slova glasovima”, uključen pri novoj instalaciji, u naprednim postavkama (Windows: skupina Opcije u Konfiguratoru; Android: prekidač *Slova kao glasovi* u odjeljku Čitanje; Apple: odjeljak Napredno; NVDA: NVDA-ove postavke glasa; naredbeni program: `-m`). Odnosi se na slovkanje, tipkanje i na slovo koje u poruci stoji samo; riječi se i dalje izgovaraju normalno. Brojevi, interpunkcija i simboli u oba se načina čitaju imenom iz rječnika slovkanja. Brzina slovkanja opisana je u [4.4](#44-pauze).

**Engleski** se uvijek slovka nazivima slova, što god prekidač kaže: glas engleskog slova ovisi o riječi u kojoj stoji. NVDA-ove postavke glasa te aplikacije za Android i Apple ne prikazuju prekidač dok je engleski odabrani jezik. *z* je *zee* u američkom, a *zed* u britanskom i australskom engleskom.

**Velika slova.** Ako je čitač ekrana podešen da najavljuje velika slova riječju („veliko N” u NVDA-u, „veliko slovo N” u TalkBacku, „veliko početno slovo N” u VoiceOveru, „cap N” na engleskom), Laprdus riječ izgovara normalno, a slovo slovka kao i svako drugo: nazivom ili glasom, prema odabranom načinu, i brzinom slovkanja. NVDA velika slova najčešće označava povišenim glasom: postavka „Postotak promjene visine glasa za velika slova” u postavkama glasa (zadano 30) podiže visinu slovkanog velikog slova, a sljedeći znak ili riječ vraća se na visinu klizača. To vrijedi i uz uključeno prisilno korištenje Laprdusove visine: promjena se tada računa od sredine NVDA-ova klizača visine.

**Slovo samo u poruci.** Čitač ekrana često javlja znak unutar poruke: „Obrisano B”, „B odabrano”, „veliko slovo B” kad dijelove najave pošalje odvojeno. Suglasnik koji tako stoji sam, kao riječ za sebe, Laprdus čita na odabrani način kao i slovkano slovo: glasom (*bə*) kad su uključeni glasovi slova, nazivom (*be*) kad nisu. Isto vrijedi za takvo slovo u običnom tekstu (*Plan B*, *tipka F 5*). Prijedlozi *s* i *k* (na slovenskom i *v, z, h*) ispred riječi ostaju prijedlozi, kratice (*USB*, *s.a.r.s.*) i slova u složenicama (*S-klasa*) čitaju se nazivima, a strana slova *q, x, y* uvijek nazivima; *w* je *duplo v* ili *duplo ve*, kao pri slovkanju.

**Rječnik slovkanja i glasovi slova.** Vaši unosi u rječniku slovkanja (odjeljak [5.4](#54-rječnik-slovkanja-spellingjson)) vrijede u oba načina, s jednom iznimkom: kad se slova slovkaju glasovima, unos koji je samo naziv slova (*be*, *jot*, *lje*) također je naziv i ustupa mjesto glasu, dok se unos koji kaže nešto drugo (na primjer *B* → *bum*) izgovara kako ste ga napisali. Tako stari unosi kojima ste ispravljali nazive ne isključuju glasove.

### 4.8 Laprdus Konfigurator (Windows)

Na Windows sustavu, dodatne postavke možete podesiti putem Laprdus Konfiguratora:

1. Otvorite Windows Start izbornik, a zatim pronađite Laprdus konfigurator u programskoj mapi Laprdus i otvorite ga tipkom Enter.
2. Ili ako vam je Laprdus instaliran kao NVDA dodatak, otvorite NVDA izbornik > Laprdus podizbornik > Laprdus Konfigurator

Na zaslonu za prijavu u Windows i na ostalim sigurnim zaslonima u NVDA izborniku nema Laprdus podizbornika, kako se s njih ne bi mogao pokrenuti nijedan program.

Konfigurator je na hrvatskom, srpskom, slovenskom i engleskom jeziku. Prati jezik prikaza Windowsa, a kad ga otvorite iz NVDA izbornika, prati jezik NVDA-a. Bosanski jezik prikaza daje hrvatski tekst, a svaki drugi jezik engleski. Instalacijski program također nudi ta četiri jezika, a NVDA dodatak prati jezik NVDA-a.

Konfigurator omogućuje podešavanje:
- Brzine, visine i glasnoće govora (brzinu i visinu čitač ekrana ili program ubrzava, usporava, podiže i spušta, osim kad je uključeno prisilno korištenje Laprdusovih vrijednosti; vidi [4.1](#41-brzina-govora))
- Razine infleksije i ubrzanja (za sve glasove)
- Kvalitete glasa: veličine glave, daha, hrapavosti i svjetline te niskih, srednjih i visokih tonova, gumbom „Kvaliteta glasa...” ispod pojačanja glasnoće (vidi [4.9](#49-kvaliteta-glasa))
- Načina čitanja brojeva
- Trajanja pauza, i one između riječi, te brzine slovkanja
- Slovkanja slova glasovima umjesto nazivima
- Glasovnih oznaka s obrnutim apostrofom (vidi [4.10](#410-glasovne-oznake))
- Prilagodbu korisničkih rječnika

Svi klizači Konfiguratora osim pauza pokazuju postotak, a čitač ekrana izgovara isti taj postotak (vidi [4.1](#41-brzina-govora)); pauze pokazuju milisekunde. Strelice pomiču klizač za 1 % (pauze za 10 ms, onu između riječi za 5 ms), a tipke Page Up i Page Down za 10 % (pauze za 200 ms, onu između riječi za 50 ms).

Postavke se spremaju u korisničkoj mapi `%APPDATA%\Laprdus`. Programi koji koriste SAPI5 koriste ih sve. NVDA dodatak iz njih uzima brzinu, visinu i glasnoću s prekidačima za njihovo prisilno korištenje, čitanje emodžija i korisničke rječnike; kvaliteta glasa, niski, srednji i visoki tonovi, pojačanje glasnoće, čitanje brojeva, pauze, brzina slovkanja, slovkanje glasovima i glasovne oznake NVDA-ove su vlastite postavke glasa (vidi [3.3](#33-nvda-postavke)).

### 4.9 Kvaliteta glasa

Četiri postavke kvalitete glasa slijede model glasovnih parametara klasičnih formantnih sintetizatora: veličina glave, dah, hrapavost i svjetlina. Podešavaju se u Laprdus Konfiguratoru gumbom „Kvaliteta glasa...” ispod pojačanja glasnoće, svaka od 0 do 100, a 50 je glas kakav jest, i vrijede za SAPI5; u NVDA-u ta četiri klizača nalaze se među NVDA-ovim postavkama glasa, pa dodatak ne čita vrijednosti Konfiguratora. U datoteci `settings.json` zapisane su kao `speech.head_size`, `speech.breathiness`, `speech.roughness` i `speech.brightness`. Iza njih, jednako u Konfiguratoru, među NVDA-ovim postavkama glasa i u prstenu postavki sintetizatora, dolaze još tri postavke: Niski tonovi, Srednji tonovi i Visoki tonovi (`speech.bass`, `speech.mid` i `speech.treble`), također od 0 do 100, a 50 je zvuk kakav jest.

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

Uključuje ih postavka „Glasovne oznake s obrnutim apostrofom”: u NVDA-ovim postavkama glasa, u Laprdus Konfiguratoru (skupina Opcije), na Androidu u odjeljku Čitanje, a na Appleovim uređajima u odjeljku Napredno. U naredbenom programu to je opcija `--voice-tags`. Postavka iz Konfiguratora vrijedi za programe koji koriste SAPI5, pa i za NVDA kad govori SAPI5 glasom Laprdusa.

Na Linuxu ih uključuje `"voice_tags": true` u odjeljku `speech` datoteke `settings.json`. Za Speech Dispatcher to nije dovoljno: uz svoje uobičajene postavke on obrnuti apostrof ukloni iz teksta ili ga pročita imenom prije nego što tekst dođe do Laprdusa. Da bi oznake stigle, u datoteku `speechd.conf` (u mapi `/etc/speech-dispatcher` ili `~/.config/speech-dispatcher`) dodajte redak `SymbolsPreproc "none"` i ponovno pokrenite Speech Dispatcher. On tada više ne imenuje interpunkciju i simbole, pa to učinite samo ako vam oznake trebaju.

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

**Rječnici za jedan jezik.** Svaki od ovih rječnika može imati i datoteku samo za jedan jezik, s oznakom jezika u imenu: `user_hr.json`, `user_sr.json`, `user_bs.json` i `user_sl.json`, a jednako tako `spelling_sl.json`, `emoji_sr.json` ili `accents_bs.json`. Engleski ima jedan skup za sva tri izgovora: `user_en.json`, `emoji_en.json`, `accents_en.json` i tako dalje. Datoteka bez oznake vrijedi za sve jezike. Dok Laprdus govori nekim jezikom, prvo dolaze unosi iz datoteke tog jezika, zatim oni iz datoteke za sve jezike, a vaši unosi uvijek dolaze prije ugrađenih, pa vaš unos za neku riječ ima prednost pred Laprdusovim vlastitim izgovorom te riječi (do inačice 2.0 ugrađeni su išli prvi, pa vaš unos za riječ koju Laprdus već zna nije djelovao). U Laprdus Konfiguratoru datoteku birate popisom Jezik pokraj vrste rječnika (vidi [5.6](#56-uređivanje-rječnika-na-windowsu-laprdus-konfigurator)); Android aplikacija i aplikacija za iPhone, iPad i Mac nude isti izbor u svojim uređivačima rječnika.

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

**grapheme (tekst koji se zamjenjuje):**

- Čita se točno kako je napisan, znak po znak. Znakovi poput `+`, `.`, `(`, `)`, `*` i `?` nemaju posebno značenje, pa se mogu zamijeniti i `C++`, `.NET` ili `(R)`

**caseSensitive (razlikovanje velikih i malih slova):**

- `false` (zadano): "Facebook", "facebook", "FACEBOOK" će svi biti zamijenjeni
- `true`: Samo točno podudaranje će biti zamijenjeno

**wholeWord (samo cijela riječ):**

- `true` (zadano): Zamjenjuje samo kada je tekst cijela riječ
  - "TV" u "TV program" će biti zamijenjeno
  - "TV" u "Latvija" neće biti zamijenjeno (jer je dio veće riječi)
  - "OK" u "šok" neće biti zamijenjeno: č, ć, đ, š, ž i slova svih pisama dio su riječi, a unos koji završava na č ili ć zamjenjuje se i ispred razmaka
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

Laprdus dolazi s ugrađenim rječnikom slovkanja brojeva, interpunkcije i simbola (nazivi su hrvatski; na slovenskom Laprdus ima vlastite nazive: *ena, dva, pika, vejica, podpičje, vprašaj, klicaj, oklepaj, zaklepaj, poševnica, afna, lojtra, zvezdica, enačaj* ..., a na engleskom engleske, ovisno o izgovoru: *period* ili *full stop*, *exclamation point* ili *exclamation mark*, *number sign* ili *hash*). Slova se imenuju ovako:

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
- **Jezik:** *Svi jezici*, ili hrvatski, srpski, bosanski, slovenski, poljski, španjolski odnosno engleski ako unos vrijedi samo za jedan jezik (slovenski i engleski unos pišu se svojim zapisom, vidi [5.11](#511-naglasni-rječnik-accentsjson)); u naglasnom rječniku jednog jezika polje pokazuje taj jezik i ne može se promijeniti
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
- Bilješku, ili unos koji privremeno ne želite, možete pretvoriti u komentar: `//` do kraja retka ili `/* ... */`. Laprdus komentare preskače. Kad rječnik spremite iz uređivača rječnika, datoteka se zapisuje iznova, bez komentara

**Korak 4: Spremite datoteku**

- **Obavezno** spremite datoteku s **UTF-8 kodiranjem** (za podršku hrvatskih znakova)
- **Windows Notepad:** Datoteka > Spremi kao > Encoding: UTF-8
- **Linux:** Većina editora automatski koristi UTF-8
- Datoteku `settings.json` koju ne može pročitati (na primjer spremljenu kao „Unicode”, odnosno UTF-16) Laprdus ostavlja kakva jest i govori sa zadanim postavkama dok je ne spremite kao UTF-8. Novu datoteku sa zadanim postavkama stvara samo kad datoteke nema

**Korak 5: Primijenite promjene**

- **Windows SAPI5:** Ništa: SAPI5 glasovi promijenjeni, novi ili obrisani rječnik (kao i `settings.json`) primijete sami pri sljedećem izgovoru
- **NVDA:** Ništa: dodatak promijenjeni, novi ili obrisani rječnik primijeti sam pri sljedećem izgovoru; ako se promjena ne čuje, prijeđite na drugi sintetizator pa se vratite na Laprdus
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

Formantni glasovi (Zvonko, Stojan, Mirsad i pjevački glasovi) sami određuju mjesto naglaska, dužinu i ton svake riječi: prvo iz naglasnih znakova u tekstu, zatim iz ugrađenog leksikona, pa po pravilima za nastavke i vrste riječi (posuđenice i izvedenice s dugim zadnjim slogom osnove, glagoli s prefiksom, glagoli na -ovati), a ako ništa ne pogodi, naglasak ide na prvi slog. Engleske riječi i imena čitaju se glasovima našeg jezika (*Croatian* kao *kro-a-ti-an*), ali s naglaskom na slogu na kojem ga ima engleski (*Croàtian*, *Ábleton*, *compùter*) i bez uzlaznog tona naših riječi; riječ pisana s velikim slovom u sredini čita se kao njezini dijelovi (*ElevenLabs* kao *Eleven Labs*). Riječ koja tako ispadne krivo može se ispraviti u naglasnom rječniku, i to ne samo jedan njezin oblik: unos može pokriti cijelu osnovu, popis oblika ili cijeli glagol sa svim licima i vremenima. Snimljeni glasovi (Josip i izvedeni) naglasak određuju na isti način i koriste isti rječnik; rječnik vrijedi za odabrani jezik, kojim god glasom se govori.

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
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` ili `en` ograničava unos na taj jezik, kojim god glasom se govori (`en` je engleski u sva tri izgovora, `en_us`, `en_gb` i `en_au` samo jedan izgovor); bez toga vrijedi za sve jezike osim španjolskog i engleskog, koji koriste samo unose u kojima su navedeni (španjolski samo riječi, s jednim apostrofom ispred naglašenog samoglasnika: `v'ideo`; za engleski vidi niže).
- `comment`: bilješka za vas, Laprdus je ne čita.

#### Slovenski unosi

Slovenski naglasak nema tonova, pa se slovenski unos (`"language": "sl"`) piše drukčije: riječ se napiše onako kako se izgovara, znakovima slovenskih rječnika (SSKJ, Slovenski pravopis):

| Znak | Značenje |
|------|----------|
| `á í ú ŕ` | dugi naglašeni samoglasnik (`ŕ` slogotvorno r) |
| `é ó` | dugi naglašeni uski (zatvoreni) e, o: *mésto*, *góra* |
| `ê ô` | dugi naglašeni široki (otvoreni) e, o: *člôvek*, *ôkno* |
| `à è ì ò ù` | kratki naglašeni samoglasnik (e i o široki): *bràt*, *pès*, *otròk* |
| `ə` | poluglas pisan slovom e: *vétər*; naglašen `ə̀` ili `'ə` (*p'əs*) |
| `w` | l koje se izgovara [u̯]: *bíw*, *délaw*; obično `l` slijedi pravila |
| `'` i `:` | ASCII zamjena: `'` ispred naglašenog samoglasnika, `:` iza dugog (`m'é:sto` = *mésto*) |
| `*` | na kraju: osnova, vrijedi i za oblike s do pet slova više (`d'é:la*` pokriva *délal, délala, délajo*) |
| `\|` | `osnova\|nastavak\|nastavak`: po jedan točan oblik, naglasni znakovi mogu biti i u nastavku |
| `=` | `pisanje=izgovor`, kad se izgovor ne može pročitati natrag u pisanje (`hotel=hotél`) |

Primjer: `{ "word": "člôvek", "language": "sl" }`, `{ "word": "govor'i:ti", "language": "sl" }`, `{ "word": "d'é:la*", "language": "sl" }`. Glagolski unosi (`verb`) na slovenskom ne postoje; unos bez jezika vrijedi i za slovenski kad se može pročitati u ovom zapisu.

#### Engleski unosi

Engleski se ispravlja unosima za cijele riječi, u `accents_en.json` ili s poljem `language`; glagoli, osnove i popisi oblika za engleski ne postoje. Engleski unos je riječ, znak `=` i njezin izgovor, po jedan znak za svaki glas, s `'` ispred naglašenog samoglasnika i `%` ispred samoglasnika sa sporednim naglaskom. Samoglasnici se zovu po riječima leksičkih skupova J. C. Wellsa (*Accents of English*, 1982), pa jedan unos vrijedi za sva tri izgovora: Laprdus iz njega tvori samoglasnike svakog izgovora, a `r` napisan ondje gdje ga ima američki engleski u britanskom i australskom se ne izgovara kad iza njega nema samoglasnika. START se piše `Ar`, NORTH i FORCE `Or`, NURSE `3r`, završetak riječi *letter* `@r`. Unos bez `'` ili sa znakom kojeg zapis nema preskače se; unos možete poslušati s `laprdus -L en-US "tomato"`. Riječ čiji se izgovori razlikuju na način koji skupovi ne obuhvaćaju dobiva unos za jedan izgovor:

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

Točan oblik ima prednost pred osnovom, dulja osnova pred kraćom, a vaš unos pred ugrađenim. Naglasni znakovi napisani u samom tekstu, ili u zamjeni glavnog rječnika (`telèfon`), imaju prednost pred svime.

Neispravan unos (bez naglasnog znaka, s dva naglaska, s nepoznatim slovom ili nepoznatom vrstom glagola) preskače se, a ostali vrijede. Na naredbenoj liniji `laprdus -w` ispisuje koliko je unosa prihvaćeno i što je bilo krivo s prvim odbijenim; NVDA dodatak to upisuje u svoj dnevnik. Rezultat možete odmah čuti:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**Uređivanje:** naglasni rječnik uređuje se kao i ostali rječnici: u Laprdus Konfiguratoru na Windowsu (gumb **Rječnici...**, vrsta rječnika *Naglasni rječnik*, vidi [5.6](#56-uređivanje-rječnika-na-windowsu-laprdus-konfigurator)), u Android aplikaciji ([5.7](#57-uređivanje-rječnika-na-androidu)) i u aplikaciji za iPhone, iPad i Mac (kartica Rječnici, vrsta *Naglasni rječnik*). Svaki unos ima polja Unos, Vrsta unosa (riječ ili glagol), Jezik i Komentar, a uređivač ga provjerava istim pravilima kojima ga Laprdus čita, pa neispravan unos ne može biti spremljen. Datoteku možete i dalje uređivati ručno ([5.8](#58-ručno-uređivanje-json-datoteka-napredno)); aplikacije na Androidu i Appleu čitaju je iz istog direktorija kao ostale rječnike kad su korisnički rječnici uključeni.

## 6. Glasovi

### 6.1 Dostupni glasovi

Laprdus uključuje sedamnaest glasova - jedan osnovni, tri izvedena, tri formantna i deset pjevajućih. **Glas govori jezike u kojima ima ime.** Formantni glasovi Zvonko, Stojan i Mirsad govore svih sedam jezika, engleski u svakom od tri izgovora, i u svakom imaju svoje ime (Zvonko je na srpskom Milorad, na bosanskom Senad, na slovenskom Boštjan, na poljskom Janusz, na španjolskom Mateo, a na engleskom Michael; Stojan je na hrvatskom Krešimir, na bosanskom Enes, na slovenskom Matjaž, na poljskom Franciszek, na španjolskom Gabriel, a na engleskom John; Mirsad je na hrvatskom Ante, na srpskom Aleksandar, na slovenskom Jernej, na poljskom Piotr, na španjolskom Rafael, a na engleskom Chris), pjevajući glasovi govore sve osim španjolskog i engleskog pod istim imenima, a osnovni i izvedeni glasovi hrvatski, srpski i bosanski; kad se od glasa zatraži jezik koji ne govori (slovenski, poljski ili engleski tekst uz Josipa), taj tekst izgovara Zvonko. Glas određuje samo zvuk; jezik (hrvatski, srpski, bosanski, slovenski, poljski, španjolski ili engleski) određuje pravila izgovora, naglasni rječnik, brojevne riječi (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) i nazive slova pri slovkanju, a bira se odvojeno od glasa, na svakoj platformi na svoj način (vidi [6.3](#63-odabir-glasa)). *Izvorni jezik* u tablici jezik je kojim glas govori kad se ništa drugo ne zatraži; nijednom glasu slovenski, poljski, španjolski ni engleski nije izvorni jezik. Španjolski je latinoamerički španjolski u prvoj inačici, koju izvorni govornici još nisu provjerili. **Zadani glas je Zvonko**, na svim platformama i za sve jezike. Oznaka glasa (u stupcu Oznaka) piše se bez dijakritičkih znakova namjerno, da se glasovi sigurno registriraju na svakoj platformi; oznake iz prijašnjih inačica (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) i dalje vrijede u spremljenim postavkama i skriptama. Glas Vlado iz prijašnjih inačica uklonjen je: gdje je bio odabran (`vlado`), govori Josip.

| Glas | Oznaka | Vrsta | Izvorni jezik | Opis |
|------|--------|-------|---------------|------|
| **Josip** | `josip` | Osnovni | Hrvatski | Muški glas normalne visine. |
| **Detence** | `detence` | Izvedeni | Hrvatski | Dječji glas. Izveden iz glasa Josip s povišenom visinom. |
| **Baba** | `baba` | Izvedeni | Hrvatski | Stariji ženski glas. Izveden iz glasa Josip s blago povišenom visinom. |
| **Đedo** | `djedo` | Izvedeni | Srpski | Stariji muški glas. Izveden iz glasa Josip sa sniženom visinom. |
| **Zvonko** | `zvonko` | Formantni | Hrvatski | Muški glas. Govor nastaje pravilima, bez snimaka. Zadani glas. |
| **Stojan** | `stojan` | Formantni | Srpski | Muški glas, dublji i tamniji. Govor nastaje pravilima, bez snimaka. |
| **Mirsad** | `mirsad` | Formantni | Bosanski | Muški glas, viši i melodičniji. Govor nastaje pravilima, bez snimaka. |
| **Orguljaš - Vila Velebita** | `orguljas` | Pjevajući | Hrvatski | Zvonko za orguljama: pjeva *Vilu Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Pjevajući | Hrvatski | Zvonko kao cijela klapa: pjeva *Vilu Velebita*. |
| **Lika Velebit** | `lika_velebit` | Pjevajući | Hrvatski | Zvonko pjeva svojim glasom, u svojoj visini: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Pjevajući | Srpski | Stojan kao truba: pjeva *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Pjevajući | Srpski | Stojan kao harmonika: pjeva *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Pjevajući | Srpski | Stojan pjeva svojim glasom: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Pjevajući | Bosanski | Mirsad pjeva sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Pjevajući | Bosanski | Mirsad kao saz: pjeva *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Pjevajući | Bosanski | Mirsad pjeva svojim glasom: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Pjevajući | Hrvatski | Zvonko svojim glasom pjeva bećarac: svaki deseterački dvostih sjeda na napjev. |

### 6.2 Osnovni i izvedeni glasovi

**Osnovni glas** (Josip) koristi fizičke snimke fonema - stvarne zvučne zapise govornika. Snimke se spajaju period po period, pa se brzina, visina, naglasak riječi i rečenična melodija (ista kao kod formantnih glasova) dobivaju bez naknadne obrade zvuka i bez klikova na spojevima.

**Izvedeni glasovi** (Detence, Baba, Đedo) koriste iste zvučne zapise kao osnovni glas, ali s prilagođenom visinom glasa:

- **Detence** koristi Josipove foneme s visinom 1.5x (viši glas)
- **Baba** koristi Josipove foneme s visinom 1.2x (blago viši glas)
- **Đedo** koristi Josipove foneme s visinom 0.75x (niži glas)

Osnovni i izvedeni glasovi govore hrvatski, srpski i bosanski: Josip na srpskom kaže *hiljada* i slovka *lje*, Đedo na hrvatskom *tisuća* i *elj*. Nisu namijenjeni slovenskom, poljskom, španjolskom ni engleskom: kad je odabran jedan od njih, umjesto njih govori Zvonko (Boštjan, Janusz, Mateo, Michael).

**Formantni glasovi** (Zvonko, Stojan, Mirsad) ne koriste snimke. Govor se u cijelosti računa pravilima, kao kod klasičnih formantnih sintetizatora: iz teksta se određuju glasovi, naglasak i rečenična intonacija, a zatim se zvuk stvara formantnim sintetizatorom. Zato ovi glasovi:

- ne trebaju datoteke s glasovnim podacima
- ostaju čisti i razumljivi pri vrlo velikim brzinama, jer se brzina i visina ne dobivaju naknadnom obradom zvuka
- imaju rečeničnu intonaciju (izjava, pitanje, zarez, usklik)
- brojeve izgovaraju, kao i svi glasovi, prema odabranom jeziku (hrvatski: *tisuća*, *milijun*; srpski: *hiljada*, *milion*, *dvesta*; bosanski: *hiljada*, *milion*, *dvjesto*; slovenski: *tisoč*, *milijon*, *dvesto*, *enaindvajset*; poljski: *tysiąc*, *milion*, *dwadzieścia jeden*; španjolski: *mil*, *millón*, *veintiuno*; engleski: *thousand*, *million*, a u britanskom i australskom *one hundred and five*)

Ako formantni glas neku riječ naglasi na pogrešnom slogu, naglasak možete zadati u rječniku izgovora uobičajenim naglasnim znakovima, na primjer `telèfon`, `gláva`, `kȕća` ili `grȃd`.

**Pjevajući glasovi** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit i Bećarac Zvonkovim glasom, Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska i Solunac Stojanovim, Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu i Sarajevo Bembaša Mirsadovim) su formantni glasovi koji tekst ne govore nego pjevaju, kao što su to činili pjevajući glasovi klasičnih sintetizatora i stolnih računala. Svaki slog dobiva jednu notu narodne pjesme (Zvonkovi glasovi pjevaju *Vilu Velebita*, Stojanovi *Kreće se lađa francuska*, Mirsadovi *Kad ja pođoh na Bembašu*), na onom od svojih pet jezika (hrvatski, srpski, bosanski, slovenski, poljski) koji je odabran; prva kitica pjesme točno sjeda na melodiju, a svaki drugi tekst pjeva se na istu melodiju, slog po slog, iz početka sa svakom novom rečenicom koju program pošalje. Brzina govora određuje tempo, visina transponira pjesmu, a intonacija određuje dubinu vibrata (0% ga isključuje). Umjesto grkljana svaki glas ima svoj "instrument": orgulje s odjekom crkve, klapu od nekoliko glasova s basom oktavu niže, trubu, dvije harmonikaške piskove ugođene za nekoliko centa različito, sevdalijski glas sa širokim vibratom i saz s tremolom. Lika Velebit, Solunac i Sarajevo Bembaša pjevaju običnim glasom Zvonka, Stojana i Mirsada, bez instrumenta i odjeka, a pjesma im je prenesena u visinu u kojoj inače govore.

### 6.3 Odabir glasa

#### Windows SAPI5

SAPI5 nudi svaki Laprdus glas jednom za svaki jezik kojim govori, ukupno 89 glasova, a svaki se zove Laprdus, pa ime glasa na tom jeziku i jezik: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian i tako dalje. SAPI5 glas bira i glas i jezik; Laprdus Konfigurator nema odabir glasa, a njegove postavke vrijede za sve njih. Zadani glas je Zvonko.

1. Otvorite Upravljačku ploču
2. Odaberite "Olakšani pristup" > "Prepoznavanje govora" > "Tekst u govor"
3. U padajućem izborniku "Odabir glasa" odaberite željeni glas i jezik, na primjer Laprdus Krešimir - Croatian ili Laprdus Boštjan - Slovenian
4. Kliknite "Primijeni"

#### NVDA

**Metoda 1: Postavke govora**
1. Otvorite NVDA izbornik (NVDA tipka + N)
2. Odaberite Opcije > Postavke > Govor
3. U padajućem izborniku "Glas" odaberite željeni glas (popis pokazuje glasove jezika odabranog u izborniku "Jezik", pod imenima koja u njemu imaju; u izborniku "Jezik" su hrvatski, srpski, bosanski, slovenski, poljski, španjolski i tri engleska)
4. Pritisnite "U redu" ili "Primijeni"

**Metoda 2: Brzi prsten postavki**
1. Pritisnite Control + NVDA tipka + strelica lijevo/desno za promjenu glasa
2. Ili koristite Control + NVDA tipka + V za otvaranje dijaloga za odabir glasa

#### Linux (Speech Dispatcher)

Speech Dispatcher svaki glas navodi za svaki jezik kojim govori, pod imenom koje u njemu ima (Stojan je pod hrvatskim naveden kao Krešimir), a glas se može odabrati bilo kojim od svojih imena. Jezik zahtjeva (`-l`) određuje jezik, a glas (`-y`) ostaje onaj koji ste odabrali; bez odabranog glasa govori Zvonko, na svakom jeziku. Engleski su tri jezika, `en-US`, `en-GB` i `en-AU`; sam `-l en` je engleski postavljen kao `english` pod `voice` u `settings.json`, inače izgovor regije sustava kad je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače američki. Simbolički glasovi isti su za sve jezike: MALE1 je Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; na slovenskom, poljskom, španjolskom i engleskom, kojima snimljeni glasovi ne govore, umjesto njih govori Zvonko.

```bash
# Lista dostupnih glasova
spd-say -o laprdus -L

# Korištenje određenog glasa (govori svoj izvorni jezik)
spd-say -o laprdus -y Josip "Tekst na hrvatskom"
spd-say -o laprdus -y Đedo "Tekst na srpskom"

# Bilo koji glas na bilo kojem jeziku
spd-say -o laprdus -l sr -y Zvonko "Zvonko govori srpski"
spd-say -o laprdus -l hr -y Đedo "Đedo govori hrvatski"
spd-say -o laprdus -l bs "Zvonko govori bosanski"
spd-say -o laprdus -l sl "Zvonko govori slovensko"
spd-say -o laprdus -l en-GB -y John "John speaks British English"
```

Za trajnu promjenu u Orca čitaču ekrana:
1. Otvorite Orca postavke (Insert+Razmaknica)
2. Na kartici "Voice" odaberite željeni glas iz padajućeg izbornika; jezik kojim govori određuje jezik koji Orca traži

#### Android

Laprdus sustavu nudi svaki glas pod svakim jezikom kojim govori (89 glasova sustava: Josip i glasovi izvedeni iz njega nisu ponuđeni pod slovenskim, poljskim, španjolskim i engleskim, a pjevajući pod španjolskim i engleskim). Jezik koji zatraži TalkBack ili druga aplikacija određuje jezik, a glas ostaje onaj odabran u aplikaciji; zadani je Zvonko.

1. Otvorite Laprdus aplikaciju
2. Dodirnite "Laprdus postavke"
3. U odjeljku "Glas" dodirnite **"Glas"**
4. Odaberite željeni glas s popisa
5. Postavka **"Jezik"** prikazuje jezik kojim Laprdus govori. Kad je jezik uređaja jedan od onih koje Laprdus govori (engleski u izgovoru regije uređaja: SAD, Ujedinjeno Kraljevstvo ili Australija, a engleski druge regije u najbližem od tri), govori se taj jezik, u aplikaciji i u TalkBacku, a postavka to pokazuje i ne da se mijenjati; drugi jezik odaberete tako da uključite "Prisilno koristi jezik" (u odjeljku "Aplikacije i čitači zaslona") i zatim odaberete jezik: tada se njime govori svugdje, koji god jezik aplikacije zatražile. Kad jezik uređaja nije jedan od njih, govori se odabrani jezik

Za promjenu zadanog glasa u sustavu:
1. Otvorite Postavke > Pristupačnost > Tekst u govor
2. Dodirnite ikonu zupčanika pored "Laprdus TTS"
3. Odaberite željeni glas

#### Apple (iPhone, iPad i Mac)

U Izgovorenom sadržaju (iOS: Postavke > Pristupačnost > Izgovoreni sadržaj > Glasovi; macOS: Postavke sustava > Pristupačnost > Izgovoreni sadržaj > Glas sustava > Upravljaj glasovima) i u VoiceOverovim postavkama glasa svaki je Laprdusov glas naveden pod svakim jezikom kojim govori, pod imenom koje u njemu ima; stavka koju odaberete bira i glas i jezik. Michael, John i Chris (Zvonko, Stojan i Mirsad) navedeni su pod američkim, britanskim i australskim engleskim. U aplikaciji Laprdus izbornik "Glas" bira glas, a izbornik "Jezik" jezik za govor u samoj aplikaciji. Zadani glas je Zvonko.

---

## 7. Uklanjanje (deinstalacija)

### 7.1 Windows SAPI5

Laprdus se s Windows sustava uklanja putem standardnog Windows programa za uklanjanje.

#### Metoda 1: Putem Upravljačke ploče

1. Otvorite Upravljačku ploču (pritisnite tipku Windows, upišite "Upravljačka ploča" i pritisnite Enter)
2. Odaberite "Programi" > "Programi i značajke"
3. U popisu programa pronađite "Laprdus" strelicom dolje
4. Pritisnite Enter ili kliknite "Deinstaliraj"
5. Potvrdite uklanjanje kada se pojavi upit

#### Metoda 2: Putem Windows postavki

1. Otvorite Postavke (tipka Windows + I)
2. Odaberite "Aplikacije" > "Instalirane aplikacije"
3. Pronađite "Laprdus" u popisu
4. Kliknite na tri točkice ili pritisnite Enter i odaberite "Deinstaliraj"
5. Potvrdite uklanjanje

Program za uklanjanje automatski briše:
- Sve datoteke iz instalacijskog direktorija (`C:\Program Files\Laprdus`)
- Registracijske ključeve za SAPI5 glasove
- Prečace iz Start izbornika
- Prečac s radne površine (ako je bio stvoren)

### 7.2 NVDA dodatak

Za uklanjanje Laprdus dodatka iz NVDA čitača ekrana:

1. Otvorite NVDA izbornik (NVDA tipka + N)
2. Strelicom dolje pronađite "Alati" i pritisnite Enter
3. Odaberite "Upravljanje dodacima" i pritisnite Enter
4. U popisu dodataka strelicom dolje pronađite "Laprdus"
5. Tipkom Tab pronađite gumb "Ukloni" i pritisnite Enter
6. Potvrdite uklanjanje
7. Ponovno pokrenite NVDA kada se to zatraži

NVDA će automatski ukloniti sve datoteke dodatka iz korisničkog direktorija.

### 7.3 Linux

#### Debian i Ubuntu

Pokrenite sljedeću naredbu u terminalu:

```bash
sudo dpkg -r laprdus
```

Ili alternativno:

```bash
sudo apt remove laprdus
```

Ovo automatski:
- Uklanja biblioteku `/usr/lib/liblaprdus.so` i pripadajuće simboličke veze
- Uklanja naredbeni program `/usr/bin/laprdus`
- Uklanja glasovne podatke iz `/usr/share/laprdus/`
- Uklanja Speech Dispatcher modul (`sd_laprdus`) i njegovu konfiguraciju
- Uklanja Laprdus konfiguraciju iz `/etc/speech-dispatcher/speechd.conf`
- Ponovno pokreće Speech Dispatcher servis
- Ažurira predmemoriju biblioteka (`ldconfig`)

Za potpuno čišćenje, uključujući konfiguracijske datoteke:

```bash
sudo dpkg --purge laprdus
```

#### Fedora

Pokrenite sljedeću naredbu u terminalu:

```bash
sudo dnf remove laprdus
```

Ili alternativno:

```bash
sudo rpm -e laprdus
```

Ako ste instalirali i razvojni paket:

```bash
sudo dnf remove laprdus laprdus-devel
```

Ovo automatski uklanja iste datoteke i konfiguracije kao i za Debian/Ubuntu sustave.

#### Arch Linux

Pokrenite sljedeću naredbu u terminalu:

```bash
sudo pacman -R laprdus
```

Za uklanjanje zajedno s ovisnostima koje nisu potrebne drugim paketima:

```bash
sudo pacman -Rs laprdus
```

#### Ručna instalacija (iz tarball arhive)

Ako ste Laprdus instalirali iz tarball arhive, koristite instalirani skript za uklanjanje:

```bash
sudo /usr/local/share/laprdus/uninstall.sh
```

Ako ste pri instalaciji koristili prilagođeni prefiks (npr. `/usr`), skript se nalazi na odgovarajućoj lokaciji:

```bash
sudo /usr/share/laprdus/uninstall.sh
```

Skript za uklanjanje automatski:
- Uklanja biblioteku, naredbeni program i glasovne podatke
- Uklanja Speech Dispatcher modul i konfiguraciju
- Uklanja Laprdus konfiguraciju iz `/etc/speech-dispatcher/speechd.conf`
- Uklanja konfiguraciju za učitavanje biblioteke iz `/etc/ld.so.conf.d/laprdus.conf` (ako postoji)
- Ažurira predmemoriju biblioteka (`ldconfig`)

#### Instalacija iz izvornog koda

Ako ste Laprdus instalirali putem `cargo xtask install`, uklonite ga skriptom iz izvornog koda, kojoj se navodi prefiks instalacije (zadani je `/usr/local`):

```bash
sudo installers/linux/tarball/uninstall.sh /usr/local
```

### 7.4 Android

Za uklanjanje Laprdus aplikacije s Android uređaja:

1. Otvorite Postavke na svom uređaju
2. Odaberite "Aplikacije" (ili "Upravljanje aplikacijama")
3. Pronađite "Laprdus" u popisu instaliranih aplikacija
4. Dodirnite "Deinstaliraj"
5. Potvrdite uklanjanje

Alternativno:

1. Pronađite ikonu Laprdus aplikacije u ladici aplikacija
2. Dugo pritisnite ikonu
3. Povucite na opciju "Deinstaliraj" ili odaberite "Deinstaliraj" iz izbornika

Android automatski uklanja sve podatke aplikacije, uključujući postavke i korisničke rječnike.

**Napomena:** Ako je Laprdus bio postavljen kao zadani TTS, Android će automatski prebaciti na drugi dostupni sintetizator.

### 7.5 Brisanje korisničkih postavki i rječnika

Uklanjanje Laprdusa **ne briše** korisničke postavke i rječnike na Windows i Linux sustavima. Ako želite potpuno ukloniti sve tragove Laprdusa, ručno izbrišite sljedeće direktorije:

**Windows:**

1. Pritisnite tipke Windows+R
2. Upišite: `%APPDATA%\Laprdus`
3. Pritisnite Enter
4. Izbrišite mapu `Laprdus` (ili sve datoteke unutar nje)

Ovaj direktorij sadrži korisničke rječnike (`user.json`, `spelling.json`, `emoji.json`, `accents.json` i one pojedinih jezika, npr. `user_sl.json`) i postavke (`settings.json`).

**Linux:**

Pokrenite sljedeću naredbu u terminalu:

```bash
rm -rf ~/.config/Laprdus
```

Ovaj direktorij sadrži korisničke rječnike i postavke.

**Android:**

Na Androidu se svi podaci aplikacije automatski brišu prilikom deinstalacije. Nije potrebna dodatna akcija.

**Napomena:** Ako planirate ponovno instalirati Laprdus, možda ćete htjeti sačuvati korisničke rječnike jer sadrže vaše prilagodbe izgovora.

---

## 8. Rješavanje problema

### 8.1 Česti problemi

#### Nema zvuka

1. Provjerite je li Laprdus odabran kao aktivni sintetizator
2. Provjerite da glasnoća nije postavljena na 0
3. Provjerite sistemsku glasnoću računala
4. Ponovno pokrenite program koji koristite

#### Laprdus je vidljiv na popisu Android sintetizatora, ali ne govori

Ovaj problem je zabilježen na Honor uređajima (MagicOS), a moguć je i na Huawei
(EMUI) te drugim uređajima s agresivnim upravljanjem aplikacijama.

1. Ažurirajte Laprdus na najnoviju verziju (ispravak je uključen od builda 9)
2. Ponovno odaberite Laprdus kao željeni sintetizator:
   **Postavke > Pristupačnost > Tekst-u-govor** (naziv se može razlikovati
   ovisno o uređaju), zatim provjerite radi li opcija "Poslušaj primjer"
3. Na Honor/Huawei uređajima isključite automatsko upravljanje pokretanjem
   aplikacije:
   - **Postavke > Aplikacije > Pokretanje aplikacija** > Laprdus > isključite
     **"Upravljaj automatski"** te uključite sve tri opcije: **Automatsko
     pokretanje**, **Sekundarno pokretanje** i **Izvođenje u pozadini**
   - **Postavke > Baterija > Optimizacija baterije** > Laprdus > odaberite
     **"Ne dopusti"** (ne optimiziraj)
4. Ponovno pokrenite uređaj i provjerite govor

#### Govor je prebrz ili prespor

Podesite brzinu govora:
- U NVDA: NVDA tipka + N > Opcije > Postavke > Govor > Brzina
- Na Androidu: Otvorite Laprdus aplikaciju i podesite klizač brzine u Laprdus postavkama, ili brzinu govora u TalkBacku
- Na iPhoneu, iPadu i Macu: klizač brzine u Laprdus postavkama ili brzina govora VoiceOvera
- U naredbenom programu: koristite opciju `-r`

#### NVDA ne pronalazi Laprdus

1. Provjerite je li dodatak ispravno instaliran (NVDA izbornik > Alati > Upravitelj dodataka)
2. Ponovno pokrenite NVDA
3. Provjerite da dodatak nije onemogućen

#### Speech Dispatcher ne radi na Linuxu

1. Provjerite je li Laprdus modul instaliran:
   ```bash
   spd-say -O
   ```

2. Provjerite konfiguraciju:
   ```bash
   grep laprdus /etc/speech-dispatcher/speechd.conf
   ```

3. Ponovno pokrenite Speech Dispatcher:
   ```bash
   systemctl --user restart speech-dispatcher
   ```

### 8.2 Dijagnostički zapisnici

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

### 8.3 Kontakt i podrška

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

### 8.4 Podaci drugih autora

Laprdus je slobodan program pod licencom GNU GPL v3. Naglasak engleskih riječi formantni i snimljeni glasovi uzimaju iz tablice izrađene iz izgovornog rječnika Sveučilišta Carnegie Mellon (CMU Pronouncing Dictionary), čija licenca traži da se uz program navede ova obavijest:

> Copyright (C) 1993-2015 Carnegie Mellon University. All rights reserved.
>
> Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
>
> 1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer. The contents of this file are deemed to be source code.
> 2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.
>
> This work was supported in part by funding from the Defense Advanced Research Projects Agency, the Office of Naval Research and the National Science Foundation of the United States of America, and by member companies of the Carnegie Mellon Sphinx Speech Consortium. We acknowledge the contributions of many volunteers to the expansion and improvement of this dictionary.
>
> THIS SOFTWARE IS PROVIDED BY CARNEGIE MELLON UNIVERSITY "AS IS" AND ANY EXPRESSED OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL CARNEGIE MELLON UNIVERSITY NOR ITS EMPLOYEES BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

Naglasak slovenskih riječi glasovi uzimaju iz tablica izrađenih iz dvaju slovenskih rječnika, oba pod licencom Creative Commons Imenovanje-Dijeli pod istim uvjetima 4.0 (CC BY-SA 4.0):

- Sloleks 3.1, leksikon oblika slovenskih riječi (Centar za jezične resurse i tehnologije Sveučilišta u Ljubljani, CJVT; CLARIN.SI, http://hdl.handle.net/11356/2080);
- OptiLEX, Slovar izgovarjav (Jerneja Žganec Gros, Tanja Mirtič, Miroslav Romih, Kozma Ahačič; ZRC SAZU, Inštitut za slovenski jezik Frana Ramovša, Ljubljana 2022, DOI 10.3986/9789610506720).

Tablice se nalaze u izvornom kodu programa (`src/common/languages/sl/tables/`), a način na koji su izrađene opisan je u dokumentaciji za razvoj.

Koja ekavska ili ikavska riječ odgovara kojoj ijekavskoj (*mleko*, *mliko*, *mlijeko*) glasovi uzimaju iz tablice izrađene iz leksikona hrLex 1.3 i srLex 1.3 (Nikola Ljubešić; CLARIN.SI, http://hdl.handle.net/11356/1232 i http://hdl.handle.net/11356/1233), pod licencom CC BY-SA 4.0. Tablica je u `src/common/languages/hr/tables/jat.txt`.

Naglasak čestih hrvatskih, srpskih i bosanskih riječi glasovi uzimaju iz tablice izrađene iz snimaka govora u hrvatskom i srpskom parlamentu ParlaSpeech 3.0 (Nikola Ljubešić, Peter Rupnik, Ivan Porupski, Taja Kuzman Pungeršek, Danijel Koržinek, Matyáš Kopp; CLARIN.SI, http://hdl.handle.net/11356/1833), iz leksikona hrLex 1.3 i srLex 1.3 te iz srpskohrvatskih natuknica engleskoga Wikirječnika (https://en.wiktionary.org, preko https://kaikki.org), sve pod licencom CC BY-SA 4.0, a uspoređena je sa Školskim rječnikom hrvatskoga jezika i Hrvatskim jezičnim portalom. Tablica je u `src/common/languages/hr/tables/stress.txt`, pod istom licencom.

---

Zadnja izmjena: kolovoz 2026.

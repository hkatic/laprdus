# Laprdus - Korisničko uputstvo

Verzija 2.0

---

## Sadržaj

1. [Uvod](#1-uvod)
    - [1.1 Šta je Laprdus?](#11-šta-je-laprdus)
    - [1.2 Kome je Laprdus namenjen?](#12-kome-je-laprdus-namenjen)
    - [1.3 Podržane platforme](#13-podržane-platforme)
    - [1.4 Mogućnosti](#14-mogućnosti)
2. [Instalacija](#2-instalacija)
    - [2.1 Windows SAPI5](#21-windows-sapi5)
    - [2.2 NVDA dodatak](#22-nvda-dodatak)
    - [2.3 Linux](#23-linux)
    - [2.4 Android](#24-android)
3. [Upotreba](#3-upotreba)
    - [3.1 Osnovna upotreba](#31-osnovna-upotreba)
    - [3.2 Komandna linija (Linux i Windows)](#32-komandna-linija-linux-i-windows)
    - [3.3 NVDA podešavanja](#33-nvda-podešavanja)
    - [3.4 Android aplikacija](#34-android-aplikacija)
4. [Podešavanja](#4-podešavanja)
    - [4.1 Brzina govora](#41-brzina-govora)
    - [4.2 Visina glasa](#42-visina-glasa)
    - [4.3 Jačina](#43-jačina)
    - [4.4 Pauze](#44-pauze)
    - [4.5 Način čitanja brojeva](#45-način-čitanja-brojeva)
    - [4.6 Intonacija](#46-intonacija)
    - [4.7 Sricanje](#47-sricanje)
    - [4.8 Laprdus konfigurator (Windows)](#48-laprdus-konfigurator-windows)
    - [4.9 Kvalitet glasa](#49-kvalitet-glasa)
    - [4.10 Glasovne oznake](#410-glasovne-oznake)
    - [4.11 SSML](#411-ssml)
5. [Rečnici](#5-rečnici)
    - [5.1 Vrste rečnika](#51-vrste-rečnika)
    - [5.2 Lokacije datoteka rečnika](#52-lokacije-datoteka-rečnika)
    - [5.3 Glavni rečnik (user.json)](#53-glavni-rečnik-userjson)
    - [5.4 Rečnik sricanja (spelling.json)](#54-rečnik-sricanja-spellingjson)
    - [5.5 Rečnik emodžija (emoji.json)](#55-rečnik-emodžija-emojijson)
    - [5.6 Uređivanje rečnika na Windowsu](#56-uređivanje-rečnika-na-windowsu-laprdus-konfigurator)
    - [5.7 Uređivanje rečnika na Androidu](#57-uređivanje-rečnika-na-androidu)
    - [5.8 Ručno uređivanje JSON datoteka](#58-ručno-uređivanje-json-datoteka-napredno)
    - [5.9 Primeri praktične upotrebe](#59-primeri-praktične-upotrebe)
    - [5.10 Rešavanje problema sa rečnicima](#510-rešavanje-problema-sa-rečnicima)
    - [5.11 Naglasni rečnik (accents.json)](#511-naglasni-rečnik-accentsjson)
6. [Glasovi](#6-glasovi)
    - [6.1 Dostupni glasovi](#61-dostupni-glasovi)
    - [6.2 Osnovni i izvedeni glasovi](#62-osnovni-i-izvedeni-glasovi)
    - [6.3 Izbor glasa](#63-izbor-glasa)
7. [Rešavanje problema](#7-rešavanje-problema)
    - [7.1 Česti problemi](#71-česti-problemi)
    - [7.2 Dijagnostički dnevnici](#72-dijagnostički-dnevnici)
    - [7.3 Kontakt i podrška](#73-kontakt-i-podrška)

---

## 1. Uvod

### 1.1 Šta je Laprdus?

Laprdus je sintetizator govora (TTS - Text-to-Speech) za hrvatski, srpski, bosanski, slovenački, poljski, latinoamerički španski i engleski jezik. Njegovi izvorni glasovi koriste tehnologiju konkatenativne sinteze i proizvode govor spajanjem unapred snimljenih fonemskih jedinica, a formantni glasovi govor u celosti izračunavaju po pravilima, bez snimaka. Formantni glasovi govore svih sedam jezika, svaki pod svojim imenom na svakom jeziku, a izvorni glasovi hrvatski, srpski i bosanski. Engleski govore u tri referentna izgovora, svaki sa sopstvenim pravilima izgovora, glasovima i intonacijom: američkom (General American), britanskom (Standard Southern British) i australijskom (General Australian). Iako ne dostiže kvalitet savremenih neuronskih TTS sistema, Laprdus nudi visoke performanse i minimalnu potrošnju memorije.

Laprdus je razvijen da korisnicima čitača ekrana obezbedi jednostavan i brz pristup računarima i mobilnim uređajima na njihovom maternjem jeziku, besplatno.

Laprdus je započet kao moj lični hobi projekat, a zamišljen je i kao eksperimentalan, što mi omogućava da vidim dokle mogu da doguram s njim.

### 1.2 Kome je Laprdus namenjen?

Laprdus nije namenjen svima. Dobar je izbor za one koji uživaju u nostalgičnom zvuku retro sintetizatora govora iz 1980-ih i 1990-ih godina.

Možda neće odgovarati korisnicima koji su navikli na visok kvalitet glasa savremenih sintetizatora koji koriste veštačku inteligenciju i neuronske mreže. Međutim, Laprdus može da bude idealan za one kojima su performanse i minimalna potrošnja resursa važniji od kvaliteta glasa.

Ukratko: savremeni sintetizatori nude kvalitet po cenu resursa; Laprdus nudi performanse po cenu kvaliteta.

### 1.3 Podržane platforme

Laprdus je dostupan na sledećim platformama:

- **Windows 7 (sa servisnim paketom SP1), 8, 8.1, 10 i 11** - preko standarda Microsoft SAPI5, što omogućava korišćenje Laprdusa u svim programima koji podržavaju Windows govor, uključujući i čitače ekrana kao što su Narrator, NVDA i JAWS
- **Direktna integracija sa NVDA čitačem ekrana** - dostupan je i kao poseban dodatak za besplatni Windows čitač ekrana NVDA; poslednji NVDA za Windows 7 i 8 je 2023.3, a za Windows 8.1 2025.3, i dodatak radi sa oba
- **Linux** - preko sistema Speech Dispatcher za čitač ekrana Orca, kao dodatak za čitač ekrana Linda i kao program za komandnu liniju
- **Android** - kao ugrađeni sintetizator govora za Android uređaje

### 1.4 Mogućnosti

Laprdus nudi sledeće mogućnosti:

- Govor na hrvatskom, srpskom, bosanskom, slovenačkom, poljskom, latinoameričkom španskom i engleskom jeziku (podržani su latinica i ćirilica; engleski u američkom, britanskom i australijskom izgovoru)
- Sedamnaest glasova (jedan osnovni, tri izvedena, tri formantna i deset pevajućih): formantni glasovi govore svih sedam jezika (hrvatski, srpski, bosanski, slovenački, poljski, španski i engleski), pod svojim imenom na svakom, pevajući sve osim španskog i engleskog, a osnovni i izvedeni glasovi hrvatski, srpski i bosanski; jezik se bira odvojeno od glasa
- Podešavanje brzine govora
- Podešavanje visine glasa
- Podešavanje jačine
- Kvalitet glasa (veličina glave, dah, hrapavost, svetlina) i niski, srednji i visoki tonovi
- Klizači u procentima: 50% je normalna vrednost, a čitač ekrana izgovara isti procenat koji vidite
- Prirodna intonacija koja prati interpunkciju
- Čitanje celih brojeva ili cifru po cifru
- Podešavanje trajanja pauza za različite znakove interpunkcije i između reči
- Glasovne oznake u tekstu koje menjaju brzinu, visinu ili glas i podrška za SSML
- Korisničke rečnike za prilagođavanje izgovora reči, fraza, simbola i emodžija

---

## 2. Instalacija

### 2.1 Windows SAPI5

Da biste instalirali Laprdus u operativnom sistemu Windows, uradite sledeće:

#### Korak 1: Preuzimanje

1. Posetite zvaničnu stranicu Laprdusa: https://hrvojekatic.com/laprdus
2. Pronađite odeljak za preuzimanje i kliknite na vezu za Windows SAPI5
3. Preuzmite instalacioni program (datoteka pod nazivom `Laprdus_SAPI5_Setup.exe`)
4. Datoteka se čuva u fascikli Preuzimanja (Downloads)

#### Korak 2: Pokretanje instalacije

1. Otvorite Windows Explorer (tasteri Windows+E)
2. Strelicom nadole pronađite fasciklu Preuzimanja i otvorite je tasterom Enter
3. Pronađite preuzeti instalacioni program Laprdusa (datoteka pod nazivom `Laprdus_SAPI5_Setup.exe`)
4. **Preporučeno:** Pritisnite taster menija ili Shift+F10 na datoteci, a zatim izaberite „Pokreni kao administrator”
    - Alternativa: Pritisnite Enter za normalno pokretanje
5. Ako se pojavi prozor Kontrola korisničkih naloga (UAC), izaberite „Da”

#### Korak 3: Postupak instalacije

1. Izaberite jezik instalacije strelicom nadole i pritisnite Enter
2. Izaberite lokaciju instalacije (podrazumevano: `C:\Program Files\Laprdus`), tabulatorom izaberite „Dalje” i pritisnite Enter
3. Razmaknicom potvrdite izbor ako želite da se na radnoj površini napravi prečica za Laprdus konfigurator, a zatim tabulatorom pronađite „Dalje” i pritisnite Enter.
4. Tabulatorom pronađite „Instaliraj”, pritisnite Enter i sačekajte da se instalacija završi
5. Na kraju instalacije pritisnite Enter na dugmetu „Završi” da biste zatvorili instalacioni program

#### Korak 4: Provera instalacije

1. Otvorite Kontrolnu tablu (Control Panel):
    - Pritisnite Windows taster
    - Upišite „Kontrolna tabla” i pritisnite Enter
2. Izaberite „Lakši pristup” > „Prepoznavanje govora”
3. Tabulatorom pronađite „Pretvaranje teksta u govor” i pritisnite Enter
4. U padajućem meniju „Izbor glasa” treba da vidite Laprdus glasove, po jedan za svaki glas na svakom jeziku kojim govori, na primer:
    - Laprdus Zvonko - Croatian
    - Laprdus Krešimir - Croatian
    - Laprdus Milorad - Serbian
    - Laprdus Boštjan - Slovenian
    - Laprdus Janusz - Polish
    - Laprdus Mateo - Spanish
    - Laprdus Michael - English (United Kingdom)

    Ukupno ih je 89: Zvonko, Stojan i Mirsad na hrvatskom, srpskom, bosanskom, slovenačkom, poljskom, španskom i na svakom od tri engleska, deset pevajućih glasova na svima osim španskog i engleskog, a Josip, Detence, Baba i Đedo na hrvatskom, srpskom i bosanskom. Zvonko, Stojan i Mirsad na svakom jeziku imaju svoje ime, pa je Krešimir Stojan koji govori hrvatski, Boštjan Zvonko koji govori slovenački, Janusz Zvonko koji govori poljski, a Michael, John i Chris Zvonko, Stojan i Mirsad koji govore engleski (pogledajte [6.1](#61-dostupni-glasovi)). SAPI5 glas koji izaberete određuje i glas i jezik. Instalacioni program pri instalaciji, nadogradnji i popravci uklanja glasove koje su registrovale prethodne verzije (po jedan za svaki jezik, a pre toga po jedan za svaki Laprdus glas); ako je neki od njih bio podrazumevani glas Windowsa, to postaje Zvonko na istom jeziku.

### 2.2 NVDA dodatak

Da biste koristili Laprdus sa NVDA čitačem ekrana, uradite sledeće:

#### Korak 1: Preuzimanje

1. Posetite zvaničnu stranicu Laprdusa: https://hrvojekatic.com/laprdus
2. Pronađite odeljak za preuzimanje i kliknite na vezu za NVDA dodatak
3. Preuzmite NVDA dodatak (datoteka sa nastavkom `.nvda-addon`)
4. Datoteka se čuva u fascikli Preuzimanja

#### Korak 2: Instalacija dodatka

1. Otvorite Windows Explorer (tasteri Windows+E)
2. Pronađite fasciklu Preuzimanja
3. Pronađite preuzetu datoteku Laprdus NVDA dodatka (datoteka sa nastavkom `.nvda-addon`)
4. Pritisnite Enter na datoteci
    - **Alternativa:** Pritisnite taster menija (ili Shift+F10) da biste otvorili kontekstualni meni, a zatim izaberite „Otvori”
5. NVDA prikazuje dijalog sa pitanjem „Da li ste sigurni da želite da instalirate ovaj dodatak?”
6. Tabulatorom pronađite dugme „Da” i pritisnite Enter ili jednostavno pritisnite taster D za DA
7. Sačekajte da se instalacija završi

#### Korak 3: Ponovno pokretanje NVDA-a

1. NVDA traži da ga ponovo pokrenete
2. Izaberite „Da” da biste ga odmah ponovo pokrenuli
3. Sačekajte da se NVDA ponovo pokrene

#### Korak 4: Izbor Laprdusa kao sintetizatora

**Metod 1: Preko NVDA menija**

1. Otvorite NVDA meni: pritisnite NVDA taster + N (Napomena: NVDA taster na vašem sistemu može da bude Insert ili Caps Lock, zavisno od toga kako ste ga konfigurisali. Ako je NVDA taster podešen na Insert, možete da pritisnete Insert + N.)
2. Strelicom nadole pronađite „Opcije” i pritisnite Enter
3. Strelicom nadole pronađite „Podešavanja” i pritisnite Enter
4. U dijalogu Podešavanja strelicom nadole pronađite kategoriju „Govor”
5. Tabulatorom pronađite dugme „Promeni...” koje se nalazi odmah pored opcije „Sintetizator”
6. Pritisnite Enter na dugmetu „Promeni...”
7. Na spisku sintetizatora strelicom nadole pronađite „Laprdus” i pritisnite Enter
8. Pritisnite Escape da biste zatvorili podešavanja

**Metod 2: Brza prečica (preporučeno)**

1. Pritisnite prečicu Control + NVDA taster + S (Napomena: NVDA taster na vašem sistemu može da bude Insert ili Caps Lock, zavisno od toga kako ste ga konfigurisali. Ako je NVDA taster podešen na Insert, možete da pritisnete Control + Insert + S.)
2. Otvara se dijalog za izbor sintetizatora
3. Strelicom nadole pronađite „Laprdus” i pritisnite Enter

### 2.3 Linux

#### Debian i Ubuntu

Otvorite terminal i pokrenite sledeću komandu (zamenite naziv datoteke nazivom preuzete .deb datoteke):

```bash
sudo dpkg -i laprdus_amd64.deb
```

#### Fedora

Pokrenite sledeću komandu (zamenite naziv datoteke nazivom preuzete .rpm datoteke):

```bash
sudo rpm -i laprdus.x86_64.rpm
```

#### Arch Linux

1. Preuzmite PKGBUILD datoteku sa veb stranice
2. U terminalu pređite u direktorijum sa PKGBUILD datotekom
3. Pokrenite:

```bash
makepkg -si
```

#### Ručna instalacija (iz tarball arhive)

1. Raspakujte arhivu (zamenite naziv datoteke nazivom preuzete arhive):

        tar xf laprdus-linux-x86_64.tar.xz
        cd laprdus-linux-x86_64

2. Pokrenite instalacionu skriptu:

        sudo ./install.sh

#### Konfigurisanje za čitač ekrana Orca

Posle instalacije Laprdus se automatski konfiguriše za Speech Dispatcher. Da biste ga koristili sa čitačem ekrana Orca:

1. Za svaki slučaj, preporučuje se da ponovo pokrenete Speech Dispatcher:

        systemctl --user restart speech-dispatcher

2. Otvorite Orca podešavanja:
    - Pritisnite Insert+razmaknica da biste otvorili podešavanja (ili Caps Lock + razmaknica ako je Orca modifikator podešen na Caps Lock ili Laptop raspored)
    - Ili u okruženju radne površine Gnome ili Mate: pritisnite Alt+F2, upišite orca -s, a zatim pritisnite Enter

3. Tabulatorom ili kombinacijom Shift + Tab pređite na kartice podešavanja, strelicom nadesno pronađite karticu „Voice” (Glas), a zatim uzastopnim pritiskanjem tabulatora izaberite:
    - Speech system: Pritisnite razmaknicu da biste proširili padajući meni, strelicom nadole izaberite Speech Dispatcher ako već nije podešen i pritisnite Enter
    - Speech synthesizer: Pritisnite razmaknicu da biste proširili padajući meni, strelicom nadole izaberite Laprdus i pritisnite Enter
    - Voice: Pritisnite razmaknicu da biste proširili padajući meni, strelicom nadole izaberite željeni glas (Zvonko, Josip, Đedo itd.; svaki glas je naveden za jezike kojima govori, pod imenom koje na svakom ima, pa je Stojan pod hrvatskim naveden kao Krešimir, a jezik koji Orca traži određuje kojim jezikom govori) i pritisnite Enter

4. Tabulatorom pronađite „Apply” (Primeni) i zatvorite podešavanja

#### Dodatak za čitač ekrana Linda

Linda je čitač ekrana za Linux nastao iz NVDA-a i za nju postoji poseban Laprdusov dodatak. Dodatku nije potreban nijedan drugi Laprdusov paket i ne koristi Speech Dispatcher. NVDA dodatak za Windows ne radi u Lindi, a dodatak za Lindu ne radi u NVDA-u.

1. Preuzmite dodatak za Lindu (datoteka čiji naziv počinje sa `linda-laprdus`, a završava se sa `.nvda-addon`)
2. Otvorite Lindin meni: pritisnite Linda taster + N (Linda taster je Insert, ili Caps Lock ako ste ga tako podesili)
3. Izaberite Alati, a zatim „Prodavnica dodataka...”
4. Tabulatorom pronađite dugme „Instaliraj iz eksternog izvora” i pritisnite Enter
5. Izaberite preuzetu datoteku i potvrdite da želite da instalirate dodatak
6. Zatvorite prodavnicu dodataka i potvrdite kada Linda zatraži ponovno pokretanje
7. Pritisnite Control + Linda taster + S, strelicom nadole na spisku pronađite „Laprdus” i pritisnite Enter

Ako Linda posle ažuriranja dodatka progovori drugim sintetizatorom, ponovo je pokrenite još jednom: Laprdus se tada vraća, sa vašim podešavanjima.

Podešavanja glasa u Lindi opisana su u [3.3](#33-nvda-podešavanja).

### 2.4 Android

#### Korak 1: Preuzimanje APK datoteke

1. Na Android uređaju otvorite veb pregledač
2. Posetite: https://hrvojekatic.com/laprdus
3. Preuzmite APK datoteku (datoteka sa nastavkom `.apk`)

#### Korak 2: Omogućavanje instalacije iz nepoznatih izvora

Ovo je potrebno samo ako aplikaciju instalirate izvan prodavnice Google Play.

**Za Android 8.0 i novije verzije:**

1. Otvorite Podešavanja na uređaju
2. Idite na: Aplikacije > Poseban pristup aplikacijama > Instaliranje nepoznatih aplikacija
    - Ili: Podešavanja > Bezbednost > Instaliranje nepoznatih aplikacija
3. Pronađite veb pregledač koji koristite (npr. Chrome)
4. Uključite opciju „Dozvoli iz ovog izvora”

**Za starije verzije Androida:**

1. Otvorite Podešavanja
2. Idite na: Bezbednost
3. Uključite opciju „Nepoznati izvori”

#### Korak 3: Instalacija aplikacije

1. Otvorite menadžer datoteka na uređaju
2. Pronađite preuzetu APK datoteku (obično u fascikli „Download” ili „Preuzimanja”)
3. Dodirnite APK datoteku
4. Kada se pojavi upit, dodirnite „Instaliraj”
5. Sačekajte da se instalacija završi
6. Dodirnite „Otvori” da biste pokrenuli aplikaciju ili „Gotovo” da biste zatvorili prozor

#### Korak 4: Podešavanje Laprdusa kao podrazumevanog TTS-a

1. Otvorite Podešavanja na uređaju
2. Idite na: Pristupačnost > Izlaz za pretvaranje teksta u govor (Text-to-speech)
    - Na nekim uređajima: Podešavanja > Sistem > Jezici i unos > Izlaz za pretvaranje teksta u govor
    - Na Samsung uređajima: Podešavanja > Opšte upravljanje > Jezik i unos > Izlaz za pretvaranje teksta u govor
3. Dodirnite „Željeni mehanizam” ili ikonu zupčanika
4. Izaberite „Laprdus TTS” sa spiska
5. Vratite se na prethodni ekran i dodirnite „Poslušajte primer” da biste testirali govor

#### Napomena za korisnike čitača ekrana TalkBack

Ako koristite TalkBack, svi interfejsi aplikacije Laprdus potpuno su pristupačni:

- Koristite standardne TalkBack pokrete za navigaciju
- Dvostruki dodir za aktiviranje dugmadi i opcija
- Prevlačenje sa dva prsta za pomeranje kroz liste

---

## 3. Upotreba

### 3.1 Osnovna upotreba

Posle instalacije Laprdus je automatski dostupan svim programima koji koriste sintezu govora na vašem sistemu. To uključuje:

- Čitače ekrana (NVDA, Orca, Narrator)
- Veb pregledače sa mogućnošću čitanja
- Programe za čitanje dokumenata
- Bilo koji program koji koristi Windows SAPI5 ili Android TTS

### 3.2 Komandna linija (Linux i Windows)

Laprdus sadrži program za komandnu liniju pomoću kog možete da pretvarate tekst u govor direktno iz terminala.

#### Osnovni primeri

```bash
# Izgovor teksta
laprdus "Dobar dan!"

# Korišćenje drugog glasa (bez -L glas govori svoj izvorni jezik, Đedo srpski)
laprdus -v djedo "Zdravo svete!"

# Svaki glas na svakom jeziku: Zvonko govori srpski, Đedo hrvatski
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# Engleski u jednom od svojih izgovora: en-US (američki), en-GB (britanski), en-AU (australijski)
laprdus -L en-GB "Good morning, everyone!"

# Podešavanje brzine govora
laprdus -r 1.5 "Brži govor"

# Čuvanje u WAV datoteci
laprdus -o govor.wav "Tekst za snimanje"

# Čitanje iz datoteke
laprdus -i dokument.txt

# Čitanje sa standardnog ulaza
echo "Tekst" | laprdus
```

#### Opcije programa za komandnu liniju

| Opcija | Opis |
|--------|------|
| `-v, --voice` | Izbor glasa (zvonko (podrazumevano), stojan, mirsad, josip, detence, baba, djedo ili pevajući glas: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Jezik: `hr`, `sr`, `bs`, `sl`, `pl`, `es`, `en-US`, `en-GB` ili `en-AU`, jedan od onih kojima glas govori (`laprdus -l` ih navodi; Josip i glasovi izvedeni iz njega ne govore slovenački, poljski, španski ni engleski, a pevajući glasovi španski ni engleski); sam `en` je engleski podešen kao `english` pod `voice` u `settings.json`, inače onaj regiona sistema (`LC_ALL`, `LC_MESSAGES` ili `LANG`) kada je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače američki; engleski drugog regiona je najbliži od tri izgovora (`en-NZ` australijski, `en-IE` britanski, `en-CA` američki); bez ove opcije glas govori svoj izvorni jezik |
| `-r, --speech-rate` | Brzina govora (0.5-2.0, podrazumevano: 1.0; formantni glasovi 0.25-4.0) |
| `-p, --speech-pitch` | Visina glasa (0.5-2.0, podrazumevano: 1.0; formantni glasovi 0.25-4.0) |
| `-I, --inflection` | Nivo intonacije, 0-100 (podrazumevano: 50; 0 je monotono) |
| `-a, --acceleration` | Ubrzanje, množilac brzine 0.5-3.0 (podrazumevano: 1.0) |
| `--head-size PERCENT` | Kvalitet glasa: dužina govornog trakta, 0-100 (podrazumevano: 50 = glas kakav jeste) |
| `--breathiness PERCENT` | Dah, 0-100: 0 napet glas, 100 šapat (podrazumevano: 50; formantni glasovi) |
| `--roughness PERCENT` | Hrapavost, 0-100: 0 potpuno miran glas, iznad 50 promuklost (podrazumevano: 50; formantni glasovi) |
| `--brightness PERCENT` | Boja tona, 0-100 (podrazumevano: 50; 0 tamno, s blažim s i š, 100 oštro) |
| `--bass PERCENT` | Niski tonovi, 0-100: ispod 200 Hz, -12 dB na 0, +12 dB na 100 (podrazumevano: 50 = zvuk kakav jeste) |
| `--mid PERCENT` | Srednji tonovi, 0-100: oko 1 kHz (od 500 Hz do 2 kHz), -12 dB na 0, +12 dB na 100 (podrazumevano: 50 = zvuk kakav jeste) |
| `--treble PERCENT` | Visoki tonovi, 0-100: iznad 4 kHz, -12 dB na 0, +12 dB na 100 (podrazumevano: 50 = zvuk kakav jeste) |
| `-V, --speech-volume` | Jačina (0.0-1.0, podrazumevano: 1.0) |
| `-B, --volume-boost PERCENT` | Pojačanje jačine, 0-100: 0 tiše, 75 najglasnije bez izobličenja, 100 najglasnije, uz izobličen zvuk (podrazumevano: 50 = jačina kakva jeste) |
| `-d, --numbers-digits` | Čitaj brojeve cifru po cifru |
| `--voice-tags` | Izvršavaj glasovne oznake u tekstu (pogledajte [4.10](#410-glasovne-oznake)); bez ove opcije se čitaju |
| `--plain` | SSML dokument pročitaj onako kako je napisan (pogledajte [4.11](#411-ssml)) |
| `-s, --spell` | Sriči tekst znak po znak |
| `-S, --spelling-speed` | Brzina sricanja, 0-100; niže vrednosti produžavaju pauze (podrazumevano: 50) |
| `-m, --spelling-mode` | Sricanje: `sounds` (glasovi slova: b, c, d; podrazumevano) ili `names` (nazivi slova: be, ce, de) |
| `-c, --comma-pauses` | Trajanje pauze za zarez u ms (podrazumevano: 100) |
| `-e, --period-pauses` | Trajanje pauze posle rečenice (tačka, uzvičnik, upitnik) u ms (podrazumevano: 100) |
| `-x, --exclamationmark-pauses` | Prihvata se, ali ništa ne menja: za uzvičnik važi pauza `-e` |
| `-q, --questionmark-pauses` | Prihvata se, ali ništa ne menja: za upitnik važi pauza `-e` |
| `-n, --newline-pauses` | Trajanje pauze za novi red u ms (podrazumevano: 100) |
| `--word-pauses MS` | Trajanje pauze između reči u ms (podrazumevano: 0 = nema je) |
| `-D, --data-dir` | Direktorijum sa glasovnim podacima |
| `-o, --output-file` | Sačuvaj govor u WAV datoteci |
| `-i, --input-file` | Učitaj tekst iz datoteke |
| `-l, --list-voices` | Prikaži spisak dostupnih glasova sa njihovim izvornim jezikom |
| `-w, --verbose` | Opširniji ispis (za dijagnostiku) |
| `-h, --help` | Prikaži pomoć |

### 3.3 NVDA podešavanja

Kada koristite Laprdus sa NVDA čitačem ekrana, podešavanja glasa možete da promenite na sledeći način:

1. Otvorite NVDA meni (NVDA taster + N)
2. Izaberite podmeni Opcije, a zatim Podešavanja > kategorija Govor
3. U dijalogu možete da podesite:
    - Jezik (hrvatski, srpski, bosanski, slovenački, poljski, španski ili engleski: SAD, Ujedinjeno Kraljevstvo ili Australija)
    - Glas (glasovi izabranog jezika, pod imenima koja na njemu imaju: 17 na hrvatskom, srpskom i bosanskom, 13 na slovenačkom i na poljskom, 3 na španskom, 3 na svakom engleskom (Michael, John i Chris), kao u [6.1](#61-dostupni-glasovi); podrazumevani je Zvonko)
    - Brzinu govora
    - Visinu glasa
    - Modulaciju (nivo rečenične melodije, pogledajte [4.6](#46-intonacija))
    - Jačinu
    - Povećanje brzine ili Rate Boost (svaki položaj klizača brzine čini tri puta bržim)
    - Pojačanje jačine (glasniji govor, pogledajte [4.3](#43-jačina))
    - Veličinu glave, Dah, Hrapavost, Svetlinu, Niske tonove, Srednje tonove i Visoke tonove (pogledajte [4.9](#49-kvalitet-glasa))
    - Sricanje slova glasovima, čitanje brojeva cifru po cifru, pauze posle rečenice, posle zareza, kod novog reda i između reči i brzinu sricanja (pogledajte [4.4](#44-pauze), [4.5](#45-način-čitanja-brojeva) i [4.7](#47-sricanje))
    - Glasovne oznake sa obrnutim apostrofom (pogledajte [4.10](#410-glasovne-oznake))

**Podešavanja koja se jednom preuzimaju iz Laprdus konfiguratora.** Pojačanje jačine, sricanje slova glasovima, čitanje brojeva cifru po cifru, tri pauze i brzina sricanja su NVDA sopstvena podešavanja, koja NVDA pamti kao i ostala podešavanja glasa (i u konfiguracionim profilima). Ima ih i Laprdus konfigurator, a do ove verzije dodatak je koristio njegove vrednosti. Da se ništa što ste tamo podesili ne izgubi, dodatak svako od tih podešavanja jednom preuzima iz konfiguratora (`settings.json`): prvi put kada NVDA za njega nema sačuvanu vrednost, na primer posle instalacije ove verzije. Posle toga ih menjajte u NVDA podešavanjima glasa: vrednosti tih podešavanja iz konfiguratora važe samo za programe koji koriste SAPI5. Ako NVDA konfiguraciju vratite na fabrička podešavanja, dodatak ih iz konfiguratora preuzima još jednom. Kvalitet glasa i niski, srednji i visoki tonovi oduvek su NVDA sopstvena podešavanja i ne preuzimaju se iz konfiguratora. Čitanje emodžija, prekidači za prinudno korišćenje Laprdus brzine, visine i jačine i korisnički rečnici i dalje se podešavaju u konfiguratoru, isto za NVDA i za SAPI5. Pauza između reči i glasovne oznake se ne preuzimaju: u NVDA-u je pauza između reči 0, a oznake su isključene, dok ih tamo ne promenite.

**Jezik je odvojen od glasa.** Jezik birate u zasebnom padajućem meniju „Jezik”, koji dolazi pre glasa, kao kod drugih sintetizatora, a spisak „Glas” prikazuje glasove tog jezika, pod imenima koja na njemu imaju. Zvonko, Stojan i Mirsad govore svih sedam jezika i na svakom imaju svoje ime: Stojan je na hrvatskom Krešimir, a Zvonko na slovenačkom Boštjan, na poljskom Janusz, na španskom Mateo i na engleskom Michael. Pevajući glasovi govore hrvatski, srpski, bosanski, slovenački i poljski pod istim imenima, a Josip, Detence, Baba i Đedo hrvatski, srpski i bosanski. Kada izaberete drugi jezik, spisak glasova se odmah menja; ako vaš glas ne govori novi jezik (Josip i slovenački, poljski, španski ili engleski), glas postaje Zvonko. Jezik određuje pravila izgovora, naglasni rečnik, nazive slova pri sricanju i reči za brojeve (*tisuća*, *milijun* na hrvatskom; *hiljada*, *milion* na srpskom i bosanskom; *tisoč*, *milijon* na slovenačkom; *tysiąc*, *milion* na poljskom, gde se brojevi slažu s imenicom u padežu i rodu; *thousand*, *million* na engleskom): Josip tako može da govori srpski, a Stojan hrvatski, slovenački ili poljski. Nova instalacija počinje na jeziku NVDA-a ako ga Laprdus govori (engleski u izgovoru regiona regionalnog formata Windowsa kada je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače u američkom), inače na hrvatskom; jezik koji sami izaberete NVDA pamti kao i ostala podešavanja. Jezik se nalazi i u krugu govornih podešavanja (Control + NVDA taster + strelice). NVDA rečnike glasa imenuje po imenu glasa, pa Stojanov rečnik glasa na srpskom nije Krešimirov na hrvatskom.

**Automatska promena jezika.** Kada je u NVDA podešavanjima govora uključena opcija „Automatska promena jezika (kada je podržana)”, tekst označen kao hrvatski, srpski, bosanski, slovenački, poljski, španski ili engleski Laprdus izgovara na tom jeziku, istim glasom; ako taj glas ne govori taj jezik (slovenački, poljski ili engleski tekst uz Josipa), taj tekst izgovara Zvonko. Tekst označen kao engleski SAD-a, Ujedinjenog Kraljevstva ili Australije izgovara u tom izgovoru, a engleski drugog regiona u najbližem od tri (Novi Zeland: australijski; Irska, Indija, Južnoafrička Republika: britanski; Kanada: američki); engleski bez regiona izgovara na engleskom koji ste izabrali u spisku „Jezik”, a ako ste izabrali drugi jezik, u izgovoru regiona regionalnog formata Windowsa (inače u američkom). Tekst na bilo kom drugom jeziku izgovara na jeziku koji ste izabrali. Glas koji ste izabrali pritom se nikada ne menja.

**Datumi i brojevi na slovenačkom.** NVDA-ova slovenačka tabela simbola tačku između cifara pri nižim nivoima interpunkcije pretvara u razmak, a pri višim u reč „pika”, a crticu i dugu crtu pri nižim nivoima izostavlja, dok ih hrvatska, srpska i bosanska tabela čuvaju. U svakoj verziji NVDA-a sa kojom dodatak radi (od 2019.3, i u NVDA-u 2023.3.4 na sistemima Windows 7 i 8) dodatak Laprdusu predaje datume („18.11.2026”, „18/11/2026”), vreme („ob 8.30”), decimalne brojeve („3.14”) i reči sa crticom („2-krat”) onako kako su napisani, i kada NVDA govori Laprdusovim SAPI5 glasovima. Crticu i dugu crtu na slovenačkom dodatak čuva i za druge sintetizatore.

**Datumi i telefonski brojevi na engleskom.** NVDA-ova engleska tabela simbola kosu crtu i plus izgovara na svakom nivou interpunkcije osim najnižeg, na kom umesto njih piše razmak, pa bi 03/04/2027 Laprdusu stiglo kao tri broja, a telefonski broj bez plusa. Na tom nivou dodatak zato kose crte datuma sa četvorocifrenom godinom piše kao crtice, a plus telefonskog broja kao reč „plus”, pa ih Laprdus čita kao datum i telefonski broj; delove datuma u engleskom tekstu ne razdvaja razmacima kao u ostalim jezicima. Laprdus datum čita redosledom engleskog kojim govori: u američkom prvo mesec, u britanskom i australijskom prvo dan, pa je 03/04/2027 na američkom 4. marta, a na druga dva 3. aprila.

#### Podešavanja glasa u čitaču ekrana Linda

Dodatak za Lindu ima ista podešavanja glasa na istom mestu: Lindin meni (Linda taster + N) > Opcije > Podešavanja > kategorija Govor. Linda ima i krug govornih podešavanja (Control + Linda taster + strelice). Sve što gore piše o jeziku, glasovima i automatskoj promeni jezika važi i za Lindu. Razlike su sledeće:

- Nema podmenija Laprdus ni Laprdus konfiguratora. Sva podešavanja glasa su Lindina sopstvena i počinju od podrazumevanih vrednosti; nijedno se ne preuzima iz drugog programa
- Korisničke rečnike uređujete ručno, u fascikli `~/.config/Laprdus/` (pogledajte [5.2](#52-lokacije-datoteka-rečnika) i [5.8](#58-ručno-uređivanje-json-datoteka-napredno)). Linda promenu koristi od sledećeg teksta koji izgovori, bez ponovnog pokretanja
- Čitanje emodžija, pauza posle sricanog znaka i prekidači za prinudno korišćenje Laprdus brzine, visine i jačine uzimaju se iz datoteke `settings.json` u istoj fascikli (pogledajte [5.5](#55-rečnik-emodžija-emojijson)). Dodatak tu datoteku samo čita i nikada je ne menja
- Ako u rečniku ima grešaka, poruka o njima nalazi se u Lindinom dnevniku
- Engleski tekst bez navedenog regiona, dok je u podešavanju Jezik izabran drugi jezik, čita se izgovorom regiona iz jezika sistema (`LC_ALL`, `LC_MESSAGES` ili `LANG`) ako su to SAD, Ujedinjeno Kraljevstvo ili Australija, a inače američkim

### 3.4 Android aplikacija

Android aplikacija Laprdus ima ekran sa podešavanjima na kom možete da:

1. Izaberete glas (spisak prikazuje glasove jezika kojim se govori, pod imenima koja na njemu imaju)
2. Izaberete jezik (hrvatski, srpski, bosanski, slovenački, poljski, španski ili engleski: SAD, Ujedinjeno Kraljevstvo ili Australija) za govor u samoj aplikaciji; govor koji traže druge aplikacije i TalkBack ide na jeziku koji one zatraže, osim kada je uključeno „Prinudno koristi jezik”
3. Podesite brzinu govora
4. Podesite visinu glasa
5. Podesite jačinu
6. Podesite čitanje emodžija
7. Podesite način čitanja brojeva
8. Podesite trajanje pauza i brzinu sricanja
9. Izaberete sricanje nazivima slova ili glasovima
10. Uključite ili isključite glasovne oznake (pogledajte [4.10](#410-glasovne-oznake))

Da biste otvorili podešavanja:

1. Otvorite aplikaciju Laprdus iz fioke aplikacija
2. Dodirnite dugme „Laprdus podešavanja”
3. Promenite podešavanja po želji (promene se automatski čuvaju)

---

## 4. Podešavanja

### 4.1 Brzina govora

Brzina govora određuje koliko brzo Laprdus izgovara tekst. 1,0 je normalna brzina glasa. Zvonko, Stojan, Mirsad i pevajući glasovi govore od četiri puta sporije (0,25) do četiri puta brže (4,0), a Josip i glasovi izvedeni iz njega od upola sporije (0,5) do dvostruko brže (2,0).

**Klizači u procentima.** U Laprdus podešavanjima (Laprdus konfigurator na Windowsu, aplikacija za Android i aplikacija za Apple uređaje) svaki klizač prikazuje procenat, a čitač ekrana izgovara taj isti procenat, nikada unutrašnju vrednost; samo pauze ostaju u milisekundama. Za brzinu, visinu glasa i ubrzanje 50% je normalna vrednost (1,0), 0% najmanja, a 100% najveća. Svaki korak klizača menja vrednost za isti odnos, pa je kod Zvonka 75% dvostruko brže, a 25% upola sporije:

| Klizač | Zvonko, Stojan, Mirsad i pevajući glasovi | Josip i glasovi izvedeni iz njega | Ubrzanje |
|--------|-------------------------------------------|-----------------------------------|----------|
| 0% | 0,25 (četiri puta sporije) | 0,5 (upola sporije) | 0,5 |
| 25% | 0,5 (upola sporije) | 0,71 | 0,71 |
| 50% | 1,0 (normalno) | 1,0 (normalno) | 1,0 (bez ubrzanja) |
| 75% | 2,0 (dvostruko brže) | 1,41 | 1,73 |
| 100% | 4,0 (četiri puta brže) | 2,0 (dvostruko brže) | 3,0 |

Konfigurator ne zna koji će glas izabrati program koji koristi SAPI5, pa njegovi klizači brzine i visine uvek imaju Zvonkov opseg: kod Josipa i glasova izvedenih iz njega položaji ispod 25% daju upola sporiji, a položaji iznad 75% dvostruko brži govor, jer sporije i brže ne govore. Sačuvana podešavanja ostaju kakva su bila: u datoteci `settings.json` brzina je i dalje zapisana kao broj (na primer 1.5, što klizač prikazuje kao 65%), pa se ništa što ste podesili ne gubi, a program za komandnu liniju brzinu, visinu i ubrzanje i dalje prima kao broj (pogledajte [3.2](#32-komandna-linija-linux-i-windows)).

Napomena: U NVDA dodatku opcija „Povećanje brzine” ili „Rate Boost” svaki položaj klizača brzine čini tri puta bržim, kao kod drugih sintetizatora; Josip i glasovi izvedeni iz njega zaustavljaju se na četvorostrukoj brzini.

**Brzina u Laprdusu i brzina čitača ekrana.** Brzina iz Laprdus podešavanja normalna je brzina glasa, a čitač ekrana ili aplikacija (TalkBack, VoiceOver, NVDA, programi koji koriste SAPI5, Speech Dispatcher) svoju brzinu zadaje u odnosu na nju. Dok čitač ekrana govori svojom normalnom brzinom, Laprdus govori upravo brzinom iz svojih podešavanja; dvostruko brži čitač ekrana daje dvostruko veću brzinu. Zato govor ubrzavaju i usporavaju i klizač brzine u Laprdusu i klizač u čitaču ekrana. Prekidač „Prinudno koristi Laprdus brzinu” (u Windows konfiguratoru „Prinudno koristi Laprdus brzinu govora u svim aplikacijama”) zanemaruje brzinu koju traži čitač ekrana ili aplikacija, pa Laprdus govori samo brzinom iz svojih podešavanja. [Ubrzanje](#46-intonacija) na kraju množi tu brzinu.

### 4.2 Visina glasa

Visina glasa omogućava podešavanje osnovne frekvencije glasa. 1,0 je prirodna visina glasa. Zvonko, Stojan, Mirsad i pevajući glasovi idu od 0,25 (dve oktave niže) do 4,0 (dve oktave više), a Josip i glasovi izvedeni iz njega od 0,5 (oktavu niže) do 2,0 (oktavu više). Klizač visine prikazuje procenat kao i klizač brzine (pogledajte tabelu u [4.1](#41-brzina-govora)): 50% je prirodna visina, a kod Zvonka je 75% oktavu više, a 25% oktavu niže. Kao i brzina, visina iz Laprdus podešavanja normalna je visina glasa koju čitač ekrana podiže ili spušta, osim kada je uključen prekidač „Prinudno koristi Laprdus visinu”.

Napomena: Podešavanje visine glasa ne utiče na karakter glasa (nema „efekta crtaća”).

### 4.3 Jačina

Jačina određuje koliko će govor biti glasan. Klizač jačine ide od 0% (tiho, nema zvuka) do 100% (maksimalna jačina); u programu za komandnu liniju i u datoteci `settings.json` to je od 0.0 do 1.0.

#### Pojačanje jačine govora

Klizač **Pojačanje jačine** u Laprdus konfiguratoru čini govor glasnijim nego što to dozvoljava klizač jačine na 100%, ili tišim. Ide od 0% do 100%. Na 50%, što je podrazumevano, jačina je tačno onakva kakva je bez pojačanja. Važi za sve glasove, a NVDA klizač jačine i dalje menja pojačani govor.

- **Iznad 50%** govor je glasniji. To je namenjeno bučnim mestima (saobraćaj, ulica) i slušalici telefona kada je zvučnik isključen: na primer da čujete koga zovete dok se poziv uspostavlja ili da pronađete dugme za uključivanje zvučnika tokom poziva.
- **Do 75%** zvuk ostaje čist. Ograničavač vrhova menja pojačanje samo između slogova, suglasnici zadržavaju razmak prema samoglasnicima, a visine iznad 4 kHz malo su utišane, jer zvučnik telefona na najvećoj jačini tamo ima sopstveni vrh. Na 75% Zvonko, Stojan i Mirsad su glasniji za oko 6 dB. Josip i glasovi nastali od njegovih snimaka dobijaju samo oko 1 dB, jer su snimci već na punoj jačini.
- **Od 75% do 100%** govor je sve glasniji, ali je zvuk izobličen, to više što idete dalje. Izaberite najveću vrednost koju još rado slušate. Na 100% Zvonko je glasniji za oko 13 dB, a Josip za oko 8 dB.
- **Ispod 50%** govor je tiši, na 0% za 12 dB.

U NVDA-u pojačanje je klizač „Pojačanje jačine” u NVDA podešavanjima glasa, odmah iza jačine, a nalazi se i u krugu govornih podešavanja; klizač konfiguratora tada važi za programe koji koriste SAPI5 (pogledajte [3.3](#33-nvda-podešavanja)).

### 4.4 Pauze

Laprdus automatski ubacuje pauze posle znakova interpunkcije da bi govor zvučao prirodnije. Možete da podesite trajanje pauza za:

- **Kraj rečenice** - Pauza posle tačke, uzvičnika i upitnika (podrazumevano: 100 ms)
- **Zarez** - Kratka pauza unutar rečenice (podrazumevano: 100 ms)
- **Novi red** - Pauza za prelom reda (podrazumevano: 100 ms)
- **Između reči** - Pauza između svake dve reči (podrazumevano: 0 ms, nema je)

Vrednosti se izražavaju u milisekundama (ms). Opseg je od 0 do 2000 ms. U NVDA-u su pauza posle rečenice (tačka, uzvičnik, upitnik), pauza posle zareza, pauza kod novog reda i pauza između reči klizači u NVDA podešavanjima glasa, u koracima od 10 ms, a pauza između reči od 5 ms (pogledajte [3.3](#33-nvda-podešavanja)).

**Pauza između reči** služi polaganom i razgovetnom čitanju, na primer kada po diktatu nešto zapisujete. Jednako je duga pri svakoj brzini govora. Nema je iza predloga bez samoglasnika (s, k, u slovenačkom i v, z, h), koji se izgovaraju zajedno sa sledećom rečju, ni unutar skraćenice kao što je USB. Broj koji se čita sa više reči ima je i između njih. Pevajući glasovi je ne koriste. U aplikacijama za Android i Apple uređaje klizač se do 200 ms pomera za 5 ms, a dalje za 50 ms; u NVDA-u i konfiguratoru za 5 ms, a tasterima Page Up i Page Down za 50 ms.

**Napomena:** Tačka, uzvičnik i upitnik imaju jednu zajedničku pauzu, u podešavanjima i u programu za komandnu liniju (`-e`).

U istom odeljku podešavanja nalazi se i **brzina sricanja** (0–100%, podrazumevano 50%): niža vrednost produžava pauzu posle svakog sricanog ili otkucanog znaka, a sam znak se uvek izgovara uobičajenom brzinom govora. Na 100% nema dodatne pauze; na 50% dodaje se oko 41% trajanja izgovora znaka, na 20% oko 74%, a na 0% celo trajanje. Ta tišina se dodaje osnovnoj pauzi sricanja (podrazumevano 200 ms, `pauses.spelling` u `settings.json`). Pauza sledi i posle poslednjeg znaka, pa je razmak isti bez obzira na to da li čitač ekrana šalje celu reč ili znak po znak. U NVDA-u to je klizač „Brzina sricanja” u NVDA podešavanjima glasa.

U NVDA-u prednost ima NVDA opcija „Odloženi opisi znakova pri pomeranju kursora” (podešavanja govora): kada je uključena, NVDA posle slova na koje ste se pomerili čeka jednu sekundu, a zatim izgovara njegov opis (npr. „Alan” za A). Laprdus tada ne dodaje pauzu brzine sricanja posle tog slova, pa opis dolazi tačno posle te sekunde, bez obzira na brzinu sricanja. Sricanje reči i kucanje zadržavaju ritam brzine sricanja.

### 4.5 Način čitanja brojeva

Laprdus može da čita brojeve na dva načina:

1. **Rečima** (podrazumevano) - Brojevi se čitaju kao cele reči
    - Primer: „123” se čita kao „sto dvadeset tri”

2. **Ciframa** - Brojevi se čitaju cifru po cifru
    - Primer: „123” se čita kao „jedan dva tri”

Čitanje rečima podržava brojeve do centiliona (10^303) i koristi ispravne gramatičke oblike izabranog jezika.

**Engleski** brojeve, datume, vreme, novčane iznose i telefonske brojeve čita na način izgovora kojim govori: *one hundred and five* u britanskom i australijskom, a *one hundred five* u američkom engleskom, datume sa mesecom na prvom mestu u američkom, a sa danom na prvom mestu u britanskom i australijskom, telefonske brojeve cifru po cifru u njihovim grupama (*double oh seven* u britanskom i australijskom).

U NVDA-u čitanje ciframa uključuje polje za potvrdu „Čitaj brojeve cifru po cifru” u NVDA podešavanjima glasa (pogledajte [3.3](#33-nvda-podešavanja)).

### 4.6 Intonacija

Intonacija je prirodna promena visine glasa koja prati interpunkciju:

- Tačka na kraju rečenice izaziva pad visine glasa
- Upitnik izaziva porast visine glasa na kraju
- Uzvičnik daje naglasak
- Zarez izaziva blag porast visine glasa

Veličinu intonacije određuje klizač, a prekidača za uključivanje i isključivanje iz verzije 1.0 više nema: monoton govor dobija se klizačem na 0%. Za sve glasove važe dva podešavanja:

- **Nivo intonacije** (0-100%) određuje veličinu svih pokreta visine: 0% je monoton govor, 50% prirodna melodija, a 100% udvostručuje svaki pokret.
- **Ubrzanje** (0,5-3) množi brzinu govora, pa klizač brzine u čitaču ekrana ili sistemu dostiže veću (ili manju) najveću brzinu. Josip i glasovi izvedeni iz njega zaustavljaju se na četvorostrukoj brzini; Zvonko, Stojan i Mirsad idu do osmostruke. Klizač ubrzanja prikazuje procenat kao i klizač brzine (pogledajte tabelu u [4.1](#41-brzina-govora)): 50% je bez ubrzanja, 0% upola sporije, a 100% tri puta brže. Iza procenta piše najveća brzina koju tada dostiže klizač brzine čitača ekrana, u rečima u minuti, na primer „50% (do 350 reči/min)”.

U NVDA-u nivo intonacije određuje NVDA klizač Modulacija u podešavanjima glasa: 50 je prirodna melodija, 0 monoton govor, a na 100 svaki pokret je dvostruk. Intonacija iz konfiguratora se tada ne koristi. Ubrzanje se u NVDA-u ne koristi; veće brzine dostižu se NVDA opcijom Povećanje brzine (Rate Boost).

### 4.7 Sricanje

Kada čitač ekrana sriče tekst ili izgovara znakove dok kucate, Laprdus svako slovo čita na jedan od dva načina:

- **Nazivima slova**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; strana slova *ku, duplo ve, iks, ipsilon*. To su nazivi iz hrvatskog pravopisa, a važe i za bosanski. Na srpskom svaki glas sledi odluku Odbora za standardizaciju srpskog jezika: *lje, nje* i *ša* umesto *elj, enj* i *eš*, ostala slova isto, ćirilična kao i latinična (*Љ* je *lje*, *Ш* je *ša*). Na slovenačkom važe nazivi iz Slovenačkog pravopisa: isti nazivi za njegovih 25 slova, *dvojni ve* za W i *mehki če* i *mehki dže* za Ć i Đ. Na poljskom važe nazivi Saveta za poljski jezik (Rada Języka Polskiego) i rečnika SGJP: *a, ą, be, ce, cie, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, er, es, eś, te, u, wu, igrek* (y)*, zet, ziet* (ź)*, żet* (ż); strana slova *ku* (q), *fau* (v), *iks* (x); *ó* je *u kreska*, kako ga naziva RHVoice. Nazive određuje izabrani jezik, ne glas: Josip na srpskom kaže *lje*, Stojan na hrvatskom *elj*.
- **Glasovima slova** (podrazumevano): umesto naziva izgovara se glas koji slovo označava, kao kada dete uči da čita i kao što ih sriču neki sintetizatori: suglasnik i posle njega kratak neutralni samoglasnik (*bə, cə, čə, fə, sə, mə*), samoglasnici kao samoglasnici. Strana slova *q, x* i *y* nisu slova naše abecede, pa se i ovde čitaju nazivima (*ku, iks, ipsilon*), a *w* je *duplo v* (na slovenačkom *dvojni v*), sa *v* izgovorenim kao glas. Poljski se uvek sriče nazivima slova (vidi niže). Slovenačka abeceda nema slova *ć* i *đ*, pa je na slovenačkom sricano ili kucano *ć* *mehki ć*, a *đ* *mehki đ*, sa slovom izgovorenim kao glas; u rečima (*Katić*, *Đurić*) čitaju se kao i dosad. Engleski nazivi i engleski izgovor se ne koriste. Na španskom se slova uvek čitaju nazivima (*be, ce, uve, ye, zeta*), kakvo god bilo ovo podešavanje.

Način sricanja je prekidač „Sriči slova glasovima”, uključen pri novoj instalaciji, u naprednim podešavanjima (Windows: grupa Opcije u konfiguratoru; Android i Apple: odeljak Napredno; NVDA: NVDA podešavanja glasa; program za komandnu liniju: `-m`). Odnosi se na sricanje, kucanje i slovo koje u poruci stoji samo; reči se i dalje izgovaraju normalno. Brojevi, interpunkcija i simboli se u oba načina čitaju imenom iz rečnika sricanja. Brzina sricanja opisana je u [4.4](#44-pauze). Izuzeci su poljski i španski (a i engleski, pogledajte niže): u poljskom slovo ne označava uvek jedan glas (*cz, sz, rz, ch*, *ó* i *u*), pa se slova oba jezika uvek sriču nazivima, kako god prekidač stajao. Dok je jedan od njih izabrani jezik, prekidača nema u NVDA podešavanjima glasa ni u podešavanjima na Androidu i Appleu, kao ni u konfiguratoru sa interfejsom na poljskom; za ostale jezike prekidač zadržava svoju vrednost.

**Engleski** se uvek sriče nazivima slova, šta god prekidač kaže: glas engleskog slova zavisi od reči u kojoj stoji. NVDA podešavanja glasa i aplikacije za Android i Apple ne prikazuju prekidač dok je engleski izabrani jezik. *z* je *zee* u američkom, a *zed* u britanskom i australijskom engleskom.

**Velika slova.** Ako je čitač ekrana podešen da najavljuje velika slova rečju („veliko N” u NVDA-u, „veliko slovo N” u TalkBacku, „veliko početno slovo N” u VoiceOveru, „cap N” na engleskom), Laprdus reč izgovara normalno, a slovo sriče kao i svako drugo: nazivom ili glasom, prema izabranom načinu, i brzinom sricanja. NVDA velika slova najčešće označava povišenim glasom: podešavanje „Procenat promene visine za velika slova” u podešavanjima glasa (podrazumevano 30) podiže visinu sricanog velikog slova, a sledeći znak ili reč vraćaju se na visinu klizača. To važi i kada je uključeno prinudno korišćenje Laprdus visine: promena se tada računa od sredine NVDA klizača visine.

**Slovo samo u poruci.** Čitač ekrana često javlja znak unutar poruke: „Obrisano B”, „B odabrano”, „veliko slovo B” kada delove najave pošalje odvojeno. Suglasnik koji tako stoji sam, kao reč za sebe, Laprdus čita na izabrani način kao i sricano slovo: glasom (*bə*) kada su uključeni glasovi slova, nazivom (*be*) kada nisu. Isto važi za takvo slovo u običnom tekstu (*Plan B*, *tipka F 5*). Predlozi *s* i *k* (na slovenačkom i *v, z, h*, na poljskom *w, z*) ispred reči ostaju predlozi, skraćenice (*USB*, *s.a.r.s.*) i slova u složenicama (*S-klasa*) čitaju se nazivima, a strana slova *q, x, y* uvek nazivima, kao i svako slovo na poljskom; *w* je *duplo v* ili *duplo ve*, kao pri sricanju.

**Rečnik sricanja i glasovi slova.** Vaši unosi u rečniku sricanja (odeljak [5.4](#54-rečnik-sricanja-spellingjson)) važe u oba načina, uz jedan izuzetak: kada se slova sriču glasovima, unos koji je samo naziv slova (*be*, *jot*, *lje*) smatra se nazivom i ustupa mesto glasu, dok se unos koji kaže nešto drugo (na primer *B* → *bum*) izgovara onako kako ste ga napisali. Tako stari unosi kojima ste ispravljali nazive ne isključuju glasove.

### 4.8 Laprdus konfigurator (Windows)

U operativnom sistemu Windows dodatna podešavanja možete da promenite u Laprdus konfiguratoru:

1. Otvorite Windows meni Start, pronađite Laprdus konfigurator u programskoj fascikli Laprdus i otvorite ga tasterom Enter.
2. Ili, ako je Laprdus instaliran kao NVDA dodatak, otvorite NVDA meni > podmeni Laprdus > Laprdus konfigurator

Na ekranu za prijavljivanje u Windows i na ostalim bezbednim ekranima u NVDA meniju nema podmenija Laprdus, kako se sa njih ne bi mogao pokrenuti nijedan program.

Konfigurator je na hrvatskom, srpskom, slovenačkom, poljskom i engleskom jeziku. Prati jezik prikaza Windowsa, a kada ga otvorite iz NVDA menija, prati jezik NVDA-a. Bosanski jezik prikaza daje hrvatski tekst, a svaki drugi jezik engleski. I instalacioni program nudi tih pet jezika, a NVDA dodatak i ovo uputstvo, takođe na engleskom, hrvatskom, srpskom, slovenačkom i poljskom, prate jezik NVDA-a.

Konfigurator omogućava podešavanje:

- Brzine, visine i jačine govora (brzinu i visinu NVDA klizači ubrzavaju, usporavaju, podižu i spuštaju, osim kada je uključeno prinudno korišćenje Laprdus vrednosti; pogledajte [4.1](#41-brzina-govora))
- Intonacije i ubrzanja, za sve glasove: intonacija od 0% (monotono) preko 50% (podrazumevano, prirodni pokreti) do 100% (dvostruko veći pokreti), u SAPI5 programima (u NVDA-u je određuje NVDA klizač Modulacija); ubrzanje množi brzinu govora u SAPI5 programima (od 0,5x na 0% do 3,0x na 100%, podrazumevano 50%, bez ubrzanja), a u NVDA-u se ne koristi jer veće brzine daje NVDA opcija Povećanje brzine. Klizači brzine i visine idu od 0,25x na 0% do 4,0x na 100%, a normalna brzina i visina, 1,0x, su na 50% (pogledajte [4.1](#41-brzina-govora)).
- Kvaliteta glasa: veličine glave, daha, hrapavosti i svetline, kao i niskih, srednjih i visokih tonova, dugmetom „Kvalitet glasa...” ispod pojačanja jačine (pogledajte [4.9](#49-kvalitet-glasa))
- Načina čitanja brojeva
- Trajanja pauza, i one između reči, i brzine sricanja
- Sricanja slova glasovima umesto nazivima
- Glasovnih oznaka sa obrnutim apostrofom (pogledajte [4.10](#410-glasovne-oznake))
- Prilagođavanja korisničkih rečnika

Svi klizači konfiguratora osim pauza prikazuju procenat, a čitač ekrana izgovara isti taj procenat (pogledajte [4.1](#41-brzina-govora)); pauze prikazuju milisekunde. Strelice pomeraju klizač za 1% (pauze za 10 ms, onu između reči za 5 ms), a tasteri Page Up i Page Down za 10% (pauze za 200 ms, onu između reči za 50 ms).

Podešavanja se čuvaju u korisničkoj fascikli `%APPDATA%\Laprdus`. Programi koji koriste SAPI5 koriste ih sva. NVDA dodatak iz njih uzima brzinu, visinu i jačinu sa prekidačima za njihovo prinudno korišćenje, čitanje emodžija i korisničke rečnike; kvalitet glasa, niski, srednji i visoki tonovi, pojačanje jačine, čitanje brojeva, pauze, brzina sricanja, sricanje glasovima i glasovne oznake su NVDA sopstvena podešavanja glasa (pogledajte [3.3](#33-nvda-podešavanja)).

### 4.9 Kvalitet glasa

Četiri podešavanja kvaliteta glasa slede model glasovnih parametara klasičnih formantnih sintetizatora: veličina glave, dah, hrapavost i svetlina. U NVDA to su NVDA sopstvena podešavanja glasa: klizači Veličina glave, Dah, Hrapavost i Svetlina u NVDA podešavanjima glasa, iza jačine, i u krugu govornih podešavanja (Control + NVDA taster + strelice), svako od 0 do 100, a 50 je glas kakav jeste; NVDA ih pamti kao i ostala svoja podešavanja. Laprdus konfigurator ima ista četiri iza dugmeta „Kvalitet glasa...”, ali te vrednosti važe samo za SAPI5 (u datoteci `settings.json` zapisana su kao `speech.head_size`, `speech.breathiness`, `speech.roughness` i `speech.brightness`), kao i njegova podešavanja infleksije. Iza njih, isto u NVDA podešavanjima glasa, u krugu govornih podešavanja i u dijalogu konfiguratora, dolaze još tri podešavanja: Niski tonovi, Srednji tonovi i Visoki tonovi (`speech.bass`, `speech.mid` i `speech.treble`), takođe od 0 do 100, a 50 je zvuk kakav jeste.

- **Veličina glave** – dužina govornog trakta: 0 je 40 % duži (svaki formant ×0,7, glas diva), 100 je 30 % kraći (×1,4, dečji glas). Deluje na sve glasove.
- **Dah** – dah u glasu: 0 je napet, tvrd glas bez daha, 50 glas kakav jeste; iznad 50 u glasu je sve više daha, a 100 je šapat, samo dah bez zvučnosti. Deluje na formantne glasove (Zvonko, Stojan, Mirsad i pevajući glasovi).
- **Hrapavost** – nepravilnosti visine i jačine od titraja do titraja (jitter i shimmer): 0 ih nema, a ni visina ne koleba (potpuno miran glas), 50 je glas kakav jeste; iznad 50 svaki drugi titraj glasa dolazi ranije i slabiji je, promuklost koja raste do 100. Deluje na formantne glasove.
- **Svetlina** – boja tona: 0 je tamno i prigušeno, 100 oštro i svetlo. Deluje na sve glasove kroz nagib celog zvuka oko 1,5 kHz (na formantne i kroz izvor glasa), pa niže vrednosti ublažavaju i glasove kao što su s i š.
- **Niski tonovi** – niske frekvencije, ispod 200 Hz: 0 ih utišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk tačno onakvim kakav jeste. Deluju na sve glasove.
- **Srednji tonovi** – srednje frekvencije, oko 1 kHz (od 500 Hz do 2 kHz): 0 ih utišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk tačno onakvim kakav jeste. Deluju na sve glasove.
- **Visoki tonovi** – visoke frekvencije, iznad 4 kHz: 0 ih utišava za 12 dB, 100 ih pojačava za 12 dB, a 50 ostavlja zvuk tačno onakvim kakav jeste. Deluju na sve glasove.

Ono što niski, srednji i visoki tonovi pojačaju ograničavač drži ispod pune jačine, pa se ništa ne odseca. Zato se na punoj jačini pojačani tonovi čuju slabije nego na manjoj jačini, najviše srednji, u kojima je najglasniji deo govora: Zvonkovi srednji tonovi na 100 na punoj jačini glasniji su za oko 4 dB, a na jačini od 25% za 9 do 12 dB. Josipovi s i š već na snimcima dostižu punu jačinu, pa ih visoki tonovi pojačavaju manje od ostalih njegovih glasova.

### 4.10 Glasovne oznake

Glasovna oznaka je kratka naredba u samom tekstu: obrnuti apostrof (znak `` ` ``) i odmah iza njega kod. Njome deo teksta može da se izgovori drugom brzinom, visinom ili drugim glasom. Oznake su isključene dok ih ne uključite, i tada se čitaju kao svaki drugi tekst.

Uključuje ih podešavanje „Glasovne oznake sa obrnutim apostrofom”: u NVDA i Lindinim podešavanjima glasa, u Laprdus konfiguratoru (grupa Opcije), na Androidu u odeljku Čitanje, a na Apple uređajima u odeljku Napredno. U programu za komandnu liniju to je opcija `--voice-tags`. Podešavanje iz konfiguratora važi za programe koji koriste SAPI5, pa i za NVDA kada govori SAPI5 glasom Laprdusa.

U ostalim programima na Linuxu uključuje ih `"voice_tags": true` u odeljku `speech` datoteke `settings.json`. Za Speech Dispatcher to nije dovoljno: uz svoja uobičajena podešavanja on obrnuti apostrof ukloni iz teksta ili ga pročita imenom pre nego što tekst stigne do Laprdusa. Da bi oznake stigle, u datoteku `speechd.conf` (u fascikli `/etc/speech-dispatcher` ili `~/.config/speech-dispatcher`) dodajte red `SymbolsPreproc "none"` i ponovo pokrenite Speech Dispatcher. On tada više ne imenuje interpunkciju i simbole, pa to uradite samo ako su vam oznake potrebne.

**Pre čitanja tabele isključite oznake.** Ako tabelu slušate Laprdusom dok su uključene, Laprdus će ih izvršiti umesto da ih pročita.

| Oznaka | Značenje |
|---|---|
| `` `vs0 `` – `` `vs100 `` | Brzina: 50 je normalna, 0 najmanja, 100 najveća |
| `` `vb0 `` – `` `vb100 `` | Visina: 50 je normalna, 0 najniža, 100 najviša |
| `` `vf0 `` – `` `vf100 `` | Intonacija: 0 je monotono, 50 prirodna melodija |
| `` `vh0 `` – `` `vh100 `` | Veličina glave (pogledajte [4.9](#49-kvalitet-glasa)); 50 je glas kakav jeste |
| `` `vr0 `` – `` `vr100 `` | Hrapavost (pogledajte [4.9](#49-kvalitet-glasa)); 50 je glas kakav jeste |
| `` `vy0 `` – `` `vy100 `` | Dah (pogledajte [4.9](#49-kvalitet-glasa)); 50 je glas kakav jeste |
| `` `vv0 `` – `` `vv100 `` | Jačina kao deo one koju ste podesili: 100 je vaša jačina, 50 njena polovina |
| `` `v0 `` – `` `v8 `` | Glas: 1 Zvonko, 2 Stojan, 3 Detence, 4 Mirsad, 5 Josip, 7 Baba, 8 Đedo; 0 i 6 su glas koji ste izabrali. Oznaka glasa poništava i brzinu, visinu, intonaciju, jačinu i kvalitet glasa koje su postavile oznake pre nje |
| `` `p500 `` | Pauza u milisekundama (ovde 500), najviše 10000 |
| `` `ts0 ``, `` `ts1 ``, `` `ts2 `` | Sricanje: 0 ga isključuje, 1 sriče slova i cifre, 2 sriče svaki znak |
| `` `lhr ``, `` `lsr ``, `` `lbs ``, `` `lsl `` | Jezik: hrvatski, srpski, bosanski, slovenački |
| `` `00 ``, `` `0 ``, `` `1 ``, `` `2 ``, `` `3 ``, `` `4 `` | Naglašenost sledeće reči: 00 oslabljena, 0 bez isticanja, 1 obična, od 2 do 4 sve jača |

Primer:

```
`vs70 Ovo je brže. `vs50 `vb70 Ovo je više. `v5 Ovo govori Josip. `p500 Ovo dolazi nakon pola sekunde.
```

- Oznaka se piše malim slovima. Stoji na početku teksta, iza razmaka, iza otvorene zagrade ili navodnika ili odmah iza druge oznake, a iza nje dolazi razmak ili interpunkcija. Obrnuti apostrof koji ne počinje takvu oznaku, na primer u programskom kodu, ostaje deo teksta.
- Broj veći od 100 kod klizača važi kao 100.
- Oznaka važi do kraja teksta koji je Laprdus dobio odjednom, a sledeći počinje vašim podešavanjima. Zato nijedna veb-stranica ne može trajno da promeni vaš glas. Kada NVDA čita ceo dokument, šalje ga red po red, pa oznaka važi samo do kraja reda.
- Pri sricanju se oznake čitaju znak po znak.

### 4.11 SSML

SSML je standard organizacije W3C kojim programi u tekstu označavaju kako treba da se izgovori. Laprdus ga podržava uvek, bez ikakvog podešavanja. Kao SSML tumači samo tekst koji je u celini takav dokument, od `<speak>` do `</speak>`. Tekst koji SSML samo pominje, na primer članak ili izvorni kod, čita se kao svaki drugi. NVDA dodatak SSML nikada ne traži u tekstu koji čitate, jer mu NVDA promene glasa šalje na drugi način.

| Element | Šta radi |
|---|---|
| `<prosody>` | Brzina (`rate`), visina (`pitch`), raspon melodije (`range`) i jačina (`volume`) |
| `<break>` | Pauza, zadata trajanjem (`time`) ili jačinom (`strength`), najviše 10 sekundi |
| `<p>`, `<s>` | Pasus i rečenica: kratka pauza između njih |
| `<voice>` | Glas, prema imenu (`name`), jeziku, polu ili uzrastu |
| `<lang>` | Jezik: svaki koji Laprdus govori (hrvatski, srpski, bosanski, slovenački, poljski, španski i engleski); uz svaki drugi ostaje dotadašnji |
| `<say-as>` | Sricanje (`characters`), cifra po cifra (`digits`) ili datum (`date`) |
| `<emphasis>` | Naglašenost reči |
| `<sub>` | Umesto teksta izgovara se zamena (`alias`) |

Primer:

```
<speak>Ovo je <emphasis>važno</emphasis>. <break time="500ms"/> <prosody rate="slow">Ovo je sporije.</prosody></speak>
```

Od ostalih elemenata izgovara se njihov tekst. Brzina, visina, jačina i jezik iz SSML-a ne važe dok je uključeno prinudno korišćenje Laprdus vrednosti. Programu za komandnu liniju opcijom `--plain` možete da kažete da SSML dokument pročita onako kako je napisan.

---

## 5. Rečnici

Rečnici omogućavaju da prilagodite način na koji Laprdus izgovara određene reči, skraćenice, simbole i emodžije. Pomoću rečnika možete da ispravite izgovor stranih reči, dodate izgovor za skraćenice ili prilagodite čitanje posebnih znakova.

### 5.1 Vrste rečnika

Laprdus koristi tri vrste rečnika, od kojih svaka ima posebnu namenu, i uz njih naglasni rečnik:

| Vrsta rečnika | Datoteka | Namena |
|----------------|----------|---------|
| **Glavni rečnik** | `user.json` | Zamena reči i fraza prilagođenim izgovorom |
| **Rečnik sricanja** | `spelling.json` | Izgovor pojedinačnih znakova (slova, brojeva, simbola) |
| **Rečnik emodžija** | `emoji.json` | Pretvaranje emodžija u tekstualni opis |
| **Naglasni rečnik** | `accents.json` | Naglasak, dužina i ton reči (pogledajte [5.11](#511-naglasni-rečnik-accentsjson)) |

**Rečnici za jedan jezik.** Svaki od ovih rečnika može da ima i datoteku samo za jedan jezik, sa oznakom jezika u imenu: `user_hr.json`, `user_sr.json`, `user_bs.json`, `user_sl.json` i `user_pl.json`, a na isti način `spelling_sl.json`, `emoji_sr.json` ili `accents_bs.json`. Engleski ima jedan skup za sva tri izgovora: `user_en.json`, `emoji_en.json`, `accents_en.json` i tako dalje. Datoteka bez oznake važi za sve jezike. Dok Laprdus govori nekim jezikom, prvo dolaze unosi iz datoteke tog jezika, zatim oni iz datoteke za sve jezike, a vaši unosi uvek dolaze pre ugrađenih, pa vaš unos za neku reč ima prednost u odnosu na Laprdusov sopstveni izgovor te reči. U Laprdus konfiguratoru datoteku birate spiskom Jezik pored vrste rečnika (pogledajte [5.6](#56-uređivanje-rečnika-na-windowsu-laprdus-konfigurator)); Android aplikacija i aplikacija za iPhone, iPad i Mac nude isti izbor u svojim uređivačima rečnika.

### 5.2 Lokacije datoteka rečnika

Lokacija datoteka rečnika zavisi od platforme koju koristite:

#### Windows (SAPI5 i NVDA)

Sve datoteke rečnika nalaze se u korisničkoj fascikli Laprdusa:

```
%APPDATA%\Laprdus\
```

Puna putanja je obično: `C:\Users\VašeKorisničkoIme\AppData\Roaming\Laprdus\`

**Kako da otvorite ovu fasciklu:**

1. Pritisnite tastere Windows+R da biste otvorili dijalog „Pokretanje”
2. Upišite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

Datoteke u ovoj fascikli:

| Datoteka | Opis |
|----------|------|
| `settings.json` | Glavna podešavanja Laprdusa |
| `user.json` | Vaš korisnički rečnik izgovora |
| `spelling.json` | Rečnik sricanja (izgovor znakova) |
| `emoji.json` | Rečnik emodžija |
| `accents.json` | Naglasni rečnik |
| `user_sl.json`, `accents_hr.json` ... | Isti rečnici za samo jedan jezik (pogledajte [5.1](#51-vrste-rečnika)) |

**Napomena:** Ove datoteke se kreiraju automatski kada prvi put dodate unos u Laprdus konfiguratoru. Možete i ručno da ih kreirate.

#### Linux

Datoteke rečnika nalaze se u:

```
~/.config/Laprdus/
```

Koristite iste nazive datoteka kao na Windowsu (`user.json`, `spelling.json`, `emoji.json`, `accents.json` i one za jedan jezik).

#### Android

Na Androidu se rečnici uređuju isključivo preko interfejsa aplikacije Laprdus. Datoteke se čuvaju u internoj memoriji aplikacije i nisu direktno dostupne korisniku.

### 5.3 Glavni rečnik (user.json)

Glavni rečnik služi za zamenu reči ili fraza prilagođenim izgovorom. Koristan je za:

- **Strane reči i brendove** - npr. da se „Facebook” izgovara kao „Fejzbuk”
- **Skraćenice** - npr. da se „TV” izgovara kao „Te Ve”
- **Tehničke pojmove** - npr. da se „ChatGPT” izgovara kao „ČetDžipiti”
- **Imena sa neuobičajenim izgovorom** - npr. da se „Sean” izgovara kao „Šon”

#### Format datoteke

Datoteka `user.json` koristi JSON format. Evo primera:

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
            "comment": "Skraćenica za televiziju"
        },
        {
            "grapheme": "ChatGPT",
            "phoneme": "ČetDžipiti",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "AI četbot"
        }
    ]
}
```

#### Opis polja

| Polje | Obavezno | Opis | Podrazumevana vrednost |
|-------|----------|------|-------------------|
| `grapheme` | Da | Izvorni tekst koji se zamenjuje | - |
| `phoneme` | Da | Zamenski izgovor | - |
| `caseSensitive` | Ne | Da li se razlikuju velika i mala slova | `false` |
| `wholeWord` | Ne | Zamenjuje se samo cela reč | `true` |
| `comment` | Ne | Komentar za referencu (ne utiče na izgovor) | - |

#### Objašnjenje opcija

**caseSensitive (razlikovanje velikih i malih slova):**

- `false` (podrazumevano): „Facebook”, „facebook” i „FACEBOOK” se zamenjuju
- `true`: Zamenjuje se samo tačno podudaranje

**wholeWord (samo cela reč):**

- `true` (podrazumevano): Zamenjuje se samo kada je tekst cela reč
    - „TV” u „TV program” se zamenjuje
    - „TV” u „žrtva” se ne zamenjuje (jer je deo veće reči)
- `false`: Zamenjuje se i unutar drugih reči
    - Korisno za sufikse i prefikse

### 5.4 Rečnik sricanja (spelling.json)

Rečnik sricanja definiše kako se izgovaraju pojedinačni znakovi kada čitač ekrana sriče tekst (čitanje znak po znak). Koristan je za:

- **Brojeve** - npr. da se „5” izgovara kao „pet”
- **Interpunkciju** - npr. da se „.” izgovara kao „točka”
- **Posebne znakove** - npr. da se „@” izgovara kao „at”
- **Slova abecede** - ako želite da se neko slovo zove drugačije nego što ga Laprdus sam zove, npr. „W” kao „dvostruko ve”

Slova abecede Laprdus sam imenuje, na izabranom jeziku (pogledajte [4.7](#47-sricanje)), pa ih ugrađeni rečnik ne sadrži; vaš unos za slovo ima prednost nad ugrađenim nazivom. Kada je uključeno sricanje glasovima, unos koji je samo naziv slova se zanemaruje, a svaki drugi unos važi.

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

Laprdus dolazi sa ugrađenim rečnikom sricanja brojeva, interpunkcije i simbola (nazivi su hrvatski). Slova se imenuju ovako:

**Slova abecede** (ugrađena u Laprdus, ne u rečnik):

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

Ćirilična slova imenuju se kao njihovi latinični parnjaci, a velika i mala slova isto.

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

### 5.5 Rečnik emodžija (emoji.json)

Rečnik emodžija pretvara emodži simbole u izgovoreni tekst.

#### Uključivanje čitanja emodžija

**Windows (Laprdus konfigurator):**

1. Otvorite Laprdus konfigurator (Start > Laprdus > Laprdus konfigurator)
2. Tabulatorom pronađite opciju „Čitaj emodžije”
3. Potvrdite izbor u polju za potvrdu
4. Tabulatorom izaberite „U redu” i pritisnite Enter

**NVDA:**

1. Otvorite NVDA meni (NVDA taster + N) > podmeni Laprdus > Laprdus konfigurator
2. Tabulatorom pronađite opciju „Čitaj emodžije”
3. Potvrdite izbor u polju za potvrdu
4. Tabulatorom izaberite „U redu” i pritisnite Enter

**Linux (Linda, Speech Dispatcher):**

1. Otvorite datoteku `~/.config/Laprdus/settings.json` u uređivaču teksta. Ako je nema, napravite je sa ovim sadržajem:

        {
            "speech": {
                "emoji": true
            }
        }

2. Ako datoteka postoji, u njenom odeljku `speech` postavite `"emoji"` na `true` i sačuvajte je
3. Ako koristite Speech Dispatcher, ponovo ga pokrenite; Linda promenu koristi od sledećeg teksta koji izgovori

**Android:**

1. Otvorite aplikaciju Laprdus
2. Dodirnite „Laprdus podešavanja”
3. Pronađite prekidač „Omogući čitanje emodžija” i uključite ga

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

Laprdus dolazi sa obimnim ugrađenim rečnikom emodžija koji sadrži preko 1100 emodžija sa hrvatskim opisima. Evo nekoliko primera:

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

### 5.6 Uređivanje rečnika na Windowsu (Laprdus konfigurator)

Laprdus konfigurator pruža grafički interfejs za jednostavno upravljanje rečnicima. Ovo je **preporučeni metod** za korisnike koji više vole grafički interfejs.

**Kako da otvorite konfigurator:**

- **Iz menija Start:** Start > Laprdus > Laprdus konfigurator
- **Iz NVDA menija:** NVDA taster + N > podmeni Laprdus > Laprdus konfigurator

**Uređivanje rečnika:**

1. U Laprdus konfiguratoru tabulatorom ili kombinacijom Shift+Tab pronađite dugme **„Rečnici...”** i pritisnite Enter
2. Otvara se prozor Upravljanje rečnicima
3. Na vrhu prozora nalazi se padajući meni za izbor vrste rečnika koji želite da prilagodite:
    - **Glavni korisnički rečnik** - za zamenu reči i fraza
    - **Rečnik sricanja** - za izgovor pojedinačnih znakova
    - **Rečnik emodžija** - za pretvaranje emodžija u tekst
    - **Naglasni rečnik** - za naglasak, dužinu i ton reči, za sve njene oblike odjednom (zapis u [5.11](#511-naglasni-rečnik-accentsjson))
4. Izaberite željenu vrstu rečnika strelicom nadole
5. Pored njega spisak **Jezik** bira datoteku: *Svi jezici* uređuje rečnik za sve jezike, a Hrvatski, Srpski, Bosanski, Slovenački, Poljski, Španski ili Engleski rečnik samo tog jezika, engleski jedan za sva tri izgovora (pogledajte [5.1](#51-vrste-rečnika)). Kada promenite vrstu ili jezik, konfigurator najpre čuva rečnik koji ste uređivali

**Dodavanje novog unosa:**

1. Kliknite na dugme **„Dodaj”**
2. Otvara se dijalog za unos:
    - **Izvorni tekst:** Upišite tekst koji želite da zamenite
    - **Zamenski tekst:** Upišite kako želite da se tekst izgovara
    - **Razlikuj velika i mala slova:** Potvrdite izbor ako je važno tačno podudaranje
    - **Samo cela reč:** Potvrdite izbor ako ne želite zamenu unutar drugih reči
    - **Komentar:** Opcioni opis unosa
3. Pritisnite Enter ili tabulatorom pronađite dugme **„U redu”** i potvrdite tasterom Enter da biste sačuvali unos

**Uređivanje postojećeg unosa:**

1. Izaberite unos na spisku strelicama nadole ili nagore
2. Tabulatorom pronađite dugme **„Uredi”**, a korisnici miša mogu i da kliknu dvaput na unos
3. Izmenite željene vrednosti
4. Pritisnite Enter ili tabulatorom pronađite dugme **„U redu”** i pritisnite Enter

**Brisanje unosa:**

1. Izaberite unos na spisku strelicama nagore ili nadole
2. Tabulatorom pronađite dugme **„Izbriši”** i pritisnite Enter

**Dupliciranje unosa:**

1. Izaberite unos koji želite da duplicirate
2. Tabulatorom pronađite dugme **„Dupliciraj”** i pritisnite Enter
3. Novi unos sa kopiranim vrednostima dodaje se na spisak
4. Uredite duplicirani unos po potrebi

**Unos u naglasni rečnik:**

Kada je izabran naglasni rečnik, dijalog za unos ima druga polja:

- **Unos:** reč, osnova, spisak oblika ili glagol sa naglasnim znakovima, u zapisu iz [5.11](#511-naglasni-rečnik-accentsjson), npr. `kontr'o:l*` ili `ur'e:d=i<p`
- **Vrsta unosa:** *Reč* (reč, osnova sa `*` ili oblici sa `|`) ili *Glagol* (cela osnova sa znakom `=` i vrstom ili koren sa dugim *ije*)
- **Jezik:** *Svi jezici*, ili hrvatski, srpski, bosanski, slovenački, poljski, španski odnosno engleski ako unos važi samo za jedan jezik; u naglasnom rečniku jednog jezika polje prikazuje taj jezik i ne može da se promeni
- **Komentar:** opciona beleška, npr. oblici koje unos pokriva

Ispod polja stoji kratak podsetnik na znakove. Unos se proverava istim pravilima po kojima ga Laprdus čita: unos bez naglasnog znaka, sa dva naglaska ili sa nepoznatom vrstom glagola konfigurator odbija i kaže šta nije u redu, pa u datoteku ne može da dospe unos koji bi se pri učitavanju preskočio. Dupliciranje ne menja tekst unosa.

### 5.7 Uređivanje rečnika na Androidu

Android aplikacija pruža ugrađeni interfejs za upravljanje rečnicima.

**Korak 1: Otvorite rečnike**

1. Otvorite aplikaciju Laprdus iz fioke aplikacija
2. Dodirnite dugme **„Laprdus podešavanja”**
3. Dodirnite dugme **„Upravljanje rečnicima”**

**Korak 2: Izaberite vrstu rečnika**

Na vrhu ekrana nalazi se padajući meni za izbor vrste rečnika:

- **Glavni rečnik** - za zamenu reči i fraza
- **Rečnik sricanja** - za izgovor znakova
- **Rečnik emodžija** - za pretvaranje emodžija
- **Naglasni rečnik** - za naglasak reči (zapis u [5.11](#511-naglasni-rečnik-accentsjson))

Dodirnite padajući meni i izaberite željenu vrstu.

**Korak 3: Dodavanje novog unosa**

1. Dodirnite dugme **„+”** (plus) u donjem desnom uglu ekrana
2. Otvara se ekran za unos:
    - **Izvorni tekst:** Upišite reč ili frazu koju želite da zamenite
    - **Zamenski izgovor:** Upišite kako želite da se izgovara
    - **Razlikuj velika i mala slova:** Uključite ako je važno tačno podudaranje
    - **Samo cela reč:** Uključite ako ne želite zamenu unutar drugih reči
    - **Komentar:** Opcioni opis (npr. „Društvena mreža”)
3. Dodirnite dugme **„Sačuvaj”** na dnu ekrana

Za naglasni rečnik ekran za unos ima polja **Unos** (reč, osnova, oblici ili glagol sa naglaskom, npr. `kontr'o:l*`), **Vrsta unosa** (reč ili glagol), **Jezik** (svi jezici ili jedan od sedam) i **Komentar**, sa podsetnikom na znakove ispod njih. Unos koji nije ispravan aplikacija odbija i ispisuje razlog ispod polja.

**Korak 4: Uređivanje postojećeg unosa**

1. Pronađite unos na spisku
2. Dodirnite ga i izaberite **„Uredi”**
3. Izmenite željene vrednosti
4. Dodirnite **„Sačuvaj”**

**Korak 5: Brisanje unosa**

1. Pronađite unos na spisku
2. Dodirnite ga i izaberite **„Izbriši”**
3. Potvrdite brisanje

U istom meniju je i **„Dupliciraj”**, koji od unosa pravi još jedan isti.

**Napomena za korisnike čitača ekrana TalkBack:**

- Koristite standardne TalkBack pokrete za navigaciju
- Dvostruki dodir za aktiviranje dugmadi
- Dvostruki dodir na unosu otvara meni sa „Uredi”, „Dupliciraj” i „Izbriši”

### 5.8 Ručno uređivanje JSON datoteka (napredno)

Ovaj metod je namenjen **naprednim korisnicima** koji žele da direktno uređuju JSON datoteke rečnika. Većini korisnika preporučujemo da koriste Laprdus konfigurator (Windows) ili interfejs Android aplikacije.

**Prednosti ručnog uređivanja:**

- Brže masovno dodavanje/uređivanje velikog broja unosa
- Mogućnost deljenja rečnika sa drugim korisnicima
- Pravljenje rezervnih kopija rečnika

**Korak 1: Otvorite fasciklu sa rečnicima**

**Windows:**

1. Pritisnite Windows+R
2. Upišite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

**Linux:**

1. Otvorite menadžer datoteka
2. Otvorite skrivenu fasciklu `.config` u ličnom direktorijumu
3. Otvorite fasciklu `Laprdus`
    - Ili u terminalu: `cd ~/.config/Laprdus`

**Korak 2: Otvorite ili kreirajte datoteku**

- Ako datoteka već postoji, otvorite je u uređivaču teksta (Windows: Notepad, Linux: gedit, nano, vim)
- Ako datoteka ne postoji, kreirajte novu tekstualnu datoteku sa odgovarajućim imenom:
    - `user.json` za glavni rečnik
    - `spelling.json` za rečnik sricanja
    - `emoji.json` za rečnik emodžija
    - `accents.json` za naglasni rečnik (zapis u [5.11](#511-naglasni-rečnik-accentsjson))
    - ista imena sa oznakom jezika za rečnik jednog jezika, na primer `user_sl.json` ili `accents_hr.json` (pogledajte [5.1](#51-vrste-rečnika))

**Korak 3: Uredite sadržaj**

Koristite JSON format opisan u prethodnim odeljcima (5.3, 5.4, 5.5). Primer za `user.json`:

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
            "comment": "Pretraživač"
        }
    ]
}
```

**VAŽNO - Pravila JSON sintakse:**

- Svi ključevi i tekstualne vrednosti moraju da budu unutar dvostrukih navodnika `"`
- Zarezi `,` između unosa, ALI NE posle poslednjeg unosa
- Vitičaste zagrade `{}` za svaki unos
- Uglaste zagrade `[]` za listu unosa

**Korak 4: Sačuvajte datoteku**

- **Obavezno** sačuvajte datoteku sa **UTF-8 kodiranjem** (za podršku srpskih znakova)
- **Windows Notepad:** Datoteka > Sačuvaj kao > Kodiranje: UTF-8
- **Linux:** Većina uređivača automatski koristi UTF-8

**Korak 5: Primenite promene**

- **Windows SAPI5:** Ne treba ništa da radite: Laprdus promenjeni, novi ili obrisani rečnik primeti pre sledeće rečenice programa
- **NVDA:** Ne treba ništa da radite: dodatak promenjeni, novi ili obrisani rečnik primeti pre nego što NVDA ponovo progovori; ako ne čujete promenu, pređite na drugi sintetizator, pa se vratite na Laprdus
- **Linux:** Ponovo pokrenite aplikaciju ili Speech Dispatcher: `systemctl --user restart speech-dispatcher`

**Napomena:** Ako uredite rečnik dok je Android aplikacija pokrenuta, promene se neće videti sve dok ne osvežite spisak ili ponovo ne otvorite aplikaciju.

### 5.9 Primeri praktične upotrebe

#### Primer 1: Strane kompanije i brendovi

Mnoge strane kompanije i brendovi imaju izgovor koji se razlikuje od pisanog oblika:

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

#### Primer 2: Skraćenice

Skraćenice za koje želite da se čitaju slovo po slovo:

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
    "comment": "Skraćenica za Hrvatsku"
}
```

```json
{
    "grapheme": "EU",
    "phoneme": "E U",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Evropska unija"
}
```

#### Primer 3: Tehnički pojmovi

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

#### Primer 4: Imena sa neuobičajenim izgovorom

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

#### Primer 5: Zamena unutar reči (wholeWord: false)

Da biste zamenili sufikse ili prefikse, podesite `wholeWord` na `false`:

```json
{
    "grapheme": "tion",
    "phoneme": "šen",
    "caseSensitive": false,
    "wholeWord": false,
    "comment": "Engleski sufiks -tion"
}
```

Sa ovim unosom reči kao što je „information” sadrže izgovor „šen” umesto „tion”.

### 5.10 Rešavanje problema sa rečnicima

#### Problem: Promene u rečniku se ne primenjuju

**Mogući uzroci i rešenja:**

1. **Primena korisničkih rečnika je isključena**
    - Uključite opciju **„Primena korisničkih rečnika”** u Laprdus konfiguratoru (Windows) ili u Laprdus podešavanjima (Android)

2. **Sintaksna greška u JSON datoteci**
    - Proverite da li su svi navodnici pravilno zatvoreni
    - Proverite da li su zarezi na pravim mestima
    - Koristite JSON validator na mreži da biste proverili sintaksu

3. **Datoteka nije sačuvana sa UTF-8 kodiranjem**
    - U Notepadu: Datoteka > Sačuvaj kao > Kodiranje: UTF-8
    - U drugim uređivačima: proverite podešavanja kodiranja

4. **Sintetizator nije ponovo pokrenut** (Linux; SAPI5 i NVDA promenjeni rečnik čitaju sami)
    - Zatvorite i ponovo otvorite aplikaciju
    - Ili ponovo pokrenite Speech Dispatcher: `systemctl --user restart speech-dispatcher`

5. **Datoteka je na pogrešnoj lokaciji**
    - Windows: `%APPDATA%\Laprdus\`
    - Linux: `~/.config/Laprdus/`

6. **Unos je u datoteci drugog jezika**
    - Unos u `user_sl.json` važi samo dok Laprdus govori slovenački, a unos u `user_en.json` dok govori engleski u bilo kom od tri izgovora; unosi za sve jezike idu u `user.json`
    - U konfiguratoru proverite spisak Jezik pored vrste rečnika

#### Problem: Reč se zamenjuje na pogrešnim mestima

**Rešenje:** Uključite opciju **„Samo cela reč”** za problematični unos ili ručno promenite vrednost za taj unos u konfiguracionoj datoteci, `wholeWord: true`

Primer problema: Unos za „TV” zamenjuje i deo reči „žrtva” jer sadrži „TV”.

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "wholeWord": true
}
```

#### Problem: Zamena ne radi za velika/mala slova

**Rešenje:** Proverite opciju **„Razlikuj velika i mala slova”** za problematični unos ili proverite upis u konfiguracionoj datoteci za taj unos, `caseSensitive`

- Za zamenu nezavisno od veličine slova: `caseSensitive: false`, odnosno isključeno
- Za tačno podudaranje: `caseSensitive: true`, odnosno uključeno

#### Problem: Sintaksna greška u JSON-u

Česte greške u JSON formatu:

**Zaboravljen zarez:**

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

**Rešenje:** Proverite da li je čitanje emodžija uključeno

1. Otvorite Laprdus konfigurator ili Android podešavanja
2. Pronađite opciju „Čitaj emodžije” (na Androidu „Omogući čitanje emodžija”)
3. Uključite opciju
4. Sačuvajte podešavanja

---

### 5.11 Naglasni rečnik (accents.json)

Formantni glasovi (Zvonko, Stojan, Mirsad i pevajući glasovi) sami određuju mesto naglaska, dužinu i ton svake reči: prvo iz naglasnih znakova u tekstu, zatim iz ugrađenog leksikona, pa po pravilima za nastavke i vrste reči (pozajmljenice i izvedenice sa dugim poslednjim slogom osnove, glagoli sa prefiksom, glagoli na -ovati), a ako ništa ne odgovara, naglasak ide na prvi slog. Reč koja tako bude pogrešno naglašena može da se ispravi u naglasnom rečniku, i to ne samo jedan njen oblik: unos može da pokrije celu osnovu, spisak oblika ili ceo glagol sa svim licima i vremenima. Snimljeni glasovi (Josip i izvedeni) naglasak određuju na isti način i koriste isti rečnik; rečnik važi za izabrani jezik, kojim god glasom da se govori.

Datoteka `accents.json` stoji uz ostale rečnike (`%APPDATA%\Laprdus` na Windowsu, `~/.config/Laprdus` na Linuxu) i učitava se zajedno s njima kada su korisnički rečnici uključeni. Učitava se jednom, pri pokretanju i pri promeni datoteke; govor zbog nje nije nimalo sporiji. Naglasni rečnik jednog jezika (`accents_sl.json`, `accents_hr.json` ...) sadrži unose tog jezika bez polja `language`; unos u njemu koji navodi drugi jezik se preskače. Za istu reč ili glagol unos iz datoteke jezika ima prednost u odnosu na onaj iz `accents.json`.

#### Zapis

Unosi se pišu u zapisu ugrađenog leksikona:

| Znak | Značenje |
|------|----------|
| `'` | ispred naglašenog samoglasnika (ili slogotvornog r); ton se bira sam |
| `^` | ispred naglašenog samoglasnika: silazni naglasak |
| `/` | ispred naglašenog samoglasnika: uzlazni naglasak |
| `:` | iza dugog samoglasnika |
| `*` | na kraju: osnova, koja važi i za oblike sa do tri slova više (kontróla, kontróle, kontrólom) |
| `\|` | `osnova\|nastavak\|nastavak`: po jedan tačan oblik za svaki nastavak; prazan nastavak je sama osnova |

Primer datoteke:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "kontr'o:l*", "comment": "kontróla, kontróle, kontrólom" },
        { "word": "sign'a:l|a|u|om|e|i|ima", "comment": "signála, signálu...; sìgnal ostaje kako jeste" },
        { "word": "p^oruk*", "comment": "pȍruka: silazni naglasak na prvom slogu" },
        { "word": "dir'ektor*", "language": "sr", "comment": "samo na srpskom, kojim god glasom" },
        { "verb": "ur'e:d=i<p", "comment": "uréditi, urédim, urédio, uređen" },
        { "verb": "dijel:i", "comment": "podijeliti, raspodijeliti, podijelim, podijeljen" }
    ]
}
```

- `word`: reč, osnova (`*`) ili spisak oblika (`|`).
- `verb`: glagol. Piše se cela osnova sa naglaskom infinitiva, znak `=` i vrsta: `i` za glagole na -iti/-im, `a` na -ati/-am, `u` na -nuti/-nem, `t` na -ati sa drugom osnovom u prezentu i `e` za tu osnovu (`pok'a:z=t` i `pok'a:ž=e`). Iza vrste mogu da stoje oznake: `<` pomera naglasak jedan slog unazad u prezentu, `p` i u trpnom pridevu (*ùključim, ùključen*), na srpskom, hrvatskom i bosanskom jednako, `n` kada je imperativ jednak obliku neke imenice (potvrdi, uredi), pa se čita kao glagol samo na početku rečenice. Glagol sa dugim *ije* u korenu piše se kao `korijen:vrsta` i važi sa svakim prefiksom.
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` ili `en` ograničava unos na taj jezik (`en` je engleski u sva tri izgovora, `en_us`, `en_gb` i `en_au` samo jedan izgovor), kojim god glasom da se govori; bez toga važi za sve jezike osim španskog i engleskog (za slovenački i poljski kada može da se pročita u njihovom zapisu), koji koriste samo unose u kojima su navedeni (španski samo reči, s jednim apostrofom ispred naglašenog samoglasnika: `v'ideo`). Slovenački unos piše se u zapisu slovenačkih rečnika (`mésto`, `člôvek`, `p'əs`, `d'é:la*`): ostrivec za dugi naglašeni samoglasnik (é, ó uski), strešica za dugi široki ê, ô, krativec za kratki naglašeni, `ə` za poluglasnik i `w` za l koji se izgovara kao u (bíw). Poljski unos je uvek reč (glagolskih unosa na poljskom nema) i piše se u svom zapisu: `'` ispred naglašenog samoglasnika (`matem'atyka`, `men'u`); `-` između dva slova koja su dva glasa tamo gde bi ih pravila pročitala kao jedan (`mar-znąć`: r i z, a ne rz; `pod-ziemny`; `s-inus`: tvrdo s; `ne-utralny`: dva samoglasnika, a ne dvoglas); pisanje, znak jednakosti i izgovor kada se slova čitaju drugačije nego što su napisana (`jury=ż'iri`); `*` na kraju čini unos osnovom za svaku reč koja počinje tim slovima (`mar-zn*`: marznąć, marzniesz). Engleski unosi opisani su niže.
- `comment`: beleška za vas, Laprdus je ne čita.

Tačan oblik ima prednost nad osnovom, duža osnova nad kraćom, a vaš unos nad ugrađenim. Naglasni znakovi napisani u samom tekstu ili u zameni glavnog rečnika (`telèfon`) imaju prednost nad svime.

Neispravan unos (bez naglasnog znaka, sa dva naglaska, sa nepoznatim slovom ili nepoznatom vrstom glagola) se preskače, a ostali važe. Na komandnoj liniji `laprdus -w` ispisuje koliko je unosa prihvaćeno i šta nije bilo u redu sa prvim odbijenim; NVDA dodatak to upisuje u svoj dnevnik. Rezultat možete odmah da čujete:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**Engleski.** Engleski se ispravlja unosima za cele reči, u `accents_en.json` ili poljem `language`; glagoli, osnove i spiskovi oblika za engleski ne postoje. Engleski unos je reč, znak `=` i njen izgovor, po jedan znak za svaki glas, sa `'` ispred naglašenog samoglasnika i `%` ispred samoglasnika sa sporednim naglaskom. Samoglasnici se zovu po rečima leksičkih skupova J. C. Wellsa (*Accents of English*, 1982), pa jedan unos važi za sva tri izgovora: Laprdus iz njega pravi samoglasnike svakog izgovora, a `r` napisano tamo gde ga ima američki engleski u britanskom i australijskom se ne izgovara kada iza njega nema samoglasnika. START se piše `Ar`, NORTH i FORCE `Or`, NURSE `3r`, završetak reči *letter* `@r`. Unos bez `'` ili sa znakom koji zapis nema se preskače; unos možete da poslušate sa `laprdus -L en-US "tomato"`. Reč čiji se izgovori razlikuju na način koji skupovi ne obuhvataju dobija unos za jedan izgovor:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "tomato=t@m'Ato", "language": "en", "comment": "PALM, kao u britanskom i australijskom engleskom" },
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

**Uređivanje:** naglasni rečnik se uređuje kao i ostali rečnici: u Laprdus konfiguratoru na Windowsu (dugme **Rečnici...**, vrsta rečnika *Naglasni rečnik*, pogledajte [5.6](#56-uređivanje-rečnika-na-windowsu-laprdus-konfigurator)), u Android aplikaciji ([5.7](#57-uređivanje-rečnika-na-androidu)) i u aplikaciji za iPhone, iPad i Mac (kartica Rečnici, vrsta *Naglasni rečnik*). Svaki unos ima polja Unos, Vrsta unosa (reč ili glagol), Jezik i Komentar, a uređivač ga proverava istim pravilima po kojima ga Laprdus čita, pa neispravan unos ne može da bude sačuvan. Datoteku možete i dalje da uređujete ručno ([5.8](#58-ručno-uređivanje-json-datoteka-napredno)); aplikacije na Androidu i Appleu čitaju je iz iste fascikle kao ostale rečnike kada su korisnički rečnici uključeni.

## 6. Glasovi

### 6.1 Dostupni glasovi

Laprdus sadrži sedamnaest glasova - jedan osnovni, tri izvedena, tri formantna i deset pevajućih. **Glas govori jezike na kojima ima ime.** Formantni glasovi Zvonko, Stojan i Mirsad govore svih sedam jezika, engleski u svakom od tri izgovora, i na svakom imaju svoje ime (kolona „Jezici i imena”), pevajući glasovi govore sve osim španskog i engleskog pod istim imenima, a osnovni i izvedeni glasovi hrvatski, srpski i bosanski; kada se od glasa zatraži jezik koji ne govori (slovenački, poljski ili engleski tekst uz Josipa), taj tekst izgovara Zvonko. Glas određuje samo zvuk; jezik (hrvatski, srpski, bosanski, slovenački, poljski, španski ili engleski) određuje pravila izgovora, naglasni rečnik, reči za brojeve (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) i nazive slova pri sricanju, a bira se odvojeno od glasa, na svakoj platformi na svoj način (pogledajte [6.3](#63-izbor-glasa)). *Izvorni jezik* u tabeli je jezik kojim glas govori kada se ništa drugo ne zatraži. Španski je latinoamerički španski u prvoj verziji, koju izvorni govornici još nisu proverili. **Podrazumevani glas je Zvonko**, na svim platformama i za sve jezike. Oznaka glasa (u koloni Oznaka) ista je na svakom jeziku i namerno se piše bez dijakritičkih znakova, da bi se glasovi sigurno registrovali na svakoj platformi; oznake iz prethodnih verzija (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) i dalje važe u sačuvanim podešavanjima i skriptama. Glas Vlado iz prethodnih verzija je uklonjen: gde je bio izabran (`vlado`), govori Josip.

| Glas | Oznaka | Vrsta | Izvorni jezik | Jezici i imena | Opis |
|------|--------|-------|---------------|------|------|
| **Josip** | `josip` | Osnovni | Hrvatski | hrvatski, srpski, bosanski | Muški glas normalne visine. |
| **Detence** | `detence` | Izvedeni | Hrvatski | hrvatski, srpski, bosanski | Dečji glas. Izveden iz glasa Josip sa povišenom visinom. |
| **Baba** | `baba` | Izvedeni | Hrvatski | hrvatski, srpski, bosanski | Stariji ženski glas. Izveden iz glasa Josip sa blago povišenom visinom. |
| **Đedo** | `djedo` | Izvedeni | Srpski | hrvatski, srpski, bosanski | Stariji muški glas. Izveden iz glasa Josip sa sniženom visinom. |
| **Zvonko** | `zvonko` | Formantni | Hrvatski | hrvatski *Zvonko*, srpski *Milorad*, bosanski *Senad*, slovenački *Boštjan*, poljski *Janusz*, španski *Mateo*, engleski *Michael* | Muški glas. Govor nastaje po pravilima, bez snimaka. Podrazumevani glas. |
| **Stojan** | `stojan` | Formantni | Srpski | hrvatski *Krešimir*, srpski *Stojan*, bosanski *Enes*, slovenački *Matjaž*, poljski *Franciszek*, španski *Gabriel*, engleski *John* | Muški glas, dublji i tamniji. Govor nastaje po pravilima, bez snimaka. |
| **Mirsad** | `mirsad` | Formantni | Bosanski | hrvatski *Ante*, srpski *Aleksandar*, bosanski *Mirsad*, slovenački *Jernej*, poljski *Piotr*, španski *Rafael*, engleski *Chris* | Muški glas, viši i melodičniji. Govor nastaje po pravilima, bez snimaka. |
| **Orguljaš - Vila Velebita** | `orguljas` | Pevajući | Hrvatski | svi osim španskog i engleskog, isto ime | Zvonko za orguljama: peva *Vilu Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Pevajući | Hrvatski | svi osim španskog i engleskog, isto ime | Zvonko kao cela klapa: peva *Vilu Velebita*. |
| **Lika Velebit** | `lika_velebit` | Pevajući | Hrvatski | svi osim španskog i engleskog, isto ime | Zvonko peva svojim glasom, u svojoj visini: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Pevajući | Srpski | svi osim španskog i engleskog, isto ime | Stojan kao truba: peva *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Pevajući | Srpski | svi osim španskog i engleskog, isto ime | Stojan kao harmonika: peva *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Pevajući | Srpski | svi osim španskog i engleskog, isto ime | Stojan peva svojim glasom: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Pevajući | Bosanski | svi osim španskog i engleskog, isto ime | Mirsad peva sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Pevajući | Bosanski | svi osim španskog i engleskog, isto ime | Mirsad kao saz: peva *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Pevajući | Bosanski | svi osim španskog i engleskog, isto ime | Mirsad peva svojim glasom: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Pevajući | Hrvatski | svi osim španskog i engleskog, isto ime | Zvonko svojim glasom peva bećarac: svaki deseterački dvostih leže na napev. |

### 6.2 Osnovni i izvedeni glasovi

**Osnovni glas** (Josip) koristi fizičke snimke fonema - stvarne zvučne zapise govornika.

**Izvedeni glasovi** (Detence, Baba, Đedo) koriste iste zvučne zapise kao osnovni glas, ali sa prilagođenom visinom glasa:

- **Detence** koristi Josipove foneme sa visinom 1,5x (viši glas)
- **Baba** koristi Josipove foneme sa visinom 1,2x (blago viši glas)
- **Đedo** koristi Josipove foneme sa visinom 0,75x (niži glas)

Osnovni i izvedeni glasovi govore hrvatski, srpski i bosanski: Josip na srpskom kaže *hiljada* i sriče *lje*, Đedo na hrvatskom *tisuća* i *elj*. Nisu namenjeni slovenačkom, poljskom, španskom ni engleskom: kada je izabran jedan od njih, umesto njih govori Zvonko (na slovenačkom Boštjan, na poljskom Janusz, na španskom Mateo, na engleskom Michael).

**Formantni glasovi** (Zvonko, Stojan, Mirsad) ne koriste snimke. Govor se u celosti izračunava po pravilima, kao kod klasičnih formantnih sintetizatora: iz teksta se određuju glasovi, naglasak i rečenična intonacija, a zatim formantni sintetizator stvara zvuk. Zato ovi glasovi:

- ne traže datoteke sa glasovnim podacima
- ostaju čisti i razumljivi pri veoma velikim brzinama, jer se brzina i visina ne dobijaju naknadnom obradom zvuka
- imaju rečeničnu intonaciju (izjava, pitanje, zarez, uzvik)
- brojeve izgovaraju, kao i svi glasovi, prema izabranom jeziku (hrvatski: *tisuća*, *milijun*; srpski: *hiljada*, *milion*, *dvesta*; bosanski: *hiljada*, *milion*, *dvjesto*; slovenački: *tisoč*, *milijon*, *enaindvajset*; poljski: *tysiąc*, *milion*, *dwadzieścia jeden*; španski: *mil*, *millón*, *veintiuno*; engleski: *thousand*, *million*, a u britanskom i australijskom *one hundred and five*)

Ako formantni glas neku reč naglasi na pogrešnom slogu, naglasak možete da odredite u rečniku izgovora uobičajenim naglasnim znakovima, na primer `telèfon`, `gláva`, `kȕća` ili `grȃd`.

**Pevajući glasovi** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit i Bećarac Zvonkovim glasom, Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska i Solunac Stojanovim, Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu i Sarajevo Bembaša Mirsadovim) formantni su glasovi koji tekst ne govore nego pevaju, kao što su to radili pevajući glasovi klasičnih sintetizatora i stonih računara. Svaki slog dobija jednu notu narodne pesme (Zvonkovi glasovi pevaju *Vilu Velebita*, Stojanovi *Kreće se lađa francuska*, Mirsadovi *Kad ja pođoh na Bembašu*), na onom od svojih pet jezika (hrvatski, srpski, bosanski, slovenački, poljski) koji je izabran; prva strofa pesme tačno leže na melodiju, a svaki drugi tekst peva se na istu melodiju, slog po slog, ispočetka sa svakom novom rečenicom koju program pošalje. Brzina govora određuje tempo, visina transponuje pesmu, a intonacija određuje dubinu vibrata (0% ga isključuje). Umesto grkljana svaki glas ima svoj „instrument”: orgulje sa odjekom crkve, klapu od nekoliko glasova sa basom oktavu niže, trubu, dva harmonikaška piska štimovana s razlikom od nekoliko centi, sevdalijski glas sa širokim vibratom i saz sa tremolom. Lika Velebit, Solunac i Sarajevo Bembaša pevaju običnim glasom Zvonka, Stojana i Mirsada, bez instrumenta i odjeka, a pesma im je preneta u visinu u kojoj inače govore.

### 6.3 Izbor glasa

#### Windows SAPI5

SAPI5 nudi svaki Laprdus glas jednom za svaki jezik kojim govori, ukupno 89 glasova, a svaki se zove Laprdus, pa ime glasa na tom jeziku i jezik: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Janusz - Polish (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian i tako dalje. SAPI5 glas bira i glas i jezik; Laprdus konfigurator nema izbor glasa, a njegova podešavanja važe za sve njih. Podrazumevani glas je Zvonko.

1. Otvorite Kontrolnu tablu
2. Izaberite „Lakši pristup” > „Prepoznavanje govora” > „Pretvaranje teksta u govor”
3. U padajućem meniju „Izbor glasa” izaberite željeni glas i jezik, na primer Laprdus Krešimir - Croatian ili Laprdus Boštjan - Slovenian
4. Kliknite na „Primeni”

#### NVDA

U NVDA-u se jezik i glas biraju odvojeno (pogledajte [3.3](#33-nvda-podešavanja)); spisak glasova prikazuje glasove izabranog jezika, pod imenima koja na njemu imaju. Podrazumevani glas je Zvonko.

**Metod 1: Podešavanja govora**

1. Otvorite NVDA meni (NVDA taster + N)
2. Izaberite Opcije > Podešavanja > Govor
3. U padajućem meniju „Jezik” izaberite hrvatski, srpski, bosanski, slovenački, poljski, španski ili jedan od tri engleska (English (United States), English (United Kingdom), English (Australia))
4. U padajućem meniju „Glas” izaberite željeni glas (glasovi tog jezika: 17 na hrvatskom, srpskom i bosanskom, 13 na slovenačkom i na poljskom, 3 na španskom, 3 na svakom engleskom)
5. Pritisnite „U redu” ili „Primeni”

**Metod 2: Krug govornih podešavanja**

1. Pritiskajte Control + NVDA taster + strelica nalevo/nadesno dok ne dođete do podešavanja „Glas” ili „Jezik”, a zatim strelicom nagore/nadole promenite vrednost
2. Ili koristite Control + NVDA taster + V da biste otvorili dijalog za izbor glasa

Ako je uključena NVDA opcija „Automatska promena jezika (kada je podržana)”, Laprdus među hrvatskim, srpskim, bosanskim, slovenačkim, poljskim, španskim i tri engleska sam prelazi prema jeziku teksta, ne menjajući glas; ako glas ne govori taj jezik, taj tekst izgovara Zvonko.

#### Linux (Speech Dispatcher)

Speech Dispatcher svaki glas navodi za svaki jezik kojim govori, pod imenom koje na njemu ima (Stojan je pod hrvatskim naveden kao Krešimir), a glas se može izabrati bilo kojim od svojih imena. Jezik zahteva (`-l`) određuje jezik, a glas (`-y`) ostaje onaj koji ste izabrali; bez izabranog glasa govori Zvonko, na svakom jeziku. Engleski su tri jezika, `en-US`, `en-GB` i `en-AU`; sam `-l en` je engleski podešen kao `english` pod `voice` u `settings.json`, inače izgovor regiona sistema kada je to SAD, Ujedinjeno Kraljevstvo ili Australija, inače američki. Simbolički glasovi su isti za sve jezike: MALE1 je Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; na slovenačkom, poljskom, španskom i engleskom, kojima snimljeni glasovi ne govore, umesto njih govori Zvonko.

```bash
# Spisak dostupnih glasova
spd-say -o laprdus -L

# Korišćenje određenog glasa (govori svoj izvorni jezik)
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

Za trajnu promenu u čitaču ekrana Orca:

1. Otvorite Orca podešavanja (Insert+razmaknica)
2. Na kartici „Voice” izaberite željeni glas iz padajućeg menija; jezik kojim govori određuje jezik koji Orca traži

#### Android

Laprdus sistemu nudi svaki glas pod svakim jezikom kojim govori (89 sistemskih glasova: Josip i glasovi izvedeni iz njega nisu ponuđeni pod slovenačkim, poljskim, španskim i engleskim, a pevajući pod španskim i engleskim). Jezik koji zatraži TalkBack ili druga aplikacija određuje jezik, a glas ostaje onaj izabran u aplikaciji (ako ne govori taj jezik, govori Zvonko); podrazumevani je Zvonko.

1. Otvorite aplikaciju Laprdus
2. Dodirnite „Laprdus podešavanja”
3. U odeljku „Glas” dodirnite padajući meni **„Glas”**
4. Izaberite željeni glas sa spiska (prikazuje glasove jezika kojim se govori, pod imenima koja na njemu imaju; izbor jezika koji glas ne govori menja glas u Zvonka)
5. U meniju **„Jezik”** izaberite jezik za govor u samoj aplikaciji; kada je uključeno „Prinudno koristi jezik”, tim jezikom se govori i kada aplikacije zatraže drugi

Da biste promenili podrazumevani glas u sistemu:

1. Otvorite Podešavanja > Pristupačnost > Izlaz za pretvaranje teksta u govor
2. Dodirnite ikonu zupčanika pored „Laprdus TTS”
3. Izaberite željeni glas

#### Apple (iPhone, iPad i Mac)

U Izgovorenom sadržaju (iOS: Podešavanja > Pristupačnost > Izgovoreni sadržaj > Glasovi; macOS: Sistemska podešavanja > Pristupačnost > Izgovoreni sadržaj > Sistemski glas > Upravljaj glasovima) i u VoiceOver podešavanjima glasa svaki Laprdus glas je naveden pod svakim jezikom kojim govori, pod imenom koje na njemu ima; stavka koju izaberete bira i glas i jezik. U aplikaciji Laprdus meni „Jezik” bira jezik za govor u samoj aplikaciji, a meni „Glas” glas, među glasovima tog jezika. Podrazumevani glas je Zvonko.

---

## 7. Rešavanje problema

### 7.1 Česti problemi

#### Nema zvuka

1. Proverite da li je Laprdus izabran kao aktivni sintetizator
2. Proverite da jačina nije podešena na 0
3. Proverite sistemsku jačinu zvuka na računaru
4. Ponovo pokrenite program koji koristite

#### Govor je prebrz ili prespor

Podesite brzinu govora:

- U NVDA-u: NVDA taster + N > Opcije > Podešavanja > Govor > Brzina
- Na Androidu: Otvorite aplikaciju Laprdus i podesite klizač brzine u Laprdus podešavanjima
- U programu za komandnu liniju: koristite opciju `-r`

#### NVDA ne pronalazi Laprdus

1. Proverite da li je dodatak ispravno instaliran (NVDA meni > Alati > Prodavnica dodataka)
2. Ponovo pokrenite NVDA
3. Proverite da dodatak nije onemogućen

#### Speech Dispatcher ne radi na Linuxu

1. Proverite da li je Laprdus modul instaliran:

        spd-say -O

2. Proverite konfiguraciju:

        grep laprdus /etc/speech-dispatcher/speechd.conf

3. Ponovo pokrenite Speech Dispatcher:

        systemctl --user restart speech-dispatcher

### 7.2 Dijagnostički dnevnici

#### NVDA dodatak

Da biste uključili dijagnostičke dnevnike za NVDA dodatak:

1. Kreirajte praznu datoteku `laprdus_debug` u privremenoj fascikli
    - Windows: `%TEMP%\laprdus_debug`
2. Ponovo pokrenite NVDA
3. Dnevnici se čuvaju u `%TEMP%\laprdus_debug.log`

Dnevnik sadrži početak svakog teksta koji NVDA izgovori i svaki znak koji sriče, pa u njemu mogu biti lični podaci: poruke, imena, adrese. Pročitajte ga pre nego što ga bilo kome pošaljete, uklonite ono što je privatno i pošaljite ga e-poštom umesto da ga priložite javnoj prijavi. Kada završite, izbrišite datoteke `laprdus_debug` i `laprdus_debug.log` i ponovo pokrenite NVDA.

#### Linux

Koristite opciju `-w` za opširniji ispis:

```bash
laprdus -w "Test"
```

### 7.3 Kontakt i podrška

Za pomoć i podršku:

- **E-pošta:** hrvojekatic@gmail.com
- **Veb stranica:** https://hrvojekatic.com/laprdus
- **Izvorni kod:** https://github.com/hkatic/laprdus

Kada prijavljujete problem, navedite:

- Verziju Laprdusa
- Operativni sistem
- Korišćeni čitač ekrana (ako je primenljivo)
- Opis problema
- Korake za reprodukciju problema

U javnu prijavu nemojte stavljati lične podatke, ni svoje ni tuđe.

---

Poslednja izmena: novembar 2026.

# Laprdus - Uporabniški priročnik

Različica 2.0

---

## Kazalo

1. [Uvod](#1-uvod)
    - [1.1 Kaj je Laprdus?](#11-kaj-je-laprdus)
    - [1.2 Komu je Laprdus namenjen?](#12-komu-je-laprdus-namenjen)
    - [1.3 Podprte platforme](#13-podprte-platforme)
    - [1.4 Zmožnosti](#14-zmožnosti)
2. [Nameščanje](#2-nameščanje)
    - [2.1 Windows SAPI5](#21-windows-sapi5)
    - [2.2 Dodatek za NVDA](#22-dodatek-za-nvda)
    - [2.3 Linux](#23-linux)
    - [2.4 Android](#24-android)
3. [Uporaba](#3-uporaba)
    - [3.1 Osnovna uporaba](#31-osnovna-uporaba)
    - [3.2 Ukazna vrstica (Linux in Windows)](#32-ukazna-vrstica-linux-in-windows)
    - [3.3 Nastavitve v NVDA](#33-nastavitve-v-nvda)
    - [3.4 Aplikacija za Android](#34-aplikacija-za-android)
4. [Nastavitve](#4-nastavitve)
    - [4.1 Hitrost govora](#41-hitrost-govora)
    - [4.2 Višina glasu](#42-višina-glasu)
    - [4.3 Glasnost](#43-glasnost)
    - [4.4 Premori](#44-premori)
    - [4.5 Način branja števil](#45-način-branja-števil)
    - [4.6 Intonacija](#46-intonacija)
    - [4.7 Črkovanje](#47-črkovanje)
    - [4.8 Konfigurator Laprdus (Windows)](#48-konfigurator-laprdus-windows)
    - [4.9 Kakovost glasu](#49-kakovost-glasu)
    - [4.10 Glasovne oznake](#410-glasovne-oznake)
    - [4.11 SSML](#411-ssml)
5. [Slovarji](#5-slovarji)
    - [5.1 Vrste slovarjev](#51-vrste-slovarjev)
    - [5.2 Kje so datoteke slovarjev](#52-kje-so-datoteke-slovarjev)
    - [5.3 Glavni slovar (user.json)](#53-glavni-slovar-userjson)
    - [5.4 Slovar črkovanja (spelling.json)](#54-slovar-črkovanja-spellingjson)
    - [5.5 Slovar emodžijev (emoji.json)](#55-slovar-emodžijev-emojijson)
    - [5.6 Urejanje slovarjev v sistemu Windows](#56-urejanje-slovarjev-v-sistemu-windows-konfigurator-laprdus)
    - [5.7 Urejanje slovarjev v Androidu](#57-urejanje-slovarjev-v-androidu)
    - [5.8 Ročno urejanje datotek JSON](#58-ročno-urejanje-datotek-json-napredno)
    - [5.9 Primeri praktične uporabe](#59-primeri-praktične-uporabe)
    - [5.10 Odpravljanje težav s slovarji](#510-odpravljanje-težav-s-slovarji)
    - [5.11 Naglasni slovar (accents.json)](#511-naglasni-slovar-accentsjson)
6. [Glasovi](#6-glasovi)
    - [6.1 Razpoložljivi glasovi](#61-razpoložljivi-glasovi)
    - [6.2 Osnovni in izpeljani glasovi](#62-osnovni-in-izpeljani-glasovi)
    - [6.3 Izbira glasu](#63-izbira-glasu)
7. [Odpravljanje težav](#7-odpravljanje-težav)
    - [7.1 Pogoste težave](#71-pogoste-težave)
    - [7.2 Diagnostični dnevniki](#72-diagnostični-dnevniki)
    - [7.3 Stik in podpora](#73-stik-in-podpora)

---

## 1. Uvod

### 1.1 Kaj je Laprdus?

Laprdus je govorni sintetizator (TTS – Text-to-Speech) za hrvaščino, srbščino, bosanščino, slovenščino, poljščino, latinskoameriško španščino in angleščino. Njegovi prvotni glasovi uporabljajo tehnologijo konkatenativne sinteze in govor sestavljajo iz vnaprej posnetih fonemskih enot, formantni glasovi pa govor v celoti izračunajo po pravilih, brez posnetkov. Formantni glasovi govorijo vseh sedem jezikov, vsak s svojim imenom v vsakem jeziku, prvotni glasovi pa hrvaško, srbsko in bosansko. Angleško govorijo v treh referenčnih izgovarjavah, vsaka s svojimi pravili izgovarjave, glasovi in intonacijo: ameriški (General American), britanski (Standard Southern British) in avstralski (General Australian). Čeprav ne doseže kakovosti sodobnih nevronskih sistemov TTS, ponuja Laprdus visoko zmogljivost in zelo majhno porabo pomnilnika.

Laprdus je bil razvit, da bi uporabnikom bralnikov zaslona brezplačno omogočil preprost in hiter dostop do računalnikov in mobilnih naprav v njihovem maternem jeziku.

Laprdus, ki se je začel kot moj osebni konjiček, je zamišljen tudi kot poskus: z njim preverjam, kako daleč lahko pridem.

### 1.2 Komu je Laprdus namenjen?

Laprdus ni namenjen vsem. Dobra izbira je za tiste, ki uživajo v nostalgičnem zvoku retro govornih sintetizatorjev iz osemdesetih in devetdesetih let 20. stoletja.

Morda ne bo ustrezal uporabnikom, ki so vajeni visoke kakovosti glasu sodobnih sintetizatorjev z umetno inteligenco in nevronskimi mrežami. Lahko pa je idealen za tiste, ki sta jim zmogljivost in majhna poraba virov pomembnejši od kakovosti glasu.

Na kratko: sodobni sintetizatorji ponujajo kakovost na račun virov, Laprdus pa zmogljivost na račun kakovosti.

### 1.3 Podprte platforme

Laprdus je na voljo na teh platformah:

- **Windows 7 (s servisnim paketom SP1), 8, 8.1, 10 in 11** – prek standarda Microsoft SAPI5, zato lahko Laprdus uporabljate v vseh programih, ki podpirajo govor v sistemu Windows, tudi v bralnikih zaslona, kot so Pripovedovalec, NVDA in JAWS
- **Neposredna integracija z bralnikom zaslona NVDA** – na voljo je tudi kot poseben dodatek za brezplačni bralnik zaslona NVDA za Windows; zadnji NVDA za Windows 7 in 8 je 2023.3, za Windows 8.1 pa 2025.3, dodatek deluje z obema
- **Linux** – prek sistema Speech Dispatcher za bralnik zaslona Orca, kot dodatek za bralnik zaslona Linda in kot program za ukazno vrstico
- **Android** – kot vgrajen govorni sintetizator za naprave Android

### 1.4 Zmožnosti

Laprdus ponuja te zmožnosti:

- Govor v hrvaščini, srbščini, bosanščini, slovenščini, poljščini, latinskoameriški španščini in angleščini (podprti sta latinica in cirilica; angleščina v ameriški, britanski in avstralski izgovarjavi)
- Sedemnajst glasov (en osnovni, trije izpeljani, trije formantni in deset pojočih): formantni glasovi govorijo vseh sedem jezikov (hrvaščino, srbščino, bosanščino, slovenščino, poljščino, španščino in angleščino), s svojim imenom v vsakem, pojoči vse razen španščine in angleščine, osnovni in izpeljani glasovi pa hrvaško, srbsko in bosansko; jezik izberete ločeno od glasu
- Nastavljanje hitrosti govora
- Nastavljanje višine glasu
- Nastavljanje glasnosti
- Kakovost glasu (velikost glave, dih, hrapavost, svetlost) ter nizki, srednji in visoki toni
- Drsniki v odstotkih: 50 % je običajna vrednost, bralnik zaslona pa izgovori isti odstotek, kot ga vidite
- Naravna intonacija, ki sledi ločilom
- Branje celih števil ali števko za števko
- Nastavljanje trajanja premorov za različna ločila in med besedami
- Glasovne oznake v besedilu, ki spremenijo hitrost, višino ali glas, ter podpora za SSML
- Uporabniški slovarji za prilagajanje izgovarjave besed, fraz, simbolov in emodžijev

---

## 2. Nameščanje

### 2.1 Windows SAPI5

Če želite namestiti Laprdus v sistem Windows, sledite tem korakom:

#### 1. korak: prenos

1. Obiščite uradno spletno mesto Laprdusa: https://hrvojekatic.com/laprdus
2. Poiščite razdelek za prenos in izberite povezavo za Windows SAPI5
3. Prenesite namestitveni program (datoteka z imenom `Laprdus_SAPI5_Setup.exe`)
4. Datoteka se shrani v mapo Prenosi (Downloads)

#### 2. korak: zagon namestitve

1. Odprite Raziskovalec (tipki Windows+E)
2. S puščico dol poiščite mapo Prenosi in jo odprite s tipko Enter
3. Poiščite preneseni namestitveni program Laprdusa (datoteka z imenom `Laprdus_SAPI5_Setup.exe`)
4. **Priporočeno:** Na datoteki pritisnite tipko za aplikacije ali tipki Shift+F10, nato izberite »Zaženi kot skrbnik«
    - Druga možnost: Pritisnite Enter za običajen zagon
5. Če se prikaže okno Nadzor uporabniškega računa (UAC), izberite »Da«

#### 3. korak: potek namestitve

1. S puščico dol izberite jezik namestitve in pritisnite Enter
2. Izberite mesto namestitve (privzeto: `C:\Program Files\Laprdus`), s tipko Tab pojdite na »Naprej« in pritisnite Enter
3. Če želite na namizju ikono za Konfigurator Laprdus, s preslednico označite »Ustvari bližnjico na namizju«, nato s tipko Tab poiščite »Naprej« in pritisnite Enter.
4. S tipko Tab poiščite »Namesti«, pritisnite Enter in počakajte, da se namestitev konča
5. Na koncu namestitve pritisnite Enter na gumbu »Končaj«, da zaprete namestitveni program

#### 4. korak: preverjanje namestitve

1. Odprite Nadzorno ploščo (Control Panel):
    - Pritisnite tipko Windows
    - Vnesite »Nadzorna plošča« in pritisnite Enter
2. Izberite »Dostopnost« > »Prepoznavanje govora«
3. S tipko Tab poiščite »Pretvorba besedila v govor« in pritisnite Enter
4. V spustnem seznamu »Izbira glasu« bi morali videti glasove Laprdus, po enega za vsak glas v vsakem jeziku, ki ga govori, na primer:
    - Laprdus Zvonko - Croatian
    - Laprdus Krešimir - Croatian
    - Laprdus Milorad - Serbian
    - Laprdus Boštjan - Slovenian
    - Laprdus Janusz - Polish
    - Laprdus Mateo - Spanish
    - Laprdus Michael - English (United Kingdom)

    Skupaj jih je 89: Zvonko, Stojan in Mirsad v hrvaščini, srbščini, bosanščini, slovenščini, poljščini, španščini in v vsaki od treh angleščin, deset pojočih glasov v vseh razen španščine in angleščine, Josip, Detence, Baba in Đedo pa v hrvaščini, srbščini in bosanščini. Zvonko, Stojan in Mirsad imajo v vsakem jeziku svoje ime, zato je Krešimir Stojan, ki govori hrvaško, Boštjan Zvonko, ki govori slovensko, Janusz Zvonko, ki govori poljsko, Michael, John in Chris pa so Zvonko, Stojan in Mirsad, ki govorijo angleško (glejte [6.1](#61-razpoložljivi-glasovi)). Glas SAPI5, ki ga izberete, določi glas in jezik. Namestitveni program pri namestitvi, nadgradnji in popravilu odstrani glasove, ki so jih registrirale prejšnje različice (po enega za vsak jezik, pred tem pa po enega za vsak glas Laprdusa); če je bil eden od njih privzeti glas sistema Windows, to postane Zvonko v istem jeziku.

### 2.2 Dodatek za NVDA

Za uporabo Laprdusa z bralnikom zaslona NVDA:

#### 1. korak: prenos

1. Obiščite uradno spletno mesto Laprdusa: https://hrvojekatic.com/laprdus
2. Poiščite razdelek za prenos in izberite povezavo za dodatek za NVDA
3. Prenesite dodatek za NVDA (datoteka s pripono `.nvda-addon`)
4. Datoteka se shrani v mapo Prenosi

#### 2. korak: nameščanje dodatka

1. Odprite Raziskovalec (tipki Windows+E)
2. Poiščite mapo Prenosi
3. Poiščite preneseno datoteko dodatka Laprdus za NVDA (datoteka s pripono `.nvda-addon`)
4. Na datoteki pritisnite Enter
    - **Druga možnost:** Pritisnite tipko za aplikacije (ali tipki Shift+F10), da odprete priročni meni, nato izberite »Odpri«
5. NVDA prikaže pogovorno okno z vprašanjem »Ste prepričani, da želite namestiti ta dodatek?«
6. S tipko Tab poiščite gumb »Da« in pritisnite Enter ali preprosto pritisnite D za »Da«
7. Počakajte, da se nameščanje konča

#### 3. korak: ponovni zagon NVDA

1. NVDA vas pozove k ponovnemu zagonu
2. Izberite »Da« za takojšen ponovni zagon
3. Počakajte, da se NVDA znova zažene

#### 4. korak: izbira Laprdusa kot sinteze

**1. način: prek menija NVDA**

1. Odprite meni NVDA: pritisnite tipko NVDA + N (Opomba: tipka NVDA je v vašem sistemu lahko Insert ali Caps Lock, odvisno od tega, kako ste jo nastavili. Če je tipka NVDA nastavljena na Insert, lahko pritisnete Insert + N.)
2. S puščico dol poiščite »Izbire« in pritisnite Enter
3. S puščico dol poiščite »Nastavitve...« in pritisnite Enter
4. V pogovornem oknu Nastavitve s puščico dol poiščite kategorijo »Govor«
5. S tipko Tab poiščite gumb »Spremeni...«, ki je takoj ob možnosti »Sinteza«
6. Na gumbu »Spremeni...« pritisnite Enter
7. Na seznamu sintez s puščico dol poiščite »Laprdus« in pritisnite Enter
8. Pritisnite Escape, da zaprete nastavitve

**2. način: hitra bližnjica (priporočeno)**

1. Pritisnite bližnjico Control + tipka NVDA + S (Opomba: tipka NVDA je v vašem sistemu lahko Insert ali Caps Lock, odvisno od tega, kako ste jo nastavili. Če je tipka NVDA nastavljena na Insert, lahko pritisnete Control + Insert + S.)
2. Odpre se pogovorno okno »Izberi Sintezo«
3. S puščico dol poiščite »Laprdus« in pritisnite Enter

### 2.3 Linux

#### Debian in Ubuntu

Odprite terminal in zaženite ta ukaz (ime datoteke zamenjajte z imenom prenesene datoteke .deb):

```bash
sudo dpkg -i laprdus_amd64.deb
```

#### Fedora

Zaženite ta ukaz (ime datoteke zamenjajte z imenom prenesene datoteke .rpm):

```bash
sudo rpm -i laprdus.x86_64.rpm
```

#### Arch Linux

1. S spletnega mesta prenesite datoteko PKGBUILD
2. V terminalu se premaknite v mapo z datoteko PKGBUILD
3. Zaženite:

```bash
makepkg -si
```

#### Ročna namestitev (iz arhiva tarball)

1. Razširite arhiv (ime datoteke zamenjajte z imenom prenesenega arhiva):

        tar xf laprdus-linux-x86_64.tar.xz
        cd laprdus-linux-x86_64

2. Zaženite namestitveni skript:

        sudo ./install.sh

#### Nastavitev za bralnik zaslona Orca

Laprdus se po namestitvi samodejno nastavi za Speech Dispatcher. Za uporabo z bralnikom zaslona Orca:

1. Za vsak primer priporočamo, da znova zaženete Speech Dispatcher:

        systemctl --user restart speech-dispatcher

2. Odprite nastavitve bralnika Orca:
    - Pritisnite Insert+preslednica, da odprete nastavitve (ali Caps Lock + preslednica, če je modifikator bralnika Orca nastavljen na Caps Lock ali postavitev Laptop)
    - Ali pa v namiznem okolju Gnome ali Mate pritisnite Alt+F2, vnesite orca -s in pritisnite Enter

3. S tipko Tab ali Shift + Tab se premaknite na zavihke nastavitev, s puščico desno poiščite zavihek »Voice« (Glas), nato z večkratnim pritiskom tipke Tab izberite:
    - Speech system: Pritisnite preslednico, da razširite spustni seznam, s puščico dol izberite Speech Dispatcher, če še ni izbran, in pritisnite Enter
    - Speech synthesizer: Pritisnite preslednico, da razširite spustni seznam, s puščico dol izberite Laprdus in pritisnite Enter
    - Voice: Pritisnite preslednico, da razširite spustni seznam, s puščico dol izberite želeni glas (Zvonko, Josip, Đedo itd.; vsak glas je naveden za jezike, ki jih govori, z imenom, ki ga ima v vsakem, zato je Stojan pod hrvaščino naveden kot Krešimir, jezik, ki ga zahteva Orca, pa določa, v katerem jeziku bo govoril) in pritisnite Enter

4. S tipko Tab poiščite »Apply« (Uporabi) in zaprite nastavitve

#### Dodatek za bralnik zaslona Linda

Linda je bralnik zaslona za Linux, ki je nastal iz NVDA, in zanj obstaja poseben dodatek Laprdus. Dodatek ne potrebuje nobenega drugega Laprdusovega paketa in ne uporablja sistema Speech Dispatcher. Dodatek NVDA za Windows v Lindi ne deluje, dodatek za Lindo pa ne deluje v NVDA.

1. Prenesite dodatek za Lindo (datoteka, katere ime se začne z `linda-laprdus` in konča z `.nvda-addon`)
2. Odprite Lindin meni: pritisnite tipko Linda + N (tipka Linda je Insert ali Caps Lock, če ste jo tako nastavili)
3. Izberite »Tools« (Orodja), nato »Add-on store...« (Trgovina z dodatki)
4. S tipko Tab poiščite gumb »Install from external source« (Namesti iz zunanjega vira) in pritisnite Enter
5. Izberite preneseno datoteko in potrdite, da želite namestiti dodatek
6. Zaprite trgovino z dodatki in potrdite, ko Linda zahteva ponovni zagon
7. Pritisnite Control + tipka Linda + S, s puščico dol na seznamu poiščite »Laprdus« in pritisnite Enter

Če Linda po posodobitvi dodatka govori z drugim sintetizatorjem, jo še enkrat znova zaženite: Laprdus se takrat vrne, z vašimi nastavitvami.

Nastavitve glasu v Lindi so opisane v [3.3](#33-nastavitve-v-nvda).

### 2.4 Android

#### 1. korak: prenos datoteke APK

1. V napravi Android odprite spletni brskalnik
2. Obiščite: https://hrvojekatic.com/laprdus
3. Prenesite datoteko APK (datoteka s pripono `.apk`)

#### 2. korak: omogočanje nameščanja iz neznanih virov

To je potrebno samo, če aplikacijo nameščate zunaj trgovine Google Play.

**Za Android 8.0 in novejše različice:**

1. V napravi odprite Nastavitve
2. Pojdite na: Aplikacije > Posebni dostop za aplikacije > Nameščanje neznanih aplikacij
    - Ali: Nastavitve > Varnost > Nameščanje neznanih aplikacij
3. Poiščite spletni brskalnik, ki ga uporabljate (npr. Chrome)
4. Vklopite možnost »Dovoli iz tega vira«

**Za starejše različice Androida:**

1. Odprite Nastavitve
2. Pojdite na: Varnost
3. Vklopite možnost »Neznani viri«

#### 3. korak: nameščanje aplikacije

1. V napravi odprite upravitelja datotek
2. Poiščite preneseno datoteko APK (običajno v mapi »Download« ali »Prenosi«)
3. Tapnite datoteko APK
4. Ko se prikaže poziv, tapnite »Namesti«
5. Počakajte, da se nameščanje konča
6. Tapnite »Odpri«, da zaženete aplikacijo, ali »Končano«, da okno zaprete

#### 4. korak: nastavitev Laprdusa kot privzetega govornega sintetizatorja

1. V napravi odprite Nastavitve
2. Pojdite na: Funkcije za ljudi s posebnimi potrebami > Pretvorba besedila v govor (Text-to-speech)
    - V nekaterih napravah: Nastavitve > Sistem > Jeziki in vnos > Pretvorba besedila v govor
    - V napravah Samsung: Nastavitve > Splošno upravljanje > Jezik in vnos > Pretvorba besedila v govor
3. Tapnite »Prednostni mehanizem« ali ikono zobnika
4. Na seznamu izberite »Laprdus TTS«
5. Vrnite se na prejšnji zaslon in tapnite »Poslušaj primer«, da preizkusite govor

#### Opomba za uporabnike bralnika zaslona TalkBack

Če uporabljate TalkBack, so vsi vmesniki aplikacije Laprdus v celoti dostopni:

- Za premikanje uporabljajte običajne poteze bralnika TalkBack
- Dvakrat tapnite, da aktivirate gumbe in možnosti
- Povlecite z dvema prstoma, da se pomikate po seznamih

---

## 3. Uporaba

### 3.1 Osnovna uporaba

Po namestitvi je Laprdus samodejno na voljo vsem programom, ki v vašem sistemu uporabljajo sintezo govora. To so:

- Bralniki zaslona (NVDA, Orca, Pripovedovalec)
- Spletni brskalniki z možnostjo branja
- Programi za branje dokumentov
- Kateri koli program, ki uporablja Windows SAPI5 ali Android TTS

### 3.2 Ukazna vrstica (Linux in Windows)

Laprdus vključuje program za ukazno vrstico, s katerim lahko besedilo pretvorite v govor neposredno iz terminala.

#### Osnovni primeri

```bash
# Izgovorjava besedila
laprdus "Dobar dan!"

# Uporaba drugega glasu (brez -L govori glas svoj izvorni jezik, Đedo srbsko)
laprdus -v djedo "Zdravo svete!"

# Vsak glas v vsakem jeziku: Zvonko govori srbsko, Đedo hrvaško
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# Angleščina v eni od svojih izgovarjav: en-US (ameriška), en-GB (britanska), en-AU (avstralska)
laprdus -L en-GB "Good morning, everyone!"

# Nastavitev hitrosti govora
laprdus -r 1.5 "Brži govor"

# Shranjevanje v datoteko WAV
laprdus -o govor.wav "Tekst za snimanje"

# Branje iz datoteke
laprdus -i dokument.txt

# Branje s standardnega vhoda
echo "Tekst" | laprdus
```

#### Možnosti programa za ukazno vrstico

| Možnost | Opis |
|--------|------|
| `-v, --voice` | Izbira glasu (zvonko (privzeto), stojan, mirsad, josip, detence, baba, djedo ali pojoči glas: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Jezik: `hr`, `sr`, `bs`, `sl`, `pl`, `es`, `en-US`, `en-GB` ali `en-AU`, eden od tistih, ki jih glas govori (`laprdus -l` jih navede; Josip in glasovi, izpeljani iz njega, ne govorijo slovensko, poljsko, špansko ali angleško, pojoči glasovi pa ne špansko ali angleško); sam `en` je angleščina, nastavljena kot `english` pod `voice` v `settings.json`, sicer tista iz regije sistema (`LC_ALL`, `LC_MESSAGES` ali `LANG`), če so to ZDA, Združeno kraljestvo ali Avstralija, sicer ameriška; angleščina druge regije je najbližja od treh izgovarjav (`en-NZ` avstralska, `en-IE` britanska, `en-CA` ameriška); brez te možnosti glas govori svoj izvorni jezik |
| `-r, --speech-rate` | Hitrost govora (0.5-2.0, privzeto: 1.0; formantni glasovi 0.25-4.0) |
| `-p, --speech-pitch` | Višina glasu (0.5-2.0, privzeto: 1.0; formantni glasovi 0.25-4.0) |
| `-I, --inflection` | Raven intonacije, 0–100 (privzeto: 50; 0 je enoličen govor) |
| `-a, --acceleration` | Pospešek, množitelj hitrosti 0.5-3.0 (privzeto: 1.0) |
| `--head-size PERCENT` | Kakovost glasu: dolžina govornega trakta, 0–100 (privzeto: 50 = glas, kakršen je) |
| `--breathiness PERCENT` | Dih, 0–100: 0 napet glas, 100 šepet (privzeto: 50; formantni glasovi) |
| `--roughness PERCENT` | Hrapavost, 0–100: 0 povsem miren glas, nad 50 hripavost (privzeto: 50; formantni glasovi) |
| `--brightness PERCENT` | Barva tona, 0–100 (privzeto: 50; 0 zamolklo, z mehkejšima s in š, 100 ostro) |
| `--bass PERCENT` | Nizki toni, 0–100: pod 200 Hz, -12 dB pri 0, +12 dB pri 100 (privzeto: 50 = zvok, kakršen je) |
| `--mid PERCENT` | Srednji toni, 0–100: okoli 1 kHz (od 500 Hz do 2 kHz), -12 dB pri 0, +12 dB pri 100 (privzeto: 50 = zvok, kakršen je) |
| `--treble PERCENT` | Visoki toni, 0–100: nad 4 kHz, -12 dB pri 0, +12 dB pri 100 (privzeto: 50 = zvok, kakršen je) |
| `-V, --speech-volume` | Glasnost (0.0-1.0, privzeto: 1.0) |
| `-B, --volume-boost PERCENT` | Povečanje glasnosti, 0-100: 0 tišje, 75 najglasneje brez popačenja, 100 najglasneje, s popačenim zvokom (privzeto: 50 = glasnost, kakršna je) |
| `-d, --numbers-digits` | Beri števila po števkah |
| `--voice-tags` | Izvajaj glasovne oznake v besedilu (glejte [4.10](#410-glasovne-oznake)); brez te možnosti se preberejo |
| `--plain` | Dokument SSML preberi tako, kot je zapisan (glejte [4.11](#411-ssml)) |
| `-s, --spell` | Črkuj besedilo znak za znakom |
| `-S, --spelling-speed` | Hitrost črkovanja, 0–100; nižje vrednosti podaljšajo premore (privzeto: 50) |
| `-m, --spelling-mode` | Črkovanje: `sounds` (glasovi črk: b, c, d; privzeto) ali `names` (imena črk: be, ce, de) |
| `-c, --comma-pauses` | Trajanje premora za vejico v ms (privzeto: 100) |
| `-e, --period-pauses` | Trajanje premora za povedjo (pika, klicaj, vprašaj) v ms (privzeto: 100) |
| `-x, --exclamationmark-pauses` | Sprejeto, vendar ne spremeni ničesar: za klicaj velja premor `-e` |
| `-q, --questionmark-pauses` | Sprejeto, vendar ne spremeni ničesar: za vprašaj velja premor `-e` |
| `-n, --newline-pauses` | Trajanje premora ob novi vrstici v ms (privzeto: 100) |
| `--word-pauses MS` | Trajanje premora med besedami v ms (privzeto: 0 = ga ni) |
| `-D, --data-dir` | Mapa s podatki glasov |
| `-o, --output-file` | Shrani govor v datoteko WAV |
| `-i, --input-file` | Naloži besedilo iz datoteke |
| `-l, --list-voices` | Prikaži seznam razpoložljivih glasov z njihovim izvornim jezikom |
| `-w, --verbose` | Podrobnejši izpis (za diagnostiko) |
| `-h, --help` | Prikaži pomoč |

### 3.3 Nastavitve v NVDA

Ko Laprdus uporabljate z bralnikom zaslona NVDA, nastavitve glasu spremenite takole:

1. Odprite meni NVDA (tipka NVDA + N)
2. Izberite podmeni Izbire, nato Nastavitve > kategorija Govor
3. V pogovornem oknu lahko nastavite:
    - Jezik (hrvaščina, srbščina, bosanščina, slovenščina, poljščina, španščina ali angleščina: ZDA, Združeno kraljestvo ali Avstralija)
    - Glas (glasovi izbranega jezika z imeni, ki jih imajo v njem: 17 v hrvaščini, srbščini in bosanščini, 13 v slovenščini in v poljščini, 3 v španščini, 3 v vsaki angleščini (Michael, John in Chris), kot v [6.1](#61-razpoložljivi-glasovi); privzeti je Zvonko)
    - Hitrost
    - Višino
    - Glasovno modulacijo (raven intonacije, glejte [4.6](#46-intonacija))
    - Glasnost
    - Dvig hitrosti ali Rate boost (vsak položaj drsnika hitrosti naredi trikrat hitrejši)
    - Povečanje glasnosti (glasnejši govor, glejte [4.3](#43-glasnost))
    - Velikost glave, Dih, Hrapavost, Svetlost, Nizke tone, Srednje tone in Visoke tone (glejte [4.9](#49-kakovost-glasu))
    - Črkovanje z glasovi črk, branje števil po števkah, premore za povedmi, za vejicami, ob novi vrstici in med besedami ter hitrost črkovanja (glejte [4.4](#44-premori), [4.5](#45-način-branja-števil) in [4.7](#47-črkovanje))
    - Glasovne oznake s krativcem (glejte [4.10](#410-glasovne-oznake))

**Nastavitve, ki se iz Konfiguratorja Laprdus prevzamejo enkrat.** Povečanje glasnosti, črkovanje z glasovi črk, branje števil po števkah, trije premori in hitrost črkovanja so NVDA-jeve lastne nastavitve, ki si jih NVDA zapomni kot druge nastavitve glasu (tudi v konfiguracijskih profilih). Ima jih tudi Konfigurator Laprdus, do te različice pa je dodatek uporabljal njegove vrednosti. Da se nič, kar ste tam nastavili, ne izgubi, dodatek vsako od teh nastavitev enkrat prevzame iz Konfiguratorja (`settings.json`): ko NVDA zanjo prvič nima shranjene vrednosti, na primer po namestitvi te različice. Nato jih spreminjajte v NVDA-jevih nastavitvah glasu: vrednosti teh nastavitev iz Konfiguratorja veljajo le za programe, ki uporabljajo SAPI5. Če NVDA-jeve nastavitve ponastavite na tovarniške vrednosti, jih dodatek iz Konfiguratorja prevzame še enkrat. Kakovost glasu ter nizki, srednji in visoki toni so bili vedno NVDA-jeve lastne nastavitve in se iz Konfiguratorja ne prevzemajo. Branje emodžijev, stikala za vsiljevanje hitrosti, višine in glasnosti Laprdusa ter uporabniški slovarji se še naprej nastavljajo v Konfiguratorju, enako za NVDA in za SAPI5. Premor med besedami in glasovne oznake se ne prevzamejo: v NVDA je premor 0, oznake pa so izklopljene, dokler jih tam ne spremenite.

**Jezik je ločen od glasu.** Jezik izberete v posebnem spustnem seznamu »Jezik«, ki je pred glasom, kot pri drugih sintetizatorjih, seznam »Glas« pa kaže glasove tega jezika z imeni, ki jih imajo v njem. Zvonko, Stojan in Mirsad govorijo vseh sedem jezikov in imajo v vsakem svoje ime: Stojan je v hrvaščini Krešimir, Zvonko pa v slovenščini Boštjan, v poljščini Janusz, v španščini Mateo in v angleščini Michael. Pojoči glasovi govorijo hrvaško, srbsko, bosansko, slovensko in poljsko z istimi imeni, Josip, Detence, Baba in Đedo pa hrvaško, srbsko in bosansko. Ko izberete drug jezik, se seznam glasov takoj spremeni; če vaš glas novega jezika ne govori (Josip in slovenščina, poljščina, španščina ali angleščina), postane glas Zvonko. Jezik določa pravila izgovarjave, naglasni slovar, imena črk pri črkovanju in besede za števila (*tisuća*, *milijun* v hrvaščini; *hiljada*, *milion* v srbščini in bosanščini; *tisoč*, *milijon* v slovenščini; *tysiąc*, *milion* v poljščini, kjer se števniki s samostalnikom ujemajo v sklonu in spolu; *thousand*, *million* v angleščini): Josip lahko tako govori srbsko, Stojan pa hrvaško, slovensko ali poljsko. Nova namestitev se začne v jeziku NVDA, če ga Laprdus govori (angleščina v izgovarjavi regije področne oblike sistema Windows, če so to ZDA, Združeno kraljestvo ali Avstralija, sicer v ameriški), sicer v hrvaščini; jezik, ki ga izberete sami, si NVDA zapomni kot druge nastavitve. Jezik je tudi v krogu nastavitev sinteze (Control + tipka NVDA + puščice). NVDA slovarje glasu poimenuje po imenu glasu, zato Stojanov slovar glasu v srbščini ni Krešimirov v hrvaščini.

**Samodejna menjava jezika.** Če je v nastavitvah govora NVDA vklopljena možnost »Samodejna menjava jezika, (ko je to možno)«, Laprdus besedilo, označeno kot hrvaško, srbsko, bosansko, slovensko, poljsko, špansko ali angleško, izgovori v tem jeziku in z istim glasom; če ta glas tega jezika ne govori (slovensko, poljsko ali angleško besedilo pri Josipu), to besedilo izgovori Zvonko. Besedilo, označeno kot angleščina ZDA, Združenega kraljestva ali Avstralije, izgovori v tej izgovarjavi, angleščino druge regije pa v najbližji od treh (Nova Zelandija: avstralska; Irska, Indija, Južnoafriška republika: britanska; Kanada: ameriška); angleščino brez regije izgovori v angleščini, ki ste jo izbrali v seznamu »Jezik«, če ste izbrali drug jezik, pa v izgovarjavi regije področne oblike sistema Windows (sicer v ameriški). Besedilo v katerem koli drugem jeziku izgovori v jeziku, ki ste ga izbrali. Glas, ki ste ga izbrali, se pri tem nikoli ne spremeni.

**Datumi in števila v slovenščini.** Slovenska tabela simbolov NVDA piko med števkami pri nižjih ravneh ločil spremeni v presledek, pri višjih pa v besedo »pika«, vezaj in dolgo črtico pa pri nižjih ravneh izpusti, medtem ko ju hrvaška, srbska in bosanska tabela ohranijo. V vsaki različici NVDA, s katero dodatek deluje (od 2019.3 dalje, tudi v NVDA 2023.3.4 v sistemih Windows 7 in 8), dodatek Laprdusu preda datume (»18.11.2026«, »18/11/2026«), čas (»ob 8.30«), decimalna števila (»3.14«) in besede z vezajem (»2-krat«) tako, kot so zapisani, tudi kadar NVDA govori z glasovi Laprdus SAPI5. Vezaj in dolgo črtico dodatek v slovenščini ohrani tudi za druge sintetizatorje.

**Datumi in telefonske številke v angleščini.** Angleška tabela simbolov NVDA poševnico in plus izgovori na vsaki ravni ločil razen najnižje, na kateri ju nadomesti s presledkom, zato bi 03/04/2027 prišlo do Laprdusa kot tri števila, telefonska številka pa brez plusa. Na tej ravni dodatek zato poševnice datuma s štirimestnim letom zapiše kot vezaje, plus telefonske številke pa kot besedo »plus«, tako da ju Laprdus prebere kot datum in telefonsko številko; delov datuma v angleškem besedilu ne loči s presledki kot v drugih jezikih. Laprdus datum prebere v vrstnem redu angleščine, v kateri govori: v ameriški najprej mesec, v britanski in avstralski najprej dan, zato je 03/04/2027 v ameriški 4. marca, v drugih dveh pa 3. aprila.

#### Nastavitve glasu v bralniku zaslona Linda

Dodatek za Lindo ima enake nastavitve glasu na istem mestu: Lindin meni (tipka Linda + N) > Izbire > Nastavitve > kategorija Govor. Linda ima tudi krog nastavitev sinteze (Control + tipka Linda + puščice). Vse, kar je zgoraj zapisano o jeziku, glasovih in samodejni menjavi jezika, velja tudi za Lindo. Razlike so te:

- Podmenija Laprdus in Konfiguratorja Laprdus ni. Vse nastavitve glasu so Lindine lastne in se začnejo s privzetimi vrednostmi; nobena se ne prevzame iz drugega programa
- Uporabniške slovarje urejate ročno, v mapi `~/.config/Laprdus/` (glejte [5.2](#52-kje-so-datoteke-slovarjev) in [5.8](#58-ročno-urejanje-datotek-json-napredno)). Linda spremembo uporabi pri naslednjem besedilu, ki ga izgovori, brez ponovnega zagona
- Branje emodžijev, premor za črkovanim znakom in stikala za vsiljevanje hitrosti, višine in glasnosti Laprdusa se vzamejo iz datoteke `settings.json` v isti mapi (glejte [5.5](#55-slovar-emodžijev-emojijson)). Dodatek to datoteko samo bere in je nikoli ne spremeni
- Če so v slovarju napake, je sporočilo o njih v Lindinem dnevniku
- Angleško besedilo brez navedene regije, medtem ko je v nastavitvi Jezik izbran drug jezik, se bere v izgovarjavi regije iz jezika sistema (`LC_ALL`, `LC_MESSAGES` ali `LANG`), če so to ZDA, Združeno kraljestvo ali Avstralija, sicer pa v ameriški

### 3.4 Aplikacija za Android

Aplikacija Laprdus za Android ima zaslon z nastavitvami, kjer lahko:

1. Izberete glas (seznam kaže glasove jezika, v katerem se govori, z imeni, ki jih imajo v njem)
2. Izberete jezik (hrvaščina, srbščina, bosanščina, slovenščina, poljščina, španščina ali angleščina: ZDA, Združeno kraljestvo ali Avstralija) za govor v sami aplikaciji; govor, ki ga zahtevajo druge aplikacije in TalkBack, je v jeziku, ki ga te zahtevajo, razen če je vklopljena možnost »Vsili izbrani jezik«
3. Nastavite hitrost govora
4. Nastavite višino glasu
5. Nastavite glasnost
6. Nastavite branje emodžijev
7. Nastavite način branja števil
8. Nastavite trajanje premorov in hitrost črkovanja
9. Izberete črkovanje z imeni ali glasovi črk
10. Vklopite ali izklopite glasovne oznake (glejte [4.10](#410-glasovne-oznake))

Do nastavitev pridete takole:

1. Odprite aplikacijo Laprdus v predalu z aplikacijami
2. Tapnite gumb »Nastavitve Laprdusa«
3. Po želji spremenite nastavitve (spremembe se shranijo samodejno)

---

## 4. Nastavitve

### 4.1 Hitrost govora

Hitrost govora določa, kako hitro Laprdus izgovarja besedilo. 1,0 je običajna hitrost glasu. Zvonko, Stojan, Mirsad in pojoči glasovi govorijo od štirikrat počasneje (0,25) do štirikrat hitreje (4,0), Josip in glasovi, izpeljani iz njega, pa od polovične (0,5) do dvojne hitrosti (2,0).

**Drsniki v odstotkih.** V nastavitvah Laprdusa (Konfigurator Laprdus v sistemu Windows, aplikacija za Android in aplikacija za naprave Apple) vsak drsnik prikazuje odstotek, bralnik zaslona pa izgovori isti odstotek, nikoli notranje vrednosti; le premori ostanejo v milisekundah. Pri hitrosti, višini glasu in pospešku je 50 % običajna vrednost (1,0), 0 % najmanjša in 100 % največja. Vsak korak drsnika spremeni vrednost za isto razmerje, zato je pri Zvonku 75 % dvojna hitrost, 25 % pa polovična:

| Drsnik | Zvonko, Stojan, Mirsad in pojoči glasovi | Josip in glasovi, izpeljani iz njega | Pospešek |
|--------|------------------------------------------|--------------------------------------|----------|
| 0 % | 0,25 (štirikrat počasneje) | 0,5 (polovična hitrost) | 0,5 |
| 25 % | 0,5 (polovična hitrost) | 0,71 | 0,71 |
| 50 % | 1,0 (običajno) | 1,0 (običajno) | 1,0 (brez pospeška) |
| 75 % | 2,0 (dvojna hitrost) | 1,41 | 1,73 |
| 100 % | 4,0 (štirikrat hitreje) | 2,0 (dvojna hitrost) | 3,0 |

Konfigurator ne ve, kateri glas bo izbral program, ki uporablja SAPI5, zato imata njegova drsnika hitrosti in višine vedno Zvonkov razpon: pri Josipu in glasovih, izpeljanih iz njega, dajo položaji pod 25 % polovično, položaji nad 75 % pa dvojno hitrost, ker počasneje in hitreje ne govorijo. Shranjene nastavitve ostanejo takšne, kot so bile: v datoteki `settings.json` je hitrost še vedno zapisana kot število (na primer 1.5, kar drsnik prikaže kot 65 %), tako da se nič, kar ste nastavili, ne izgubi, ukazni program pa hitrost, višino in pospešek še vedno sprejme kot število (glejte [3.2](#32-ukazna-vrstica-linux-in-windows)).

Opomba: V dodatku za NVDA možnost »Dvig hitrosti« ali »Rate boost« naredi vsak položaj drsnika hitrosti trikrat hitrejši, kot pri drugih sintetizatorjih; Josip in glasovi, izpeljani iz njega, se ustavijo pri štirikratni hitrosti.

**Hitrost v Laprdusu in hitrost bralnika zaslona.** Hitrost iz nastavitev Laprdusa je običajna hitrost glasu, bralnik zaslona ali aplikacija (TalkBack, VoiceOver, NVDA, programi, ki uporabljajo SAPI5, Speech Dispatcher) pa svojo hitrost določa glede nanjo. Dokler bralnik zaslona govori s svojo običajno hitrostjo, Laprdus govori natanko s hitrostjo iz svojih nastavitev; dvakrat hitrejši bralnik zaslona pomeni dvakrat večjo hitrost. Zato govor pospešujeta in upočasnjujeta drsnik hitrosti v Laprdusu in drsnik v bralniku zaslona. Stikalo »Vsili hitrost govora v Laprdusu« (v Konfiguratorju za Windows »Vsili hitrost govora Laprdusa v vseh aplikacijah«) prezre hitrost, ki jo zahteva bralnik zaslona ali aplikacija, zato Laprdus govori samo s hitrostjo iz svojih nastavitev. [Pospešek](#46-intonacija) to hitrost na koncu še pomnoži.

### 4.2 Višina glasu

Višina glasu omogoča nastavljanje osnovne frekvence glasu. 1,0 je naravna višina glasu. Zvonko, Stojan, Mirsad in pojoči glasovi gredo od 0,25 (dve oktavi niže) do 4,0 (dve oktavi višje), Josip in glasovi, izpeljani iz njega, pa od 0,5 (oktavo niže) do 2,0 (oktavo višje). Drsnik višine prikazuje odstotek tako kot drsnik hitrosti (glejte preglednico v [4.1](#41-hitrost-govora)): 50 % je naravna višina, pri Zvonku je 75 % oktavo višje, 25 % pa oktavo niže. Tako kot hitrost je tudi višina iz nastavitev Laprdusa običajna višina glasu, ki jo bralnik zaslona zvišuje ali znižuje, razen kadar je vklopljeno stikalo »Vsili višino glasu v Laprdusu«.

Opomba: Nastavljanje višine glasu ne vpliva na značaj glasu (ni »učinka risanke«).

### 4.3 Glasnost

Glasnost določa, kako glasen bo govor. Drsnik glasnosti gre od 0 % (tišina, ni zvoka) do 100 % (največja glasnost); v ukaznem programu in v datoteki `settings.json` je to od 0.0 do 1.0.

#### Povečanje glasnosti

Drsnik **Povečanje glasnosti** v Konfiguratorju Laprdus naredi govor glasnejši, kot ga dopušča drsnik glasnosti pri 100 %, ali tišji. Gre od 0 % do 100 %. Pri 50 %, kar je privzeto, je glasnost natanko takšna, kot je brez povečanja. Velja za vse glasove, drsnik glasnosti v NVDA pa še vedno spreminja ojačani govor.

- **Nad 50 %** je govor glasnejši. To je namenjeno hrupnim okoljem (promet, ulica) in telefonski slušalki, ko je zvočnik izklopljen: na primer, da slišite, koga kličete, medtem ko se klic vzpostavlja, ali da med klicem najdete gumb za vklop zvočnika.
- **Do 75 %** zvok ostane čist. Omejevalnik vrhov spreminja ojačanje le med zlogi, soglasniki ohranijo razdaljo do samoglasnikov, visoki toni nad 4 kHz pa so nekoliko utišani, ker ima zvočnik telefona pri največji glasnosti tam svoj vrh. Pri 75 % so Zvonko, Stojan in Mirsad glasnejši za približno 6 dB. Josip in glasovi, narejeni iz njegovih posnetkov, pridobijo le približno 1 dB, ker so posnetki že pri polni glasnosti.
- **Od 75 % do 100 %** je govor vse glasnejši, zvok pa je popačen, tem bolj, čim višje greste. Izberite največjo vrednost, ki jo še radi poslušate. Pri 100 % je Zvonko glasnejši za približno 13 dB, Josip pa za približno 8 dB.
- **Pod 50 %** je govor tišji, pri 0 % za 12 dB.

V NVDA je povečanje drsnik »Povečanje glasnosti« v NVDA-jevih nastavitvah glasu, takoj za glasnostjo, najdete pa ga tudi v krogu nastavitev sinteze; drsnik Konfiguratorja takrat velja za programe, ki uporabljajo SAPI5 (glejte [3.3](#33-nastavitve-v-nvda)).

### 4.4 Premori

Laprdus za ločili samodejno vstavi premore, da je govor bolj naraven. Nastavite lahko trajanje premorov za:

- **Konec povedi** – Premor za piko, klicajem in vprašajem (privzeto: 100 ms)
- **Vejica** – Kratek premor znotraj povedi (privzeto: 100 ms)
- **Nova vrstica** – Premor ob prelomu vrstice (privzeto: 100 ms)
- **Med besedami** – Premor med vsakima dvema besedama (privzeto: 0 ms, ga ni)

Vrednosti so izražene v milisekundah (ms). Razpon je od 0 do 2000 ms. V NVDA so premor za povedmi (pika, klicaj, vprašaj), premor za vejicami, premor ob novi vrstici in premor med besedami drsniki v NVDA-jevih nastavitvah glasu, v korakih po 10 ms, premor med besedami pa po 5 ms (glejte [3.3](#33-nastavitve-v-nvda)).

**Premor med besedami** je namenjen počasnemu in razločnemu branju, na primer kadar po nareku nekaj zapisujete. Pri vsaki hitrosti govora je enako dolg. Ni ga za predlogom brez samoglasnika (s, k, v slovenščini tudi v, z, h), ki se izgovori skupaj z naslednjo besedo, in ne znotraj kratice, kot je USB. Število, ki se prebere z več besedami, ga ima tudi med njimi. Pojoči glasovi ga ne uporabljajo. V aplikacijah za Android in naprave Apple se drsnik do 200 ms premika po 5 ms, naprej pa po 50 ms; v NVDA in Konfiguratorju po 5 ms, s tipkama Page Up in Page Down pa po 50 ms.

**Opomba:** Pika, klicaj in vprašaj imajo en skupen premor, v nastavitvah in v programu za ukazno vrstico (`-e`).

V istem razdelku nastavitev je tudi **hitrost črkovanja** (0–100 %, privzeto 50 %): nižja vrednost podaljša premor za vsakim črkovanim ali vtipkanim znakom, sam znak pa se vedno izgovori z običajno hitrostjo govora. Pri 100 % ni dodatnega premora; pri 50 % se doda približno 41 % trajanja izgovarjave znaka, pri 20 % približno 74 %, pri 0 % pa celotno trajanje. Ta tišina se prišteje osnovnemu premoru črkovanja (privzeto 200 ms, `pauses.spelling` v `settings.json`). Premor sledi tudi zadnjemu znaku, zato je razmik enak, ne glede na to, ali bralnik zaslona pošlje celo besedo ali znak za znakom. V NVDA je to drsnik »Hitrost črkovanja« v NVDA-jevih nastavitvah glasu.

V NVDA ima prednost možnost »Delayed descriptions for characters on cursor movement« (zakasnjeni opisi znakov ob premiku kazalke) v nastavitvah govora: ko je vklopljena, NVDA po črki, na katero ste se premaknili, počaka eno sekundo in nato izgovori njen opis (npr. »Alan« za A). Laprdus takrat za to črko ne doda premora hitrosti črkovanja, zato opis pride natanko po sekundi NVDA, ne glede na hitrost črkovanja. Črkovanje besed in tipkanje ohranita ritem hitrosti črkovanja.

### 4.5 Način branja števil

Laprdus lahko števila bere na dva načina:

1. **Z besedami** (privzeto) – Števila se berejo kot cele besede
    - Primer: »123« se prebere kot »sto dvadeset tri«

2. **S števkami** – Števila se berejo števko za števko
    - Primer: »123« se prebere kot »jedan dva tri«

Branje z besedami podpira števila do centilijona (10^303) in uporablja pravilne gramatične oblike izbranega jezika.

**Angleščina** števila, datume, čas, denarne zneske in telefonske številke bere na način izgovarjave, v kateri govori: *one hundred and five* v britanski in avstralski, *one hundred five* pa v ameriški angleščini, datume z mesecem na prvem mestu v ameriški in z dnevom na prvem mestu v britanski in avstralski, telefonske številke števko za števko v njihovih skupinah (*double oh seven* v britanski in avstralski).

V NVDA branje s števkami vklopi potrditveno polje »Beri števila po števkah« v NVDA-jevih nastavitvah glasu (glejte [3.3](#33-nastavitve-v-nvda)).

### 4.6 Intonacija

Intonacija je naravno spreminjanje višine glasu, ki sledi ločilom:

- Pika na koncu povedi povzroči padec višine glasu
- Vprašaj povzroči dvig višine glasu na koncu
- Klicaj doda poudarek
- Vejica povzroči rahel dvig višine glasu

Obseg intonacije določa drsnik, stikala za vklop in izklop iz različice 1.0 pa ni več: enoličen govor dobite, če drsnik nastavite na 0 %. Za vse glasove veljata dve nastavitvi:

- **Raven intonacije** (0–100 %) določa obseg vseh premikov višine: 0 % je enoličen govor, 50 % naravna melodija, 100 % pa podvoji vsak premik.
- **Pospešek** (0,5–3) pomnoži hitrost govora, tako da drsnik hitrosti v bralniku zaslona ali sistemu doseže večjo (ali manjšo) največjo hitrost. Josip in glasovi, izpeljani iz njega, se ustavijo pri štirikratni hitrosti; Zvonko, Stojan in Mirsad gredo do osemkratne. Drsnik pospeška prikazuje odstotek tako kot drsnik hitrosti (glejte preglednico v [4.1](#41-hitrost-govora)): 50 % je brez pospeška, 0 % polovična hitrost, 100 % pa trikratna. Za odstotkom je zapisana največja hitrost, ki jo takrat doseže drsnik hitrosti bralnika zaslona, v besedah na minuto, na primer »50 % (do 350 besed/min)«.

V NVDA raven intonacije določa drsnik »Glasovna modulacija« v nastavitvah govora: 50 je naravna melodija, 0 enoličen govor, pri 100 pa je vsak premik dvojen. Intonacija iz Konfiguratorja se takrat ne uporablja. Pospešek se v NVDA ne uporablja; večje hitrosti dosežete z možnostjo »Dvig hitrosti« (Rate boost) v NVDA.

### 4.7 Črkovanje

Kadar bralnik zaslona črkuje besedilo ali izgovarja znake med tipkanjem, Laprdus vsako črko prebere na enega od dveh načinov:

- **Z imeni črk**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; tuje črke *ku, duplo ve, iks, ipsilon*. To so imena iz hrvaškega pravopisa, veljajo pa tudi v bosanščini. V srbščini vsak glas sledi odločitvi Odbora za standardizacijo srbskega jezika: *lje, nje* in *ša* namesto *elj, enj* in *eš*, druge črke enako, cirilične in latinične (*Љ* je *lje*, *Ш* je *ša*). V slovenščini veljajo imena iz Slovenskega pravopisa: enaka imena za njegovih 25 črk, *dvojni ve* za W ter *mehki če* in *mehki dže* za Ć in Đ. V poljščini veljajo imena Sveta za poljski jezik (Rada Języka Polskiego) in slovarja SGJP: *a, ą, be, ce, cie, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, er, es, eś, te, u, wu, igrek* (y)*, zet, ziet* (ź)*, żet* (ż); tuje črke *ku* (q), *fau* (v), *iks* (x); *ó* je *u kreska*, kot jo imenuje RHVoice. Imena določa izbrani jezik, ne glas: Josip v srbščini reče *lje*, Stojan v hrvaščini *elj*.
- **Z glasovi črk** (privzeto): namesto imena se izgovori glas, ki ga črka označuje, kot pri otroku, ki se uči brati, in kot jih črkujejo nekateri sintetizatorji: soglasnik, za njim pa kratek nevtralni samoglasnik (*bə, cə, čə, fə, sə, mə*), samoglasniki pa kot samoglasniki. Tuje črke *q, x* in *y* niso črke naše abecede, zato se tudi tukaj berejo z imeni (*ku, iks, ipsilon*), *w* pa je *dvojni v* (v drugih jezikih *duplo v*), pri čemer se *v* izgovori kot glas. Poljščina se vedno črkuje z imeni črk (glejte spodaj). Slovenska abeceda nima črk *ć* in *đ*, zato je v slovenščini črkovani ali natipkani *ć* *mehki ć*, *đ* pa *mehki đ*, pri čemer se črka izgovori kot glas; v besedah (*Katić*, *Đurić*) se bereta kot doslej. Angleška imena in angleška izgovarjava se ne uporabljajo. V španščini se črke vedno berejo z imeni (*be, ce, uve, ye, zeta*), kakršna koli je ta nastavitev.

Način črkovanja določa stikalo v naprednih nastavitvah, ki je pri novi namestitvi vklopljeno (Windows: skupina Možnosti v Konfiguratorju, »Pri črkovanju beri glasove črk (b, c, d) namesto njihovih imen (be, ce, de)«; Android: razdelek Napredno, »Črkovanje«; Apple: razdelek Napredno, »Črkuj z glasovi črk«; NVDA: NVDA-jeve nastavitve glasu, »Pri črkovanju beri glasove črk«; program za ukazno vrstico: `-m`). Velja za črkovanje, tipkanje in črko, ki v sporočilu stoji sama; besede se še naprej izgovarjajo običajno. Števila, ločila in simboli se v obeh načinih berejo z imenom iz slovarja črkovanja. Hitrost črkovanja je opisana v [4.4](#44-premori). Izjemi sta poljščina in španščina (pa tudi angleščina, glejte spodaj): v poljščini črka ne označuje vedno enega glasu (*cz, sz, rz, ch*, *ó* in *u*), zato se črke obeh jezikov vedno črkujejo z imeni, ne glede na stikalo. Dokler je izbrani jezik eden od njiju, stikala ni v nastavitvah glasu NVDA ne v nastavitvah na Androidu in Applu, pa tudi ne v Konfiguratorju s poljskim vmesnikom; za druge jezike stikalo ohrani svojo vrednost.

**Angleščina** se vedno črkuje z imeni črk, ne glede na stikalo: glas angleške črke je odvisen od besede, v kateri stoji. Nastavitve glasu NVDA ter aplikaciji za Android in Apple stikala ne prikažejo, dokler je izbrani jezik angleščina. *z* je *zee* v ameriški, *zed* pa v britanski in avstralski angleščini.

**Velike črke.** Če je bralnik zaslona nastavljen tako, da velike črke napove z besedo (»veliko N« v NVDA, »veliko slovo N« v bralniku TalkBack, »veliko početno slovo N« v bralniku VoiceOver, »cap N« v angleščini), Laprdus besedo izgovori običajno, črko pa črkuje kot vsako drugo: z imenom ali glasom, glede na izbrani način, in s hitrostjo črkovanja. NVDA velike črke najpogosteje označi s povišanim glasom: nastavitev »Sprememba višine glasu pri velikih črkah v odstotkih« v nastavitvah govora (privzeto 30) zviša višino črkovane velike črke, naslednji znak ali beseda pa se vrne na višino drsnika. To velja tudi, če je vklopljeno vsiljevanje višine glasu Laprdusa: sprememba se takrat računa od sredine drsnika višine v NVDA.

**Črka sama v sporočilu.** Bralnik zaslona pogosto sporoči znak znotraj sporočila: »Obrisano B«, »B odabrano«, »veliko slovo B«, kadar dele napovedi pošlje ločeno. Soglasnik, ki tako stoji sam, kot samostojna beseda, Laprdus prebere na izbrani način kot črkovano črko: z glasom (*bə*), če so vklopljeni glasovi črk, z imenom (*be*), če niso. Enako velja za takšno črko v navadnem besedilu (*Plan B*, *tipka F 5*). Predlogi *s* in *k* (v slovenščini tudi *v, z, h*, v poljščini *w, z*) pred besedo ostanejo predlogi, kratice (*USB*, *s.a.r.s.*) in črke v zloženkah (*S-klasa*) se berejo z imeni, tuje črke *q, x, y* pa vedno z imeni, prav tako vse črke v poljščini; *w* je *dvojni v* ali *dvojni ve*, kot pri črkovanju.

**Slovar črkovanja in glasovi črk.** Vaši vnosi v slovarju črkovanja (razdelek [5.4](#54-slovar-črkovanja-spellingjson)) veljajo v obeh načinih, z eno izjemo: kadar se črke črkujejo z glasovi, je vnos, ki je samo ime črke (*be*, *jot*, *lje*), prav tako ime in se umakne glasu, vnos, ki pove kaj drugega (na primer *B* → *bum*), pa se izgovori, kot ste ga napisali. Tako stari vnosi, s katerimi ste popravljali imena, ne izklopijo glasov.

### 4.8 Konfigurator Laprdus (Windows)

V sistemu Windows lahko dodatne nastavitve prilagodite s Konfiguratorjem Laprdus:

1. Odprite začetni meni sistema Windows, v programski mapi Laprdus poiščite Konfigurator Laprdus in ga odprite s tipko Enter.
2. Če imate Laprdus nameščen kot dodatek za NVDA, odprite meni NVDA > podmeni Laprdus > Konfigurator Laprdus

Med vpisom v Windows in na drugih varnih namizjih v meniju NVDA ni podmenija Laprdus, da od tam ni mogoče zagnati nobenega programa.

Konfigurator je v hrvaščini, srbščini, slovenščini, poljščini in angleščini. Sledi jeziku prikaza sistema Windows, če pa ga odprete iz menija NVDA, sledi jeziku NVDA. Pri bosanskem jeziku prikaza je besedilo hrvaško, pri vsakem drugem pa angleško. Namestitveni program prav tako ponuja teh pet jezikov, dodatek za NVDA in ta priročnik, prav tako v angleščini, hrvaščini, srbščini, slovenščini in poljščini, pa sledita jeziku NVDA.

Konfigurator omogoča nastavljanje:

- Hitrosti, višine in glasnosti govora (hitrost in višino drsniki NVDA pospešujejo, upočasnjujejo, zvišujejo in znižujejo, razen kadar je vklopljeno vsiljevanje vrednosti Laprdusa; glejte [4.1](#41-hitrost-govora))
- Intonacije in pospeška, za vse glasove: intonacija od 0 % (enolično) prek 50 % (privzeto, naravni premiki) do 100 % (dvakrat večji premiki), v programih SAPI5 (v NVDA jo določa drsnik »Glasovna modulacija«); pospešek pomnoži hitrost govora v programih SAPI5 (od 0,5x pri 0 % do 3,0x pri 100 %, privzeto 50 %, brez pospeška), v NVDA pa se ne uporablja, ker večje hitrosti da možnost »Dvig hitrosti«. Drsnika hitrosti in višine gresta od 0,25x pri 0 % do 4,0x pri 100 %, običajna hitrost in višina, 1,0x, pa sta pri 50 % (glejte [4.1](#41-hitrost-govora)).
- Kakovosti glasu: velikosti glave, diha, hrapavosti in svetlosti ter nizkih, srednjih in visokih tonov, z gumbom »Kakovost glasu...« pod povečanjem glasnosti (glejte [4.9](#49-kakovost-glasu))
- Načina branja števil
- Trajanja premorov, tudi tistega med besedami, in hitrosti črkovanja
- Črkovanja z glasovi črk namesto z imeni
- Glasovnih oznak s krativcem (glejte [4.10](#410-glasovne-oznake))
- Prilagajanja uporabniških slovarjev

Vsi drsniki Konfiguratorja razen premorov prikazujejo odstotek, bralnik zaslona pa izgovori isti odstotek (glejte [4.1](#41-hitrost-govora)); premori prikazujejo milisekunde. Puščice premaknejo drsnik za 1 % (premor za 10 ms, tistega med besedami za 5 ms), tipki Page Up in Page Down pa za 10 % (premor za 200 ms, tistega med besedami za 50 ms).

Nastavitve se shranijo v uporabniško mapo `%APPDATA%\Laprdus`. Programi, ki uporabljajo SAPI5, uporabljajo vse. Dodatek za NVDA iz njih vzame hitrost, višino in glasnost s stikali za njihovo vsiljevanje, branje emodžijev in uporabniške slovarje; kakovost glasu, nizki, srednji in visoki toni, povečanje glasnosti, branje števil, premori, hitrost črkovanja, črkovanje z glasovi in glasovne oznake pa so NVDA-jeve lastne nastavitve glasu (glejte [3.3](#33-nastavitve-v-nvda)).

### 4.9 Kakovost glasu

Štiri nastavitve kakovosti glasu sledijo modelu glasovnih parametrov klasičnih formantnih sintetizatorjev: velikost glave, dih, hrapavost in svetlost. V NVDA so to NVDA-jeve lastne nastavitve glasu: drsniki Velikost glave, Dih, Hrapavost in Svetlost v NVDA-jevih nastavitvah glasu, za glasnostjo, in v krogu nastavitev sinteze (Control + tipka NVDA + puščice), vsak od 0 do 100, pri čemer je 50 glas, kakršen je; NVDA si jih zapomni kot druge svoje nastavitve. Konfigurator Laprdus ima iste štiri za gumbom »Kakovost glasu...«, vendar te vrednosti veljajo le za SAPI5 (v datoteki `settings.json` so zapisane kot `speech.head_size`, `speech.breathiness`, `speech.roughness` in `speech.brightness`), tako kot njegove nastavitve intonacije. Za njimi so, enako v NVDA-jevih nastavitvah glasu, v krogu in v pogovornem oknu Konfiguratorja, še tri nastavitve: Nizki toni, Srednji toni in Visoki toni (`speech.bass`, `speech.mid` in `speech.treble`), prav tako od 0 do 100, pri čemer je 50 zvok, kakršen je.

- **Velikost glave** – dolžina govornega trakta: 0 je za 40 % daljši (vsak formant ×0,7, glas velikana), 100 za 30 % krajši (×1,4, otroški glas). Deluje na vse glasove.
- **Dih** – dih v glasu: 0 je napet, trd glas brez diha, 50 glas, kakršen je; nad 50 je v glasu vse več diha, 100 pa je šepet, samo dih brez zvenečnosti. Deluje na formantne glasove (Zvonko, Stojan, Mirsad in pojoči glasovi).
- **Hrapavost** – nepravilnosti višine in glasnosti od nihaja do nihaja (jitter in shimmer): 0 jih ni, pa tudi višina ne niha (povsem miren glas), 50 je glas, kakršen je; nad 50 vsak drugi nihaj glasu pride prej in šibkejši, hripavost, ki narašča do 100. Deluje na formantne glasove.
- **Svetlost** – barva tona: 0 je temno in zamolklo, 100 ostro in svetlo. Deluje na vse glasove prek nagiba celotnega zvoka okoli 1,5 kHz (na formantne tudi prek vira glasu), zato nižje vrednosti omilijo tudi glasove, kot sta s in š.
- **Nizki toni** – nizke frekvence pod 200 Hz: 0 jih utiša za 12 dB, 100 jih okrepi za 12 dB, 50 pa pusti zvok natanko takšen, kakršen je. Delujejo na vse glasove.
- **Srednji toni** – srednje frekvence okoli 1 kHz (od 500 Hz do 2 kHz): 0 jih utiša za 12 dB, 100 jih okrepi za 12 dB, 50 pa pusti zvok natanko takšen, kakršen je. Delujejo na vse glasove.
- **Visoki toni** – visoke frekvence nad 4 kHz: 0 jih utiša za 12 dB, 100 jih okrepi za 12 dB, 50 pa pusti zvok natanko takšen, kakršen je. Delujejo na vse glasove.

Kar nizki, srednji in visoki toni okrepijo, omejevalnik zadrži pod polno glasnostjo, tako da se nič ne poreže. Zato se pri polni glasnosti okrepljeni toni slišijo šibkeje kot pri nižji glasnosti, najbolj srednji, v katerih je najglasnejši del govora: Zvonkovi srednji toni pri 100 so pri polni glasnosti glasnejši za približno 4 dB, pri glasnosti 25 % pa za 9 do 12 dB. Josipova s in š sta že v posnetkih polno glasna, zato ju visoki toni okrepijo manj kot njegove druge glasove.

### 4.10 Glasovne oznake

Glasovna oznaka je kratek ukaz v samem besedilu: krativec (znak `` ` ``) in takoj za njim koda. Z njo je del besedila lahko izgovorjen z drugo hitrostjo, višino ali z drugim glasom. Oznake so izklopljene, dokler jih ne vklopite, in se do takrat berejo kot vsako drugo besedilo.

Vklopi jih nastavitev »Glasovne oznake s krativcem«: v NVDA-jevih in Lindinih nastavitvah glasu, v Konfiguratorju Laprdus (skupina Možnosti), v sistemu Android v razdelku Branje, v napravah Apple pa v razdelku Napredno. V programu za ukazno vrstico je to možnost `--voice-tags`. Nastavitev v Konfiguratorju velja za programe, ki uporabljajo SAPI5, torej tudi za NVDA, kadar govori z glasom SAPI5 Laprdusa.

V drugih programih v sistemu Linux jih vklopi `"voice_tags": true` v razdelku `speech` datoteke `settings.json`. Za Speech Dispatcher to ni dovolj: s svojimi običajnimi nastavitvami krativec odstrani iz besedila ali ga prebere z imenom, preden besedilo pride do Laprdusa. Da bi oznake prispele, v datoteko `speechd.conf` (v mapi `/etc/speech-dispatcher` ali `~/.config/speech-dispatcher`) dodajte vrstico `SymbolsPreproc "none"` in znova zaženite Speech Dispatcher. Ta potem ne imenuje več ločil in simbolov, zato to storite le, če oznake potrebujete.

**Pred branjem tabele oznake izklopite.** Če tabelo poslušate z Laprdusom, ko so vklopljene, jih Laprdus izvede, namesto da bi jih prebral.

| Oznaka | Pomen |
|---|---|
| `` `vs0 `` – `` `vs100 `` | Hitrost: 50 je običajna, 0 najmanjša, 100 največja |
| `` `vb0 `` – `` `vb100 `` | Višina: 50 je običajna, 0 najnižja, 100 najvišja |
| `` `vf0 `` – `` `vf100 `` | Intonacija: 0 je enolična, 50 naravna |
| `` `vh0 `` – `` `vh100 `` | Velikost glave (glejte [4.9](#49-kakovost-glasu)); 50 je glas, kakršen je |
| `` `vr0 `` – `` `vr100 `` | Hrapavost (glejte [4.9](#49-kakovost-glasu)); 50 je glas, kakršen je |
| `` `vy0 `` – `` `vy100 `` | Dih (glejte [4.9](#49-kakovost-glasu)); 50 je glas, kakršen je |
| `` `vv0 `` – `` `vv100 `` | Glasnost kot delež tiste, ki ste jo nastavili: 100 je vaša glasnost, 50 njena polovica |
| `` `v0 `` – `` `v8 `` | Glas: 1 Zvonko, 2 Stojan, 3 Detence, 4 Mirsad, 5 Josip, 7 Baba, 8 Đedo; 0 in 6 sta glas, ki ste ga izbrali. Oznaka glasu razveljavi tudi hitrost, višino, intonacijo, glasnost in kakovost glasu, ki so jih nastavile oznake pred njo |
| `` `p500 `` | Premor v milisekundah (tukaj 500), največ 10000 |
| `` `ts0 ``, `` `ts1 ``, `` `ts2 `` | Črkovanje: 0 ga izklopi, 1 črkuje črke in števke, 2 črkuje vsak znak |
| `` `lhr ``, `` `lsr ``, `` `lbs ``, `` `lsl `` | Jezik: hrvaščina, srbščina, bosanščina, slovenščina |
| `` `00 ``, `` `0 ``, `` `1 ``, `` `2 ``, `` `3 ``, `` `4 `` | Poudarjenost naslednje besede: 00 oslabljena, 0 brez poudarka, 1 običajna, od 2 do 4 vse močnejša |

Primer:

```
`vs70 Ovo je brže. `vs50 `vb70 Ovo je više. `v5 Ovo govori Josip. `p500 Ovo dolazi nakon pola sekunde.
```

- Oznaka je zapisana z malimi črkami. Stoji na začetku besedila, za presledkom, za oklepajem ali narekovajem ali takoj za drugo oznako, za njo pa je presledek ali ločilo. Krativec, ki ne začne take oznake, na primer v programski kodi, ostane del besedila.
- Število, večje od 100, pri drsnikih velja kot 100.
- Oznaka velja do konca besedila, ki ga je Laprdus dobil naenkrat, naslednje pa se začne z vašimi nastavitvami. Zato nobena spletna stran ne more trajno spremeniti vašega glasu. Ko NVDA bere celoten dokument, ga pošilja vrstico za vrstico, zato oznaka velja samo do konca vrstice.
- Pri črkovanju se oznake berejo znak za znakom.

### 4.11 SSML

SSML je standard organizacije W3C, s katerim programi v besedilu označijo, kako naj bo izgovorjeno. Laprdus ga podpira vedno, brez kakršne koli nastavitve. Kot SSML razume samo besedilo, ki je v celoti tak dokument, od `<speak>` do `</speak>`. Besedilo, ki SSML samo omenja, na primer članek ali izvorna koda, se bere kot vsako drugo. Dodatek za NVDA nikoli ne išče SSML v besedilu, ki ga berete, ker mu NVDA spremembe glasu pošilja na drug način.

| Element | Kaj naredi |
|---|---|
| `<prosody>` | Hitrost (`rate`), višina (`pitch`), razpon intonacije (`range`) in glasnost (`volume`) |
| `<break>` | Premor, podan s trajanjem (`time`) ali jakostjo (`strength`), največ 10 sekund |
| `<p>`, `<s>` | Odstavek in poved: kratek premor med njimi |
| `<voice>` | Glas po imenu (`name`), jeziku, spolu ali starosti |
| `<lang>` | Jezik: vsak, ki ga Laprdus govori (hrvaščina, srbščina, bosanščina, slovenščina, poljščina, španščina in angleščina); pri vsakem drugem ostane dotedanji |
| `<say-as>` | Črkovanje (`characters`), števka za števko (`digits`) ali datum (`date`) |
| `<emphasis>` | Poudarjenost besed |
| `<sub>` | Namesto besedila je izgovorjena zamenjava (`alias`) |

Primer:

```
<speak>Ovo je <emphasis>važno</emphasis>. <break time="500ms"/> <prosody rate="slow">Ovo je sporije.</prosody></speak>
```

Pri drugih elementih je izgovorjeno njihovo besedilo. Hitrost, višina, glasnost in jezik iz SSML ne veljajo, dokler je vklopljeno vsiljevanje vrednosti Laprdusa. Programu za ukazno vrstico lahko z možnostjo `--plain` poveste, naj dokument SSML prebere tako, kot je zapisan.

---

## 5. Slovarji

Slovarji omogočajo prilagajanje načina, kako Laprdus izgovarja določene besede, kratice, simbole in emodžije. S slovarji lahko popravite izgovarjavo tujih besed, dodate izgovarjavo kratic ali prilagodite branje posebnih znakov.

### 5.1 Vrste slovarjev

Laprdus uporablja tri vrste slovarjev, vsak s svojim namenom, poleg njih pa še naglasni slovar:

| Vrsta slovarja | Datoteka | Namen |
|----------------|----------|---------|
| **Glavni slovar** | `user.json` | Zamenjava besed in fraz s prilagojeno izgovarjavo |
| **Slovar črkovanja** | `spelling.json` | Izgovarjava posameznih znakov (črk, števk, simbolov) |
| **Slovar emodžijev** | `emoji.json` | Pretvorba emodžijev v besedilni opis |
| **Naglasni slovar** | `accents.json` | Naglas, dolžina in ton besed (glejte [5.11](#511-naglasni-slovar-accentsjson)) |

**Slovarji za en jezik.** Vsak od teh slovarjev ima lahko tudi datoteko samo za en jezik, z oznako jezika v imenu: `user_hr.json`, `user_sr.json`, `user_bs.json`, `user_sl.json` in `user_pl.json`, enako pa tudi `spelling_sl.json`, `emoji_sr.json` ali `accents_bs.json`. Angleščina ima en nabor za vse tri izgovarjave: `user_en.json`, `emoji_en.json`, `accents_en.json` in tako naprej. Datoteka brez oznake velja za vse jezike. Ko Laprdus govori v nekem jeziku, so najprej na vrsti vnosi iz datoteke tega jezika, nato tisti iz datoteke za vse jezike, vaši vnosi pa so vedno pred vgrajenimi, zato ima vaš vnos za besedo prednost pred Laprdusovo lastno izgovarjavo te besede. V Konfiguratorju Laprdus datoteko izberete s seznamom Jezik poleg vrste slovarja (glejte [5.6](#56-urejanje-slovarjev-v-sistemu-windows-konfigurator-laprdus)); aplikacija za Android in aplikacija za iPhone, iPad in Mac ponujata enako izbiro v svojih urejevalnikih slovarjev.

### 5.2 Kje so datoteke slovarjev

Mesto datotek slovarjev je odvisno od platforme, ki jo uporabljate:

#### Windows (SAPI5 in NVDA)

Vse datoteke slovarjev so v uporabniški mapi Laprdusa:

```
%APPDATA%\Laprdus\
```

Celotna pot je običajno: `C:\Users\VašeKorisničkoIme\AppData\Roaming\Laprdus\`

**Kako odprete to mapo:**

1. Pritisnite tipki Windows+R, da odprete pogovorno okno »Zaženi«
2. Vnesite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

Datoteke v tej mapi:

| Datoteka | Opis |
|----------|------|
| `settings.json` | Glavne nastavitve Laprdusa |
| `user.json` | Vaš uporabniški slovar izgovarjave |
| `spelling.json` | Slovar črkovanja (izgovarjava znakov) |
| `emoji.json` | Slovar emodžijev |
| `accents.json` | Naglasni slovar |
| `user_sl.json`, `accents_hr.json` ... | Isti slovarji za en sam jezik (glejte [5.1](#51-vrste-slovarjev)) |

**Opomba:** Te datoteke se ustvarijo samodejno, ko prvič dodate vnos s Konfiguratorjem Laprdus. Ustvarite jih lahko tudi ročno.

#### Linux

Datoteke slovarjev so v mapi:

```
~/.config/Laprdus/
```

Uporabite ista imena datotek kot v sistemu Windows (`user.json`, `spelling.json`, `emoji.json`, `accents.json` in tiste za en jezik).

#### Android

V Androidu se slovarji urejajo izključno prek vmesnika aplikacije Laprdus. Datoteke so shranjene v notranjem pomnilniku aplikacije in uporabniku niso neposredno dostopne.

### 5.3 Glavni slovar (user.json)

Glavni slovar je namenjen zamenjavi besed ali fraz s prilagojeno izgovarjavo. Uporaben je za:

- **Tuje besede in blagovne znamke** – npr. »Facebook« naj se izgovori kot »Fejzbuk«
- **Kratice** – npr. »TV« naj se izgovori kot »Te Ve«
- **Tehnične izraze** – npr. »ChatGPT« naj se izgovori kot »ČetDžipiti«
- **Imena z neobičajno izgovarjavo** – npr. »Sean« naj se izgovori kot »Šon«

#### Oblika datoteke

Datoteka `user.json` uporablja obliko JSON. Tukaj je primer:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "Facebook",
            "phoneme": "Fejzbuk",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Družbeno omrežje"
        },
        {
            "grapheme": "TV",
            "phoneme": "Te Ve",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Kratica za televizijo"
        },
        {
            "grapheme": "ChatGPT",
            "phoneme": "ČetDžipiti",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Klepetalni robot z umetno inteligenco"
        }
    ]
}
```

#### Opis polj

| Polje | Obvezno | Opis | Privzeta vrednost |
|-------|----------|------|-------------------|
| `grapheme` | Da | Izvirno besedilo, ki se zamenja | - |
| `phoneme` | Da | Nadomestna izgovarjava | - |
| `caseSensitive` | Ne | Ali se razlikujejo velike in male črke | `false` |
| `wholeWord` | Ne | Zamenja samo celo besedo | `true` |
| `comment` | Ne | Komentar za vas (ne vpliva na izgovarjavo) | - |

#### Razlaga možnosti

**caseSensitive (razlikovanje velikih in malih črk):**

- `false` (privzeto): »Facebook«, »facebook«, »FACEBOOK« se zamenjajo vsi
- `true`: Zamenja se samo natančno ujemanje

**wholeWord (samo cela beseda):**

- `true` (privzeto): Zamenja samo, kadar je besedilo cela beseda
    - »TV« v »TV program« se zamenja
    - »TV« v »Latvija« se ne zamenja (ker je del daljše besede)
- `false`: Zamenja tudi znotraj drugih besed
    - Uporabno za pripone in predpone

### 5.4 Slovar črkovanja (spelling.json)

Slovar črkovanja določa, kako se izgovarjajo posamezni znaki, kadar bralnik zaslona črkuje besedilo (branje znak za znakom). Uporaben je za:

- **Števke** – npr. »5« naj se izgovori kot »pet«
- **Ločila** – npr. ».« naj se izgovori kot »točka«
- **Posebne znake** – npr. »@« naj se izgovori kot »at«
- **Črke abecede** – če želite, da se neka črka imenuje drugače, kot jo imenuje Laprdus sam, npr. »W« kot »dvostruko ve«

Črke abecede Laprdus poimenuje sam, v izbranem jeziku (glejte [4.7](#47-črkovanje)), zato jih vgrajeni slovar ne vsebuje; vaš vnos za črko ima prednost pred vgrajenim imenom. Kadar je vklopljeno črkovanje z glasovi, se vnos, ki je samo ime črke, prezre, vsak drug vnos pa velja.

#### Oblika datoteke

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

#### Vgrajene izgovarjave znakov

Laprdus ima vgrajen slovar črkovanja za števke, ločila in simbole (imena so hrvaška). Črke se imenujejo takole:

**Črke abecede** (vgrajeno v Laprdus, ne v slovar):

| Črka | Hrvaščina in bosanščina | Srbščina | Črka | Hrvaščina in bosanščina | Srbščina |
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

Cirilične črke se imenujejo kot njihove latinične ustreznice, velike in male črke pa enako.

**Števke:**

| Znak | Izgovarjava |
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

**Običajna ločila:**

| Znak | Izgovarjava |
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

**Posebni znaki:**

| Znak | Izgovarjava |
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

### 5.5 Slovar emodžijev (emoji.json)

Slovar emodžijev pretvarja emodžije v govorjeno besedilo.

#### Vklop branja emodžijev

**Windows (Konfigurator Laprdus):**

1. Odprite Konfigurator Laprdus (začetni meni > Laprdus > Konfigurator Laprdus)
2. S tipko Tab poiščite možnost »Beri emodžije«
3. Označite potrditveno polje
4. S tipko Tab izberite »V redu« in pritisnite Enter

**NVDA:**

1. Odprite meni NVDA (tipka NVDA + N) > podmeni Laprdus > Konfigurator Laprdus
2. S tipko Tab poiščite možnost »Beri emodžije«
3. Označite potrditveno polje
4. S tipko Tab izberite »V redu« in pritisnite Enter

**Linux (Linda, Speech Dispatcher):**

1. Odprite datoteko `~/.config/Laprdus/settings.json` v urejevalniku besedil. Če je ni, jo ustvarite s to vsebino:

        {
            "speech": {
                "emoji": true
            }
        }

2. Če datoteka obstaja, v njenem razdelku `speech` nastavite `"emoji"` na `true` in jo shranite
3. Če uporabljate Speech Dispatcher, ga znova zaženite; Linda spremembo uporabi pri naslednjem besedilu, ki ga izgovori

**Android:**

1. Odprite aplikacijo Laprdus
2. Tapnite »Nastavitve Laprdusa«
3. Poiščite stikalo »Omogoči branje emodžijev« in ga vklopite

#### Oblika datoteke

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

#### Vgrajeni emodžiji

Laprdus ima obsežen vgrajen slovar emodžijev z več kot 1100 emodžiji s hrvaškimi opisi. Nekaj primerov:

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

### 5.6 Urejanje slovarjev v sistemu Windows (Konfigurator Laprdus)

Konfigurator Laprdus ponuja grafični vmesnik za preprosto upravljanje slovarjev. To je **priporočeni način** za uporabnike, ki imajo raje grafični vmesnik.

**Kako odprete Konfigurator:**

- **Iz začetnega menija:** začetni meni > Laprdus > Konfigurator Laprdus
- **Iz menija NVDA:** tipka NVDA + N > podmeni Laprdus > Konfigurator Laprdus

**Urejanje slovarjev:**

1. V Konfiguratorju Laprdus s tipko Tab ali Shift+Tab poiščite gumb **»Slovarji...«** in pritisnite Enter
2. Odpre se okno Upravljanje slovarjev
3. Na vrhu okna je spustni seznam za izbiro vrste slovarja, ki ga želite prilagoditi:
    - **Glavni uporabniški slovar** – za zamenjavo besed in fraz
    - **Slovar črkovanja** – za izgovarjavo posameznih znakov
    - **Slovar emodžijev** – za pretvorbo emodžijev v besedilo
    - **Naglasni slovar** – za naglas, dolžino in ton besede, za vse njene oblike hkrati (zapis v [5.11](#511-naglasni-slovar-accentsjson))
4. S puščico dol izberite želeno vrsto slovarja
5. Poleg njega seznam **Jezik** izbere datoteko: *Vsi jeziki* ureja slovar za vse jezike, Hrvaščina, Srbščina, Bosanščina, Slovenščina, Poljščina, Španščina ali Angleščina pa slovar samo tega jezika, angleščina enega za vse tri izgovarjave (glejte [5.1](#51-vrste-slovarjev)). Ko spremenite vrsto ali jezik, Konfigurator najprej shrani slovar, ki ste ga urejali

**Dodajanje novega vnosa:**

1. Izberite gumb **»Dodaj«**
2. Odpre se pogovorno okno za vnos:
    - **Izvirno besedilo:** Vnesite besedilo, ki ga želite zamenjati
    - **Nadomestno besedilo:** Vnesite, kako naj se besedilo izgovori
    - **Razlikuj velike in male črke:** Označite, če je pomembno natančno ujemanje
    - **Samo cela beseda:** Označite, če ne želite zamenjave znotraj drugih besed
    - **Komentar:** Neobvezen opis vnosa
3. Pritisnite Enter ali s tipko Tab poiščite gumb **»V redu«** in potrdite s tipko Enter, da shranite vnos

**Urejanje obstoječega vnosa:**

1. Na seznamu izberite vnos s puščico dol ali gor
2. S tipko Tab poiščite gumb **»Uredi«**, uporabniki miške pa lahko vnos tudi dvokliknejo
3. Spremenite želene vrednosti
4. Pritisnite Enter ali s tipko Tab poiščite gumb **»V redu«** in pritisnite Enter

**Brisanje vnosa:**

1. Na seznamu izberite vnos s puščico gor ali dol
2. S tipko Tab poiščite gumb **»Izbriši«** in pritisnite Enter

**Podvajanje vnosa:**

1. Izberite vnos, ki ga želite podvojiti
2. S tipko Tab poiščite gumb **»Podvoji«** in pritisnite Enter
3. Nov vnos s kopiranimi vrednostmi se doda na seznam
4. Po potrebi uredite podvojeni vnos

**Vnos v naglasni slovar:**

Kadar je izbran naglasni slovar, ima pogovorno okno za vnos druga polja:

- **Vnos:** beseda, osnova, seznam oblik ali glagol z naglasnimi znamenji, v zapisu iz [5.11](#511-naglasni-slovar-accentsjson), npr. `kontr'o:l*` ali `ur'e:d=i<p`
- **Vrsta vnosa:** *Beseda* (beseda, osnova z `*` ali oblike z `|`) ali *Glagol* (celotna osnova z znakom `=` in razredom ali koren z dolgim *ije*)
- **Jezik:** *Vsi jeziki* ali hrvaščina, srbščina, bosanščina, slovenščina, poljščina, španščina oz. angleščina, če vnos velja samo za en jezik; v naglasnem slovarju enega jezika polje kaže ta jezik in ga ni mogoče spremeniti
- **Komentar:** neobvezna opomba, npr. oblike, ki jih vnos zajema

Pod polji je kratek opomnik o oznakah. Vnos se preverja po istih pravilih, po katerih ga bere Laprdus: vnos brez naglasnega znamenja, z dvema naglasoma ali z neznanim razredom glagola Konfigurator zavrne in pove, kaj je narobe, zato v datoteko ne more priti vnos, ki bi bil ob nalaganju preskočen. Podvajanje ne spremeni besedila vnosa.

### 5.7 Urejanje slovarjev v Androidu

Aplikacija za Android ima vgrajen vmesnik za upravljanje slovarjev.

**1. korak: odprite slovarje**

1. Odprite aplikacijo Laprdus v predalu z aplikacijami
2. Tapnite gumb **»Nastavitve Laprdusa«**
3. Tapnite gumb **»Upravljanje slovarjev«**

**2. korak: izberite vrsto slovarja**

Na vrhu zaslona je spustni seznam za izbiro vrste slovarja:

- **Glavni slovar** – za zamenjavo besed in fraz
- **Slovar črkovanja** – za izgovarjavo znakov
- **Slovar emodžijev** – za pretvorbo emodžijev
- **Naglasni slovar** – za naglas besed (zapis v [5.11](#511-naglasni-slovar-accentsjson))

Tapnite spustni seznam in izberite želeno vrsto.

**3. korak: dodajanje novega vnosa**

1. Tapnite gumb **»+«** (plus) v spodnjem desnem kotu zaslona
2. Odpre se zaslon za vnos:
    - **Izvirno besedilo:** Vnesite besedo ali frazo, ki jo želite zamenjati
    - **Nadomestna izgovarjava:** Vnesite, kako naj se izgovori
    - **Razlikuj velike in male črke:** Vklopite, če je pomembno natančno ujemanje
    - **Ujemanje samo s celo besedo:** Vklopite, če ne želite zamenjave znotraj drugih besed
    - **Komentar (neobvezno):** Opis (npr. »Družbeno omrežje«)
3. Tapnite gumb **»Shrani«** na dnu zaslona

Za naglasni slovar ima zaslon za vnos polja **Vnos** (beseda, osnova, oblike ali glagol z naglasom, npr. `kontr'o:l*`), **Vrsta vnosa** (beseda ali glagol), **Jezik** (vsi jeziki ali eden od sedmih) in **Komentar**, pod njimi pa je opomnik o oznakah. Neveljaven vnos aplikacija zavrne in razlog izpiše pod poljem.

**4. korak: urejanje obstoječega vnosa**

1. Poiščite vnos na seznamu
2. Tapnite ga in izberite **»Uredi«**
3. Spremenite želene vrednosti
4. Tapnite **»Shrani«**

**5. korak: brisanje vnosa**

1. Poiščite vnos na seznamu
2. Tapnite ga in izberite **»Izbriši«**
3. Potrdite brisanje

V istem meniju je tudi **»Podvoji«**, ki iz vnosa naredi še enega enakega.

**Opomba za uporabnike bralnika TalkBack:**

- Za premikanje uporabljajte običajne poteze bralnika TalkBack
- Dvakrat tapnite, da aktivirate gumb
- Dvojni tap vnosa odpre meni z »Uredi«, »Podvoji« in »Izbriši«

### 5.8 Ročno urejanje datotek JSON (napredno)

Ta način je namenjen **naprednim uporabnikom**, ki želijo datoteke JSON slovarjev urejati neposredno. Večini uporabnikov priporočamo Konfigurator Laprdus (Windows) ali vmesnik aplikacije za Android.

**Prednosti ročnega urejanja:**

- Hitrejše množično dodajanje in urejanje velikega števila vnosov
- Možnost deljenja slovarjev z drugimi uporabniki
- Ustvarjanje varnostnih kopij slovarjev

**1. korak: odprite mapo s slovarji**

**Windows:**

1. Pritisnite tipki Windows+R
2. Vnesite: `%APPDATA%\Laprdus`
3. Pritisnite Enter

**Linux:**

1. Odprite upravitelja datotek
2. Odprite skrito mapo `.config` v domači mapi
3. Odprite mapo `Laprdus`
    - Ali v terminalu: `cd ~/.config/Laprdus`

**2. korak: odprite ali ustvarite datoteko**

- Če datoteka že obstaja, jo odprite v urejevalniku besedila (Windows: Beležnica, Linux: gedit, nano, vim)
- Če datoteka ne obstaja, ustvarite novo besedilno datoteko z ustreznim imenom:
    - `user.json` za glavni slovar
    - `spelling.json` za slovar črkovanja
    - `emoji.json` za slovar emodžijev
    - `accents.json` za naglasni slovar (zapis v [5.11](#511-naglasni-slovar-accentsjson))
    - ista imena z oznako jezika za slovar enega jezika, na primer `user_sl.json` ali `accents_hr.json` (glejte [5.1](#51-vrste-slovarjev))

**3. korak: uredite vsebino**

Uporabite obliko JSON, opisano v prejšnjih razdelkih (5.3, 5.4, 5.5). Primer za `user.json`:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "YouTube",
            "phoneme": "Jutjub",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Videoplatforma"
        },
        {
            "grapheme": "Google",
            "phoneme": "Gugl",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Spletni iskalnik"
        }
    ]
}
```

**POMEMBNO – pravila sintakse JSON:**

- Vsi ključi in besedilne vrednosti morajo biti v dvojnih narekovajih `"`
- Vejice `,` med vnosi, VENDAR NE za zadnjim vnosom
- Zaviti oklepaji `{}` za vsak vnos
- Oglati oklepaji `[]` za seznam vnosov

**4. korak: shranite datoteko**

- **Obvezno** shranite datoteko s **kodiranjem UTF-8** (za podporo slovenskih znakov)
- **Beležnica v sistemu Windows:** Datoteka > Shrani kot > Kodiranje: UTF-8
- **Linux:** Večina urejevalnikov samodejno uporablja UTF-8

**5. korak: uveljavite spremembe**

- **Windows SAPI5:** Ni vam treba storiti ničesar: Laprdus spremenjeni, novi ali izbrisani slovar opazi pred naslednjo povedjo programa
- **NVDA:** Ni vam treba storiti ničesar: dodatek spremenjeni, novi ali izbrisani slovar opazi, preden NVDA spet spregovori; če spremembe ne slišite, preklopite na drugo sintezo in se vrnite na Laprdus
- **Linux:** Znova zaženite aplikacijo ali Speech Dispatcher: `systemctl --user restart speech-dispatcher`

**Opomba:** Če uredite slovar, medtem ko je aplikacija za Android zagnana, spremembe ne bodo vidne, dokler ne osvežite seznama ali znova odprete aplikacije.

### 5.9 Primeri praktične uporabe

#### 1. primer: tuja podjetja in blagovne znamke

Številna tuja podjetja in blagovne znamke imajo izgovarjavo, ki se razlikuje od zapisa:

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

#### 2. primer: kratice

Kratice, ki naj se berejo črko za črko:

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
    "comment": "Kratica za Hrvaško"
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

#### 3. primer: tehnični izrazi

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

#### 4. primer: imena z neobičajno izgovarjavo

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

#### 5. primer: zamenjava znotraj besede (wholeWord: false)

Če želite zamenjati pripono ali predpono, nastavite `wholeWord` na `false`:

```json
{
    "grapheme": "tion",
    "phoneme": "šen",
    "caseSensitive": false,
    "wholeWord": false,
    "comment": "Angleška pripona -tion"
}
```

S tem vnosom bodo besede, kot je »information«, vsebovale izgovarjavo »šen« namesto »tion«.

### 5.10 Odpravljanje težav s slovarji

#### Težava: spremembe v slovarju se ne uveljavijo

**Možni vzroki in rešitve:**

1. **Uporaba uporabniških slovarjev je izklopljena**
    - Vklopite možnost **»Uporabi uporabniške slovarje«** v Konfiguratorju Laprdus (Windows) ali v nastavitvah Laprdusa (Android)

2. **Sintaktična napaka v datoteki JSON**
    - Preverite, ali so vsi narekovaji pravilno zaprti
    - Preverite, ali so vejice na pravih mestih
    - Sintakso preverite s spletnim preverjevalnikom JSON

3. **Datoteka ni shranjena s kodiranjem UTF-8**
    - V Beležnici: Datoteka > Shrani kot > Kodiranje: UTF-8
    - V drugih urejevalnikih: preverite nastavitve kodiranja

4. **Sintetizator ni bil znova zagnan** (Linux; SAPI5 in NVDA spremenjeni slovar prebereta sama)
    - Zaprite in znova odprite aplikacijo
    - Ali znova zaženite Speech Dispatcher: `systemctl --user restart speech-dispatcher`

5. **Datoteka je na napačnem mestu**
    - Windows: `%APPDATA%\Laprdus\`
    - Linux: `~/.config/Laprdus/`

6. **Vnos je v datoteki drugega jezika**
    - Vnos v `user_sl.json` velja le, ko Laprdus govori slovensko, vnos v `user_en.json` pa, ko govori angleško v kateri koli od treh izgovarjav; vnosi za vse jezike sodijo v `user.json`
    - V Konfiguratorju preverite seznam Jezik poleg vrste slovarja

#### Težava: beseda se zamenja na napačnih mestih

**Rešitev:** Za problematični vnos vklopite možnost **»Samo cela beseda«** ali za ta vnos ročno spremenite vrednost v konfiguracijski datoteki, `wholeWord: true`

Primer težave: Vnos za »TV« zamenja tudi del besede »Latvija«, ker vsebuje »TV«.

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "wholeWord": true
}
```

#### Težava: zamenjava ne deluje za velike in male črke

**Rešitev:** Za problematični vnos preverite možnost **»Razlikuj velike in male črke«** ali v konfiguracijski datoteki preverite vnos `caseSensitive`

- Za zamenjavo ne glede na velikost črk: `caseSensitive: false` oz. izklopljeno
- Za natančno ujemanje: `caseSensitive: true` oz. vklopljeno

#### Težava: sintaktična napaka JSON

Pogoste napake v obliki JSON:

**Pozabljena vejica:**

```json
// NAPAČNO:
{
    "grapheme": "test"
    "phoneme": "test"
}

// PRAVILNO:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

**Vejica na koncu:**

```json
// NAPAČNO:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" },
    ]
}

// PRAVILNO:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" }
    ]
}
```

**Manjkata zavita oklepaja:**

```json
// NAPAČNO:
"grapheme": "test",
"phoneme": "test"

// PRAVILNO:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

#### Težava: emodžiji se ne berejo

**Rešitev:** Preverite, ali je branje emodžijev vklopljeno

1. Odprite Konfigurator Laprdus ali nastavitve v Androidu
2. Poiščite možnost »Beri emodžije« (v Androidu »Omogoči branje emodžijev«)
3. Vklopite možnost
4. Shranite nastavitve

---

### 5.11 Naglasni slovar (accents.json)

Formantni glasovi (Zvonko, Stojan, Mirsad in pojoči glasovi) sami določijo mesto naglasa, dolžino in ton vsake besede: najprej iz naglasnih znamenj v besedilu, nato iz vgrajenega leksikona, nato po pravilih za končnice in besedne vrste (prevzete besede in izpeljanke z dolgim zadnjim zlogom osnove, glagoli s predpono, glagoli na -ovati), če pa nič od tega ne ustreza, gre naglas na prvi zlog. Besedo, ki se tako izgovori napačno, lahko popravite v naglasnem slovarju, in to ne samo eno njeno obliko: vnos lahko zajame celotno osnovo, seznam oblik ali cel glagol z vsemi osebami in časi. Posneti glasovi (Josip in izpeljani) naglas določajo na enak način in uporabljajo isti slovar; slovar velja za izbrani jezik, s katerim koli glasom se govori.

Datoteka `accents.json` je poleg drugih slovarjev (`%APPDATA%\Laprdus` v sistemu Windows, `~/.config/Laprdus` v sistemu Linux) in se naloži skupaj z njimi, kadar so uporabniški slovarji vklopljeni. Naloži se enkrat, ob zagonu in ob spremembi datoteke; govor zaradi nje ni nič počasnejši. Naglasni slovar enega jezika (`accents_sl.json`, `accents_hr.json` ...) vsebuje vnose tega jezika brez polja `language`; vnos v njem, ki navaja drug jezik, se preskoči. Za isto besedo ali glagol ima vnos iz datoteke jezika prednost pred vnosom iz `accents.json`.

#### Zapis

Vnosi se pišejo v zapisu vgrajenega leksikona:

| Znak | Pomen |
|------|----------|
| `'` | pred naglašenim samoglasnikom (ali zložnim r); ton se izbere samodejno |
| `^` | pred naglašenim samoglasnikom: padajoči naglas |
| `/` | pred naglašenim samoglasnikom: rastoči naglas |
| `:` | za dolgim samoglasnikom |
| `*` | na koncu: osnova, ki velja tudi za oblike z do tremi črkami več (kontróla, kontróle, kontrólom) |
| `\|` | `osnova\|nastavak\|nastavak`: po ena natančna oblika za vsako končnico; prazna končnica je sama osnova |

Primer datoteke:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "kontr'o:l*", "comment": "kontróla, kontróle, kontrólom" },
        { "word": "sign'a:l|a|u|om|e|i|ima", "comment": "signála, signálu ...; sìgnal ostane, kot je" },
        { "word": "p^oruk*", "comment": "pȍruka: padajoči naglas na prvem zlogu" },
        { "word": "dir'ektor*", "language": "sr", "comment": "samo v srbščini, s katerim koli glasom" },
        { "verb": "ur'e:d=i<p", "comment": "uréditi, urédim, urédio, uređen" },
        { "verb": "dijel:i", "comment": "podijeliti, raspodijeliti, podijelim, podijeljen" }
    ]
}
```

- `word`: beseda, osnova (`*`) ali seznam oblik (`|`).
- `verb`: glagol. Piše se celotna osnova z naglasom nedoločnika, znak `=` in razred: `i` za glagole na -iti/-im, `a` na -ati/-am, `u` na -nuti/-nem, `t` na -ati z drugo osnovo v sedanjiku in `e` za to osnovo (`pok'a:z=t` in `pok'a:ž=e`). Za razredom so lahko oznake: `<` premakne naglas za en zlog nazaj v sedanjiku, `p` tudi v trpnem deležniku (*ùključim, ùključen*), v hrvaščini, srbščini in bosanščini enako, `n`, kadar je velelnik enak obliki nekega samostalnika (potvrdi, uredi), zato se bere kot glagol samo na začetku povedi. Glagol z dolgim *ije* v korenu se piše kot `korijen:vrsta` in velja s vsako predpono.
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` ali `en` omeji vnos na ta jezik (`en` je angleščina v vseh treh izgovarjavah, `en_us`, `en_gb` in `en_au` le ena izgovarjava), s katerim koli glasom se govori; brez tega velja za vse jezike razen španščine in angleščine (za slovenščino in poljščino, kadar se ga da prebrati v njunem zapisu), ki uporabljata le vnose, v katerih sta navedeni (španščina samo besede, z enim opuščajem pred naglašenim samoglasnikom: `v'ideo`). Slovenski vnos se piše v zapisu slovenskih slovarjev (`mésto`, `člôvek`, `p'əs`, `d'é:la*`): ostrivec za dolgi naglašeni samoglasnik (ozka é, ó), strešica za dolga široka ê, ô, krativec za kratki naglašeni, `ə` za polglasnik in `w` za l, ki se izgovori kot u (bíw). Poljski vnos je vedno beseda (glagolskih vnosov v poljščini ni) in se piše v svojem zapisu: `'` pred naglašenim samoglasnikom (`matem'atyka`, `men'u`); `-` med dvema črkama, ki sta dva glasova, kjer bi ju pravila prebrala kot enega (`mar-znąć`: r in z, ne rz; `pod-ziemny`; `s-inus`: trdi s; `ne-utralny`: dva samoglasnika, ne dvoglasnik); zapis, enačaj in izgovarjava, kadar se črke berejo drugače, kot so zapisane (`jury=ż'iri`); `*` na koncu naredi vnos za osnovo vsake besede, ki se začne s temi črkami (`mar-zn*`: marznąć, marzniesz). Angleški vnosi so opisani spodaj.
- `comment`: opomba za vas, Laprdus je ne bere.

Natančna oblika ima prednost pred osnovo, daljša osnova pred krajšo, vaš vnos pa pred vgrajenim. Naglasna znamenja, napisana v samem besedilu ali v zamenjavi glavnega slovarja (`telèfon`), imajo prednost pred vsem.

Neveljaven vnos (brez naglasnega znamenja, z dvema naglasoma, z neznano črko ali neznanim razredom glagola) se preskoči, drugi pa veljajo. V ukazni vrstici `laprdus -w` izpiše, koliko vnosov je bilo sprejetih in kaj je bilo narobe s prvim zavrnjenim; dodatek za NVDA to zapiše v svoj dnevnik. Rezultat lahko takoj slišite:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**Angleščina.** Angleščino popravljate z vnosi za cele besede, v `accents_en.json` ali s poljem `language`; glagolov, osnov in seznamov oblik za angleščino ni. Angleški vnos je beseda, znak `=` in njena izgovarjava, po en znak za vsak glas, z `'` pred naglašenim samoglasnikom in `%` pred samoglasnikom s stranskim naglasom. Samoglasniki se imenujejo po besedah leksikalnih skupin J. C. Wellsa (*Accents of English*, 1982), zato en vnos velja za vse tri izgovarjave: Laprdus iz njega naredi samoglasnike vsake izgovarjave, `r`, zapisan tam, kjer ga ima ameriška angleščina, pa se v britanski in avstralski ne izgovori, kadar mu ne sledi samoglasnik. START se piše `Ar`, NORTH in FORCE `Or`, NURSE `3r`, končnica besede *letter* `@r`. Vnos brez `'` ali z znakom, ki ga zapis nima, se preskoči; vnos lahko poslušate z `laprdus -L en-US "tomato"`. Beseda, katere izgovarjave se razlikujejo na način, ki ga skupine ne zajamejo, dobi vnos za eno izgovarjavo:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "tomato=t@m'Ato", "language": "en", "comment": "PALM, kot v britanski in avstralski angleščini" },
        { "word": "tomato=t@m'eto", "language": "en_us", "comment": "FACE v ameriški angleščini" }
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

**Urejanje:** naglasni slovar se ureja kot drugi slovarji: v Konfiguratorju Laprdus v sistemu Windows (gumb **Slovarji...**, vrsta slovarja *Naglasni slovar*, glejte [5.6](#56-urejanje-slovarjev-v-sistemu-windows-konfigurator-laprdus)), v aplikaciji za Android ([5.7](#57-urejanje-slovarjev-v-androidu)) in v aplikaciji za iPhone, iPad in Mac (zavihek Slovarji, vrsta *Naglasni slovar*). Vsak vnos ima polja Vnos, Vrsta vnosa (beseda ali glagol), Jezik in Komentar, urejevalnik pa ga preverja po istih pravilih, po katerih ga bere Laprdus, zato neveljavnega vnosa ni mogoče shraniti. Datoteko lahko še vedno urejate ročno ([5.8](#58-ročno-urejanje-datotek-json-napredno)); aplikaciji za Android in Apple jo bereta iz iste mape kot druge slovarje, kadar so uporabniški slovarji vklopljeni.

## 6. Glasovi

### 6.1 Razpoložljivi glasovi

Laprdus vključuje sedemnajst glasov – en osnovni, tri izpeljane, tri formantne in deset pojočih. **Glas govori jezike, v katerih ima ime.** Formantni glasovi Zvonko, Stojan in Mirsad govorijo vseh sedem jezikov, angleščino v vsaki od treh izgovarjav, in imajo v vsakem svoje ime (stolpec »Jeziki in imena«), pojoči glasovi govorijo vse razen španščine in angleščine z istimi imeni, osnovni in izpeljani glasovi pa hrvaško, srbsko in bosansko; če se od glasu zahteva jezik, ki ga ne govori (slovensko, poljsko ali angleško besedilo pri Josipu), to besedilo izgovori Zvonko. Glas določa samo zvok; jezik (hrvaščina, srbščina, bosanščina, slovenščina, poljščina, španščina ali angleščina) določa pravila izgovarjave, naglasni slovar, besede za števila (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) in imena črk pri črkovanju, izbere pa se ločeno od glasu, na vsaki platformi na svoj način (glejte [6.3](#63-izbira-glasu)). *Izvorni jezik* v tabeli je jezik, v katerem glas govori, če ni zahtevano nič drugega. Španščina je latinskoameriška španščina v prvi različici, ki je rojeni govorci še niso preverili. **Privzeti glas je Zvonko**, na vseh platformah in za vse jezike. Oznaka glasu (v stolpcu Oznaka) je v vseh jezikih enaka in namenoma zapisana brez diakritičnih znamenj, da se glasovi zanesljivo registrirajo na vsaki platformi; oznake iz prejšnjih različic (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) še vedno veljajo v shranjenih nastavitvah in skriptih. Glas Vlado iz prejšnjih različic je odstranjen: kjer je bil izbran (`vlado`), govori Josip.

| Glas | Oznaka | Vrsta | Izvorni jezik | Jeziki in imena | Opis |
|------|--------|-------|---------------|------|------|
| **Josip** | `josip` | Osnovni | Hrvaščina | hrvaščina, srbščina, bosanščina | Moški glas normalne višine. |
| **Detence** | `detence` | Izpeljani | Hrvaščina | hrvaščina, srbščina, bosanščina | Otroški glas. Izpeljan iz glasu Josip s povišano višino. |
| **Baba** | `baba` | Izpeljani | Hrvaščina | hrvaščina, srbščina, bosanščina | Starejši ženski glas. Izpeljan iz glasu Josip z rahlo povišano višino. |
| **Đedo** | `djedo` | Izpeljani | Srbščina | hrvaščina, srbščina, bosanščina | Starejši moški glas. Izpeljan iz glasu Josip z znižano višino. |
| **Zvonko** | `zvonko` | Formantni | Hrvaščina | hrvaščina *Zvonko*, srbščina *Milorad*, bosanščina *Senad*, slovenščina *Boštjan*, poljščina *Janusz*, španščina *Mateo*, angleščina *Michael* | Moški glas. Govor nastaja po pravilih, brez posnetkov. Privzeti glas. |
| **Stojan** | `stojan` | Formantni | Srbščina | hrvaščina *Krešimir*, srbščina *Stojan*, bosanščina *Enes*, slovenščina *Matjaž*, poljščina *Franciszek*, španščina *Gabriel*, angleščina *John* | Moški glas, globlji in temnejši. Govor nastaja po pravilih, brez posnetkov. |
| **Mirsad** | `mirsad` | Formantni | Bosanščina | hrvaščina *Ante*, srbščina *Aleksandar*, bosanščina *Mirsad*, slovenščina *Jernej*, poljščina *Piotr*, španščina *Rafael*, angleščina *Chris* | Moški glas, višji in bolj melodičen. Govor nastaja po pravilih, brez posnetkov. |
| **Orguljaš - Vila Velebita** | `orguljas` | Pojoči | Hrvaščina | vsi razen španščine in angleščine, isto ime | Zvonko za orglami: poje pesem *Vila Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Pojoči | Hrvaščina | vsi razen španščine in angleščine, isto ime | Zvonko kot cela klapa: poje pesem *Vila Velebita*. |
| **Lika Velebit** | `lika_velebit` | Pojoči | Hrvaščina | vsi razen španščine in angleščine, isto ime | Zvonko poje s svojim glasom, v svoji višini: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Pojoči | Srbščina | vsi razen španščine in angleščine, isto ime | Stojan kot trobenta: poje pesem *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Pojoči | Srbščina | vsi razen španščine in angleščine, isto ime | Stojan kot harmonika: poje pesem *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Pojoči | Srbščina | vsi razen španščine in angleščine, isto ime | Stojan poje s svojim glasom: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Pojoči | Bosanščina | vsi razen španščine in angleščine, isto ime | Mirsad poje sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Pojoči | Bosanščina | vsi razen španščine in angleščine, isto ime | Mirsad kot saz: poje pesem *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Pojoči | Bosanščina | vsi razen španščine in angleščine, isto ime | Mirsad poje s svojim glasom: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Pojoči | Hrvaščina | vsi razen španščine in angleščine, isto ime | Zvonko s svojim glasom poje bećarac: vsako dvostišje v desetercih se ujame z napevom. |

### 6.2 Osnovni in izpeljani glasovi

**Osnovni glas** (Josip) uporablja fizične posnetke fonemov – resnične zvočne posnetke govorca.

**Izpeljani glasovi** (Detence, Baba, Đedo) uporabljajo iste zvočne posnetke kot osnovni glas, vendar s prilagojeno višino glasu:

- **Detence** uporablja foneme glasu Josip z višino 1,5x (višji glas)
- **Baba** uporablja foneme glasu Josip z višino 1,2x (rahlo višji glas)
- **Đedo** uporablja foneme glasu Josip z višino 0,75x (nižji glas)

Osnovni in izpeljani glasovi govorijo hrvaško, srbsko in bosansko: Josip v srbščini reče *hiljada* in črkuje *lje*, Đedo v hrvaščini *tisuća* in *elj*. Niso namenjeni slovenščini, poljščini, španščini in angleščini: ko je izbrana ena od njih, namesto njih govori Zvonko (v slovenščini Boštjan, v poljščini Janusz, v španščini Mateo, v angleščini Michael).

**Formantni glasovi** (Zvonko, Stojan, Mirsad) ne uporabljajo posnetkov. Govor se v celoti izračuna po pravilih, kot pri klasičnih formantnih sintetizatorjih: iz besedila se določijo glasovi, naglas in stavčna intonacija, nato pa zvok ustvari formantni sintetizator. Zato ti glasovi:

- ne potrebujejo datotek s podatki glasov
- ostanejo čisti in razumljivi tudi pri zelo velikih hitrostih, ker se hitrost in višina ne dobita z naknadno obdelavo zvoka
- imajo stavčno intonacijo (izjava, vprašanje, vejica, vzklik)
- števila izgovarjajo, tako kot vsi glasovi, glede na izbrani jezik (hrvaščina: *tisuća*, *milijun*; srbščina: *hiljada*, *milion*, *dvesta*; bosanščina: *hiljada*, *milion*, *dvjesto*; slovenščina: *tisoč*, *milijon*, *enaindvajset*; poljščina: *tysiąc*, *milion*, *dwadzieścia jeden*; španščina: *mil*, *millón*, *veintiuno*; angleščina: *thousand*, *million*, v britanski in avstralski pa *one hundred and five*)

Če formantni glas kakšno besedo naglasi na napačnem zlogu, lahko naglas določite v slovarju izgovarjave z običajnimi naglasnimi znamenji, na primer `telèfon`, `gláva`, `kȕća` ali `grȃd`.

**Pojoči glasovi** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit in Bećarac z Zvonkovim glasom, Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska in Solunac s Stojanovim, Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu in Sarajevo Bembaša z Mirsadovim) so formantni glasovi, ki besedila ne govorijo, ampak ga pojejo, kot so to počeli pojoči glasovi klasičnih sintetizatorjev in namiznih računalnikov. Vsak zlog dobi eno noto ljudske pesmi (Zvonkovi glasovi pojejo *Vila Velebita*, Stojanovi *Kreće se lađa francuska*, Mirsadovi *Kad ja pođoh na Bembašu*), v tistem od svojih petih jezikov (hrvaščina, srbščina, bosanščina, slovenščina, poljščina), ki je izbran; prva kitica pesmi natančno sede na melodijo, vsako drugo besedilo pa se poje na isto melodijo, zlog za zlogom, od začetka z vsako novo povedjo, ki jo program pošlje. Hitrost govora določa tempo, višina transponira pesem, intonacija pa določa globino vibrata (0 % ga izklopi). Namesto grla ima vsak glas svoj »inštrument«: orgle s cerkvenim odmevom, klapo iz več glasov z basom oktavo nižje, trobento, dva jezička harmonike, uglašena nekaj centov narazen, sevdalijski glas s širokim vibratom in saz s tremolom. Lika Velebit, Solunac in Sarajevo Bembaša pojejo z običajnim glasom Zvonka, Stojana in Mirsada, brez inštrumenta in odmeva, pesem pa jim je transponirana v višino, v kateri sicer govorijo.

### 6.3 Izbira glasu

#### Windows SAPI5

SAPI5 ponuja vsak glas Laprdusa enkrat za vsak jezik, ki ga govori, skupaj 89 glasov, vsak pa se imenuje Laprdus, nato ime glasu v tem jeziku in jezik: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Janusz - Polish (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian in tako naprej. Glas SAPI5 izbere glas in jezik; Konfigurator Laprdus nima izbire glasu, njegove nastavitve pa veljajo za vse. Privzeti glas je Zvonko.

1. Odprite Nadzorno ploščo
2. Izberite »Dostopnost« > »Prepoznavanje govora« > »Pretvorba besedila v govor«
3. V spustnem seznamu »Izbira glasu« izberite želeni glas in jezik, na primer Laprdus Krešimir - Croatian ali Laprdus Boštjan - Slovenian
4. Izberite »Uporabi«

#### NVDA

V NVDA jezik in glas izberete ločeno (glejte [3.3](#33-nastavitve-v-nvda)); seznam glasov kaže glasove izbranega jezika z imeni, ki jih imajo v njem. Privzeti glas je Zvonko.

**1. način: nastavitve govora**

1. Odprite meni NVDA (tipka NVDA + N)
2. Izberite Izbire > Nastavitve > Govor
3. V spustnem seznamu »Jezik« izberite hrvaščino, srbščino, bosanščino, slovenščino, poljščino, španščino ali eno od treh angleščin (English (United States), English (United Kingdom), English (Australia))
4. V spustnem seznamu »Glas« izberite želeni glas (glasovi tega jezika: 17 v hrvaščini, srbščini in bosanščini, 13 v slovenščini in v poljščini, 3 v španščini, 3 v vsaki angleščini)
5. Pritisnite »V redu« ali »Uporabi«

**2. način: hitri krog nastavitev**

1. Pritisnite Control + tipka NVDA + puščica levo/desno, dokler ne pridete do nastavitve »Glas« ali »Jezik«, nato s puščico gor/dol spremenite vrednost
2. Ali pa uporabite Control + tipka NVDA + V, da odprete pogovorno okno za izbiro glasu

Če je vklopljena možnost NVDA »Samodejna menjava jezika, (ko je to možno)«, Laprdus med hrvaščino, srbščino, bosanščino, slovenščino, poljščino, španščino in tremi angleščinami preklaplja sam glede na jezik besedila, glasu pa ne spremeni; če glas tega jezika ne govori, to besedilo izgovori Zvonko.

#### Linux (Speech Dispatcher)

Speech Dispatcher vsak glas navede za vsak jezik, ki ga govori, z imenom, ki ga ima v njem (Stojan je pod hrvaščino naveden kot Krešimir), glas pa lahko izberete s katerim koli od njegovih imen. Jezik zahteve (`-l`) določa jezik, glas (`-y`) pa ostane tisti, ki ste ga izbrali; brez izbranega glasu govori Zvonko, v vsakem jeziku. Angleščina so trije jeziki, `en-US`, `en-GB` in `en-AU`; sam `-l en` je angleščina, nastavljena kot `english` pod `voice` v `settings.json`, sicer izgovarjava regije sistema, če so to ZDA, Združeno kraljestvo ali Avstralija, sicer ameriška. Simbolični glasovi so za vse jezike enaki: MALE1 je Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; v slovenščini, poljščini, španščini in angleščini, ki jih posneti glasovi ne govorijo, namesto njih govori Zvonko.

```bash
# Seznam razpoložljivih glasov
spd-say -o laprdus -L

# Uporaba določenega glasu (govori svoj izvorni jezik)
spd-say -o laprdus -y Josip "Tekst na hrvatskom"
spd-say -o laprdus -y Đedo "Tekst na srpskom"

# Glas v drugem jeziku, ki ga govori
spd-say -o laprdus -l sr -y Zvonko "Zvonko govori srpski"
spd-say -o laprdus -l hr -y Đedo "Đedo govori hrvatski"
spd-say -o laprdus -l bs "Zvonko govori bosanski"
spd-say -o laprdus -l sl "Zvonko govori slovensko"
spd-say -o laprdus -l pl "Zvonko mówi po polsku"
spd-say -o laprdus -l en-GB -y John "John speaks British English"
```

Za trajno spremembo v bralniku zaslona Orca:

1. Odprite nastavitve bralnika Orca (Insert+preslednica)
2. Na zavihku »Voice« v spustnem seznamu izberite želeni glas; jezik, v katerem govori, določa jezik, ki ga zahteva Orca

#### Android

Laprdus sistemu ponuja vsak glas pod vsakim jezikom, ki ga govori (89 sistemskih glasov: Josip in glasovi, izpeljani iz njega, niso ponujeni pod slovenščino, poljščino, španščino in angleščino, pojoči pa ne pod španščino in angleščino). Jezik, ki ga zahteva TalkBack ali druga aplikacija, določa jezik, glas pa ostane tisti, ki je izbran v aplikaciji (če tega jezika ne govori, govori Zvonko); privzeti je Zvonko.

1. Odprite aplikacijo Laprdus
2. Tapnite »Nastavitve Laprdusa«
3. V razdelku »Glas« tapnite spustni seznam **»Glas«**
4. Na seznamu izberite želeni glas (kaže glasove jezika, v katerem se govori, z imeni, ki jih imajo v njem; izbira jezika, ki ga glas ne govori, spremeni glas v Zvonka)
5. V meniju **»Jezik«** izberite jezik za govor v sami aplikaciji; če je vklopljena možnost »Vsili izbrani jezik«, se v tem jeziku govori tudi, kadar aplikacije zahtevajo drugega

Za spremembo privzetega glasu v sistemu:

1. Odprite Nastavitve > Funkcije za ljudi s posebnimi potrebami > Pretvorba besedila v govor
2. Tapnite ikono zobnika ob »Laprdus TTS«
3. Izberite želeni glas

#### Apple (iPhone, iPad in Mac)

V funkciji Branje in govorjenje (iOS: Nastavitve > Dostopnost > Branje in govorjenje > Glasovi; macOS: Nastavitve sistema > Dostopnost > Branje in govorjenje > Sistemski glas > Upravljanje glasov) in v nastavitvah glasu funkcije VoiceOver je vsak glas Laprdusa naveden pod vsakim jezikom, ki ga govori, z imenom, ki ga ima v njem; element, ki ga izberete, določi glas in jezik. V aplikaciji Laprdus meni »Jezik« izbere jezik za govor v sami aplikaciji, meni »Glas« pa glas med glasovi tega jezika. Privzeti glas je Zvonko.

---

## 7. Odpravljanje težav

### 7.1 Pogoste težave

#### Ni zvoka

1. Preverite, ali je Laprdus izbran kot aktivna sinteza
2. Prepričajte se, da glasnost ni nastavljena na 0
3. Preverite glasnost sistema v računalniku
4. Znova zaženite program, ki ga uporabljate

#### Govor je prehiter ali prepočasen

Nastavite hitrost govora:

- V NVDA: tipka NVDA + N > Izbire > Nastavitve > Govor > Hitrost
- V Androidu: Odprite aplikacijo Laprdus in v nastavitvah Laprdusa nastavite drsnik hitrosti
- V programu za ukazno vrstico: uporabite možnost `-r`

#### NVDA ne najde Laprdusa

1. Preverite, ali je dodatek pravilno nameščen (meni NVDA > Orodja > Add-on store)
2. Znova zaženite NVDA
3. Prepričajte se, da dodatek ni onemogočen

#### Speech Dispatcher ne deluje v sistemu Linux

1. Preverite, ali je modul Laprdus nameščen:

        spd-say -O

2. Preverite konfiguracijo:

        grep laprdus /etc/speech-dispatcher/speechd.conf

3. Znova zaženite Speech Dispatcher:

        systemctl --user restart speech-dispatcher

### 7.2 Diagnostični dnevniki

#### Dodatek za NVDA

Če želite vklopiti diagnostične dnevnike za dodatek za NVDA:

1. Ustvarite prazno datoteko `laprdus_debug` v začasni mapi
    - Windows: `%TEMP%\laprdus_debug`
2. Znova zaženite NVDA
3. Dnevniki se shranjujejo v `%TEMP%\laprdus_debug.log`

Dnevnik vsebuje začetek vsakega besedila, ki ga NVDA izgovori, in vsak znak, ki ga črkuje, zato so v njem lahko osebni podatki: sporočila, imena, naslovi. Preberite ga, preden ga komu pošljete, odstranite, kar je zasebno, in ga pošljite po e-pošti, namesto da ga priložite javni prijavi. Ko končate, izbrišite datoteki `laprdus_debug` in `laprdus_debug.log` ter znova zaženite NVDA.

#### Linux

Za podrobnejši izpis uporabite možnost `-w`:

```bash
laprdus -w "Test"
```

### 7.3 Stik in podpora

Za pomoč in podporo:

- **E-pošta:** hrvojekatic@gmail.com
- **Spletno mesto:** https://hrvojekatic.com/laprdus
- **Izvorna koda:** https://github.com/hkatic/laprdus

Pri prijavi težave navedite:

- Različico Laprdusa
- Operacijski sistem
- Uporabljeni bralnik zaslona (če je smiselno)
- Opis težave
- Korake za ponovitev težave

V javno prijavo ne vključujte osebnih podatkov, ne svojih ne tujih.

---

Zadnja sprememba: november 2026.

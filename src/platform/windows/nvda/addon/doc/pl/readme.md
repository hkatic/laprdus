# Laprdus - Podręcznik użytkownika

Wersja 2.0

---

## Spis treści

1. [Wprowadzenie](#1-wprowadzenie)
    - [1.1 Czym jest Laprdus?](#11-czym-jest-laprdus)
    - [1.2 Dla kogo jest Laprdus?](#12-dla-kogo-jest-laprdus)
    - [1.3 Obsługiwane platformy](#13-obsługiwane-platformy)
    - [1.4 Funkcje](#14-funkcje)
2. [Instalacja](#2-instalacja)
    - [2.1 Windows SAPI5](#21-windows-sapi5)
    - [2.2 Dodatek do NVDA](#22-dodatek-do-nvda)
    - [2.3 Linux](#23-linux)
    - [2.4 Android](#24-android)
3. [Użytkowanie](#3-użytkowanie)
    - [3.1 Podstawy użytkowania](#31-podstawy-użytkowania)
    - [3.2 Wiersz poleceń (Linux i Windows)](#32-wiersz-poleceń-linux-i-windows)
    - [3.3 Ustawienia NVDA](#33-ustawienia-nvda)
    - [3.4 Aplikacja na Androida](#34-aplikacja-na-androida)
4. [Ustawienia](#4-ustawienia)
    - [4.1 Szybkość mowy](#41-szybkość-mowy)
    - [4.2 Wysokość głosu](#42-wysokość-głosu)
    - [4.3 Głośność](#43-głośność)
    - [4.4 Pauzy](#44-pauzy)
    - [4.5 Sposób czytania liczb](#45-sposób-czytania-liczb)
    - [4.6 Intonacja](#46-intonacja)
    - [4.7 Literowanie](#47-literowanie)
    - [4.8 Konfigurator Laprdus (Windows)](#48-konfigurator-laprdus-windows)
    - [4.9 Jakość głosu](#49-jakość-głosu)
    - [4.10 Znaczniki głosowe](#410-znaczniki-głosowe)
    - [4.11 SSML](#411-ssml)
5. [Słowniki](#5-słowniki)
    - [5.1 Rodzaje słowników](#51-rodzaje-słowników)
    - [5.2 Lokalizacja plików słowników](#52-lokalizacja-plików-słowników)
    - [5.3 Słownik główny (user.json)](#53-słownik-główny-userjson)
    - [5.4 Słownik literowania (spelling.json)](#54-słownik-literowania-spellingjson)
    - [5.5 Słownik emoji (emoji.json)](#55-słownik-emoji-emojijson)
    - [5.6 Edycja słowników w systemie Windows](#56-edycja-słowników-w-systemie-windows-konfigurator-laprdus)
    - [5.7 Edycja słowników na Androidzie](#57-edycja-słowników-na-androidzie)
    - [5.8 Ręczna edycja plików JSON](#58-ręczna-edycja-plików-json-zaawansowane)
    - [5.9 Praktyczne przykłady](#59-praktyczne-przykłady)
    - [5.10 Rozwiązywanie problemów ze słownikami](#510-rozwiązywanie-problemów-ze-słownikami)
    - [5.11 Słownik akcentów (accents.json)](#511-słownik-akcentów-accentsjson)
6. [Głosy](#6-głosy)
    - [6.1 Dostępne głosy](#61-dostępne-głosy)
    - [6.2 Głosy podstawowe i pochodne](#62-głosy-podstawowe-i-pochodne)
    - [6.3 Wybór głosu](#63-wybór-głosu)
7. [Rozwiązywanie problemów](#7-rozwiązywanie-problemów)
    - [7.1 Częste problemy](#71-częste-problemy)
    - [7.2 Dzienniki diagnostyczne](#72-dzienniki-diagnostyczne)
    - [7.3 Kontakt i pomoc](#73-kontakt-i-pomoc)

---

## 1. Wprowadzenie

### 1.1 Czym jest Laprdus?

Laprdus to syntezator mowy (TTS - Text-to-Speech, zamiana tekstu na mowę) dla języka chorwackiego, serbskiego, bośniackiego, słoweńskiego, polskiego, hiszpańskiego (w odmianie latynoamerykańskiej) i angielskiego. Jego pierwotne głosy korzystają z syntezy konkatenacyjnej: tworzą mowę, łącząc wcześniej nagrane jednostki fonemowe, a głosy formantowe obliczają mowę w całości według reguł, bez żadnych nagrań. Głosy formantowe mówią we wszystkich siedmiu językach, każdy pod własną nazwą w każdym z nich, a głosy pierwotne po chorwacku, serbsku i bośniacku. Po angielsku mówią w trzech wzorcowych odmianach wymowy, z których każda ma własne reguły wymowy, głoski i intonację: amerykańskiej (General American), brytyjskiej (Standard Southern British) i australijskiej (General Australian). Choć Laprdus nie dorównuje jakością nowoczesnym neuronowym systemom TTS, oferuje wysoką wydajność i minimalne zużycie pamięci.

Laprdus powstał po to, aby użytkownicy czytników ekranu mieli bezpłatny, prosty i szybki dostęp do komputerów i urządzeń mobilnych w swoim języku ojczystym.

Laprdus zaczął się jako mój osobisty projekt hobbystyczny i ma też charakter eksperymentalny, dzięki czemu mogę sprawdzić, jak daleko uda mi się go rozwinąć.

### 1.2 Dla kogo jest Laprdus?

Laprdus nie jest dla każdego. To dobry wybór, jeśli lubisz nostalgiczne brzmienie retro syntezatorów mowy z lat 80. i 90. XX wieku.

Może ci nie odpowiadać, jeśli oczekujesz wysokiej jakości głosu, jaką dają nowoczesne syntezatory korzystające ze sztucznej inteligencji i sieci neuronowych. Laprdus może jednak okazać się idealny, jeśli wydajność i minimalne zużycie zasobów są dla ciebie ważniejsze niż jakość głosu.

Krótko mówiąc: nowoczesne syntezatory oferują jakość kosztem zasobów; Laprdus oferuje wydajność kosztem jakości.

### 1.3 Obsługiwane platformy

Laprdus jest dostępny na następujących platformach:

- **Windows 7 (z dodatkiem Service Pack 1), 8, 8.1, 10 i 11** - przez standard Microsoft SAPI5, dzięki czemu możesz używać Laprdusa w każdym programie obsługującym mowę systemu Windows, w tym w czytnikach ekranu, takich jak Narrator, NVDA i JAWS
- **Bezpośrednia integracja z czytnikiem ekranu NVDA** - Laprdus jest dostępny również jako osobny dodatek do NVDA, bezpłatnego czytnika ekranu dla systemu Windows; ostatnią wersją NVDA dla systemów Windows 7 i 8 jest 2023.3, a dla Windows 8.1 wersja 2025.3, i dodatek działa z obiema
- **Linux** - przez Speech Dispatcher dla czytnika ekranu Orca, jako dodatek do czytnika ekranu Linda oraz jako program wiersza poleceń
- **Android** - jako wbudowany syntezator mowy dla urządzeń z Androidem

### 1.4 Funkcje

Laprdus oferuje następujące funkcje:

- Mowa w języku chorwackim, serbskim, bośniackim, słoweńskim, polskim, hiszpańskim latynoamerykańskim i angielskim (obsługiwane są alfabet łaciński i cyrylica; angielski w wymowie amerykańskiej, brytyjskiej i australijskiej)
- Siedemnaście głosów (jeden podstawowy, trzy pochodne, trzy formantowe i dziesięć śpiewających): głosy formantowe mówią we wszystkich siedmiu językach (chorwackim, serbskim, bośniackim, słoweńskim, polskim, hiszpańskim i angielskim), pod własną nazwą w każdym z nich, śpiewające we wszystkich oprócz hiszpańskiego i angielskiego, a głosy podstawowe i pochodne po chorwacku, serbsku i bośniacku; język wybierasz niezależnie od głosu
- Regulacja szybkości mowy
- Regulacja wysokości głosu
- Regulacja głośności
- Jakość głosu (rozmiar głowy, oddech, chropowatość, jasność) oraz tony niskie, średnie i wysokie
- Suwaki w procentach: 50% to wartość normalna, a czytnik ekranu wypowiada ten sam procent, który widzisz
- Naturalna intonacja zgodna z interpunkcją
- Czytanie liczb w całości lub cyfra po cyfrze
- Regulacja długości pauz po różnych znakach interpunkcyjnych i między słowami
- Znaczniki głosowe w tekście, które zmieniają szybkość, wysokość lub głos, oraz obsługa SSML
- Słowniki użytkownika do dostosowania wymowy słów, wyrażeń, symboli i emoji

---

## 2. Instalacja

### 2.1 Windows SAPI5

Aby zainstalować Laprdusa w systemie Windows, wykonaj następujące kroki:

#### Krok 1: Pobieranie

1. Wejdź na oficjalną stronę Laprdusa: https://hrvojekatic.com/laprdus
2. Znajdź sekcję pobierania i kliknij łącze do wersji Windows SAPI5
3. Pobierz instalator (plik o nazwie `Laprdus_SAPI5_Setup.exe`)
4. Plik zostanie zapisany w folderze Pobrane

#### Krok 2: Uruchomienie instalatora

1. Otwórz Eksplorator plików (Windows+E)
2. Strzałką w dół znajdź folder Pobrane i naciśnij Enter, aby go otworzyć
3. Znajdź pobrany instalator Laprdusa (plik o nazwie `Laprdus_SAPI5_Setup.exe`)
4. **Zalecane:** Na pliku naciśnij klawisz aplikacji lub Shift+F10, a następnie wybierz „Uruchom jako administrator”
    - Możesz też po prostu nacisnąć Enter, aby uruchomić go w zwykły sposób
5. Jeśli pojawi się okno Kontroli konta użytkownika (UAC), wybierz „Tak”

#### Krok 3: Przebieg instalacji

1. Strzałką w dół wybierz język instalacji i naciśnij Enter
2. Wybierz miejsce instalacji (domyślnie: `C:\Program Files\Laprdus`), następnie klawiszem Tab przejdź do przycisku „Dalej” i naciśnij Enter
3. Jeśli chcesz mieć na pulpicie ikonę Konfiguratora Laprdus, zaznacz spacją pole „Utwórz skrót na pulpicie”. Następnie klawiszem Tab znajdź przycisk „Dalej” i naciśnij Enter.
4. Klawiszem Tab znajdź przycisk „Instaluj”, naciśnij Enter i poczekaj na zakończenie instalacji
5. Po zakończeniu instalacji naciśnij Enter na przycisku „Zakończ”, aby zamknąć instalator

#### Krok 4: Sprawdzenie instalacji

1. Otwórz Panel sterowania:
    - Naciśnij klawisz Windows
    - Wpisz „Panel sterowania” i naciśnij Enter
2. Wybierz „Ułatwienia dostępu” > „Rozpoznawanie mowy”
3. Klawiszem Tab znajdź „Zamiana tekstu na mowę” i naciśnij Enter
4. Na liście rozwijanej „Wybór głosu” powinny być widoczne głosy Laprdus, po jednym dla każdego głosu w każdym języku, w którym mówi, na przykład:
    - Laprdus Zvonko - Croatian
    - Laprdus Krešimir - Croatian
    - Laprdus Milorad - Serbian
    - Laprdus Boštjan - Slovenian
    - Laprdus Janusz - Polish
    - Laprdus Mateo - Spanish
    - Laprdus Michael - English (United Kingdom)

    Jest ich 89: Zvonko, Stojan i Mirsad po chorwacku, serbsku, bośniacku, słoweńsku, polsku, hiszpańsku i w każdej z trzech odmian angielskiego, dziesięć głosów śpiewających we wszystkich językach oprócz hiszpańskiego i angielskiego, a Josip, Detence, Baba i Đedo po chorwacku, serbsku i bośniacku. Zvonko, Stojan i Mirsad mają w każdym języku własną nazwę, więc Krešimir to Stojan mówiący po chorwacku, Boštjan to Zvonko mówiący po słoweńsku, Janusz to Zvonko mówiący po polsku, a Michael, John i Chris to Zvonko, Stojan i Mirsad mówiący po angielsku (zobacz [6.1](#61-dostępne-głosy)). Wybrany głos SAPI5 określa zarówno głos, jak i język. Podczas instalacji, aktualizacji i naprawy instalator usuwa głosy zarejestrowane przez wcześniejsze wersje (po jednym dla każdego języka, a jeszcze wcześniej po jednym dla każdego głosu Laprdus); jeśli jeden z nich był domyślnym głosem systemu Windows, zostaje nim Zvonko w tym samym języku.

### 2.2 Dodatek do NVDA

Aby używać Laprdusa z czytnikiem ekranu NVDA:

#### Krok 1: Pobieranie

1. Wejdź na oficjalną stronę Laprdusa: https://hrvojekatic.com/laprdus
2. Znajdź sekcję pobierania i kliknij łącze do dodatku do NVDA
3. Pobierz dodatek do NVDA (plik z rozszerzeniem `.nvda-addon`)
4. Plik zostanie zapisany w folderze Pobrane

#### Krok 2: Instalacja dodatku

1. Otwórz Eksplorator plików (Windows+E)
2. Znajdź folder Pobrane
3. Znajdź pobrany plik dodatku Laprdus do NVDA (plik z rozszerzeniem `.nvda-addon`)
4. Naciśnij Enter na pliku
    - **Możesz też:** nacisnąć klawisz aplikacji (lub Shift+F10), aby otworzyć menu kontekstowe, a następnie wybrać „Otwórz”
5. NVDA wyświetli okno z pytaniem „Czy na pewno chcesz zainstalować ten dodatek?”
6. Klawiszem Tab znajdź przycisk „Tak” i naciśnij Enter albo po prostu naciśnij T (Tak)
7. Poczekaj na zakończenie instalacji

#### Krok 3: Ponowne uruchomienie NVDA

1. NVDA poprosi o ponowne uruchomienie
2. Wybierz „Tak”, aby od razu uruchomić NVDA ponownie
3. Poczekaj, aż NVDA uruchomi się ponownie

#### Krok 4: Wybór Laprdusa jako syntezatora

**Metoda 1: Z menu NVDA**

1. Otwórz menu NVDA: naciśnij NVDA+N (Uwaga: klawiszem NVDA w twoim systemie może być Insert lub Caps Lock, zależnie od konfiguracji. Jeśli klawiszem NVDA jest Insert, możesz nacisnąć Insert+N.)
2. Strzałką w dół znajdź podmenu „Ustawienia” i naciśnij Enter
3. Strzałką w dół znajdź „Ustawienia...” i naciśnij Enter
4. W oknie Ustawienia NVDA strzałką w dół znajdź kategorię „Mowa”
5. Klawiszem Tab znajdź przycisk „Zmień...” tuż obok opcji „Syntezator”
6. Naciśnij Enter na przycisku „Zmień...”
7. Na liście syntezatorów strzałką w dół znajdź „Laprdus” i naciśnij Enter
8. Naciśnij Escape, aby zamknąć ustawienia

**Metoda 2: Szybki skrót (zalecane)**

1. Naciśnij Ctrl+NVDA+S (Uwaga: klawiszem NVDA w twoim systemie może być Insert lub Caps Lock, zależnie od konfiguracji. Jeśli klawiszem NVDA jest Insert, możesz nacisnąć Ctrl+Insert+S.)
2. Otworzy się okno wyboru syntezatora
3. Strzałką w dół znajdź „Laprdus” i naciśnij Enter

### 2.3 Linux

#### Debian i Ubuntu

Otwórz terminal i uruchom następujące polecenie (zastąp nazwę pliku nazwą pobranego pliku .deb):

```bash
sudo dpkg -i laprdus_amd64.deb
```

#### Fedora

Uruchom następujące polecenie (zastąp nazwę pliku nazwą pobranego pliku .rpm):

```bash
sudo rpm -i laprdus.x86_64.rpm
```

#### Arch Linux

1. Pobierz plik PKGBUILD ze strony internetowej
2. W terminalu przejdź do folderu, w którym znajduje się plik PKGBUILD
3. Uruchom:

```bash
makepkg -si
```

#### Instalacja ręczna (z archiwum tar)

1. Rozpakuj archiwum (zastąp nazwę pliku nazwą pobranego archiwum):

        tar xf laprdus-linux-x86_64.tar.xz
        cd laprdus-linux-x86_64

2. Uruchom skrypt instalacyjny:

        sudo ./install.sh

#### Konfiguracja czytnika ekranu Orca

Po instalacji Laprdus jest automatycznie skonfigurowany dla Speech Dispatchera. Aby używać go z czytnikiem ekranu Orca:

1. Na wszelki wypadek zalecamy ponowne uruchomienie Speech Dispatchera:

        systemctl --user restart speech-dispatcher

2. Otwórz ustawienia Orki:
    - Naciśnij Insert+Spacja, aby otworzyć ustawienia (lub Caps Lock+Spacja, jeśli modyfikatorem Orki jest Caps Lock albo układ Laptop)
    - Albo w środowisku Gnome lub Mate: naciśnij Alt+F2, wpisz orca -s i naciśnij Enter

3. Klawiszem Tab lub Shift+Tab przejdź do kart ustawień, strzałką w prawo znajdź kartę „Voice” (Głos), a następnie, naciskając kilkakrotnie Tab, wybierz:
    - Speech system: naciśnij spację, aby rozwinąć listę, strzałką w dół wybierz Speech Dispatcher, jeśli nie jest już ustawiony, i naciśnij Enter
    - Speech synthesizer: naciśnij spację, aby rozwinąć listę, strzałką w dół wybierz Laprdus i naciśnij Enter
    - Voice: naciśnij spację, aby rozwinąć listę, strzałką w dół wybierz żądany głos (Zvonko, Josip, Đedo itd.; każdy głos jest na liście dla języków, w których mówi, pod nazwą, jaką ma w każdym z nich, więc Stojan figuruje pod chorwackim jako Krešimir, a język, którego żąda Orca, określa, w jakim języku głos mówi) i naciśnij Enter

4. Klawiszem Tab znajdź „Apply” (Zastosuj) i zamknij ustawienia

#### Dodatek do czytnika ekranu Linda

Linda to czytnik ekranu dla Linuksa, który powstał z NVDA, i Laprdus ma dla niego osobny dodatek. Dodatek nie potrzebuje żadnego innego pakietu Laprdusa i nie korzysta ze Speech Dispatchera. Dodatek do NVDA dla systemu Windows nie działa w Lindzie, a dodatek do Lindy nie działa w NVDA.

1. Pobierz dodatek do Lindy (plik, którego nazwa zaczyna się od `linda-laprdus`, a kończy na `.nvda-addon`)
2. Otwórz menu Lindy: naciśnij Linda+N (klawiszem Linda jest Insert lub Caps Lock, jeśli tak go ustawiono)
3. Wybierz Narzędzia, a następnie „Add-on store...”
4. Klawiszem Tab znajdź przycisk „Zainstaluj z pliku” i naciśnij Enter
5. Wybierz pobrany plik i potwierdź, że chcesz zainstalować dodatek
6. Zamknij Add-on store i potwierdź, gdy Linda poprosi o ponowne uruchomienie
7. Naciśnij Ctrl+Linda+S, strzałką w dół znajdź na liście „Laprdus” i naciśnij Enter

Jeśli po aktualizacji dodatku Linda mówi innym syntezatorem, uruchom ją ponownie jeszcze raz: Laprdus wtedy wraca, z twoimi ustawieniami.

Ustawienia głosu w Lindzie opisano w [3.3](#33-ustawienia-nvda).

### 2.4 Android

#### Krok 1: Pobieranie pliku APK

1. Na urządzeniu z Androidem otwórz przeglądarkę internetową
2. Wejdź na: https://hrvojekatic.com/laprdus
3. Pobierz plik APK (plik z rozszerzeniem `.apk`)

#### Krok 2: Zezwolenie na instalację z nieznanych źródeł

Jest to potrzebne tylko wtedy, gdy instalujesz aplikację spoza Sklepu Google Play.

**Android 8.0 i nowsze:**

1. Otwórz Ustawienia na urządzeniu
2. Przejdź do: Aplikacje > Aplikacje ze specjalnym dostępem > Instalowanie nieznanych aplikacji
    - Albo: Ustawienia > Zabezpieczenia > Instalowanie nieznanych aplikacji
3. Znajdź używaną przeglądarkę (na przykład Chrome)
4. Włącz opcję „Zezwalaj z tego źródła”

**Starsze wersje Androida:**

1. Otwórz Ustawienia
2. Przejdź do: Zabezpieczenia
3. Włącz opcję „Nieznane źródła”

#### Krok 3: Instalacja aplikacji

1. Otwórz menedżer plików na urządzeniu
2. Znajdź pobrany plik APK (zwykle w folderze „Download” lub „Pobrane”)
3. Dotknij pliku APK
4. Gdy pojawi się prośba, dotknij „Zainstaluj”
5. Poczekaj na zakończenie instalacji
6. Dotknij „Otwórz”, aby uruchomić aplikację, lub „Gotowe”, aby zamknąć instalator

#### Krok 4: Ustawienie Laprdusa jako domyślnego mechanizmu TTS

1. Otwórz Ustawienia na urządzeniu
2. Przejdź do: Ułatwienia dostępu > Zamiana tekstu na mowę
    - Na niektórych urządzeniach: Ustawienia > System > Języki i metody wprowadzania > Zamiana tekstu na mowę
    - Na urządzeniach Samsung: Ustawienia > Zarządzanie ogólne > Język i wprowadzanie > Zamiana tekstu na mowę
3. Dotknij „Preferowany mechanizm” lub ikony koła zębatego
4. Wybierz z listy „Laprdus TTS”
5. Wróć do poprzedniego ekranu i dotknij „Odtwórz”, aby posłuchać przykładu

#### Uwaga dla użytkowników TalkBack

Jeśli używasz TalkBack, wszystkie ekrany aplikacji Laprdus są w pełni dostępne:

- Do nawigacji używaj standardowych gestów TalkBack
- Dotknij dwukrotnie, aby aktywować przyciski i opcje
- Przesuń dwoma palcami, aby przewijać listy

---

## 3. Użytkowanie

### 3.1 Podstawy użytkowania

Po instalacji Laprdus jest automatycznie dostępny dla każdego programu w systemie, który korzysta z syntezy mowy. Należą do nich:

- Czytniki ekranu (NVDA, Orca, Narrator)
- Przeglądarki internetowe, które potrafią czytać strony na głos
- Programy do czytania dokumentów
- Każdy program korzystający z Windows SAPI5 lub syntezy mowy Androida

### 3.2 Wiersz poleceń (Linux i Windows)

Laprdus zawiera program wiersza poleceń, którym możesz zamieniać tekst na mowę bezpośrednio w terminalu.

#### Podstawowe przykłady

```bash
# Wypowiedz tekst
laprdus "Dobar dan!"

# Użyj innego głosu (bez -L głos mówi w swoim języku rodzimym; Đedo mówi po serbsku)
laprdus -v djedo "Zdravo svete!"

# Dowolny głos w dowolnym języku: Zvonko mówi po serbsku, Đedo po chorwacku
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# Angielski w jednej z trzech odmian wymowy: en-US (amerykańska), en-GB (brytyjska), en-AU (australijska)
laprdus -L en-GB "Good morning, everyone!"

# Zmień szybkość mowy
laprdus -r 1.5 "Brži govor"

# Zapisz do pliku WAV
laprdus -o govor.wav "Tekst za snimanje"

# Czytaj z pliku
laprdus -i dokument.txt

# Czytaj ze standardowego wejścia
echo "Tekst" | laprdus
```

#### Opcje wiersza poleceń

| Opcja | Opis |
|--------|------|
| `-v, --voice` | Wybór głosu (zvonko (domyślny), stojan, mirsad, josip, detence, baba, djedo lub głos śpiewający: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Język: `hr`, `sr`, `bs`, `sl`, `pl`, `es`, `en-US`, `en-GB` lub `en-AU`, jeden z tych, w których głos mówi (`laprdus -l` je wymienia; Josip i głosy od niego pochodzące nie mówią po słoweńsku, po polsku, po hiszpańsku ani po angielsku, a głosy śpiewające ani po hiszpańsku, ani po angielsku); samo `en` to angielski ustawiony jako `english` w sekcji `voice` pliku `settings.json`, w przeciwnym razie angielski regionu systemu (`LC_ALL`, `LC_MESSAGES` lub `LANG`), jeśli są to Stany Zjednoczone, Wielka Brytania lub Australia, a jeśli nie, amerykański; angielski innego regionu to najbliższa z trzech odmian wymowy (`en-NZ` australijska, `en-IE` brytyjska, `en-CA` amerykańska); bez tej opcji głos mówi w swoim języku rodzimym |
| `-r, --speech-rate` | Szybkość mowy (0.5-2.0, domyślnie: 1.0; głosy formantowe 0.25-4.0) |
| `-p, --speech-pitch` | Wysokość głosu (0.5-2.0, domyślnie: 1.0; głosy formantowe 0.25-4.0) |
| `-I, --inflection` | Poziom intonacji, 0-100 (domyślnie: 50; 0 to mowa monotonna) |
| `-a, --acceleration` | Przyspieszenie, mnożnik szybkości mowy 0.5-3.0 (domyślnie: 1.0) |
| `--head-size PERCENT` | Jakość głosu: długość traktu głosowego, 0-100 (domyślnie: 50 = głos bez zmian) |
| `--breathiness PERCENT` | Oddech, 0-100: 0 napięty głos, 100 szept (domyślnie: 50; głosy formantowe) |
| `--roughness PERCENT` | Chropowatość, 0-100: 0 idealnie równy głos, powyżej 50 chrypka (domyślnie: 50; głosy formantowe) |
| `--brightness PERCENT` | Barwa, 0-100 (domyślnie: 50; 0 matowa, z łagodniejszymi s i š, 100 ostra) |
| `--bass PERCENT` | Tony niskie, 0-100: poniżej 200 Hz, -12 dB przy 0, +12 dB przy 100 (domyślnie: 50 = dźwięk bez zmian) |
| `--mid PERCENT` | Tony średnie, 0-100: około 1 kHz (od 500 Hz do 2 kHz), -12 dB przy 0, +12 dB przy 100 (domyślnie: 50 = dźwięk bez zmian) |
| `--treble PERCENT` | Tony wysokie, 0-100: powyżej 4 kHz, -12 dB przy 0, +12 dB przy 100 (domyślnie: 50 = dźwięk bez zmian) |
| `-V, --speech-volume` | Głośność (0.0-1.0, domyślnie: 1.0) |
| `-B, --volume-boost PERCENT` | Wzmocnienie głośności, 0-100: 0 ciszej, 75 najgłośniej bez zniekształceń, 100 najgłośniej, ze zniekształceniem (domyślnie: 50 = głośność bez zmian) |
| `-d, --numbers-digits` | Czytaj liczby cyfra po cyfrze |
| `-s, --spell` | Literuj tekst znak po znaku |
| `--voice-tags` | Wykonuj znaczniki głosowe w tekście (zobacz [4.10](#410-znaczniki-głosowe)); bez tej opcji są czytane jak tekst |
| `--plain` | Czytaj dokument SSML tak, jak jest zapisany (zobacz [4.11](#411-ssml)) |
| `-S, --spelling-speed` | Szybkość literowania, 0-100; niższe wartości wydłużają pauzy (domyślnie: 50) |
| `-m, --spelling-mode` | Literowanie: `sounds` (głoski: b, c, d; domyślnie) lub `names` (nazwy liter: be, ce, de) |
| `-c, --comma-pauses` | Długość pauzy po przecinku w ms (domyślnie: 100) |
| `-e, --period-pauses` | Długość pauzy po zdaniu (kropce, wykrzykniku, pytajniku) w ms (domyślnie: 100) |
| `-x, --exclamationmark-pauses` | Przyjmowane, ale niczego nie zmienia: wykrzyknik ma pauzę z `-e` |
| `-q, --questionmark-pauses` | Przyjmowane, ale niczego nie zmienia: pytajnik ma pauzę z `-e` |
| `-n, --newline-pauses` | Długość pauzy przy nowym wierszu w ms (domyślnie: 100) |
| `--word-pauses MS` | Długość pauzy między słowami w ms (domyślnie: 0 = bez pauzy) |
| `-D, --data-dir` | Folder z danymi głosów |
| `-o, --output-file` | Zapisz mowę do pliku WAV |
| `-i, --input-file` | Wczytaj tekst z pliku |
| `-l, --list-voices` | Wyświetl dostępne głosy wraz z ich językiem rodzimym |
| `-w, --verbose` | Szczegółowe komunikaty (do diagnostyki) |
| `-h, --help` | Pokaż pomoc |

### 3.3 Ustawienia NVDA

Gdy używasz Laprdusa z czytnikiem ekranu NVDA, ustawienia głosu możesz zmienić w następujący sposób:

1. Otwórz menu NVDA (NVDA+N)
2. Wybierz podmenu Ustawienia, a następnie Ustawienia... > kategoria Mowa
3. W tym oknie znajdziesz:
    - Język (chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub angielski: Stany Zjednoczone, Wielka Brytania lub Australia)
    - Głos (głosy wybranego języka, pod nazwami, jakie w nim mają: 17 w chorwackim, serbskim i bośniackim, 13 w słoweńskim i w polskim, 3 w hiszpańskim i po 3 w każdej odmianie angielskiego (Michael, John i Chris), jak w [6.1](#61-dostępne-głosy); domyślny jest Zvonko)
    - Prędkość
    - Wysokość
    - Modulacja (poziom melodii zdania, zobacz [4.6](#46-intonacja))
    - Głośność
    - Podkręć szybkość (każda pozycja suwaka prędkości staje się trzy razy szybsza)
    - Wzmocnienie głośności (głośniejsza mowa, zobacz [4.3](#43-głośność))
    - Rozmiar głowy, Oddech, Chropowatość, Jasność, Tony niskie, Tony średnie i Tony wysokie (zobacz [4.9](#49-jakość-głosu))
    - Literuj litery ich dźwiękami, Czytaj liczby cyfra po cyfrze, pauzy po zdaniu, po przecinku, po wierszu i między słowami oraz szybkość literowania (zobacz [4.4](#44-pauzy), [4.5](#45-sposób-czytania-liczb) i [4.7](#47-literowanie))
    - Znaczniki głosowe z grawisem (zobacz [4.10](#410-znaczniki-głosowe))

**Ustawienia przejmowane jednorazowo z Konfiguratora Laprdus.** Wzmocnienie głośności, literowanie liter ich dźwiękami, czytanie liczb cyfra po cyfrze, trzy pauzy i szybkość literowania są własnymi ustawieniami NVDA, które NVDA zapisuje tak jak inne ustawienia głosu (także w profilach konfiguracji). Ma je również Konfigurator Laprdus, a do tej wersji dodatek używał jego wartości. Aby nic, co tam ustawiono, nie przepadło, dodatek przejmuje każde z tych ustawień z Konfiguratora (`settings.json`) jeden raz: wtedy, gdy NVDA po raz pierwszy nie ma jego zapisanej wartości, na przykład po zainstalowaniu tej wersji. Potem zmieniaj je w ustawieniach głosu NVDA: wartości tych ustawień w Konfiguratorze dotyczą tylko programów korzystających z SAPI5. Jeśli przywrócisz konfigurację NVDA do ustawień fabrycznych, dodatek przejmie je z Konfiguratora jeszcze raz. Jakość głosu oraz tony niskie, średnie i wysokie zawsze były własnymi ustawieniami NVDA i nie są przejmowane z Konfiguratora. Czytanie emoji, przełączniki wymuszające szybkość, wysokość i głośność Laprdusa oraz słowniki użytkownika nadal ustawia się w Konfiguratorze, tak samo dla NVDA i dla SAPI5. Pauza między słowami i znaczniki głosowe nie są przejmowane: w NVDA pauza wynosi 0, a znaczniki są wyłączone, dopóki nie zmienisz ich tam.

**Język jest niezależny od głosu.** Język wybierasz na osobnej liście rozwijanej „Język”, która znajduje się przed głosem, jak w syntezatorze B, a lista „Głos” pokazuje głosy tego języka, pod nazwami, jakie w nim mają. Zvonko, Stojan i Mirsad mówią we wszystkich siedmiu językach i w każdym mają własną nazwę: Stojan po chorwacku nazywa się Krešimir, Zvonko po słoweńsku Boštjan, po polsku Janusz, po hiszpańsku Mateo, a po angielsku Michael. Głosy śpiewające mówią we wszystkich językach oprócz hiszpańskiego i angielskiego pod tymi samymi nazwami, a Josip, Detence, Baba i Đedo po chorwacku, serbsku i bośniacku. Gdy wybierzesz inny język, lista głosów od razu się zmienia; jeśli twój głos nie mówi w nowym języku (Josip, gdy wybierzesz słoweński, polski, hiszpański lub angielski), głosem staje się Zvonko. Język określa reguły wymowy, słownik akcentów, nazwy liter przy literowaniu i słowa oznaczające liczby (*tisuća*, *milijun* po chorwacku; *hiljada*, *milion* po serbsku i bośniacku; *tisoč*, *milijon* po słoweńsku; *tysiąc*, *milion* po polsku, gdzie liczebniki zgadzają się z rzeczownikiem w przypadku i rodzaju; *thousand*, *million* po angielsku): dzięki temu Josip może mówić po serbsku, a Stojan po chorwacku, słoweńsku lub polsku. Po nowej instalacji Laprdus mówi w języku NVDA, jeśli go obsługuje (po angielsku w wymowie regionu z formatu regionalnego systemu Windows, gdy są to Stany Zjednoczone, Wielka Brytania lub Australia, inaczej w wymowie amerykańskiej), a w przeciwnym razie po chorwacku; wybrany przez ciebie język NVDA zapamiętuje tak jak inne ustawienia. Ustawienie Język znajduje się też w pierścieniu ustawień syntezatora (Ctrl+NVDA+strzałki). NVDA nazywa słowniki głosu od nazwy głosu, więc słownik głosu Stojana po serbsku nie jest słownikiem Krešimira po chorwacku.

**Automatyczna zmiana języka.** Gdy w ustawieniach mowy NVDA włączona jest opcja „Automatycznie zmieniaj język, gdy wspierane”, Laprdus czyta tekst oznaczony jako chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub angielski w tym języku, tym samym głosem; jeśli ten głos nie mówi w tym języku (tekst słoweński, polski, hiszpański lub angielski przy głosie Josip), ten tekst czyta Zvonko. Tekst oznaczony jako angielski Stanów Zjednoczonych, Wielkiej Brytanii lub Australii czyta w tej wymowie, a angielski innego regionu w najbliższej z trzech (Nowa Zelandia: australijska; Irlandia, Indie, Republika Południowej Afryki: brytyjska; Kanada: amerykańska); angielski bez podanego regionu czyta w odmianie angielskiego wybranej na liście „Język”, a jeśli wybrano tam inny język, w wymowie regionu z formatu regionalnego systemu Windows (inaczej w amerykańskiej). Tekst w każdym innym języku czyta w języku wybranym przez ciebie. Wybrany przez ciebie głos nigdy się nie zmienia.

**Daty i liczby w języku słoweńskim.** Słoweńska tabela symboli NVDA na niższych poziomach interpunkcji zamienia kropkę między cyframi na spację, a na wyższych na słowo „pika”, i na niższych poziomach pomija łącznik oraz myślnik, natomiast tabele chorwacka, serbska i bośniacka je zachowują. Z każdą wersją NVDA, z którą działa dodatek (od 2019.3, w tym NVDA 2023.3.4 w systemach Windows 7 i 8), dodatek przekazuje Laprdusowi daty („18.11.2026”, „18/11/2026”), godziny („ob 8.30”), liczby dziesiętne („3.14”) i słowa z łącznikiem („2-krat”) tak, jak zostały zapisane, również wtedy, gdy NVDA mówi głosami SAPI5 Laprdus. W języku słoweńskim dodatek zachowuje łącznik i myślnik także dla innych syntezatorów.

**Daty i numery telefonów w języku angielskim.** Angielska tabela symboli NVDA wymawia ukośnik i znak plus na każdym poziomie interpunkcji oprócz najniższego, na którym zamienia je na spację, więc 03/04/2027 dotarłoby do Laprdusa jako trzy liczby, a numer telefonu bez plusa. Dlatego na tym poziomie dodatek zapisuje ukośniki daty z czterocyfrowym rokiem jako łączniki, a plus numeru telefonu jako słowo „plus”, aby Laprdus odczytał je jako datę i numer telefonu; części daty w tekście angielskim nie rozdziela spacjami, jak robi to w pozostałych językach. Laprdus czyta datę w kolejności angielskiego, w którym mówi: w amerykańskim najpierw miesiąc, w brytyjskim i australijskim najpierw dzień, więc 03/04/2027 to po amerykańsku 4 marca, a w dwóch pozostałych odmianach 3 kwietnia.

#### Ustawienia głosu w czytniku ekranu Linda

Dodatek do Lindy ma te same ustawienia głosu w tym samym miejscu: menu Lindy (Linda+N) > Opcje > Ustawienia > kategoria Mowa. Linda ma też pierścień ustawień syntezatora (Ctrl+Linda+strzałki). Wszystko, co wyżej napisano o języku, głosach i automatycznej zmianie języka, dotyczy również Lindy. Różnice są następujące:

- Nie ma podmenu Laprdus ani Konfiguratora Laprdus. Wszystkie ustawienia głosu są własnymi ustawieniami Lindy i zaczynają od wartości domyślnych; żadne nie jest przejmowane z innego programu
- Słowniki użytkownika edytuje się ręcznie, w folderze `~/.config/Laprdus/` (zobacz [5.2](#52-lokalizacja-plików-słowników) i [5.8](#58-ręczna-edycja-plików-json-zaawansowane)). Linda używa zmiany od następnego wypowiadanego tekstu, bez ponownego uruchamiania
- Czytanie emoji, pauza po literowanym znaku i przełączniki wymuszające szybkość, wysokość i głośność Laprdusa pochodzą z pliku `settings.json` w tym samym folderze (zobacz [5.5](#55-słownik-emoji-emojijson)). Dodatek tylko czyta ten plik i nigdy go nie zmienia
- Jeśli w słowniku jest błąd, komunikat o nim znajduje się w dzienniku Lindy
- Tekst angielski bez podanego regionu, gdy w ustawieniu Język wybrano inny język, jest czytany w wymowie regionu z języka systemu (`LC_ALL`, `LC_MESSAGES` lub `LANG`), jeśli są to Stany Zjednoczone, Wielka Brytania lub Australia, a w przeciwnym razie w amerykańskiej

### 3.4 Aplikacja na Androida

Aplikacja Laprdus na Androida ma ekran ustawień, na którym możesz:

1. Wybrać głos (lista pokazuje głosy języka mowy, pod nazwami, jakie w nim mają)
2. Wybrać język (chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub angielski: Stany Zjednoczone, Wielka Brytania lub Australia) mowy w samej aplikacji; mowa, o którą proszą inne aplikacje i TalkBack, jest w języku, którego żądają, chyba że włączona jest opcja „Wymuś język”
3. Zmienić szybkość mowy
4. Zmienić wysokość głosu
5. Zmienić głośność
6. Włączyć lub wyłączyć odczytywanie emoji
7. Ustawić sposób czytania liczb
8. Zmienić długość pauz i szybkość literowania
9. Wybrać, czy litery mają być literowane nazwami, czy głoskami
10. Włączyć lub wyłączyć znaczniki głosowe (zobacz [4.10](#410-znaczniki-głosowe))

Aby otworzyć ustawienia:

1. Otwórz aplikację Laprdus z szuflady aplikacji
2. Dotknij przycisku „Ustawienia Laprdusa”
3. Zmień ustawienia według potrzeb (zmiany są zapisywane automatycznie)

---

## 4. Ustawienia

### 4.1 Szybkość mowy

Szybkość mowy określa, jak szybko Laprdus czyta tekst. 1,0 to normalna szybkość głosu. Zvonko, Stojan, Mirsad i głosy śpiewające mówią od czterech razy wolniej (0,25) do czterech razy szybciej (4,0), a Josip i głosy od niego pochodne od dwóch razy wolniej (0,5) do dwóch razy szybciej (2,0).

**Suwaki w procentach.** W ustawieniach Laprdusa (Konfigurator Laprdus w systemie Windows, aplikacja na Androida i aplikacja na urządzenia Apple) każdy suwak pokazuje procent, a czytnik ekranu wypowiada ten sam procent, nigdy wartości wewnętrznej; tylko pauzy pozostają w milisekundach. Dla szybkości, wysokości głosu i przyspieszenia 50% to wartość normalna (1,0), 0% najmniejsza, a 100% największa. Każdy krok suwaka zmienia wartość o ten sam stosunek, więc w głosie Zvonko 75% to dwa razy szybciej, a 25% dwa razy wolniej:

| Suwak | Zvonko, Stojan, Mirsad i głosy śpiewające | Josip i głosy od niego pochodne | Przyspieszenie |
|-------|-------------------------------------------|---------------------------------|----------------|
| 0% | 0,25 (cztery razy wolniej) | 0,5 (dwa razy wolniej) | 0,5 |
| 25% | 0,5 (dwa razy wolniej) | 0,71 | 0,71 |
| 50% | 1,0 (normalnie) | 1,0 (normalnie) | 1,0 (bez przyspieszenia) |
| 75% | 2,0 (dwa razy szybciej) | 1,41 | 1,73 |
| 100% | 4,0 (cztery razy szybciej) | 2,0 (dwa razy szybciej) | 3,0 |

Konfigurator nie wie, który głos wybierze program korzystający z SAPI5, dlatego jego suwaki szybkości i wysokości mają zawsze zakres głosu Zvonko: dla Josipa i głosów od niego pochodnych pozycje poniżej 25% dają mowę dwa razy wolniejszą, a pozycje powyżej 75% dwa razy szybszą, bo wolniej ani szybciej te głosy nie mówią. Zapisane ustawienia pozostają bez zmian: w pliku `settings.json` szybkość jest nadal zapisana jako liczba (na przykład 1.5, co suwak pokazuje jako 65%), więc nic, co ustawiono, nie przepada, a program wiersza poleceń nadal przyjmuje szybkość, wysokość i przyspieszenie jako liczby (zobacz [3.2](#32-wiersz-poleceń-linux-i-windows)).

Uwaga: W dodatku do NVDA opcja „Podkręć szybkość” sprawia, że każda pozycja suwaka prędkości jest trzy razy szybsza, jak w innych syntezatorach; Josip i głosy od niego pochodne zatrzymują się na czterokrotności normalnej szybkości.

**Szybkość Laprdusa a szybkość czytnika ekranu.** Szybkość w ustawieniach Laprdusa to normalna szybkość głosu, a czytnik ekranu lub aplikacja (TalkBack, VoiceOver, NVDA, programy korzystające z SAPI5, Speech Dispatcher) ustawia własną szybkość względem niej. Gdy czytnik ekranu mówi z normalną szybkością, Laprdus mówi dokładnie z szybkością ustawioną w swoich ustawieniach; czytnik ekranu działający dwa razy szybciej daje dwa razy większą szybkość. Dlatego mowę przyspieszają i spowalniają zarówno suwak szybkości w Laprdusie, jak i suwak w czytniku ekranu. Przełącznik „Wymuś szybkość mowy Laprdusa” („Wymuś szybkość mowy Laprdus we wszystkich aplikacjach” w Konfiguratorze dla Windows) ignoruje szybkość, o którą prosi czytnik ekranu lub aplikacja, więc Laprdus mówi wyłącznie z szybkością ze swoich ustawień. [Przyspieszenie](#46-intonacja) mnoży następnie tę szybkość.

### 4.2 Wysokość głosu

Wysokość pozwala zmienić częstotliwość podstawową głosu. 1,0 to naturalna wysokość głosu. Zvonko, Stojan, Mirsad i głosy śpiewające mają zakres od 0,25 (dwie oktawy niżej) do 4,0 (dwie oktawy wyżej), a Josip i głosy od niego pochodne od 0,5 (oktawę niżej) do 2,0 (oktawę wyżej). Suwak wysokości pokazuje procent tak jak suwak szybkości (zobacz tabelę w [4.1](#41-szybkość-mowy)): 50% to naturalna wysokość, a w głosie Zvonko 75% to oktawa wyżej, a 25% oktawa niżej. Podobnie jak szybkość, wysokość w ustawieniach Laprdusa jest normalną wysokością głosu, którą czytnik ekranu podwyższa lub obniża, chyba że włączony jest przełącznik „Wymuś wysokość głosu Laprdusa”.

Uwaga: Zmiana wysokości nie wpływa na charakter głosu (nie ma „efektu kreskówki”).

### 4.3 Głośność

Głośność określa, jak głośna jest mowa. Suwak głośności ma zakres od 0% (cisza, brak dźwięku) do 100% (maksymalna głośność); w programie wiersza poleceń i w pliku `settings.json` jest to od 0.0 do 1.0.

#### Wzmocnienie głośności

Suwak **Wzmocnienie głośności** w Konfiguratorze Laprdus sprawia, że mowa jest głośniejsza, niż pozwala suwak głośności ustawiony na 100%, albo cichsza. Ma zakres od 0% do 100%. Przy 50%, wartości domyślnej, głośność jest dokładnie taka jak bez wzmocnienia. Dotyczy wszystkich głosów, a suwak głośności NVDA nadal zmienia wzmocnioną mowę.

- **Powyżej 50%** mowa jest głośniejsza. Jest to przeznaczone do hałaśliwych miejsc (ruch uliczny, ulica) i do słuchawki telefonu, gdy głośnik jest wyłączony: na przykład aby usłyszeć, do kogo dzwonisz, zanim połączenie zostanie nawiązane, albo aby w trakcie rozmowy znaleźć przycisk włączający głośnik.
- **Do 75%** dźwięk pozostaje czysty. Ogranicznik szczytów zmienia wzmocnienie tylko między sylabami, spółgłoski zachowują swój odstęp od samogłosek, a wysokie tony powyżej 4 kHz są nieco ściszone, ponieważ głośnik telefonu przy pełnej głośności ma tam własny szczyt. Przy 75% Zvonko, Stojan i Mirsad są głośniejsi o około 6 dB. Josip i głosy utworzone z jego nagrań zyskują tylko około 1 dB, ponieważ nagrania mają już pełną głośność.
- **Od 75% do 100%** mowa jest coraz głośniejsza, ale dźwięk jest zniekształcony, tym bardziej, im wyższa wartość. Wybierz najwyższą wartość, której nadal dobrze się słucha. Przy 100% Zvonko jest głośniejszy o około 13 dB, a Josip o około 8 dB.
- **Poniżej 50%** mowa jest cichsza, przy 0% o 12 dB.

W NVDA wzmocnienie to suwak „Wzmocnienie głośności” w ustawieniach głosu NVDA, zaraz po głośności, dostępny także w pierścieniu ustawień syntezatora; suwak z Konfiguratora dotyczy wtedy programów korzystających z SAPI5 (zobacz [3.3](#33-ustawienia-nvda)).

### 4.4 Pauzy

Laprdus automatycznie wstawia pauzy po znakach interpunkcyjnych, aby mowa brzmiała naturalniej. Możesz zmienić długość pauz po następujących znakach:

- **Koniec zdania** - pauza po kropce, wykrzykniku i pytajniku (domyślnie: 100 ms)
- **Przecinek** - krótka pauza wewnątrz zdania (domyślnie: 100 ms)
- **Nowy wiersz** - pauza przy podziale wiersza (domyślnie: 100 ms)
- **Między słowami** - pauza między każdymi dwoma słowami (domyślnie: 0 ms, bez pauzy)

Wartości podawane są w milisekundach (ms). Zakres wynosi od 0 do 2000 ms. W NVDA pauza po zdaniu (kropce, wykrzykniku, pytajniku), pauza po przecinku, pauza po wierszu i pauza między słowami to suwaki w ustawieniach głosu NVDA, z krokiem 10 ms, a pauza między słowami z krokiem 5 ms (zobacz [3.3](#33-ustawienia-nvda)).

**Pauza między słowami** służy powolnemu i wyraźnemu czytaniu, na przykład gdy zapisujesz coś ze słuchu. Przy każdej szybkości mowy trwa tyle samo. Nie ma jej po przyimku bez samogłoski (w, z; po chorwacku s, k, po słoweńsku także v, z, h), który wymawia się razem z następnym słowem, ani wewnątrz skrótu, takiego jak USB. Liczba czytana jako kilka słów też ma ją między nimi. Głosy śpiewające jej nie używają. W aplikacjach na Androida i urządzenia Apple suwak przesuwa się do 200 ms o 5 ms, a dalej o 50 ms; w NVDA i Konfiguratorze o 5 ms, a klawiszami Page Up i Page Down o 50 ms.

**Uwaga:** Kropka, wykrzyknik i pytajnik mają wspólną pauzę, w ustawieniach i w programie wiersza poleceń (`-e`).

W tej samej części ustawień znajduje się też **szybkość literowania** (0–100%, domyślnie 50%): niższa wartość wydłuża pauzę po każdym literowanym lub wpisywanym znaku, a sam znak jest zawsze wypowiadany z normalną szybkością mowy. Przy 100% nie ma dodatkowej pauzy; przy 50% dodawane jest około 41% czasu trwania znaku, przy 20% około 74%, a przy 0% cały czas jego trwania. Ta cisza jest dodawana do podstawowej pauzy literowania (domyślnie 200 ms, `pauses.spelling` w `settings.json`). Pauza następuje także po ostatnim znaku, więc odstępy są takie same niezależnie od tego, czy czytnik ekranu wysyła całe słowo, czy po jednym znaku. W NVDA jest to suwak „Szybkość literowania” w ustawieniach głosu NVDA.

W NVDA pierwszeństwo ma opcja NVDA „Opisy po nazwie liter podczas ruchu kursora” (ustawienia mowy): gdy jest włączona, NVDA czeka jedną sekundę po literze, na którą przesunięto kursor, a następnie wypowiada jej opis (na przykład „Adam” dla A). Laprdus nie dodaje wtedy po tej literze pauzy wynikającej z szybkości literowania, więc opis następuje zaraz po sekundzie odczekanej przez NVDA, niezależnie od szybkości literowania. Literowanie słów i pisanie zachowują rytm szybkości literowania.

### 4.5 Sposób czytania liczb

Laprdus może czytać liczby na dwa sposoby:

1. **Słownie** (domyślnie) - liczby są czytane pełnymi słowami
    - Przykład: „123” jest czytane jako „sto dvadeset tri”

2. **Cyframi** - liczby są czytane cyfra po cyfrze
    - Przykład: „123” jest czytane jako „jedan dva tri”

Czytanie słowne obsługuje liczby do centyliona (10^303) i używa poprawnych form gramatycznych wybranego języka.

**Angielski** czyta liczby, daty, godziny, kwoty pieniężne i numery telefonów tak, jak w odmianie wymowy, w której mówi: *one hundred and five* w angielskim brytyjskim i australijskim, a *one hundred five* w amerykańskim, daty z miesiącem na pierwszym miejscu w amerykańskim, a z dniem na pierwszym miejscu w brytyjskim i australijskim, numery telefonów cyfra po cyfrze w ich grupach (*double oh seven* w brytyjskim i australijskim).

W NVDA czytanie cyfra po cyfrze to pole wyboru „Czytaj liczby cyfra po cyfrze” w ustawieniach głosu NVDA (zobacz [3.3](#33-ustawienia-nvda)).

### 4.6 Intonacja

Intonacja to naturalna zmiana wysokości głosu zgodna z interpunkcją:

- Kropka na końcu zdania sprawia, że głos opada
- Pytajnik sprawia, że głos na końcu się podnosi
- Wykrzyknik dodaje nacisku
- Przecinek sprawia, że głos lekko się podnosi

Siłę intonacji ustawia suwak, a przełącznik włącz/wyłącz z wersji 1.0 został usunięty: aby uzyskać mowę monotonną, ustaw suwak na 0%. Dwa ustawienia dotyczą wszystkich głosów:

- **Poziom intonacji** (0-100%) określa wielkość wszystkich zmian wysokości: 0% to mowa monotonna, 50% naturalna melodia, a 100% podwaja każdą zmianę.
- **Przyspieszenie** (0,5-3) mnoży szybkość mowy, dzięki czemu suwak szybkości w czytniku ekranu lub w systemie osiąga wyższą (lub niższą) maksymalną szybkość. Josip i głosy od niego pochodne zatrzymują się na czterokrotności normalnej szybkości; Zvonko, Stojan i Mirsad dochodzą do ośmiokrotności. Suwak przyspieszenia pokazuje procent tak jak suwak szybkości (zobacz tabelę w [4.1](#41-szybkość-mowy)): 50% to brak przyspieszenia, 0% dwa razy wolniej, a 100% trzy razy szybciej. Za procentem podana jest największa szybkość, jaką osiąga wtedy suwak szybkości czytnika ekranu, w słowach na minutę, na przykład „50% (do 350 słów/min)”.

W NVDA poziom intonacji ustawia suwak Modulacja w ustawieniach głosu NVDA: 50 to naturalna melodia, 0 to mowa monotonna, a przy 100 każda zmiana jest podwojona. Intonacja z Konfiguratora nie jest wtedy używana. Przyspieszenie nie jest używane w NVDA; większe szybkości uzyskasz opcją NVDA „Podkręć szybkość”.

### 4.7 Literowanie

Gdy czytnik ekranu literuje tekst lub wypowiada znaki podczas pisania, Laprdus czyta każdą literę na jeden z dwóch sposobów:

- **Nazwami liter**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; litery obce *ku, duplo ve, iks, ipsilon*. Są to nazwy z ortografii chorwackiej, obowiązujące także w języku bośniackim. W języku serbskim każdy głos stosuje się do decyzji Komisji ds. Standaryzacji Języka Serbskiego: *lje, nje* i *ša* zamiast *elj, enj* i *eš*, pozostałe litery tak samo, zarówno w cyrylicy, jak i w alfabecie łacińskim (*Љ* to *lje*, *Ш* to *ša*). W języku słoweńskim obowiązują nazwy zgodne ze słownikiem ortograficznym Slovenski pravopis: te same nazwy dla 25 liter słoweńskiego alfabetu, *dvojni ve* dla W oraz *mehki če* i *mehki dže* dla Ć i Đ. W języku polskim obowiązują nazwy Rady Języka Polskiego i słownika SGJP: *a, ą, be, ce, cie, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, er, es, eś, te, u, wu, igrek* (y)*, zet, ziet* (ź)*, żet* (ż); litery obce *ku* (q), *fau* (v), *iks* (x); *ó* to *u kreska*, jak nazywa ją RHVoice. Nazwy zależą od wybranego języka, a nie od głosu: Josip po serbsku mówi *lje*, Stojan po chorwacku *elj*.
- **Głoskami** (domyślnie): zamiast nazwy Laprdus wypowiada głoskę, którą oznacza litera, tak jak dziecko uczące się czytać i tak jak literuje chorwacki głos syntezatora B: spółgłoskę z krótką neutralną samogłoską (*bə, cə, čə, fə, sə, mə*), a samogłoski jako samogłoski. Litery obce *q, x* i *y* nie należą do alfabetu chorwackiego, serbskiego, bośniackiego ani słoweńskiego, więc i tu są czytane nazwami (*ku, iks, ipsilon*), a *w* to *duplo v* (po słoweńsku *dvojni v*), z *v* jako głoską. Po polsku litery są zawsze literowane nazwami (zob. niżej), a po hiszpańsku również (*be, ce, uve, ye, zeta*). Alfabet słoweński nie ma liter *ć* i *đ*, więc w języku słoweńskim przeliterowane lub wpisane *ć* to *mehki ć*, a *đ* to *mehki đ*, z literą wymówioną jako głoska; w wyrazach (*Katić*, *Đurić*) czyta się je jak dotąd. Nazwy angielskie i angielska wymowa nie są używane.

Tryb literowania ustawia przełącznik „Literuj litery ich dźwiękami (b, c, d) zamiast nazw (be, ce, de)” (w aplikacji na Androida „Litery jako głoski”), w nowej instalacji włączony, w ustawieniach zaawansowanych (Windows: grupa Opcje w Konfiguratorze; Android: sekcja Czytanie; Apple: sekcja Zaawansowane; NVDA: ustawienia głosu NVDA; wiersz poleceń: `-m`). Dotyczy literowania, pisania i litery, która w komunikacie stoi samodzielnie; słowa są nadal wypowiadane normalnie. W obu trybach cyfry, znaki interpunkcyjne i symbole są czytane swoimi nazwami ze słownika literowania. Szybkość literowania opisano w sekcji [4.4](#44-pauzy). Wyjątkami są polski i hiszpański (a także angielski, zobacz niżej): w języku polskim litera nie zawsze oznacza jedną głoskę (*cz, sz, rz, ch*, *ó* i *u*), dlatego litery obu języków są zawsze literowane nazwami, niezależnie od ustawienia przełącznika. Gdy wybranym językiem jest jeden z nich, przełącznika nie ma w ustawieniach głosu NVDA ani w ustawieniach na Androidzie i urządzeniach Apple, ani w Konfiguratorze z interfejsem po polsku; dla pozostałych języków przełącznik zachowuje swoją wartość.

**Angielski** jest zawsze literowany nazwami liter, niezależnie od ustawienia przełącznika: głoska, którą oznacza angielska litera, zależy od słowa, w którym stoi. Ustawienia głosu NVDA oraz aplikacje na Androida i urządzenia Apple nie pokazują przełącznika, gdy wybranym językiem jest angielski. *z* to *zee* w angielskim amerykańskim, a *zed* w brytyjskim i australijskim.

**Wielkie litery.** Jeśli czytnik ekranu jest ustawiony tak, aby oznajmiać wielkie litery słowem („veliko N” w NVDA, „veliko slovo N” w TalkBack, „veliko početno slovo N” w VoiceOver, „cap N” po angielsku), Laprdus wypowiada to słowo normalnie, a literę literuje jak każdą inną: nazwą lub głoską, zgodnie z wybranym trybem, i z szybkością literowania. NVDA najczęściej oznacza wielkie litery wyższym głosem: ustawienie „Wyższy głos dla wielkich liter” w ustawieniach głosu (domyślnie 30) podnosi wysokość literowanej wielkiej litery, a następny znak lub słowo wraca do wysokości ustawionej suwakiem. Dotyczy to również sytuacji, gdy włączone jest wymuszanie wysokości głosu Laprdusa: zmiana jest wtedy liczona od środka suwaka wysokości NVDA.

**Litera samodzielna w komunikacie.** Czytniki ekranu często zgłaszają znak wewnątrz komunikatu: „Obrisano B”, „B odabrano”, „veliko slovo B”, gdy wysyłają części komunikatu osobno. Spółgłoska, która stoi w ten sposób samodzielnie, jako osobne słowo, jest czytana w wybranym trybie, jak literowana litera: głoską (*bə*), gdy włączone są głoski, nazwą (*be*), gdy są wyłączone. To samo dotyczy takiej litery w zwykłym tekście (*Plan B*, *tipka F 5*). Przyimki *s* i *k* (w języku słoweńskim także *v, z, h*; w polskim *w, z*) przed słowem pozostają przyimkami, skróty (*USB*, *s.a.r.s.*) i litery w złożeniach (*S-klasa*) są czytane nazwami, a litery obce *q, x, y* zawsze nazwami, podobnie jak każda litera po polsku i po hiszpańsku; *w* to *duplo v* lub *duplo ve*, jak przy literowaniu.

**Słownik literowania a głoski.** Twoje wpisy w słowniku literowania (sekcja [5.4](#54-słownik-literowania-spellingjson)) działają w obu trybach, z jednym wyjątkiem: gdy litery są literowane głoskami, wpis, który jest tylko nazwą litery (*be*, *jot*, *lje*), również jest traktowany jak nazwa i ustępuje głosce, natomiast wpis, który mówi coś innego (na przykład *B* → *bum*), jest wypowiadany tak, jak go zapisano. Dzięki temu dawne wpisy poprawiające nazwy liter nie wyłączają głosek.

### 4.8 Konfigurator Laprdus (Windows)

W systemie Windows dodatkowe ustawienia możesz zmienić w Konfiguratorze Laprdus:

1. Otwórz menu Start systemu Windows, znajdź Konfigurator Laprdus w folderze programu Laprdus i naciśnij Enter, aby go otworzyć.
2. Albo, jeśli Laprdus jest zainstalowany jako dodatek do NVDA, otwórz menu NVDA > podmenu Laprdus > Konfigurator Laprdus

Na ekranie logowania systemu Windows i na pozostałych bezpiecznych ekranach w menu NVDA nie ma podmenu Laprdus, aby nie można było z nich uruchomić żadnego programu.

Konfigurator jest dostępny w języku chorwackim, serbskim, słoweńskim, polskim i angielskim. Używa języka wyświetlania systemu Windows, a po otwarciu z menu NVDA – języka NVDA. Przy bośniackim języku wyświetlania tekst jest chorwacki, a przy każdym innym języku – angielski. Instalator również oferuje te pięć języków, a dodatek do NVDA i ten podręcznik, również w języku angielskim, chorwackim, serbskim, słoweńskim i polskim, używają języka NVDA.

Konfigurator pozwala zmienić:

- Szybkość, wysokość i głośność mowy (suwaki NVDA przyspieszają, spowalniają, podwyższają i obniżają szybkość i wysokość, chyba że włączone jest wymuszanie wartości Laprdusa; zobacz [4.1](#41-szybkość-mowy))
- Intonację i przyspieszenie, dla wszystkich głosów: intonację od 0% (monotonnie) przez 50% (domyślnie, naturalne zmiany) do 100% (dwa razy większe zmiany), w programach SAPI5 (w NVDA ustawia ją suwak Modulacja NVDA); przyspieszenie mnoży szybkość mowy w programach SAPI5 (od 0,5x przy 0% do 3,0x przy 100%, domyślnie 50%, bez przyspieszenia) i nie jest używane w NVDA, ponieważ większe szybkości zapewnia opcja NVDA „Podkręć szybkość”. Suwaki szybkości i wysokości mają zakres od 0,25x przy 0% do 4,0x przy 100%, a normalna szybkość i wysokość, 1,0x, jest przy 50% (zobacz [4.1](#41-szybkość-mowy)).
- Jakość głosu: rozmiar głowy, oddech, chropowatość i jasność oraz tony niskie, średnie i wysokie, przyciskiem „Jakość głosu...” pod wzmocnieniem głośności (zobacz [4.9](#49-jakość-głosu))
- Sposób czytania liczb
- Długość pauz, także tej między słowami, i szybkość literowania
- Literowanie liter głoskami zamiast nazwami
- Znaczniki głosowe z grawisem (zobacz [4.10](#410-znaczniki-głosowe))
- Słowniki użytkownika

Wszystkie suwaki Konfiguratora oprócz pauz pokazują procent, a czytnik ekranu wypowiada ten sam procent (zobacz [4.1](#41-szybkość-mowy)); pauzy pokazują milisekundy. Strzałki przesuwają suwak o 1% (pauzy o 10 ms, tę między słowami o 5 ms), a klawisze Page Up i Page Down o 10% (pauzy o 200 ms, tę między słowami o 50 ms).

Ustawienia są zapisywane w folderze użytkownika `%APPDATA%\Laprdus`. Programy korzystające z SAPI5 używają ich wszystkich. Dodatek do NVDA używa szybkości, wysokości i głośności wraz z przełącznikami, które je wymuszają, czytania emoji i słowników użytkownika; jakość głosu, tony niskie, średnie i wysokie, wzmocnienie głośności, sposób czytania liczb, pauzy, szybkość literowania, literowanie dźwiękami i znaczniki głosowe są własnymi ustawieniami głosu NVDA (zobacz [3.3](#33-ustawienia-nvda)).

### 4.9 Jakość głosu

Cztery ustawienia jakości głosu odpowiadają modelowi parametrów głosu klasycznego syntezatora formantowego: rozmiar głowy, oddech, chropowatość i jasność. W NVDA są to własne ustawienia głosu NVDA: suwaki Rozmiar głowy, Oddech, Chropowatość i Jasność w ustawieniach głosu NVDA, po głośności, oraz w pierścieniu ustawień syntezatora (Ctrl+NVDA+strzałki), każdy od 0 do 100, gdzie 50 to głos bez zmian; NVDA zapisuje je tak jak inne swoje ustawienia. Konfigurator Laprdus ma te same cztery ustawienia pod przyciskiem „Jakość głosu...”, ale te wartości dotyczą tylko SAPI5 (w pliku `settings.json` są zapisane jako `speech.head_size`, `speech.breathiness`, `speech.roughness` i `speech.brightness`), podobnie jak jego ustawienia intonacji. Po nich następują jeszcze trzy ustawienia, tak samo w ustawieniach głosu NVDA, w pierścieniu i w oknie Konfiguratora: Tony niskie, Tony średnie i Tony wysokie (`speech.bass`, `speech.mid` i `speech.treble`), również od 0 do 100, gdzie 50 to dźwięk bez zmian.

- **Rozmiar głowy** – długość traktu głosowego: 0 to trakt o 40% dłuższy (każdy formant ×0,7, głos olbrzyma), 100 to trakt o 30% krótszy (×1,4, głos dziecka). Działa w każdym głosie.
- **Oddech** – oddech w głosie: 0 to głos ściśnięty, twardy, bez oddechu, 50 to głos bez zmian; powyżej 50 w głosie jest coraz więcej oddechu, a 100 to szept, sam oddech bez dźwięczności. Działa w głosach formantowych (Zvonko, Stojan, Mirsad i głosy śpiewające).
- **Chropowatość** – nieregularności wysokości i głośności z okresu na okres (jitter i shimmer): 0 to brak nieregularności i brak powolnego dryfu wysokości (idealnie równy głos), 50 to głos bez zmian; powyżej 50 co drugi okres głosu przychodzi wcześniej i jest słabszy, co daje chrypkę narastającą aż do 100. Działa w głosach formantowych.
- **Jasność** – barwa: 0 to barwa ciemna i stłumiona, 100 ostra i jasna. Działa w każdym głosie, przez pochylenie całego widma wokół 1,5 kHz (w głosach formantowych także przez źródło głosu), więc niższe wartości łagodzą też głoski takie jak s i š.
- **Tony niskie** – niskie częstotliwości, poniżej 200 Hz: 0 ścisza je o 12 dB, 100 podgłaśnia je o 12 dB, a 50 pozostawia dźwięk dokładnie bez zmian. Działa w każdym głosie.
- **Tony średnie** – średnie częstotliwości, około 1 kHz (od 500 Hz do 2 kHz): 0 ścisza je o 12 dB, 100 podgłaśnia je o 12 dB, a 50 pozostawia dźwięk dokładnie bez zmian. Działa w każdym głosie.
- **Tony wysokie** – wysokie częstotliwości, powyżej 4 kHz: 0 ścisza je o 12 dB, 100 podgłaśnia je o 12 dB, a 50 pozostawia dźwięk dokładnie bez zmian. Działa w każdym głosie.

Ogranicznik utrzymuje to, co podnoszą tony niskie, średnie i wysokie, poniżej pełnej głośności, więc nic nie jest obcinane. Dlatego przy pełnej głośności podniesione tony słychać słabiej niż przy niższej głośności, najbardziej średnie, w których leży najgłośniejsza część mowy: tony średnie głosu Zvonko ustawione na 100 są przy pełnej głośności głośniejsze o około 4 dB, a przy głośności 25% o 9 do 12 dB. Głoski s i š Josipa mają już pełną głośność w jego nagraniach, więc tony wysokie podnoszą je mniej niż jego pozostałe głoski.

### 4.10 Znaczniki głosowe

Znacznik głosowy to krótkie polecenie w samym tekście: grawis (znak `` ` ``), a zaraz po nim kod. Sprawia, że część tekstu jest wypowiadana z inną szybkością lub wysokością albo innym głosem. Znaczniki są wyłączone, dopóki ich nie włączysz, a do tego czasu są czytane jak każdy inny tekst.

Włącza je ustawienie „Znaczniki głosowe z grawisem”: w ustawieniach głosu NVDA i Lindy, w Konfiguratorze Laprdus (grupa Opcje), w sekcji Czytanie na Androidzie i w sekcji Zaawansowane na urządzeniach Apple. W programie wiersza poleceń służy do tego opcja `--voice-tags`. Ustawienie Konfiguratora dotyczy programów korzystających z SAPI5, a więc i NVDA, gdy mówi głosem SAPI5 Laprdus.

W pozostałych programach w systemie Linux włącza je `"voice_tags": true` w sekcji `speech` pliku `settings.json`. W przypadku Speech Dispatchera to nie wystarcza: przy zwykłych ustawieniach usuwa on grawis z tekstu albo odczytuje jego nazwę, zanim tekst dotrze do Laprdusa. Aby znaczniki dotarły, dodaj do pliku `speechd.conf` (w folderze `/etc/speech-dispatcher` lub `~/.config/speech-dispatcher`) wiersz `SymbolsPreproc "none"` i uruchom ponownie Speech Dispatcher. Nie podaje on wtedy nazw znaków interpunkcyjnych i symboli, więc zrób to tylko wtedy, gdy potrzebujesz znaczników.

**Zanim przeczytasz tabelę, wyłącz znaczniki.** Jeśli słuchasz tabeli przez Laprdusa, gdy są włączone, Laprdus wykona je zamiast przeczytać.

| Znacznik | Znaczenie |
|---|---|
| `` `vs0 `` – `` `vs100 `` | Szybkość: 50 to normalna, 0 najwolniejsza, 100 najszybsza |
| `` `vb0 `` – `` `vb100 `` | Wysokość: 50 to normalna, 0 najniższa, 100 najwyższa |
| `` `vf0 `` – `` `vf100 `` | Intonacja: 0 to mowa monotonna, 50 naturalna melodia |
| `` `vh0 `` – `` `vh100 `` | Rozmiar głowy (zobacz [4.9](#49-jakość-głosu)); 50 to głos bez zmian |
| `` `vr0 `` – `` `vr100 `` | Chropowatość (zobacz [4.9](#49-jakość-głosu)); 50 to głos bez zmian |
| `` `vy0 `` – `` `vy100 `` | Oddech (zobacz [4.9](#49-jakość-głosu)); 50 to głos bez zmian |
| `` `vv0 `` – `` `vv100 `` | Głośność jako część tej, którą masz ustawioną: 100 to twoja głośność, 50 jej połowa |
| `` `v0 `` – `` `v8 `` | Głos: 1 Zvonko, 2 Stojan, 3 Detence, 4 Mirsad, 5 Josip, 7 Baba, 8 Đedo; 0 i 6 to głos wybrany przez ciebie. Znacznik głosu przywraca też szybkość, wysokość, intonację, głośność i jakość głosu zmienione wcześniejszymi znacznikami |
| `` `p500 `` | Pauza w milisekundach (tutaj 500), najwyżej 10000 |
| `` `ts0 ``, `` `ts1 ``, `` `ts2 `` | Literowanie: 0 je wyłącza, 1 literuje litery i cyfry, 2 każdy znak |
| `` `lhr ``, `` `lsr ``, `` `lbs ``, `` `lsl `` | Język: chorwacki, serbski, bośniacki, słoweński |
| `` `00 ``, `` `0 ``, `` `1 ``, `` `2 ``, `` `3 ``, `` `4 `` | Nacisk na następne słowo: 00 osłabiony, 0 bez nacisku, 1 zwykły, od 2 do 4 coraz mocniejszy |

Przykład:

```
`vs70 Ovo je brže. `vs50 `vb70 Ovo je više. `v5 Ovo govori Josip. `p500 Ovo dolazi nakon pola sekunde.
```

- Znacznik zapisuje się małymi literami. Stoi na początku tekstu, po spacji, po nawiasie otwierającym lub cudzysłowie albo zaraz po innym znaczniku, a po nim następuje spacja lub znak interpunkcyjny. Grawis, który nie zaczyna takiego znacznika, na przykład w kodzie programu, pozostaje częścią tekstu.
- Liczba większa niż 100 przy suwaku oznacza 100.
- Znacznik obowiązuje do końca tekstu, który Laprdus otrzymał za jednym razem, a następny zaczyna się od twoich własnych ustawień. Dlatego żadna strona internetowa nie zmieni twojego głosu na stałe. Gdy NVDA czyta cały dokument, wysyła go wiersz po wierszu, więc znacznik obowiązuje tylko do końca swojego wiersza.
- Podczas literowania tekstu znaczniki są czytane znak po znaku.

### 4.11 SSML

SSML to standard W3C, którym programy oznaczają w tekście, jak należy go wypowiedzieć. Laprdus obsługuje go zawsze i niczego nie trzeba włączać. Za SSML uznaje tylko tekst, który w całości jest takim dokumentem, od `<speak>` do `</speak>`. Tekst, który tylko wspomina o SSML, na przykład artykuł lub kod źródłowy, jest czytany jak każdy inny. Dodatek do NVDA nigdy nie szuka SSML w tekście, który czytasz, ponieważ NVDA przekazuje mu zmiany głosu w inny sposób.

| Element | Działanie |
|---|---|
| `<prosody>` | Szybkość (`rate`), wysokość (`pitch`), zakres melodii (`range`) i głośność (`volume`) |
| `<break>` | Pauza o podanej długości (`time`) lub sile (`strength`), najwyżej 10 sekund |
| `<p>`, `<s>` | Akapit i zdanie: krótka pauza między nimi |
| `<voice>` | Głos według nazwy (`name`), języka, płci lub wieku |
| `<lang>` | Język: każdy, w którym mówi Laprdus (chorwacki, serbski, bośniacki, słoweński, polski, hiszpański i angielski); przy każdym innym pozostaje dotychczasowy |
| `<say-as>` | Literowanie (`characters`), cyfra po cyfrze (`digits`) lub data (`date`) |
| `<emphasis>` | Nacisk na słowa |
| `<sub>` | Zamiast tekstu wypowiadany jest zamiennik (`alias`) |

Przykład:

```
<speak>Ovo je <emphasis>važno</emphasis>. <break time="500ms"/> <prosody rate="slow">Ovo je sporije.</prosody></speak>
```

Ze wszystkich innych elementów wypowiadany jest ich tekst. Szybkość, wysokość, głośność i język z SSML nie obowiązują, gdy włączone jest wymuszanie wartości Laprdusa. Opcją `--plain` możesz kazać programowi wiersza poleceń przeczytać dokument SSML tak, jak jest zapisany.

---

## 5. Słowniki

Słowniki pozwalają dostosować sposób, w jaki Laprdus wymawia określone słowa, skróty, symbole i emoji. Dzięki słownikom możesz poprawić wymowę słów obcych, dodać wymowę skrótów lub zmienić sposób czytania znaków specjalnych.

### 5.1 Rodzaje słowników

Laprdus używa trzech rodzajów słowników, z których każdy ma swoje zadanie, oraz słownika akcentów:

| Rodzaj słownika | Plik | Zastosowanie |
|----------------|----------|---------|
| **Słownik główny** | `user.json` | Zastępuje słowa i wyrażenia własną wymową |
| **Słownik literowania** | `spelling.json` | Określa wymowę pojedynczych znaków (liter, cyfr, symboli) |
| **Słownik emoji** | `emoji.json` | Zamienia emoji na opis tekstowy |
| **Słownik akcentów** | `accents.json` | Określa akcent, długość i ton słów (zobacz [5.11](#511-słownik-akcentów-accentsjson)) |

**Słowniki dla jednego języka.** Każdy z tych słowników może mieć też plik tylko dla jednego języka, z kodem języka w nazwie: `user_hr.json`, `user_sr.json`, `user_bs.json`, `user_sl.json` i `user_pl.json`, a w ten sam sposób `spelling_sl.json`, `emoji_sr.json` lub `accents_bs.json`. Angielski ma jeden zestaw dla wszystkich trzech odmian wymowy: `user_en.json`, `emoji_en.json`, `accents_en.json` i tak dalej. Plik bez kodu dotyczy wszystkich języków. Gdy Laprdus mówi w danym języku, najpierw stosowane są wpisy z pliku tego języka, potem z pliku dla wszystkich języków, a twoje wpisy zawsze mają pierwszeństwo przed wbudowanymi, więc twój wpis dla danego słowa wygrywa z własną wymową Laprdusa. W Konfiguratorze Laprdus plik wybierasz listą Język obok typu słownika (zobacz [5.6](#56-edycja-słowników-w-systemie-windows-konfigurator-laprdus)); aplikacja na Androida i aplikacja na iPhone'a, iPada i Maca oferują ten sam wybór w swoich edytorach słowników.

### 5.2 Lokalizacja plików słowników

Lokalizacja plików słowników zależy od platformy:

#### Windows (SAPI5 i NVDA)

Wszystkie pliki słowników znajdują się w folderze użytkownika Laprdus:

```
%APPDATA%\Laprdus\
```

Pełna ścieżka to zwykle: `C:\Users\VašeKorisničkoIme\AppData\Roaming\Laprdus\` (w miejscu VašeKorisničkoIme jest twoja nazwa użytkownika)

**Jak otworzyć ten folder:**

1. Naciśnij Windows+R, aby otworzyć okno „Uruchamianie”
2. Wpisz: `%APPDATA%\Laprdus`
3. Naciśnij Enter

Pliki w tym folderze:

| Plik | Opis |
|----------|------|
| `settings.json` | Główne ustawienia Laprdusa |
| `user.json` | Twój słownik wymowy użytkownika |
| `spelling.json` | Słownik literowania (wymowa znaków) |
| `emoji.json` | Słownik emoji |
| `accents.json` | Słownik akcentów |
| `user_sl.json`, `accents_hr.json` ... | Te same słowniki dla jednego języka (zobacz [5.1](#51-rodzaje-słowników)) |

**Uwaga:** Te pliki są tworzone automatycznie, gdy po raz pierwszy dodasz wpis w Konfiguratorze Laprdus. Możesz je też utworzyć ręcznie.

#### Linux

Pliki słowników znajdują się w folderze:

```
~/.config/Laprdus/
```

Używaj tych samych nazw plików co w systemie Windows (`user.json`, `spelling.json`, `emoji.json`, `accents.json` i tych dla jednego języka).

#### Android

W systemie Android słowniki edytujesz wyłącznie w interfejsie aplikacji Laprdus. Pliki są przechowywane w pamięci wewnętrznej aplikacji i nie masz do nich bezpośredniego dostępu.

### 5.3 Słownik główny (user.json)

Słownik główny zastępuje słowa lub wyrażenia własną wymową. Przydaje się do:

- **Słów obcych i nazw marek** - na przykład aby „Facebook” był wymawiany jako „Fejzbuk”
- **Skrótów** - na przykład aby „TV” był wymawiany jako „Te Ve”
- **Terminów technicznych** - na przykład aby „ChatGPT” był wymawiany jako „ČetDžipiti”
- **Imion o nietypowej wymowie** - na przykład aby „Sean” było wymawiane jako „Šon”

#### Format pliku

Plik `user.json` używa formatu JSON. Oto przykład:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "Facebook",
            "phoneme": "Fejzbuk",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Sieć społecznościowa"
        },
        {
            "grapheme": "TV",
            "phoneme": "Te Ve",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Skrót od telewizji"
        },
        {
            "grapheme": "ChatGPT",
            "phoneme": "ČetDžipiti",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Czatbot oparty na sztucznej inteligencji"
        }
    ]
}
```

#### Opis pól

| Pole | Wymagane | Opis | Wartość domyślna |
|-------|----------|------|-------------------|
| `grapheme` | Tak | Oryginalny tekst do zastąpienia | - |
| `phoneme` | Tak | Wymowa zastępcza | - |
| `caseSensitive` | Nie | Czy wielkie i małe litery są traktowane jako różne | `false` |
| `wholeWord` | Nie | Zastępuje tylko całe słowa | `true` |
| `comment` | Nie | Komentarz informacyjny (nie wpływa na wymowę) | - |

#### Objaśnienie opcji

**caseSensitive (uwzględnianie wielkości liter):**

- `false` (domyślnie): zastępowane są wszystkie warianty: „Facebook”, „facebook” i „FACEBOOK”
- `true`: zastępowane jest tylko dokładne dopasowanie

**wholeWord (tylko całe słowo):**

- `true` (domyślnie): tekst jest zastępowany tylko wtedy, gdy jest całym słowem
    - „TV” w „TV program” jest zastępowane
    - „TV” w „Latvija” nie jest zastępowane (bo jest częścią dłuższego słowa)
- `false`: tekst jest zastępowany również wewnątrz innych słów
    - Przydatne dla przyrostków i przedrostków

### 5.4 Słownik literowania (spelling.json)

Słownik literowania określa, jak wymawiane są pojedyncze znaki, gdy czytnik ekranu literuje tekst (czyta go znak po znaku). Przydaje się do:

- **Cyfr** - na przykład aby „5” było wymawiane jako „pet”
- **Znaków interpunkcyjnych** - na przykład aby „.” było wymawiane jako „točka”
- **Znaków specjalnych** - na przykład aby „@” było wymawiane jako „at”
- **Liter alfabetu** - jeśli chcesz, aby litera miała inną nazwę niż ta, którą nadaje jej Laprdus, na przykład „W” jako „dvostruko ve”

Laprdus sam nazywa litery alfabetu w wybranym języku (zobacz [4.7](#47-literowanie)), więc wbudowany słownik ich nie zawiera; twój wpis dla litery ma pierwszeństwo przed wbudowaną nazwą. Gdy włączone jest literowanie głoskami, wpis, który jest tylko nazwą litery, jest pomijany, a każdy inny wpis obowiązuje.

#### Format pliku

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

#### Wbudowana wymowa znaków

Laprdus ma wbudowany słownik literowania z cyframi, znakami interpunkcyjnymi i symbolami (nazwy są chorwackie; w języku polskim cyfry i znaki interpunkcyjne są czytane polskimi nazwami, na przykład *jeden*, *kropka*, *przecinek*). Litery są nazywane następująco:

**Litery alfabetu** (wbudowane w Laprdusa, a nie w słownik):

| Litera | Chorwacki i bośniacki | Serbski | Litera | Chorwacki i bośniacki | Serbski |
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

Litery cyrylicy mają te same nazwy co ich łacińskie odpowiedniki, a wielkie i małe litery są nazywane tak samo. Polskie nazwy liter podano w sekcji 4.7.

**Cyfry:**

| Znak | Wymowa |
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

**Najczęstsze znaki interpunkcyjne:**

| Znak | Wymowa |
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

**Znaki specjalne:**

| Znak | Wymowa |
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

### 5.5 Słownik emoji (emoji.json)

Słownik emoji zamienia symbole emoji na wypowiadany tekst.

#### Włączanie czytania emoji

**Windows (Konfigurator Laprdus):**

1. Otwórz Konfigurator Laprdus (Start > Laprdus > Konfigurator Laprdus)
2. Klawiszem Tab znajdź opcję „Czytaj emoji”
3. Zaznacz to pole wyboru
4. Klawiszem Tab przejdź do przycisku „OK” i naciśnij Enter

**NVDA:**

1. Otwórz menu NVDA (NVDA+N) > podmenu Laprdus > Konfigurator Laprdus
2. Klawiszem Tab znajdź opcję „Czytaj emoji”
3. Zaznacz to pole wyboru
4. Klawiszem Tab przejdź do przycisku „OK” i naciśnij Enter

**Android:**

1. Otwórz aplikację Laprdus
2. Dotknij „Ustawienia Laprdusa”
3. Znajdź przełącznik „Odczytuj emoji” i włącz go

**Linux (Linda, Speech Dispatcher):**

1. Otwórz plik `~/.config/Laprdus/settings.json` w edytorze tekstu. Jeśli go nie ma, utwórz go z taką treścią:

        {
            "speech": {
                "emoji": true
            }
        }

2. Jeśli plik istnieje, ustaw `"emoji"` na `true` w jego sekcji `speech` i zapisz go
3. W przypadku Speech Dispatchera uruchom go ponownie; Linda używa zmiany od następnego wypowiadanego tekstu

#### Format pliku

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

#### Wbudowane emoji

Laprdus ma obszerny wbudowany słownik emoji, który zawiera ponad 1100 emoji z chorwackimi opisami; w języku polskim emoji są czytane z polskimi opisami z bazy CLDR. Oto kilka przykładów opisów chorwackich:

| Emoji | Opis |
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

### 5.6 Edycja słowników w systemie Windows (Konfigurator Laprdus)

Konfigurator Laprdus zapewnia graficzny interfejs do łatwego zarządzania słownikami. Jest to **zalecana metoda**, jeśli wolisz interfejs graficzny.

**Jak otworzyć Konfigurator:**

- **Z menu Start:** Start > Laprdus > Konfigurator Laprdus
- **Z menu NVDA:** NVDA+N > podmenu Laprdus > Konfigurator Laprdus

**Edycja słowników:**

1. W Konfiguratorze Laprdus klawiszem Tab lub Shift+Tab znajdź przycisk **„Słowniki...”** i naciśnij Enter
2. Otworzy się okno Zarządzanie słownikami
3. Na górze okna znajduje się lista rozwijana „Typ słownika”, na której wybierasz słownik, który chcesz dostosować:
    - **Główny słownik użytkownika** - do zastępowania słów i wyrażeń
    - **Słownik literowania** - do wymowy pojedynczych znaków
    - **Słownik emoji** - do zamiany emoji na tekst
    - **Słownik akcentów** - do akcentu, długości i tonu słowa, dla wszystkich jego form naraz (zapis opisano w [5.11](#511-słownik-akcentów-accentsjson))
4. Strzałką w dół wybierz żądany typ słownika
5. Obok niej lista **Język** wybiera plik: *Wszystkie języki* edytuje słownik dla wszystkich języków, a Chorwacki, Serbski, Bośniacki, Słoweński, Polski, Hiszpański lub Angielski słownik tylko tego języka, angielski jeden wspólny dla trzech odmian wymowy (zobacz [5.1](#51-rodzaje-słowników)). Gdy zmienisz typ lub język, Konfigurator najpierw zapisuje dotychczas edytowany słownik

**Dodawanie nowego wpisu:**

1. Kliknij przycisk **„Dodaj”**
2. Otworzy się okno wpisu:
    - **Tekst oryginalny:** wpisz tekst, który chcesz zastąpić
    - **Tekst zamiennika:** wpisz, jak tekst ma być wymawiany
    - **Uwzględniaj wielkość liter:** zaznacz, jeśli ważne jest dokładne dopasowanie
    - **Tylko całe słowo:** zaznacz, jeśli nie chcesz zastępowania wewnątrz innych słów
    - **Komentarz:** opcjonalny opis wpisu
3. Naciśnij Enter albo klawiszem Tab znajdź przycisk **„OK”** i naciśnij Enter, aby zapisać wpis

**Edycja istniejącego wpisu:**

1. Zaznacz wpis na liście strzałką w dół lub w górę
2. Klawiszem Tab znajdź przycisk **„Edytuj”**; jeśli używasz myszy, możesz też dwukrotnie kliknąć wpis
3. Zmień żądane wartości
4. Naciśnij Enter albo klawiszem Tab znajdź przycisk **„OK”** i naciśnij Enter

**Usuwanie wpisu:**

1. Zaznacz wpis na liście strzałką w górę lub w dół
2. Klawiszem Tab znajdź przycisk **„Usuń”** i naciśnij Enter

**Powielanie wpisu:**

1. Zaznacz wpis, który chcesz powielić
2. Klawiszem Tab znajdź przycisk **„Powiel”** i naciśnij Enter
3. Do listy zostanie dodany nowy wpis ze skopiowanymi wartościami
4. W razie potrzeby zmień powielony wpis

**Wpisy słownika akcentów:**

Gdy wybrany jest słownik akcentów, okno wpisu ma inne pola:

- **Wpis:** słowo, temat, lista form lub czasownik ze znakami akcentu, w zapisie opisanym w [5.11](#511-słownik-akcentów-accentsjson), na przykład `kontr'o:l*` lub `ur'e:d=i<p`
- **Rodzaj wpisu:** *Słowo* (słowo, temat z `*` lub formy z `|`) albo *Czasownik* (cały temat ze znakiem `=` i klasą albo rdzeń z długim *ije*)
- **Język:** *Wszystkie języki* albo chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub angielski, jeśli wpis dotyczy tylko jednego języka; w słowniku akcentów jednego języka pole pokazuje ten język i nie można go zmienić
- **Komentarz:** opcjonalna notatka, na przykład formy, które obejmuje wpis

Pod polami wyświetla się krótkie przypomnienie znaków. Wpis jest sprawdzany według tych samych reguł, według których czyta go Laprdus: Konfigurator odrzuca wpis bez znaku akcentu, z dwoma akcentami lub z nieznaną klasą czasownika i informuje, co jest nie tak, więc do pliku nie może trafić wpis, który zostałby pominięty przy wczytywaniu. Powielanie nie zmienia tekstu wpisu.

### 5.7 Edycja słowników na Androidzie

Aplikacja na Androida ma wbudowany interfejs do zarządzania słownikami.

**Krok 1: Otwórz słowniki**

1. Otwórz aplikację Laprdus z szuflady aplikacji
2. Dotknij przycisku **„Ustawienia Laprdusa”**
3. Dotknij przycisku **„Zarządzaj słownikami”**

**Krok 2: Wybierz typ słownika**

Na górze ekranu znajduje się lista rozwijana do wyboru typu słownika:

- **Słownik główny** - do zastępowania słów i wyrażeń
- **Słownik literowania** - do wymowy znaków
- **Słownik emoji** - do zamiany emoji
- **Słownik akcentów** - do akcentu wyrazowego (zapis opisano w [5.11](#511-słownik-akcentów-accentsjson))

Dotknij listy rozwijanej i wybierz żądany typ.

**Krok 3: Dodaj nowy wpis**

1. Dotknij przycisku **„+”** (plus) w prawym dolnym rogu ekranu
2. Otworzy się ekran wpisu:
    - **Tekst oryginalny:** wpisz słowo lub wyrażenie, które chcesz zastąpić
    - **Wymowa zastępcza:** wpisz, jak ma być wymawiane
    - **Uwzględniaj wielkość liter:** włącz, jeśli ważne jest dokładne dopasowanie
    - **Tylko całe słowa:** włącz, jeśli nie chcesz zastępowania wewnątrz innych słów
    - **Komentarz (opcjonalnie):** opis wpisu (na przykład „Sieć społecznościowa”)
3. Dotknij przycisku **„Zapisz”** u dołu ekranu

Dla słownika akcentów ekran wpisu ma pola **Wpis** (słowo, temat, formy lub czasownik z akcentem, na przykład `kontr'o:l*`), **Rodzaj wpisu** (słowo lub czasownik), **Język** (wszystkie języki lub jeden z siedmiu) i **Komentarz (opcjonalnie)**, a pod nimi przypomnienie znaków. Aplikacja odrzuca nieprawidłowy wpis i pokazuje przyczynę pod polem.

**Krok 4: Edytuj istniejący wpis**

1. Znajdź wpis na liście
2. Dotknij go i wybierz **„Edytuj”**
3. Zmień żądane wartości
4. Dotknij **„Zapisz”**

**Krok 5: Usuń wpis**

1. Znajdź wpis na liście
2. Dotknij go i wybierz **„Usuń”**
3. Potwierdź usunięcie

To samo menu ma polecenie **„Duplikuj”**, które tworzy jeszcze jeden wpis taki jak ten.

**Uwaga dla użytkowników TalkBack:**

- Do nawigacji używaj standardowych gestów TalkBack
- Dotknij dwukrotnie, aby aktywować przyciski
- Dotknij wpisu dwukrotnie, aby otworzyć menu z poleceniami „Edytuj”, „Duplikuj” i „Usuń”

### 5.8 Ręczna edycja plików JSON (zaawansowane)

Ta metoda jest przeznaczona dla **zaawansowanych użytkowników**, którzy chcą bezpośrednio edytować pliki słowników JSON. Większości użytkowników zalecamy Konfigurator Laprdus (Windows) lub interfejs aplikacji na Androida.

**Zalety ręcznej edycji:**

- Szybsze zbiorcze dodawanie i edytowanie dużej liczby wpisów
- Możliwość udostępniania słowników innym użytkownikom
- Możliwość tworzenia kopii zapasowych słowników

**Krok 1: Otwórz folder słowników**

**Windows:**

1. Naciśnij Windows+R
2. Wpisz: `%APPDATA%\Laprdus`
3. Naciśnij Enter

**Linux:**

1. Otwórz menedżer plików
2. Otwórz ukryty folder `.config` w folderze domowym
3. Otwórz folder `Laprdus`
    - Albo w terminalu: `cd ~/.config/Laprdus`

**Krok 2: Otwórz lub utwórz plik**

- Jeśli plik już istnieje, otwórz go w edytorze tekstu (Windows: Notatnik, Linux: gedit, nano, vim)
- Jeśli plik nie istnieje, utwórz nowy plik tekstowy o odpowiedniej nazwie:
    - `user.json` dla słownika głównego
    - `spelling.json` dla słownika literowania
    - `emoji.json` dla słownika emoji
    - `accents.json` dla słownika akcentów (zapis opisano w [5.11](#511-słownik-akcentów-accentsjson))
    - te same nazwy z kodem języka dla słownika jednego języka, na przykład `user_sl.json` lub `accents_hr.json` (zobacz [5.1](#51-rodzaje-słowników))

**Krok 3: Zmień zawartość**

Użyj formatu JSON opisanego w poprzednich sekcjach (5.3, 5.4, 5.5). Przykład dla `user.json`:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "YouTube",
            "phoneme": "Jutjub",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Platforma wideo"
        },
        {
            "grapheme": "Google",
            "phoneme": "Gugl",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Wyszukiwarka"
        }
    ]
}
```

**WAŻNE - zasady składni JSON:**

- Wszystkie klucze i wartości tekstowe muszą być w cudzysłowach prostych `"`
- Przecinki `,` między wpisami, ALE NIE po ostatnim wpisie
- Nawiasy klamrowe `{}` wokół każdego wpisu
- Nawiasy kwadratowe `[]` wokół listy wpisów

**Krok 4: Zapisz plik**

- Plik **musisz** zapisać z **kodowaniem UTF-8** (aby obsługiwać znaki diakrytyczne, takie jak polskie i chorwackie litery)
- **Notatnik w systemie Windows:** Plik > Zapisz jako > Kodowanie: UTF-8
- **Linux:** Większość edytorów automatycznie używa UTF-8

**Krok 5: Zastosuj zmiany**

- **Windows SAPI5:** Nic nie trzeba robić: Laprdus zauważa zmieniony, nowy lub usunięty słownik przed kolejnym zdaniem programu
- **NVDA:** Nic nie trzeba robić: dodatek zauważa zmieniony, nowy lub usunięty słownik, zanim NVDA znowu się odezwie; jeśli nie słyszysz zmiany, przełącz się na inny syntezator, a potem z powrotem na Laprdusa
- **Linux:** Uruchom ponownie aplikację lub Speech Dispatcher: `systemctl --user restart speech-dispatcher`

**Uwaga:** Jeśli edytujesz słownik, gdy aplikacja na Androida jest uruchomiona, zmiany pojawią się dopiero po odświeżeniu listy lub ponownym otwarciu aplikacji.

### 5.9 Praktyczne przykłady

#### Przykład 1: Zagraniczne firmy i marki

Nazwy wielu zagranicznych firm i marek wymawia się inaczej, niż się je pisze:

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

#### Przykład 2: Skróty

Skróty, które mają być czytane litera po literze:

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
    "comment": "Skrót od Chorwacji"
}
```

```json
{
    "grapheme": "EU",
    "phoneme": "E U",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Unia Europejska"
}
```

#### Przykład 3: Terminy techniczne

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

#### Przykład 4: Imiona o nietypowej wymowie

```json
{
    "grapheme": "Sean",
    "phoneme": "Šon",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Imię irlandzkie"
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

#### Przykład 5: Zastępowanie wewnątrz słowa (wholeWord: false)

Aby zastąpić przyrostek lub przedrostek, ustaw `wholeWord` na `false`:

```json
{
    "grapheme": "tion",
    "phoneme": "šen",
    "caseSensitive": false,
    "wholeWord": false,
    "comment": "Angielski przyrostek -tion"
}
```

Dzięki temu wpisowi słowa takie jak „information” będą wymawiane z „šen” zamiast „tion”.

### 5.10 Rozwiązywanie problemów ze słownikami

#### Problem: Zmiany w słowniku nie działają

**Możliwe przyczyny i rozwiązania:**

1. **Stosowanie słowników użytkownika jest wyłączone**
    - Włącz opcję **„Stosuj słowniki użytkownika”** w Konfiguratorze Laprdus (Windows) lub w Ustawieniach Laprdusa (Android)

2. **Błąd składni w pliku JSON**
    - Sprawdź, czy wszystkie cudzysłowy są poprawnie zamknięte
    - Sprawdź, czy przecinki są we właściwych miejscach
    - Sprawdź składnię w walidatorze JSON online

3. **Plik nie został zapisany z kodowaniem UTF-8**
    - W Notatniku: Plik > Zapisz jako > Kodowanie: UTF-8
    - W innych edytorach: sprawdź ustawienia kodowania

4. **Syntezator nie został ponownie uruchomiony** (Linux; SAPI5 i NVDA same wczytują zmieniony słownik)
    - Zamknij i ponownie otwórz aplikację
    - Albo uruchom ponownie Speech Dispatcher: `systemctl --user restart speech-dispatcher`

5. **Plik jest w niewłaściwym miejscu**
    - Windows: `%APPDATA%\Laprdus\`
    - Linux: `~/.config/Laprdus/`

6. **Wpis jest w pliku innego języka**
    - Wpis w `user_sl.json` działa tylko wtedy, gdy Laprdus mówi po słoweńsku, a wpis w `user_en.json` wtedy, gdy mówi po angielsku w dowolnej z trzech odmian wymowy; wpisy dla wszystkich języków należą do `user.json`
    - W Konfiguratorze sprawdź listę Język obok typu słownika

#### Problem: Słowo jest zastępowane w niewłaściwych miejscach

**Rozwiązanie:** Włącz opcję **„Tylko całe słowo”** dla wpisu, który powoduje problem, albo ręcznie ustaw `wholeWord: true` dla tego wpisu w pliku konfiguracyjnym

Przykład problemu: wpis dla „TV” zastępuje także część słowa „Latvija”, ponieważ zawiera ono „TV”.

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "wholeWord": true
}
```

#### Problem: Zastępowanie nie działa dla wielkich lub małych liter

**Rozwiązanie:** Sprawdź opcję **„Uwzględniaj wielkość liter”** dla wpisu, który powoduje problem, albo sprawdź wartość `caseSensitive` tego wpisu w pliku konfiguracyjnym

- Aby zastępować niezależnie od wielkości liter: `caseSensitive: false`, czyli opcja wyłączona
- Aby zastępować tylko przy dokładnym dopasowaniu: `caseSensitive: true`, czyli opcja włączona

#### Problem: Błąd składni JSON

Częste błędy w formacie JSON:

**Brakujący przecinek:**

```json
// ŹLE:
{
    "grapheme": "test"
    "phoneme": "test"
}

// DOBRZE:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

**Przecinek po ostatnim elemencie:**

```json
// ŹLE:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" },
    ]
}

// DOBRZE:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" }
    ]
}
```

**Brakujące nawiasy klamrowe:**

```json
// ŹLE:
"grapheme": "test",
"phoneme": "test"

// DOBRZE:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

#### Problem: Emoji nie są czytane

**Rozwiązanie:** Sprawdź, czy czytanie emoji jest włączone

1. Otwórz Konfigurator Laprdus lub ustawienia na Androidzie
2. Znajdź opcję „Czytaj emoji” („Odczytuj emoji” na Androidzie)
3. Włącz tę opcję
4. Zapisz ustawienia

---

### 5.11 Słownik akcentów (accents.json)

Głosy formantowe (Zvonko, Stojan, Mirsad i głosy śpiewające) same ustalają miejsce akcentu oraz długość i ton każdego słowa: najpierw ze znaków akcentu w tekście, potem z wbudowanego leksykonu, następnie według reguł dla końcówek i rodzajów słów (zapożyczenia i wyrazy pochodne z długą ostatnią sylabą tematu, czasowniki z przedrostkiem, czasowniki na -ovati), a jeśli nic nie pasuje, akcent pada na pierwszą sylabę. Słowo, które wychodzi źle, możesz poprawić w słowniku akcentów, i to nie tylko w jednej formie: wpis może obejmować cały temat, listę form albo cały czasownik ze wszystkimi osobami i czasami. Głosy nagrane (Josip i głosy pochodne) ustalają akcent w ten sam sposób i korzystają z tego samego słownika; słownik dotyczy wybranego języka, niezależnie od tego, który głos mówi.

Plik `accents.json` znajduje się obok pozostałych słowników (`%APPDATA%\Laprdus` w systemie Windows, `~/.config/Laprdus` w systemie Linux) i jest wczytywany razem z nimi, gdy słowniki użytkownika są włączone. Jest wczytywany raz, przy uruchomieniu i po zmianie pliku, więc w ogóle nie spowalnia mowy. Słownik akcentów jednego języka (`accents_sl.json`, `accents_hr.json` ...) zawiera wpisy tego języka bez pola `language`; wpis, który w nim wskazuje inny język, jest pomijany. Dla tego samego słowa lub czasownika wpis z pliku języka wygrywa z wpisem w `accents.json`.

#### Zapis

Wpisy zapisuje się w notacji wbudowanego leksykonu:

| Znak | Znaczenie |
|------|----------|
| `'` | przed akcentowaną samogłoską (lub sylabotwórczym r); ton jest wybierany automatycznie |
| `^` | przed akcentowaną samogłoską: akcent opadający |
| `/` | przed akcentowaną samogłoską: akcent wznoszący |
| `:` | po długiej samogłosce |
| `*` | na końcu: temat, który obejmuje też formy dłuższe o najwyżej trzy litery (kontróla, kontróle, kontrólom) |
| `\|` | `osnova\|nastavak\|nastavak` (temat, a po nim końcówki): po jednej dokładnej formie dla każdej końcówki; pusta końcówka oznacza sam temat |

Przykładowy plik:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "kontr'o:l*", "comment": "kontróla, kontróle, kontrólom" },
        { "word": "sign'a:l|a|u|om|e|i|ima", "comment": "signála, signálu...; sìgnal pozostaje bez zmian" },
        { "word": "p^oruk*", "comment": "pȍruka: akcent opadający na pierwszej sylabie" },
        { "word": "dir'ektor*", "language": "sr", "comment": "tylko po serbsku, dowolnym głosem" },
        { "verb": "ur'e:d=i<p", "comment": "uréditi, urédim, urédio, uređen" },
        { "verb": "dijel:i", "comment": "podijeliti, raspodijeliti, podijelim, podijeljen" }
    ]
}
```

- `word`: słowo, temat (`*`) lub lista form (`|`).
- `verb`: czasownik. Zapisz cały temat z akcentem bezokolicznika, znak `=` i klasę: `i` dla czasowników na -iti/-im, `a` dla -ati/-am, `u` dla -nuti/-nem, `t` dla -ati z innym tematem w czasie teraźniejszym i `e` dla tego tematu (`pok'a:z=t` i `pok'a:ž=e`). Po klasie mogą stać oznaczenia: `<` przesuwa akcent o jedną sylabę wstecz w czasie teraźniejszym, `p` także w imiesłowie biernym (tak mówią Stojan i Mirsad; Zvonko zachowuje akcent bezokolicznika), a `n` oznacza tryb rozkazujący identyczny z formą rzeczownika (potvrdi, uredi), który dlatego jest czytany jako czasownik tylko na początku zdania. Czasownik z długim *ije* w rdzeniu zapisuje się jako `korijen:vrsta` (rdzeń:klasa) i obowiązuje on z każdym przedrostkiem.
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` lub `en` ogranicza wpis do tego języka (`en` to angielski we wszystkich trzech odmianach wymowy, `en_us`, `en_gb` i `en_au` tylko w jednej z nich), niezależnie od tego, który głos mówi; bez tego pola wpis dotyczy wszystkich języków oprócz hiszpańskiego i angielskiego (słoweńskiego i polskiego wtedy, gdy da się go odczytać w ich zapisie), które używają tylko wpisów, w których są podane (w hiszpańskim tylko słowa, z jednym apostrofem przed akcentowaną samogłoską: `v'ideo`). Wpis słoweński zapisuje się w notacji słowników słoweńskich (`mésto`, `člôvek`, `p'əs`, `d'é:la*`): akut oznacza długą akcentowaną samogłoskę (zamknięte é, ó), cyrkumfleks długie otwarte ê, ô, grawis krótką akcentowaną samogłoskę, `ə` szwę, a `w` głoskę l wymawianą jak u (bíw). Wpis polski jest zawsze słowem (w języku polskim nie ma wpisów czasowników) i zapisuje się go we własnej notacji: `'` przed akcentowaną samogłoską (`matem'atyka`, `men'u`); `-` między dwiema literami oznaczającymi dwie głoski tam, gdzie reguły odczytałyby jedną (`mar-znąć`: r i z, a nie rz; `pod-ziemny`; `s-inus`: s, a nie ś; `ne-utralny`: dwie samogłoski, a nie dwugłoska); pisownia, znak równości i wymowa, gdy litery czyta się inaczej, niż są zapisane (`jury=ż'iri`); `*` na końcu sprawia, że wpis jest tematem dla każdego słowa zaczynającego się od tych liter (`mar-zn*`: marznąć, marzniesz). Wpisy angielskie opisano niżej.
- `comment`: notatka dla ciebie; Laprdus jej nie czyta.

Dokładna forma ma pierwszeństwo przed tematem, dłuższy temat przed krótszym, a twój wpis przed wbudowanym. Znaki akcentu zapisane w samym tekście albo w zamienniku słownika głównego (`telèfon`) mają pierwszeństwo przed wszystkim.

Nieprawidłowy wpis (bez znaku akcentu, z dwoma akcentami, z nieznaną literą lub nieznaną klasą czasownika) jest pomijany, a pozostałe obowiązują. W wierszu poleceń `laprdus -w` wyświetla, ile wpisów zaakceptowano i co było nie tak z pierwszym odrzuconym; dodatek do NVDA zapisuje to w swoim dzienniku. Wynik możesz od razu usłyszeć:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**Angielski.** Angielski poprawia się wpisami dla całych słów, w `accents_en.json` lub z polem `language`; czasowniki, tematy i listy form nie dotyczą angielskiego. Wpis angielski to słowo, znak `=` i jego wymowa, po jednym znaku na każdą głoskę, z `'` przed akcentowaną samogłoską i `%` przed samogłoską z akcentem pobocznym. Samogłoski nazywają się od słów zbiorów leksykalnych J. C. Wellsa (*Accents of English*, 1982), dzięki czemu jeden wpis służy wszystkim trzem odmianom wymowy: Laprdus tworzy z niego samogłoski każdej odmiany, a `r` zapisane tam, gdzie ma je angielski amerykański, w brytyjskim i australijskim nie jest wymawiane, gdy nie następuje po nim samogłoska. START zapisuje się jako `Ar`, NORTH i FORCE jako `Or`, NURSE jako `3r`, a końcówkę słowa *letter* jako `@r`. Wpis bez `'` albo ze znakiem, którego notacja nie zna, jest pomijany; wpisu możesz posłuchać poleceniem `laprdus -L en-US "tomato"`. Słowo, którego odmiany wymowy różnią się w sposób, którego zbiory nie obejmują, dostaje wpis dla jednej odmiany:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "tomato=t@m'Ato", "language": "en", "comment": "PALM, jak w angielskim brytyjskim i australijskim" },
        { "word": "tomato=t@m'eto", "language": "en_us", "comment": "FACE w angielskim amerykańskim" }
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

**Edycja:** słownik akcentów edytuje się tak jak inne słowniki: w Konfiguratorze Laprdus w systemie Windows (przycisk **Słowniki...**, typ słownika *Słownik akcentów*, zobacz [5.6](#56-edycja-słowników-w-systemie-windows-konfigurator-laprdus)), w aplikacji na Androida ([5.7](#57-edycja-słowników-na-androidzie)) oraz w aplikacji na iPhone'a, iPada i Maca (karta Słowniki, typ *Słownik akcentów*). Każdy wpis ma pola Wpis, Rodzaj wpisu (słowo lub czasownik), Język i Komentarz, a edytor sprawdza go według tych samych reguł, według których czyta go Laprdus, więc nieprawidłowego wpisu nie da się zapisać. Plik nadal możesz edytować ręcznie ([5.8](#58-ręczna-edycja-plików-json-zaawansowane)); aplikacje na Androida i urządzenia Apple czytają go z tego samego folderu co inne słowniki, gdy słowniki użytkownika są włączone.

## 6. Głosy

### 6.1 Dostępne głosy

Laprdus zawiera siedemnaście głosów - jeden podstawowy, trzy pochodne, trzy formantowe i dziesięć śpiewających. **Głos mówi w tych językach, w których ma nazwę.** Głosy formantowe Zvonko, Stojan i Mirsad mówią we wszystkich siedmiu językach, po angielsku w każdej z trzech odmian wymowy, i w każdym mają własną nazwę (kolumna „Języki i nazwy”), głosy śpiewające mówią we wszystkich oprócz hiszpańskiego i angielskiego pod tymi samymi nazwami, a głosy podstawowe i pochodne po chorwacku, serbsku i bośniacku; gdy od głosu zażąda się języka, w którym nie mówi (tekst słoweński, polski, hiszpański lub angielski przy głosie Josip), ten tekst czyta Zvonko. Głos określa tylko brzmienie; język (chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub angielski) określa reguły wymowy, słownik akcentów, słowa oznaczające liczby (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) i nazwy liter przy literowaniu, a wybiera się go niezależnie od głosu, na każdej platformie w inny sposób (zobacz [6.3](#63-wybór-głosu)). *Język rodzimy* w tabeli to język, w którym głos mówi, gdy nie zażądano innego. **Domyślnym głosem jest Zvonko**, na wszystkich platformach i dla wszystkich języków. Identyfikator głosu (w kolumnie Identyfikator) jest taki sam w każdym języku i celowo zapisany bez znaków diakrytycznych, aby głosy bezpiecznie rejestrowały się na każdej platformie; identyfikatory z wcześniejszych wersji (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) nadal działają w zapisanych ustawieniach i skryptach. Głos Vlado z wcześniejszych wersji został usunięty: tam, gdzie był wybrany (`vlado`), mówi Josip.

| Głos | Identyfikator | Rodzaj | Język rodzimy | Języki i nazwy | Opis |
|------|--------|-------|---------------|------|------|
| **Josip** | `josip` | Podstawowy | Chorwacki | chorwacki, serbski, bośniacki | Głos męski o normalnej wysokości. |
| **Detence** | `detence` | Pochodny | Chorwacki | chorwacki, serbski, bośniacki | Głos dziecka. Pochodzi od głosu Josip, ma podwyższoną wysokość. |
| **Baba** | `baba` | Pochodny | Chorwacki | chorwacki, serbski, bośniacki | Głos starszej kobiety. Pochodzi od głosu Josip, ma lekko podwyższoną wysokość. |
| **Đedo** | `djedo` | Pochodny | Serbski | chorwacki, serbski, bośniacki | Głos starszego mężczyzny. Pochodzi od głosu Josip, ma obniżoną wysokość. |
| **Zvonko** | `zvonko` | Formantowy | Chorwacki | chorwacki *Zvonko*, serbski *Milorad*, bośniacki *Senad*, słoweński *Boštjan*, polski *Janusz*, hiszpański *Mateo*, angielski *Michael* | Głos męski. Mowa jest generowana według reguł, bez nagrań. Głos domyślny. |
| **Stojan** | `stojan` | Formantowy | Serbski | chorwacki *Krešimir*, serbski *Stojan*, bośniacki *Enes*, słoweński *Matjaž*, polski *Franciszek*, hiszpański *Gabriel*, angielski *John* | Głos męski, głębszy i ciemniejszy. Mowa jest generowana według reguł, bez nagrań. |
| **Mirsad** | `mirsad` | Formantowy | Bośniacki | chorwacki *Ante*, serbski *Aleksandar*, bośniacki *Mirsad*, słoweński *Jernej*, polski *Piotr*, hiszpański *Rafael*, angielski *Chris* | Głos męski, wyższy i bardziej melodyjny. Mowa jest generowana według reguł, bez nagrań. |
| **Orguljaš - Vila Velebita** | `orguljas` | Śpiewający | Chorwacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Zvonko przy organach: śpiewa *Vila Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Śpiewający | Chorwacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Zvonko jako cała klapa: śpiewa *Vila Velebita*. |
| **Lika Velebit** | `lika_velebit` | Śpiewający | Chorwacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Zvonko śpiewa własnym głosem, na własnej wysokości: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Śpiewający | Serbski | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Stojan jako trąbka: śpiewa *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Śpiewający | Serbski | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Stojan jako akordeon: śpiewa *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Śpiewający | Serbski | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Stojan śpiewa własnym głosem: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Śpiewający | Bośniacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Mirsad śpiewa sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Śpiewający | Bośniacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Mirsad jako saz: śpiewa *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Śpiewający | Bośniacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Mirsad śpiewa własnym głosem: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Śpiewający | Chorwacki | we wszystkich oprócz hiszpańskiego i angielskiego, ta sama nazwa | Zvonko śpiewa bećarac własnym głosem: każdy dziesięciozgłoskowy dwuwiersz pasuje do melodii. |

### 6.2 Głosy podstawowe i pochodne

**Głos podstawowy** (Josip) korzysta z fizycznych nagrań fonemów: prawdziwych nagrań dźwiękowych lektora.

**Głosy pochodne** (Detence, Baba, Đedo) korzystają z tych samych nagrań co głos podstawowy, ale ze zmienioną wysokością:

- **Detence** używa fonemów Josipa z wysokością 1,5x (wyższy głos)
- **Baba** używa fonemów Josipa z wysokością 1,2x (nieco wyższy głos)
- **Đedo** używa fonemów Josipa z wysokością 0,75x (niższy głos)

Głosy podstawowe i pochodne mówią po chorwacku, serbsku i bośniacku: Josip po serbsku mówi *hiljada* i literuje *lje*, Đedo po chorwacku mówi *tisuća* i *elj*. Nie są przeznaczone do słoweńskiego, polskiego, hiszpańskiego ani angielskiego: gdy wybrany jest jeden z tych języków, zamiast nich mówi Zvonko (po słoweńsku Boštjan, po polsku Janusz, po hiszpańsku Mateo, po angielsku Michael).

**Głosy formantowe** (Zvonko, Stojan, Mirsad) nie korzystają z nagrań. Mowa jest w całości obliczana według reguł, jak w klasycznych syntezatorach formantowych: z tekstu ustalane są głoski, akcent i intonacja zdania, a następnie dźwięk generuje syntezator formantowy. Dzięki temu te głosy:

- nie potrzebują plików z danymi głosu
- pozostają czyste i zrozumiałe przy bardzo dużych szybkościach, ponieważ szybkość i wysokość nie powstają przez późniejszą obróbkę dźwięku
- mają intonację zdania (stwierdzenie, pytanie, przecinek, wykrzyknienie)
- wymawiają liczby, jak wszystkie głosy, zgodnie z wybranym językiem (chorwacki: *tisuća*, *milijun*; serbski: *hiljada*, *milion*, *dvesta*; bośniacki: *hiljada*, *milion*, *dvjesto*; słoweński: *tisoč*, *milijon*, *enaindvajset*; polski: *tysiąc*, *milion*, *dwadzieścia jeden*; hiszpański: *mil*, *millón*, *veintiuno*; angielski: *thousand*, *million*, a w brytyjskim i australijskim *one hundred and five*)

Jeśli głos formantowy zaakcentuje słowo na niewłaściwej sylabie, możesz ustawić akcent w słowniku wymowy zwykłymi znakami akcentu, na przykład `telèfon`, `gláva`, `kȕća` lub `grȃd`.

**Głosy śpiewające** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit i Bećarac głosem Zvonka; Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska i Solunac głosem Stojana; Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu i Sarajevo Bembaša głosem Mirsada) to głosy formantowe, które tekst śpiewają zamiast go mówić, tak jak robiły to głosy śpiewające klasycznych syntezatorów i komputerów stacjonarnych. Każda sylaba dostaje jedną nutę pieśni ludowej (głosy Zvonka śpiewają *Vila Velebita*, głosy Stojana *Kreće se lađa francuska*, a głosy Mirsada *Kad ja pođoh na Bembašu*), w tym z ich pięciu języków (chorwacki, serbski, bośniacki, słoweński, polski), który jest wybrany; pierwsza zwrotka pieśni dokładnie pasuje do melodii, a każdy inny tekst jest śpiewany na tę samą melodię, sylaba po sylabie, od początku z każdym nowym zdaniem, które wyśle program. Szybkość mowy ustala tempo, wysokość transponuje pieśń, a intonacja ustala głębokość wibrata (0% je wyłącza). Zamiast krtani każdy głos ma swój „instrument”: organy z pogłosem kościoła, klapę z kilku głosów z basem o oktawę niżej, trąbkę, dwa stroiki akordeonu nastrojone w odstępie kilku centów, głos śpiewaka sevdah z szerokim wibratem i saz z tremolem. Lika Velebit, Solunac i Sarajevo Bembaša śpiewają zwykłymi głosami Zvonka, Stojana i Mirsada, bez instrumentu i pogłosu, a ich pieśń jest transponowana do wysokości, na której zwykle mówią.

### 6.3 Wybór głosu

#### Windows SAPI5

SAPI5 oferuje każdy głos Laprdus raz dla każdego języka, w którym mówi, łącznie 89 głosów, a nazwa każdego z nich to Laprdus, nazwa głosu w danym języku i nazwa języka: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Janusz - Polish (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian i tak dalej. Głos SAPI5 określa zarówno głos, jak i język; Konfigurator Laprdus nie ma wyboru głosu, a jego ustawienia dotyczą wszystkich głosów. Domyślnym głosem jest Zvonko.

1. Otwórz Panel sterowania
2. Wybierz „Ułatwienia dostępu” > „Rozpoznawanie mowy” > „Zamiana tekstu na mowę”
3. Na liście rozwijanej „Wybór głosu” wybierz żądany głos i język, na przykład Laprdus Janusz - Polish lub Laprdus Krešimir - Croatian
4. Kliknij „Zastosuj”

#### NVDA

W NVDA głos i język wybierasz osobno (zobacz [3.3](#33-ustawienia-nvda)); lista głosów pokazuje głosy wybranego języka, pod nazwami, jakie w nim mają. Domyślnym głosem jest Zvonko.

**Metoda 1: Ustawienia mowy**

1. Otwórz menu NVDA (NVDA+N)
2. Wybierz Ustawienia > Ustawienia... > Mowa
3. Na liście rozwijanej „Język” wybierz chorwacki, serbski, bośniacki, słoweński, polski, hiszpański lub jedną z trzech odmian angielskiego (English (United States), English (United Kingdom), English (Australia))
4. Na liście rozwijanej „Głos” wybierz żądany głos (głosy tego języka: 17 w chorwackim, serbskim i bośniackim, 13 w słoweńskim i w polskim, 3 w hiszpańskim i po 3 w każdej odmianie angielskiego)
5. Naciśnij „OK” lub „Zastosuj”

**Metoda 2: Pierścień ustawień syntezatora**

1. Naciskaj Ctrl+NVDA+strzałka w lewo lub w prawo, aż dojdziesz do ustawienia „Głos” lub „Język”, a następnie strzałką w górę lub w dół zmień wartość
2. Albo naciśnij Ctrl+NVDA+V, aby otworzyć okno ustawień głosu

Jeśli włączona jest opcja NVDA „Automatycznie zmieniaj język, gdy wspierane”, Laprdus sam przełącza się między chorwackim, serbskim, bośniackim, słoweńskim, polskim, hiszpańskim i trzema odmianami angielskiego zgodnie z językiem tekstu, nie zmieniając głosu; jeśli głos nie mówi w tym języku, ten tekst czyta Zvonko.

#### Linux (Speech Dispatcher)

Speech Dispatcher wyświetla każdy głos dla każdego języka, w którym mówi, pod nazwą, jaką ma w tym języku (Stojan figuruje pod chorwackim jako Krešimir), a głos można wybrać dowolną z jego nazw. Język żądania (`-l`) określa język, a głos (`-y`) pozostaje tym, który wybrano; gdy nie wybrano głosu, mówi Zvonko, w każdym języku. Angielski to trzy języki, `en-US`, `en-GB` i `en-AU`; samo `-l en` to angielski ustawiony jako `english` w sekcji `voice` pliku `settings.json`, w przeciwnym razie wymowa regionu systemu, jeśli są to Stany Zjednoczone, Wielka Brytania lub Australia, a jeśli nie, angielski amerykański. Głosy symboliczne są takie same dla wszystkich języków: MALE1 to Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; w słoweńskim, polskim, hiszpańskim i angielskim, w których głosy nagrane nie mówią, zamiast nich mówi Zvonko.

```bash
# Wyświetl dostępne głosy
spd-say -o laprdus -L

# Użyj określonego głosu (mówi w swoim języku rodzimym)
spd-say -o laprdus -y Josip "Tekst na hrvatskom"
spd-say -o laprdus -y Đedo "Tekst na srpskom"

# Głos w innym języku, w którym mówi
spd-say -o laprdus -l sr -y Zvonko "Zvonko govori srpski"
spd-say -o laprdus -l hr -y Đedo "Đedo govori hrvatski"
spd-say -o laprdus -l bs "Zvonko govori bosanski"
spd-say -o laprdus -l sl "Zvonko govori slovensko"
spd-say -o laprdus -l pl "Zvonko mówi po polsku"
spd-say -o laprdus -l en-GB -y John "John speaks British English"
```

Aby na stałe zmienić głos w czytniku ekranu Orca:

1. Otwórz ustawienia Orki (Insert+Spacja)
2. Na karcie „Voice” wybierz żądany głos z listy rozwijanej; język, którego żąda Orca, określa, w jakim języku głos mówi

#### Android

Laprdus udostępnia systemowi każdy głos pod każdym językiem, w którym mówi (89 głosów systemowych: Josip i głosy od niego pochodzące nie są dostępne pod słoweńskim, polskim, hiszpańskim i angielskim, a głosy śpiewające pod hiszpańskim i angielskim). Język, którego żąda TalkBack lub inna aplikacja, określa język, a głos pozostaje tym wybranym w aplikacji (jeśli nie mówi w tym języku, mówi Zvonko); domyślny jest Zvonko.

1. Otwórz aplikację Laprdus
2. Dotknij „Ustawienia Laprdusa”
3. W sekcji „Głos” dotknij listy rozwijanej **„Głos”**
4. Wybierz z listy żądany głos (lista pokazuje głosy języka mowy, pod nazwami, jakie w nim mają; wybór języka, w którym głos nie mówi, przełącza go na Zvonka)
5. W menu **„Język”** wybierz język mowy w samej aplikacji; gdy włączona jest opcja „Wymuś język”, ten język jest używany także wtedy, gdy aplikacje żądają innego

Aby zmienić domyślny głos w systemie:

1. Otwórz Ustawienia > Ułatwienia dostępu > Zamiana tekstu na mowę
2. Dotknij ikony koła zębatego obok „Laprdus TTS”
3. Wybierz żądany głos

#### Apple (iPhone, iPad i Mac)

W Treści mówionej (iOS: Ustawienia > Dostępność > Treść mówiona > Głosy; macOS: Ustawienia systemowe > Dostępność > Treść mówiona > Głos systemowy > Zarządzaj głosami) oraz w ustawieniach głosu VoiceOver każdy głos Laprdus jest wymieniony pod każdym językiem, w którym mówi, pod nazwą, jaką ma w tym języku; wybrana pozycja określa zarówno głos, jak i język. W aplikacji Laprdus menu „Język” wybiera język mowy w samej aplikacji, a menu „Głos” – głos spośród głosów tego języka. Domyślnym głosem jest Zvonko.

---

## 7. Rozwiązywanie problemów

### 7.1 Częste problemy

#### Brak dźwięku

1. Sprawdź, czy Laprdus jest wybrany jako aktywny syntezator
2. Sprawdź, czy głośność nie jest ustawiona na 0
3. Sprawdź głośność systemową komputera
4. Uruchom ponownie używany program

#### Mowa jest za szybka lub za wolna

Zmień szybkość mowy:

- W NVDA: NVDA+N > Ustawienia > Ustawienia... > Mowa > Prędkość
- Na Androidzie: otwórz aplikację Laprdus i przesuń suwak szybkości w Ustawieniach Laprdusa
- W programie wiersza poleceń: użyj opcji `-r`

#### NVDA nie znajduje Laprdusa

1. Sprawdź, czy dodatek jest poprawnie zainstalowany (menu NVDA > Narzędzia > Add-on Store...)
2. Uruchom ponownie NVDA
3. Sprawdź, czy dodatek nie jest wyłączony

#### Speech Dispatcher nie działa w systemie Linux

1. Sprawdź, czy moduł Laprdus jest zainstalowany:

        spd-say -O

2. Sprawdź konfigurację:

        grep laprdus /etc/speech-dispatcher/speechd.conf

3. Uruchom ponownie Speech Dispatcher:

        systemctl --user restart speech-dispatcher

### 7.2 Dzienniki diagnostyczne

#### Dodatek do NVDA

Aby włączyć dzienniki diagnostyczne dodatku do NVDA:

1. Utwórz pusty plik o nazwie `laprdus_debug` w folderze plików tymczasowych
    - Windows: `%TEMP%\laprdus_debug`
2. Uruchom ponownie NVDA
3. Dzienniki są zapisywane w pliku `%TEMP%\laprdus_debug.log`

Dziennik zawiera początek każdego tekstu, który NVDA wypowiada, i każdy znak, który literuje, więc może zawierać dane osobowe: wiadomości, imiona i nazwiska, adresy. Przeczytaj go, zanim komukolwiek go wyślesz, usuń z niego to, co prywatne, i wyślij go e-mailem, zamiast dołączać go do publicznego zgłoszenia. Gdy skończysz, usuń pliki `laprdus_debug` i `laprdus_debug.log` i uruchom ponownie NVDA.

#### Linux

Użyj opcji `-w`, aby uzyskać szczegółowe komunikaty:

```bash
laprdus -w "Test"
```

### 7.3 Kontakt i pomoc

Pomoc i wsparcie:

- **E-mail:** hrvojekatic@gmail.com
- **Strona internetowa:** https://hrvojekatic.com/laprdus
- **Kod źródłowy:** https://github.com/hkatic/laprdus

Zgłaszając problem, podaj:

- wersję Laprdusa
- swój system operacyjny
- używany czytnik ekranu (jeśli dotyczy)
- opis problemu
- kroki prowadzące do wystąpienia problemu

Nie umieszczaj w publicznym zgłoszeniu danych osobowych, ani swoich, ani nikogo innego.

---

Ostatnia aktualizacja: listopad 2026.

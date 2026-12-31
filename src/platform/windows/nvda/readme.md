# Laprdus - User Guide

Version 2.0

---

## Contents

1. [Introduction](#1-introduction)
    - [1.1 What is Laprdus?](#11-what-is-laprdus)
    - [1.2 Who is Laprdus for?](#12-who-is-laprdus-for)
    - [1.3 Supported platforms](#13-supported-platforms)
    - [1.4 Features](#14-features)
2. [Installation](#2-installation)
    - [2.1 Windows SAPI5](#21-windows-sapi5)
    - [2.2 NVDA add-on](#22-nvda-add-on)
    - [2.3 Linux](#23-linux)
    - [2.4 Android](#24-android)
3. [Usage](#3-usage)
    - [3.1 Basic usage](#31-basic-usage)
    - [3.2 Command line (Linux and Windows)](#32-command-line-linux-and-windows)
    - [3.3 NVDA settings](#33-nvda-settings)
    - [3.4 Android app](#34-android-app)
4. [Settings](#4-settings)
    - [4.1 Speech rate](#41-speech-rate)
    - [4.2 Pitch](#42-pitch)
    - [4.3 Volume](#43-volume)
    - [4.4 Pauses](#44-pauses)
    - [4.5 How numbers are read](#45-how-numbers-are-read)
    - [4.6 Inflection](#46-inflection)
    - [4.7 Spelling](#47-spelling)
    - [4.8 Laprdus Configurator (Windows)](#48-laprdus-configurator-windows)
    - [4.9 Voice quality](#49-voice-quality)
    - [4.10 Voice tags](#410-voice-tags)
    - [4.11 SSML](#411-ssml)
5. [Dictionaries](#5-dictionaries)
    - [5.1 Types of dictionaries](#51-types-of-dictionaries)
    - [5.2 Dictionary file locations](#52-dictionary-file-locations)
    - [5.3 Main dictionary (user.json)](#53-main-dictionary-userjson)
    - [5.4 Spelling dictionary (spelling.json)](#54-spelling-dictionary-spellingjson)
    - [5.5 Emoji dictionary (emoji.json)](#55-emoji-dictionary-emojijson)
    - [5.6 Editing dictionaries on Windows](#56-editing-dictionaries-on-windows-laprdus-configurator)
    - [5.7 Editing dictionaries on Android](#57-editing-dictionaries-on-android)
    - [5.8 Editing JSON files by hand](#58-editing-json-files-by-hand-advanced)
    - [5.9 Practical examples](#59-practical-examples)
    - [5.10 Troubleshooting dictionaries](#510-troubleshooting-dictionaries)
    - [5.11 Accent dictionary (accents.json)](#511-accent-dictionary-accentsjson)
6. [Voices](#6-voices)
    - [6.1 Available voices](#61-available-voices)
    - [6.2 Base and derived voices](#62-base-and-derived-voices)
    - [6.3 Choosing a voice](#63-choosing-a-voice)
7. [Troubleshooting](#7-troubleshooting)
    - [7.1 Common problems](#71-common-problems)
    - [7.2 Diagnostic logs](#72-diagnostic-logs)
    - [7.3 Contact and support](#73-contact-and-support)

---

## 1. Introduction

### 1.1 What is Laprdus?

Laprdus is a text-to-speech (TTS) synthesizer for Croatian, Serbian, Bosnian, Slovenian, Polish, Latin American Spanish and English. Its original voices use concatenative synthesis, joining prerecorded phoneme units to produce speech, while its formant voices compute speech entirely by rule, with no recordings. The formant voices speak all seven languages, each under a name of its own in every language, and the original voices speak Croatian, Serbian and Bosnian. English is spoken in three reference accents, each with pronunciation rules, sounds and intonation of its own: American (General American), British (Standard Southern British) and Australian (General Australian). Although it doesn't reach the quality of modern neural TTS systems, Laprdus offers high performance and minimal memory use.

Laprdus was developed to give screen reader users simple, fast access to computers and mobile devices in their native language, free of charge.

Laprdus started as my personal hobby project and is also meant to be experimental, which lets me see how far I can take it.

### 1.2 Who is Laprdus for?

Laprdus isn't for everyone. It's a good choice if you enjoy the nostalgic sound of the retro speech synthesizers of the 1980s and 1990s.

It may not suit you if you're used to the high voice quality of modern synthesizers that use artificial intelligence and neural networks. However, Laprdus could be ideal if performance and minimal resource use matter more to you than voice quality.

In short: modern synthesizers offer quality at the cost of resources; Laprdus offers performance at the cost of quality.

### 1.3 Supported platforms

Laprdus is available on the following platforms:

- **Windows 7 (with Service Pack 1), 8, 8.1, 10 and 11** - through the Microsoft SAPI5 standard, so you can use Laprdus in any program that supports Windows speech, including screen readers such as Narrator, NVDA and JAWS
- **Direct integration with the NVDA screen reader** - also available as a separate add-on for NVDA, the free Windows screen reader; the last NVDA for Windows 7 and 8 is 2023.3 and for Windows 8.1 it is 2025.3, and the add-on works with both
- **Linux** - through Speech Dispatcher for the Orca screen reader, as an add-on for the Linda screen reader, and as a command-line program
- **Android** - as a built-in speech synthesizer for Android devices

### 1.4 Features

Laprdus offers the following features:

- Speech in Croatian, Serbian, Bosnian, Slovenian, Polish, Latin American Spanish and English (Latin and Cyrillic scripts are supported; English in American, British and Australian pronunciation)
- Seventeen voices (one base, three derived, three formant and ten singing): the formant voices speak all seven languages (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish and English), under a name of their own in each, the singing voices all but Spanish and English, and the base and derived voices Croatian, Serbian and Bosnian; you choose the language separately from the voice
- Adjustable speech rate
- Adjustable pitch
- Adjustable volume
- Voice quality (head size, breathiness, roughness, brightness), and bass, midrange and treble
- Sliders in percent: 50% is the normal value, and the screen reader says the same percentage you see
- Natural intonation that follows punctuation
- Numbers read in full or digit by digit
- Adjustable pause length for different punctuation marks and between words
- Voice tags in the text that change the rate, pitch or voice, and support for SSML
- User dictionaries for customizing the pronunciation of words, phrases, symbols and emoji

---

## 2. Installation

### 2.1 Windows SAPI5

To install Laprdus on Windows, follow these steps:

#### Step 1: Download

1. Go to the official Laprdus website: https://hrvojekatic.com/laprdus
2. Find the download section and click the link for Windows SAPI5
3. Download the installer (the file named `Laprdus_SAPI5_Setup.exe`)
4. The file is saved in your Downloads folder

#### Step 2: Run the installer

1. Open File Explorer (Windows+E)
2. Use the Down Arrow key to find the Downloads folder and press Enter to open it
3. Find the Laprdus installer you downloaded (the file named `Laprdus_SAPI5_Setup.exe`)
4. **Recommended:** Press the Applications key or Shift+F10 on the file, then select "Run as administrator"
    - Alternatively: Press Enter to run it normally
5. If a User Account Control (UAC) window appears, select "Yes"

#### Step 3: Installation process

1. Use the Down Arrow key to select the setup language and press Enter
2. Choose the installation location (default: `C:\Program Files\Laprdus`), then press Tab to select "Next" and press Enter
3. If you want a desktop icon for the Laprdus Configurator, press Spacebar to select "Create desktop shortcut". Then press Tab to find "Next" and press Enter.
4. Press Tab to find "Install", press Enter and wait for the installation to finish
5. When the installation is complete, press Enter on "Finish" to close the installer

#### Step 4: Verify the installation

1. Open Control Panel:
    - Press the Windows key
    - Type "Control Panel" and press Enter
2. Select "Ease of Access" > "Speech Recognition"
3. Press Tab to find "Text to Speech" and press Enter
4. In the "Voice selection" drop-down list, you should see the Laprdus voices, one for every voice in every language it speaks, for example:
    - Laprdus Zvonko - Croatian
    - Laprdus Krešimir - Croatian
    - Laprdus Milorad - Serbian
    - Laprdus Boštjan - Slovenian
    - Laprdus Janusz - Polish
    - Laprdus Mateo - Spanish
    - Laprdus Michael - English (United Kingdom)

    There are 89 of them: Zvonko, Stojan and Mirsad in Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish and each of the three Englishes, the ten singing voices in all but Spanish and English, and Josip, Detence, Baba and Đedo in Croatian, Serbian and Bosnian. Zvonko, Stojan and Mirsad have a name of their own in each language, so Krešimir is Stojan speaking Croatian, Boštjan is Zvonko speaking Slovenian, Janusz is Zvonko speaking Polish, and Michael, John and Chris are Zvonko, Stojan and Mirsad speaking English (see [6.1](#61-available-voices)). The SAPI5 voice you choose sets both the voice and the language. During installation, upgrade and repair, the installer removes the voices registered by earlier versions (one for each language, and before that one for each Laprdus voice); if Windows' default voice was one of them, it becomes Zvonko in the same language.

### 2.2 NVDA add-on

To use Laprdus with the NVDA screen reader:

#### Step 1: Download

1. Go to the official Laprdus website: https://hrvojekatic.com/laprdus
2. Find the download section and click the link for the NVDA add-on
3. Download the NVDA add-on (the file with the `.nvda-addon` extension)
4. The file is saved in your Downloads folder

#### Step 2: Install the add-on

1. Open File Explorer (Windows+E)
2. Find the Downloads folder
3. Find the Laprdus NVDA add-on file you downloaded (the file with the `.nvda-addon` extension)
4. Press Enter on the file
    - **Alternatively:** Press the Applications key (or Shift+F10) to open the context menu, then select "Open"
5. NVDA shows a dialog that asks "Are you sure you want to install this add-on?"
6. Press Tab to find the "Yes" button and press Enter, or just press Y for Yes
7. Wait for the installation to finish

#### Step 3: Restart NVDA

1. NVDA asks you to restart it
2. Select "Yes" to restart right away
3. Wait for NVDA to restart

#### Step 4: Select Laprdus as the synthesizer

**Method 1: From the NVDA menu**

1. Open the NVDA menu: press NVDA+N (Note: The NVDA key on your system can be Insert or Caps Lock, depending on how you configured it. If the NVDA key is set to Insert, you can press Insert+N.)
2. Use the Down Arrow key to find "Preferences" and press Enter
3. Use the Down Arrow key to find "Settings..." and press Enter
4. In the NVDA Settings dialog, use the Down Arrow key to find the "Speech" category
5. Press Tab to find the "Change..." button, right next to the "Synthesizer" option
6. Press Enter on the "Change..." button
7. In the list of synthesizers, use the Down Arrow key to find "Laprdus" and press Enter
8. Press Escape to close the settings

**Method 2: Quick shortcut (recommended)**

1. Press Ctrl+NVDA+S (Note: The NVDA key on your system can be Insert or Caps Lock, depending on how you configured it. If the NVDA key is set to Insert, you can press Ctrl+Insert+S.)
2. The Select Synthesizer dialog opens
3. Use the Down Arrow key to find "Laprdus" and press Enter

### 2.3 Linux

#### Debian and Ubuntu

Open a terminal and run the following command (replace the file name with the name of the .deb file you downloaded):

```bash
sudo dpkg -i laprdus_amd64.deb
```

#### Fedora

Run the following command (replace the file name with the name of the .rpm file you downloaded):

```bash
sudo rpm -i laprdus.x86_64.rpm
```

#### Arch Linux

1. Download the PKGBUILD file from the website
2. In a terminal, go to the folder that contains the PKGBUILD file
3. Run:

```bash
makepkg -si
```

#### Manual installation (from a tarball)

1. Extract the archive (replace the file name with the name of the archive you downloaded):

        tar xf laprdus-linux-x86_64.tar.xz
        cd laprdus-linux-x86_64

2. Run the installation script:

        sudo ./install.sh

#### Configuring the Orca screen reader

After installation, Laprdus is configured for Speech Dispatcher automatically. To use it with the Orca screen reader:

1. To be safe, we recommend that you restart Speech Dispatcher:

        systemctl --user restart speech-dispatcher

2. Open the Orca settings:
    - Press Insert+Spacebar to open the settings (or Caps Lock+Spacebar if the Orca modifier is set to Caps Lock or Laptop layout)
    - Or, on the Gnome or Mate desktop: press Alt+F2, type orca -s and press Enter

3. Use Tab or Shift+Tab to move to the settings tabs, use the Right Arrow key to find the "Voice" tab, then press Tab repeatedly to select:
    - Speech system: Press Spacebar to expand the drop-down list, use the Down Arrow key to select Speech Dispatcher if it isn't already set, and press Enter
    - Speech synthesizer: Press Spacebar to expand the drop-down list, use the Down Arrow key to select Laprdus, and press Enter
    - Voice: Press Spacebar to expand the drop-down list, use the Down Arrow key to select the voice you want (Zvonko, Josip, Đedo and so on; each voice is listed for the languages it speaks, under its name in each, so Stojan is listed as Krešimir under Croatian, and the language Orca requests determines which language it speaks), and press Enter

4. Press Tab to find "Apply" and close the settings

#### Add-on for the Linda screen reader

Linda is a screen reader for Linux made from NVDA, and Laprdus has an add-on of its own for it. The add-on needs no other Laprdus package and doesn't go through Speech Dispatcher. The NVDA add-on for Windows doesn't work in Linda, and the add-on for Linda doesn't work in NVDA.

1. Download the add-on for Linda (the file whose name begins with `linda-laprdus` and ends with `.nvda-addon`)
2. Open the Linda menu: press Linda+N (the Linda key is Insert, or Caps Lock if you set it so)
3. Select Tools, then "Add-on store..."
4. Press Tab to find the "Install from external source" button and press Enter
5. Select the file you downloaded, and confirm that you want to install the add-on
6. Close the add-on store, and confirm when Linda asks to restart
7. Press Ctrl+Linda+S, use the Down Arrow key to find "Laprdus" in the list, and press Enter

If Linda speaks with another synthesizer after you update the add-on, restart Linda once more: Laprdus comes back then, with your settings.

The voice settings in Linda are described in [3.3](#33-nvda-settings).

### 2.4 Android

#### Step 1: Download the APK file

1. On your Android device, open a web browser
2. Go to: https://hrvojekatic.com/laprdus
3. Download the APK file (the file with the `.apk` extension)

#### Step 2: Allow installation from unknown sources

You need this only if you install the app from outside the Google Play Store.

**For Android 8.0 and later:**

1. Open Settings on your device
2. Go to: Apps > Special app access > Install unknown apps
    - Or: Settings > Security > Install unknown apps
3. Find the web browser you use (for example, Chrome)
4. Turn on "Allow from this source"

**For older versions of Android:**

1. Open Settings
2. Go to: Security
3. Turn on "Unknown sources"

#### Step 3: Install the app

1. Open a file manager on your device
2. Find the APK file you downloaded (usually in the "Download" or "Downloads" folder)
3. Tap the APK file
4. When prompted, tap "Install"
5. Wait for the installation to finish
6. Tap "Open" to start the app or "Done" to close the installer

#### Step 4: Set Laprdus as the default TTS engine

1. Open Settings on your device
2. Go to: Accessibility > Text-to-speech output
    - On some devices: Settings > System > Languages & input > Text-to-speech output
    - On Samsung devices: Settings > General management > Language and input > Text-to-speech
3. Tap "Preferred engine" or the gear icon
4. Select "Laprdus TTS" from the list
5. Go back to the previous screen and tap "Listen to an example" to test it

#### Note for TalkBack users

If you use TalkBack, all the screens of the Laprdus app are fully accessible:

- Use the standard TalkBack gestures to navigate
- Double-tap to activate buttons and options
- Swipe with two fingers to scroll through lists

---

## 3. Usage

### 3.1 Basic usage

After installation, Laprdus is automatically available to every program on your system that uses speech synthesis. This includes:

- Screen readers (NVDA, Orca, Narrator)
- Web browsers that can read pages aloud
- Programs that read documents
- Any program that uses Windows SAPI5 or Android TTS

### 3.2 Command line (Linux and Windows)

Laprdus includes a command-line program you can use to convert text to speech directly from a terminal.

#### Basic examples

```bash
# Speak text
laprdus "Dobar dan!"

# Use another voice (without -L a voice speaks its native language, Đedo speaks Serbian)
laprdus -v djedo "Zdravo svete!"

# Any voice in any language: Zvonko speaks Serbian, Đedo speaks Croatian
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# English in one of its accents: en-US (American), en-GB (British), en-AU (Australian)
laprdus -L en-GB "Good morning, everyone!"

# Adjust the speech rate
laprdus -r 1.5 "Brži govor"

# Save to a WAV file
laprdus -o govor.wav "Tekst za snimanje"

# Read from a file
laprdus -i dokument.txt

# Read from standard input
echo "Tekst" | laprdus
```

#### Command-line options

| Option | Description |
|--------|------|
| `-v, --voice` | Select a voice (zvonko (default), stojan, mirsad, josip, detence, baba, djedo or a singing voice: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Language: `hr`, `sr`, `bs`, `sl`, `pl`, `es`, `en-US`, `en-GB` or `en-AU`, one the voice speaks (`laprdus -l` lists them; Josip and the voices derived from him don't speak Slovenian, Polish, Spanish or English, nor the singing voices Spanish or English); `en` alone is the English set as `english` under `voice` in `settings.json`, else that of the system's region (`LC_ALL`, `LC_MESSAGES` or `LANG`) when it's the US, the United Kingdom or Australia, else American; English of another region is the nearest of the three accents (`en-NZ` Australian, `en-IE` British, `en-CA` American); without this option, a voice speaks its native language |
| `-r, --speech-rate` | Speech rate (0.5-2.0, default: 1.0; formant voices 0.25-4.0) |
| `-p, --speech-pitch` | Pitch (0.5-2.0, default: 1.0; formant voices 0.25-4.0) |
| `-I, --inflection` | Inflection level, 0-100 (default: 50; 0 is a monotone) |
| `-a, --acceleration` | Acceleration, a speech rate multiplier 0.5-3.0 (default: 1.0) |
| `--head-size PERCENT` | Voice quality: vocal tract length, 0-100 (default: 50 = the voice as it is) |
| `--breathiness PERCENT` | Breath, 0-100: 0 a tense voice, 100 a whisper (default: 50; formant voices) |
| `--roughness PERCENT` | Roughness, 0-100: 0 perfectly steady, above 50 a rasp (default: 50; formant voices) |
| `--brightness PERCENT` | Tone, 0-100 (default: 50; 0 dull, with softer s and š, 100 sharp) |
| `--bass PERCENT` | Bass, 0-100: below 200 Hz, -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is) |
| `--mid PERCENT` | Midrange, 0-100: around 1 kHz (500 Hz to 2 kHz), -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is) |
| `--treble PERCENT` | Treble, 0-100: above 4 kHz, -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is) |
| `-V, --speech-volume` | Volume (0.0-1.0, default: 1.0) |
| `-B, --volume-boost PERCENT` | Volume boost, 0-100: 0 quieter, 75 the loudest without distortion, 100 the loudest, with distortion (default: 50 = the level as it is) |
| `-d, --numbers-digits` | Read numbers digit by digit |
| `--voice-tags` | Follow voice tags in the text (see [4.10](#410-voice-tags)); without this option they are read out |
| `--plain` | Read an SSML document as it is written (see [4.11](#411-ssml)) |
| `-s, --spell` | Spell the text character by character |
| `-S, --spelling-speed` | Spelling speed, 0-100; lower values make the pauses longer (default: 50) |
| `-m, --spelling-mode` | Spelling: `sounds` (letter sounds: b, c, d; default) or `names` (letter names: be, ce, de) |
| `-c, --comma-pauses` | Comma pause length in ms (default: 100) |
| `-e, --period-pauses` | Length of the pause after a sentence (period, exclamation mark, question mark) in ms (default: 100) |
| `-x, --exclamationmark-pauses` | Accepted, but changes nothing: an exclamation mark has the pause of `-e` |
| `-q, --questionmark-pauses` | Accepted, but changes nothing: a question mark has the pause of `-e` |
| `-n, --newline-pauses` | Newline pause length in ms (default: 100) |
| `--word-pauses MS` | Pause length between words in ms (default: 0 = none) |
| `-D, --data-dir` | Voice data folder |
| `-o, --output-file` | Save the speech to a WAV file |
| `-i, --input-file` | Load text from a file |
| `-l, --list-voices` | List the available voices with their native language |
| `-w, --verbose` | Verbose output (for diagnostics) |
| `-h, --help` | Show help |

### 3.3 NVDA settings

When you use Laprdus with the NVDA screen reader, you can change the voice settings as follows:

1. Open the NVDA menu (NVDA+N)
2. Select the Preferences submenu, then Settings > the Speech category
3. In the dialog, you can adjust:
    - Language (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish, or English: United States, United Kingdom or Australia)
    - Voice (the voices of the selected language, under their names in it: 17 in Croatian, Serbian and Bosnian, 13 in Slovenian and in Polish, 3 in Spanish, 3 in each English (Michael, John and Chris), as in [6.1](#61-available-voices); the default is Zvonko)
    - Rate
    - Pitch
    - Inflection (the level of the sentence melody, see [4.6](#46-inflection))
    - Volume
    - Rate boost (makes every position of the rate slider three times faster)
    - Volume boost (louder speech, see [4.3](#43-volume))
    - Head size, Breathiness, Roughness, Brightness, Bass, Midrange and Treble (see [4.9](#49-voice-quality))
    - Spell letters by their sounds, Speak numbers digit by digit, the pauses after a sentence, after a comma, at a new line and between words, and the spelling speed (see [4.4](#44-pauses), [4.5](#45-how-numbers-are-read) and [4.7](#47-spelling))
    - Backquote voice tags (see [4.10](#410-voice-tags))

**Settings taken from the Laprdus Configurator once.** The volume boost, spelling letters by their sounds, reading numbers digit by digit, the three pauses and the spelling speed are NVDA's own settings, which NVDA saves like its other voice settings (in configuration profiles too). The Laprdus Configurator has them as well, and until this version the add-on used the Configurator's values. So that nothing you set there is lost, the add-on takes each of these settings from the Configurator (`settings.json`) once: the first time NVDA has no saved value of it, for example after you install this version. After that, change them in NVDA's voice settings: the Configurator's values of these settings apply only to programs that use SAPI5. If you reset NVDA's configuration to factory defaults, the add-on takes them from the Configurator once more. The voice quality, bass, midrange and treble have always been NVDA's own settings and aren't taken from the Configurator. Emoji reading, the switches that force the Laprdus rate, pitch and volume, and the user dictionaries are still set in the Configurator, for NVDA and SAPI5 alike. The pause between words and the voice tags are not taken: in NVDA the pause is 0 and the tags are off until you change them there.

**The language is separate from the voice.** You choose the language in a separate "Language" drop-down list, which comes before the voice, as in synthesizer B, and the "Voice" list shows the voices of that language, under their names in it. Zvonko, Stojan and Mirsad speak all seven languages and have a name of their own in each: Stojan is Krešimir in Croatian, Zvonko is Boštjan in Slovenian, Janusz in Polish, Mateo in Spanish and Michael in English. The singing voices speak Croatian, Serbian, Bosnian, Slovenian and Polish under the same names, and Josip, Detence, Baba and Đedo speak Croatian, Serbian and Bosnian. When you choose another language, the voice list changes at once; if your voice doesn't speak the new language (Josip and Slovenian, Polish, Spanish or English), the voice becomes Zvonko. The language determines the pronunciation rules, the accent dictionary, the letter names when spelling and the words for numbers (*tisuća*, *milijun* in Croatian; *hiljada*, *milion* in Serbian and Bosnian; *tisoč*, *milijon* in Slovenian; *tysiąc*, *milion* in Polish, where numerals agree with their nouns in case and gender; *thousand*, *million* in English): this way, Josip can speak Serbian, and Stojan Croatian, Slovenian or Polish. A new installation starts in NVDA's language if Laprdus speaks it (English in the accent of the region of Windows' regional format when that's the United States, the United Kingdom or Australia, otherwise in American English), and otherwise in Croatian; NVDA remembers the language you choose, like its other settings. Language is also in the synth settings ring (Ctrl+NVDA+arrow keys). NVDA names its voice dictionaries after the voice's name, so Stojan's voice dictionary in Serbian is not Krešimir's in Croatian.

**Automatic language switching.** When "Automatic language switching (when supported)" is turned on in NVDA's speech settings, Laprdus speaks text marked as Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish or English in that language, with the same voice; where that voice doesn't speak the language (a Slovenian, Polish or English text with Josip), Zvonko speaks that text. Text marked as English of the United States, the United Kingdom or Australia is spoken in that accent, and English of another region in the nearest of the three (New Zealand: Australian; Ireland, India, South Africa: British; Canada: American); English that names no region is spoken in the English you chose in the "Language" list, or, when you chose another language, in the accent of the region of Windows' regional format (otherwise American). It speaks text in any other language in the language you chose. The voice you chose never changes.

**Dates and numbers in Slovenian.** NVDA's Slovenian symbol table turns a period between digits into a space at the lower punctuation levels and into the word "pika" at the higher ones, and drops the hyphen and the em dash at the lower levels, while its Croatian, Serbian and Bosnian tables keep them. With every NVDA the add-on works with (2019.3 and later, NVDA 2023.3.4 on Windows 7 and 8 included), the add-on hands Laprdus dates ("18.11.2026", "18/11/2026"), times ("ob 8.30"), decimals ("3.14") and words with a hyphen ("2-krat") as they are written, also when NVDA speaks with the Laprdus SAPI5 voices. In Slovenian the add-on keeps the hyphen and the em dash for other synthesizers too.

**Dates and telephone numbers in English.** NVDA's English symbol table names the slash and the plus sign at every punctuation level but the lowest, where it writes a space for them, so that 03/04/2027 would reach Laprdus as three numbers and a telephone number without its plus. At that level the add-on therefore writes the slashes of a date with a four-figure year as hyphens and the plus of a telephone number as the word "plus", so that Laprdus reads them as the date and the telephone number they are; and it doesn't space the parts of a date in English text, as it does for the other languages. Laprdus reads a date in the order of the English being spoken: the month first in American English, the day first in British and Australian English, so 03/04/2027 is March the fourth to an American and the third of April to the others.

#### Voice settings in the Linda screen reader

The add-on for Linda has the same voice settings in the same place: the Linda menu (Linda+N) > Preferences > Settings > the Speech category. Linda has the synth settings ring too (Ctrl+Linda+arrow keys). What is said above about the language, the voices and automatic language switching is true for Linda as well. The differences:

- There is no Laprdus submenu and no Laprdus Configurator. All voice settings are Linda's own and start with their default values; none are taken from another program
- You edit the user dictionaries by hand, in the folder `~/.config/Laprdus/` (see [5.2](#52-dictionary-file-locations) and [5.8](#58-editing-json-files-by-hand-advanced)). Linda uses a change from the next text it speaks, without a restart
- Emoji reading, the pause after a spelled character and the switches that force the Laprdus rate, pitch and volume come from the file `settings.json` in the same folder (see [5.5](#55-emoji-dictionary-emojijson)). The add-on only reads that file and never changes it
- If a dictionary has a mistake, the message about it is in Linda's log
- English text without a region, while the Language setting is another language, is read in the accent of the region of the system's language (`LC_ALL`, `LC_MESSAGES` or `LANG`) when that is the United States, the United Kingdom or Australia, and otherwise in the American one

### 3.4 Android app

The Laprdus Android app includes a settings screen where you can:

1. Choose a voice (the list shows the voices of the language spoken, under their names in it)
2. Choose the language (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish, or English: United States, United Kingdom or Australia) for speech in the app itself; speech requested by other apps and TalkBack uses the language they request, unless "Force language" is on
3. Adjust the speech rate
4. Adjust the pitch
5. Adjust the volume
6. Turn emoji reading on or off
7. Set how numbers are read
8. Adjust the pause lengths and the spelling speed
9. Choose whether letters are spelled by their names or by their sounds
10. Turn the voice tags on or off (see [4.10](#410-voice-tags))

To open the settings:

1. Open the Laprdus app from the app drawer
2. Tap the "Laprdus Settings" button
3. Change the settings as you like (changes are saved automatically)

---

## 4. Settings

### 4.1 Speech rate

Speech rate determines how fast Laprdus speaks text. 1.0 is the voice's normal rate. Zvonko, Stojan, Mirsad and the singing voices speak from four times slower (0.25) to four times faster (4.0), and Josip and the voices derived from him from half speed (0.5) to twice as fast (2.0).

**Sliders in percent.** In the Laprdus settings (the Laprdus Configurator on Windows, the Android app and the app for Apple devices) every slider shows a percentage, and the screen reader says that same percentage, never an internal value; only the pauses stay in milliseconds. For the rate, the pitch and the acceleration, 50% is the normal value (1.0), 0% the lowest and 100% the highest. Every step of the slider changes the value by the same ratio, so for Zvonko 75% is twice as fast and 25% half as fast:

| Slider | Zvonko, Stojan, Mirsad and the singing voices | Josip and the voices derived from him | Acceleration |
|--------|-----------------------------------------------|---------------------------------------|--------------|
| 0% | 0.25 (four times slower) | 0.5 (half speed) | 0.5 |
| 25% | 0.5 (half speed) | 0.71 | 0.71 |
| 50% | 1.0 (normal) | 1.0 (normal) | 1.0 (no acceleration) |
| 75% | 2.0 (twice as fast) | 1.41 | 1.73 |
| 100% | 4.0 (four times faster) | 2.0 (twice as fast) | 3.0 |

The Configurator doesn't know which voice a program that uses SAPI5 will choose, so its rate and pitch sliders always have Zvonko's range: for Josip and the voices derived from him, positions below 25% give half speed and positions above 75% twice the speed, because they don't go slower or faster. Your saved settings stay as they were: `settings.json` still stores the rate as a number (for example 1.5, which the slider shows as 65%), so nothing you set is lost, and the command-line program still takes the rate, pitch and acceleration as numbers (see [3.2](#32-command-line-linux-and-windows)).

Note: In the NVDA add-on, the "Rate boost" option makes every position of the rate slider three times faster, as in other synthesizers; Josip and the voices derived from him stop at four times the normal rate.

**The Laprdus rate and the screen reader's rate.** The rate in the Laprdus settings is the voice's normal rate, and the screen reader or app (TalkBack, VoiceOver, NVDA, programs that use SAPI5, Speech Dispatcher) sets its own rate relative to it. While the screen reader speaks at its normal rate, Laprdus speaks at exactly the rate in its settings; a screen reader running twice as fast gives twice that rate. That's why both the rate slider in Laprdus and the slider in the screen reader speed up and slow down the speech. The "Force Laprdus speech rate" switch ("Force Laprdus speech speed for all applications" in the Windows Configurator) ignores the rate the screen reader or app asks for, so Laprdus speaks at the rate in its settings alone. [Acceleration](#46-inflection) then multiplies that rate.

### 4.2 Pitch

Pitch lets you adjust the base frequency of the voice. 1.0 is the natural pitch of the voice. Zvonko, Stojan, Mirsad and the singing voices go from 0.25 (two octaves lower) to 4.0 (two octaves higher), and Josip and the voices derived from him from 0.5 (an octave lower) to 2.0 (an octave higher). The pitch slider shows a percentage like the rate slider (see the table in [4.1](#41-speech-rate)): 50% is the natural pitch, and for Zvonko 75% is an octave higher and 25% an octave lower. Like the rate, the pitch in the Laprdus settings is the voice's normal pitch, which the screen reader raises or lowers, unless the "Force Laprdus speech pitch" switch is on.

Note: Adjusting the pitch doesn't affect the character of the voice (there's no "cartoon effect").

### 4.3 Volume

Volume determines how loud the speech is. The volume slider goes from 0% (silent, no sound) to 100% (maximum volume); in the command-line program and in `settings.json` it goes from 0.0 to 1.0.

#### Volume boost

The **Volume boost** slider in the Laprdus Configurator makes speech louder than the volume slider allows at 100%, or quieter. It goes from 0% to 100%. At 50%, the default, the level is exactly what it is without a boost. It applies to all voices, and NVDA's volume slider still changes the boosted speech.

- **Above 50%**, speech gets louder. That's meant for noisy places (traffic, the street) and for the phone's earpiece when the speaker is off: for example, to hear who you're calling while the call connects, or to find the button that turns on the speaker during a call.
- **Up to 75%**, the sound stays clean. A peak limiter changes the gain only between syllables, the consonants keep their distance from the vowels, and the treble above 4 kHz is turned down a little, since a phone's speaker at full volume has a peak of its own there. At 75%, Zvonko, Stojan and Mirsad are about 6 dB louder. Josip and the voices made from his recordings gain only about 1 dB, because the recordings are at full volume already.
- **From 75% to 100%**, speech goes on getting louder, but the sound is distorted, the more the higher you go. Use the highest value that you still find good to listen to. At 100%, Zvonko is about 13 dB louder and Josip about 8 dB.
- **Below 50%**, speech gets quieter, down to 12 dB quieter at 0%.

In NVDA, the boost is the "Volume boost" slider in NVDA's voice settings, right after the volume, and it's also in the synth settings ring; the Configurator's slider then applies to programs that use SAPI5 (see [3.3](#33-nvda-settings)).

### 4.4 Pauses

Laprdus automatically inserts pauses after punctuation marks to make speech sound more natural. You can adjust the length of the pauses for:

- **End of a sentence** - Pause after a period, an exclamation mark and a question mark (default: 100 ms)
- **Comma** - Short pause within a sentence (default: 100 ms)
- **Newline** - Pause at a line break (default: 100 ms)
- **Between words** - Pause between every two words (default: 0 ms, none)

Values are in milliseconds (ms). The range is 0 to 2000 ms. In NVDA, the pause after a sentence (period, exclamation mark, question mark), the pause after a comma, the pause at a new line and the pause between words are sliders in NVDA's voice settings, in steps of 10 ms, the pause between words in steps of 5 ms (see [3.3](#33-nvda-settings)).

**The pause between words** is for slow and clear reading, for example when you write down what is dictated. It is the same length at every speech rate. There is none after a preposition without a vowel (s, k, in Slovenian also v, z, h), which is spoken together with the next word, nor inside an abbreviation such as USB. A number read as several words has it between them too. The singing voices don't use it. In the Android and Apple apps the slider moves by 5 ms up to 200 ms and by 50 ms above that; in NVDA and the Configurator it moves by 5 ms, and by 50 ms with Page Up and Page Down.

**Note:** A period, an exclamation mark and a question mark share one pause, in the settings and in the command-line program (`-e`).

The same section of the settings also has the **spelling speed** (0–100%, default 50%): a lower value makes the pause after each spelled or typed character longer, and the character itself is always spoken at the normal speech rate. At 100% there's no extra pause; at 50% about 41% of the character's duration is added, at 20% about 74%, and at 0% its whole duration. This silence is added to the base spelling pause (default 200 ms, `pauses.spelling` in `settings.json`). The pause also follows the last character, so the spacing is the same whether the screen reader sends a whole word or one character at a time. In NVDA, it's the "Spelling speed" slider in NVDA's voice settings.

In NVDA, NVDA's "Delayed descriptions for characters on cursor movement" option (speech settings) takes precedence: when it's on, NVDA waits one second after the letter you moved to and then speaks its description (for example, "Alan" for A). Laprdus then doesn't add the spelling speed pause after that letter, so the description comes right after NVDA's one second, whatever the spelling speed. Spelling words and typing keep the rhythm of the spelling speed.

### 4.5 How numbers are read

Laprdus can read numbers in two ways:

1. **As words** (default) - Numbers are read as full words
    - Example: "123" is read as "sto dvadeset tri"

2. **As digits** - Numbers are read digit by digit
    - Example: "123" is read as "jedan dva tri"

Reading as words supports numbers up to a centillion (10^303) and uses the correct grammatical forms of the selected language.

**English** reads numbers, dates, times, amounts of money and telephone numbers the way of the accent being spoken: *one hundred and five* in British and Australian English and *one hundred five* in American English, dates with the month first in American English and the day first in British and Australian English, telephone numbers figure by figure in their groups (*double oh seven* in British and Australian English).

In NVDA, reading digit by digit is the "Speak numbers digit by digit" check box in NVDA's voice settings (see [3.3](#33-nvda-settings)).

### 4.6 Inflection

Inflection is the natural change in pitch that follows punctuation:

- A period at the end of a sentence makes the pitch fall
- A question mark makes the pitch rise at the end
- An exclamation mark adds emphasis
- A comma makes the pitch rise slightly

A slider sets the amount of inflection, and the on/off switch from version 1.0 is gone: for monotone speech, set the slider to 0%. Two settings apply to all voices:

- **Inflection level** (0-100%) sets the size of all pitch movements: 0% is monotone speech, 50% the natural melody, and 100% doubles every movement.
- **Acceleration** (0.5-3) multiplies the speech rate, so the rate slider in the screen reader or system reaches a higher (or lower) top rate. Josip and the voices derived from him stop at four times the normal rate; Zvonko, Stojan and Mirsad go up to eight times. The acceleration slider shows a percentage like the rate slider (see the table in [4.1](#41-speech-rate)): 50% is no acceleration, 0% half speed and 100% three times as fast. After the percentage it shows the top rate the screen reader's rate slider then reaches, in words per minute, for example "50% (up to 350 WPM)".

In NVDA, NVDA's Inflection slider in the voice settings sets the inflection level: 50 is the natural melody, 0 is monotone speech, and at 100 every movement is doubled. The inflection from the Configurator isn't used in that case. Acceleration isn't used in NVDA; you reach higher rates with NVDA's Rate boost.

### 4.7 Spelling

When the screen reader spells text or speaks characters as you type, Laprdus reads each letter in one of two ways:

- **By letter name**: *a, be, ce, če, će, de, dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es, eš, te, u, ve, ze, že*; foreign letters *ku, duplo ve, iks, ipsilon*. These are the names from the Croatian orthography, and they also apply in Bosnian. In Serbian, every voice follows the decision of the Committee for the Standardization of the Serbian Language: *lje, nje* and *ša* instead of *elj, enj* and *eš*, with the other letters the same, Cyrillic as well as Latin (*Љ* is *lje*, *Ш* is *ša*). In Slovenian, the names follow Slovenski pravopis: the same names for its 25 letters, *dvojni ve* for W, and *mehki če* and *mehki dže* for Ć and Đ. In Polish, the names are those of the Polish Language Council (Rada Języka Polskiego) and the SGJP dictionary: *a, ą, be, ce, cie, de, e, ę, ef, gie, ha, i, jot, ka, el, eł, em, en, eń, o, pe, er, es, eś, te, u, wu, igrek* (y)*, zet, ziet* (ź)*, żet* (ż); foreign letters *ku* (q), *fau* (v), *iks* (x); *ó* is *u kreska*, the name RHVoice gives it. The selected language determines the names, not the voice: Josip says *lje* in Serbian, Stojan says *elj* in Croatian.
- **By letter sound** (default): instead of the name, Laprdus speaks the sound the letter stands for, as when a child learns to read and as synthesizer B's Croatian voice spells letters: the consonant followed by a short neutral vowel (*bə, cə, čə, fə, sə, mə*), and vowels as vowels. The foreign letters *q, x* and *y* aren't part of the native alphabet, so they're read by name here too (*ku, iks, ipsilon*), and *w* is *duplo v* (in Slovenian *dvojni v*), with the *v* as a sound. Polish is always spelled by letter names (see below). The Slovenian alphabet has no *ć* and no *đ*, so in Slovenian a spelled or typed *ć* is *mehki ć* and *đ* is *mehki đ*, with the letter as a sound; in words (*Katić*, *Đurić*) they are read as before. English names and English pronunciation aren't used. In Spanish, letters are always read by name (*be, ce, uve, ye, zeta*), whatever this setting says.

The spelling mode is the "Spell letters by their sounds" switch, on in a new installation, in the advanced settings (Windows: the Options group in the Configurator; Android and Apple: the Advanced section; NVDA: NVDA's voice settings; command line: `-m`). It applies to spelling, typing and a letter standing alone in a message; words are still spoken normally. In both modes, numbers, punctuation and symbols are read by their names from the spelling dictionary. Spelling speed is described in [4.4](#44-pauses). Polish and Spanish are exceptions (English is another, see below): Polish letters don't each stand for one sound (*cz, sz, rz, ch*, *ó* and *u*), so the letters of both are always spelled by their names, whatever the switch says. While one of them is the selected language, NVDA's voice settings and the Android and Apple settings don't show the switch, and neither does the Configurator with its interface in Polish; the switch keeps its value for the other languages.

**English** is always spelled by the letter names, whatever the switch says: the sound of an English letter depends on the word it's in. NVDA's voice settings and the Android and Apple apps don't show the switch while English is the language. *z* is *zee* in American English and *zed* in British and Australian English.

**Capital letters.** If the screen reader is set to announce capitals with a word ("veliko N" in NVDA, "veliko slovo N" in TalkBack, "veliko početno slovo N" in VoiceOver, "cap N" in English), Laprdus speaks the word normally and spells the letter like any other: by name or by sound, according to the selected mode, and at the spelling speed. NVDA most often marks capitals with a higher pitch: the "Capital pitch change percentage" setting in the voice settings (default 30) raises the pitch of a spelled capital, and the next character or word returns to the pitch of the slider. This also applies when forcing the Laprdus pitch is on: the change is then calculated from the middle of NVDA's pitch slider.

**A letter alone in a message.** Screen readers often report a character inside a message: "Obrisano B", "B odabrano", "veliko slovo B" when they send the parts of an announcement separately. A consonant that stands alone like this, as a word of its own, is read in the selected mode, like a spelled letter: by sound (*bə*) when letter sounds are on, by name (*be*) when they're off. The same goes for such a letter in ordinary text (*Plan B*, *tipka F 5*). The prepositions *s* and *k* (in Slovenian also *v, z, h*; in Polish *w, z*) before a word stay prepositions, abbreviations (*USB*, *s.a.r.s.*) and letters in compounds (*S-klasa*) are read by name, and the foreign letters *q, x, y* always by name, as is every letter in Polish; *w* is *duplo v* or *duplo ve*, as when spelled.

**The spelling dictionary and letter sounds.** Your entries in the spelling dictionary (section [5.4](#54-spelling-dictionary-spellingjson)) apply in both modes, with one exception: when letters are spelled by sound, an entry that is only a letter's name (*be*, *jot*, *lje*) counts as a name too and gives way to the sound, while an entry that says something else (for example, *B* → *bum*) is spoken as you wrote it. This way, old entries you used to correct the names don't turn off the sounds.

### 4.8 Laprdus Configurator (Windows)

On Windows, you can adjust additional settings in the Laprdus Configurator:

1. Open the Windows Start menu, find Laprdus Configurator in the Laprdus program folder and press Enter to open it.
2. Or, if you have Laprdus installed as an NVDA add-on, open the NVDA menu > Laprdus submenu > Laprdus Configurator

On the Windows sign-in screen and the other secure screens, the NVDA menu has no Laprdus submenu, so that no program can be started from them.

The Configurator is available in Croatian, Serbian, Slovenian, Polish and English. It follows the Windows display language, and when you open it from the NVDA menu, it follows NVDA's language. A Bosnian display language gives Croatian text, and any other language gives English. The installer also offers those five languages, and the NVDA add-on and this guide, also in English, Croatian, Serbian, Slovenian and Polish, follow NVDA's language.

The Configurator lets you adjust:

- Speech rate, pitch and volume (NVDA's sliders speed up, slow down, raise and lower the rate and pitch, unless forcing the Laprdus values is on; see [4.1](#41-speech-rate))
- Inflection and acceleration, for all voices: inflection from 0% (monotone) through 50% (default, natural movements) to 100% (movements twice as large), in SAPI5 programs (in NVDA, NVDA's Inflection slider sets it); acceleration multiplies the speech rate in SAPI5 programs (from 0.5x at 0% to 3.0x at 100%, default 50%, no acceleration) and isn't used in NVDA, because NVDA's Rate boost provides higher rates. The rate and pitch sliders go from 0.25x at 0% to 4.0x at 100%, with the normal 1.0x at 50% (see [4.1](#41-speech-rate)).
- Voice quality: head size, breathiness, roughness and brightness, and bass, midrange and treble, with the "Voice quality..." button under the volume boost (see [4.9](#49-voice-quality))
- How numbers are read
- Pause lengths, the one between words included, and spelling speed
- Spelling letters by their sounds instead of their names
- Backquote voice tags (see [4.10](#410-voice-tags))
- Customizing the user dictionaries

Every slider of the Configurator except the pauses shows a percentage, and the screen reader says that same percentage (see [4.1](#41-speech-rate)); the pauses show milliseconds. The arrow keys move a slider by 1% (a pause by 10 ms, the one between words by 5 ms), and Page Up and Page Down by 10% (a pause by 200 ms, the one between words by 50 ms).

Settings are saved in the user folder `%APPDATA%\Laprdus`. Programs that use SAPI5 use all of them. The NVDA add-on uses the rate, pitch and volume with the switches that force them, emoji reading and the user dictionaries; the voice quality, bass, midrange and treble, the volume boost, number reading, the pauses, the spelling speed, spelling by sounds and the voice tags are NVDA's own voice settings (see [3.3](#33-nvda-settings)).

### 4.9 Voice quality

The four voice quality settings follow the voice-parameter model of a classic formant synthesizer: head size, breathiness, roughness and brightness. Under NVDA they are NVDA's own voice settings: the sliders Head size, Breathiness, Roughness and Brightness in NVDA's voice settings, after the volume, and in the synth settings ring (Ctrl+NVDA+arrow keys), each from 0 to 100, where 50 is the voice as it is; NVDA saves them like its other settings. The Laprdus Configurator has the same four behind its "Voice quality..." button, but those values apply to SAPI5 only (stored in `settings.json` as `speech.head_size`, `speech.breathiness`, `speech.roughness` and `speech.brightness`), as its inflection settings do. Three more settings follow them, in NVDA's voice settings, in the ring and in the Configurator's dialog alike: Bass, Midrange and Treble (`speech.bass`, `speech.mid` and `speech.treble`), also from 0 to 100, where 50 is the sound as it is.

- **Head size** – the length of the vocal tract: 0 is 40 % longer (every formant ×0.7, a giant's voice), 100 is 30 % shorter (×1.4, a child's voice). Works for every voice.
- **Breathiness** – the breath in the voice: 0 is a pressed, hard voice without breath, 50 the voice as it is; above 50 there is more and more breath in the voice, and 100 is a whisper, only breath and no voicing. Works for the formant voices (Zvonko, Stojan, Mirsad and the singing voices).
- **Roughness** – the cycle-to-cycle irregularities of pitch and loudness (jitter and shimmer): 0 is none, and no slow drift of the pitch either (a perfectly steady voice), 50 the voice as it is; above 50 every second cycle of the voice comes sooner and weaker, a rasp that grows up to 100. Works for the formant voices.
- **Brightness** – the tone: 0 is dark and muffled, 100 sharp and bright. Works for every voice, through a tilt of the whole sound around 1.5 kHz (for the formant voices also through the voice source), so lower values also soften sounds such as s and š.
- **Bass** – the low frequencies, below 200 Hz: 0 turns them down by 12 dB, 100 turns them up by 12 dB, and 50 leaves the sound exactly as it is. Works for every voice.
- **Midrange** – the middle frequencies, around 1 kHz (500 Hz to 2 kHz): 0 turns them down by 12 dB, 100 turns them up by 12 dB, and 50 leaves the sound exactly as it is. Works for every voice.
- **Treble** – the high frequencies, above 4 kHz: 0 turns them down by 12 dB, 100 turns them up by 12 dB, and 50 leaves the sound exactly as it is. Works for every voice.

A limiter keeps what bass, midrange and treble raise under full loudness, so nothing is clipped. That's why raised tones are heard less at full volume than at a lower volume, the midrange most, where the loudest part of speech lies: Zvonko's midrange at 100 is about 4 dB louder at full volume, and 9 to 12 dB louder at a volume of 25%. Josip's s and š are already at full loudness in his recordings, so a high treble raises them less than his other sounds.

### 4.10 Voice tags

A voice tag is a short command in the text itself: a backquote (the character `` ` ``) with a code right after it. It makes a part of the text be spoken at another rate or pitch, or in another voice. The tags are off until you turn them on, and until then they're read like any other text.

The setting that turns them on is "Backquote voice tags": in NVDA's and Linda's voice settings, in the Laprdus Configurator (the Options group), in the Reading section on Android, and in the Advanced section on Apple devices. In the command-line program it's the `--voice-tags` option. The Configurator's setting applies to programs that use SAPI5, and so to NVDA when it speaks with a Laprdus SAPI5 voice.

In the other programs on Linux, `"voice_tags": true` in the `speech` section of `settings.json` turns them on. For Speech Dispatcher that isn't enough: with its usual settings it takes the backquote out of the text or reads its name before the text gets to Laprdus. For the tags to arrive, add the line `SymbolsPreproc "none"` to the file `speechd.conf` (in the folder `/etc/speech-dispatcher` or `~/.config/speech-dispatcher`) and restart Speech Dispatcher. It then no longer names punctuation and symbols, so do this only if you need the tags.

**Turn the tags off before reading the table.** If you listen to the table with Laprdus while they're on, Laprdus carries them out instead of reading them.

| Tag | Meaning |
|---|---|
| `` `vs0 `` – `` `vs100 `` | Rate: 50 is normal, 0 the slowest, 100 the fastest |
| `` `vb0 `` – `` `vb100 `` | Pitch: 50 is normal, 0 the lowest, 100 the highest |
| `` `vf0 `` – `` `vf100 `` | Inflection: 0 is monotone, 50 the natural melody |
| `` `vh0 `` – `` `vh100 `` | Head size (see [4.9](#49-voice-quality)); 50 is the voice as it is |
| `` `vr0 `` – `` `vr100 `` | Roughness (see [4.9](#49-voice-quality)); 50 is the voice as it is |
| `` `vy0 `` – `` `vy100 `` | Breathiness (see [4.9](#49-voice-quality)); 50 is the voice as it is |
| `` `vv0 `` – `` `vv100 `` | Volume as a share of the one you set: 100 is your volume, 50 half of it |
| `` `v0 `` – `` `v8 `` | Voice: 1 Zvonko, 2 Stojan, 3 Detence, 4 Mirsad, 5 Josip, 7 Baba, 8 Đedo; 0 and 6 are the voice you chose. A voice tag also resets the rate, pitch, inflection, volume and voice quality set by the tags before it |
| `` `p500 `` | A pause in milliseconds (500 here), at most 10000 |
| `` `ts0 ``, `` `ts1 ``, `` `ts2 `` | Spelling: 0 turns it off, 1 spells letters and digits, 2 spells every character |
| `` `lhr ``, `` `lsr ``, `` `lbs ``, `` `lsl `` | Language: Croatian, Serbian, Bosnian, Slovenian |
| `` `00 ``, `` `0 ``, `` `1 ``, `` `2 ``, `` `3 ``, `` `4 `` | Emphasis of the next word: 00 reduced, 0 none, 1 normal, 2 to 4 increasingly strong |

Example:

```
`vs70 Ovo je brže. `vs50 `vb70 Ovo je više. `v5 Ovo govori Josip. `p500 Ovo dolazi nakon pola sekunde.
```

- A tag is written in small letters. It stands at the start of the text, after a space, after an opening bracket or quotation mark, or right after another tag, and a space or punctuation follows it. A backquote that doesn't start such a tag, for example in program code, stays part of the text.
- A number over 100 for a slider counts as 100.
- A tag holds to the end of the text Laprdus was given at once, and the next one starts with your own settings. That's why no web page can change your voice for good. When NVDA reads a whole document, it sends it line by line, so a tag holds only to the end of its line.
- When text is spelled, the tags are read character by character.

### 4.11 SSML

SSML is a W3C standard with which programs mark in a text how it should be spoken. Laprdus always supports it, with nothing to turn on. It takes only a text that is such a document as a whole, from `<speak>` to `</speak>`, for SSML. A text that only mentions SSML, such as an article or source code, is read like any other. The NVDA add-on never looks for SSML in the text you read, because NVDA sends it changes of the voice in another way.

| Element | What it does |
|---|---|
| `<prosody>` | Rate (`rate`), pitch (`pitch`), melody range (`range`) and volume (`volume`) |
| `<break>` | A pause, given by its length (`time`) or strength (`strength`), at most 10 seconds |
| `<p>`, `<s>` | Paragraph and sentence: a short pause between them |
| `<voice>` | Voice, by its name (`name`), language, gender or age |
| `<lang>` | Language: any that Laprdus speaks (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish and English); with any other the language stays as it was |
| `<say-as>` | Spelling (`characters`), digit by digit (`digits`) or a date (`date`) |
| `<emphasis>` | Emphasis on words |
| `<sub>` | The replacement (`alias`) is spoken instead of the text |

Example:

```
<speak>Ovo je <emphasis>važno</emphasis>. <break time="500ms"/> <prosody rate="slow">Ovo je sporije.</prosody></speak>
```

Of all other elements, the text is spoken. The rate, pitch, volume and language of the SSML don't apply while forcing the Laprdus values is on. With the `--plain` option you can tell the command-line program to read an SSML document as it is written.

---

## 5. Dictionaries

Dictionaries let you customize how Laprdus pronounces particular words, abbreviations, symbols and emoji. With dictionaries, you can correct the pronunciation of foreign words, add a pronunciation for abbreviations or customize how special characters are read.

### 5.1 Types of dictionaries

Laprdus uses three types of dictionaries, each with its own purpose, plus the accent dictionary:

| Dictionary type | File | Purpose |
|----------------|----------|---------|
| **Main dictionary** | `user.json` | Replaces words and phrases with a custom pronunciation |
| **Spelling dictionary** | `spelling.json` | Sets the pronunciation of individual characters (letters, numbers, symbols) |
| **Emoji dictionary** | `emoji.json` | Converts emoji to a text description |
| **Accent dictionary** | `accents.json` | Sets the stress, length and tone of words (see [5.11](#511-accent-dictionary-accentsjson)) |

**Dictionaries for one language.** Each of these dictionaries can also have a file for a single language, with the language's code in its name: `user_hr.json`, `user_sr.json`, `user_bs.json`, `user_sl.json` and `user_pl.json`, and in the same way `spelling_sl.json`, `emoji_sr.json` or `accents_bs.json`. English has one set for its three accents: `user_en.json`, `emoji_en.json`, `accents_en.json` and so on. A file without a code applies to every language. While Laprdus speaks a language, the entries of that language's file come first, then those of the file for every language, and your entries always come before the built-in ones, so your entry for a word wins over Laprdus's own pronunciation of it. In the Laprdus Configurator you choose the file with the Language list next to the dictionary type (see [5.6](#56-editing-dictionaries-on-windows-laprdus-configurator)); the Android app and the app for iPhone, iPad and Mac offer the same choice in their dictionary editors.

### 5.2 Dictionary file locations

The location of the dictionary files depends on your platform:

#### Windows (SAPI5 and NVDA)

All dictionary files are in the Laprdus user folder:

```
%APPDATA%\Laprdus\
```

The full path is usually: `C:\Users\VašeKorisničkoIme\AppData\Roaming\Laprdus\`

**How to open this folder:**

1. Press Windows+R to open the "Run" dialog
2. Type: `%APPDATA%\Laprdus`
3. Press Enter

Files in this folder:

| File | Description |
|----------|------|
| `settings.json` | Main Laprdus settings |
| `user.json` | Your user pronunciation dictionary |
| `spelling.json` | Spelling dictionary (character pronunciation) |
| `emoji.json` | Emoji dictionary |
| `accents.json` | Accent dictionary |
| `user_sl.json`, `accents_hr.json` ... | The same dictionaries for a single language (see [5.1](#51-types-of-dictionaries)) |

**Note:** These files are created automatically the first time you add an entry in the Laprdus Configurator. You can also create them by hand.

#### Linux

Dictionary files are in:

```
~/.config/Laprdus/
```

Use the same file names as on Windows (`user.json`, `spelling.json`, `emoji.json`, `accents.json` and those for a single language).

#### Android

On Android, you edit dictionaries only through the interface of the Laprdus app. The files are stored in the app's internal storage and aren't directly accessible to you.

### 5.3 Main dictionary (user.json)

The main dictionary replaces words or phrases with a custom pronunciation. It's useful for:

- **Foreign words and brands** - for example, pronouncing "Facebook" as "Fejzbuk"
- **Abbreviations** - for example, pronouncing "TV" as "Te Ve"
- **Technical terms** - for example, pronouncing "ChatGPT" as "ČetDžipiti"
- **Names with an unusual pronunciation** - for example, pronouncing "Sean" as "Šon"

#### File format

The `user.json` file uses the JSON format. Here's an example:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "Facebook",
            "phoneme": "Fejzbuk",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Social network"
        },
        {
            "grapheme": "TV",
            "phoneme": "Te Ve",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Abbreviation for television"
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

#### Field descriptions

| Field | Required | Description | Default value |
|-------|----------|------|-------------------|
| `grapheme` | Yes | The original text to replace | - |
| `phoneme` | Yes | The replacement pronunciation | - |
| `caseSensitive` | No | Whether uppercase and lowercase letters are treated as different | `false` |
| `wholeWord` | No | Replaces only whole words | `true` |
| `comment` | No | A comment for reference (doesn't affect pronunciation) | - |

#### Options explained

**caseSensitive (case sensitivity):**

- `false` (default): "Facebook", "facebook" and "FACEBOOK" are all replaced
- `true`: Only an exact match is replaced

**wholeWord (whole word only):**

- `true` (default): Replaces the text only when it's a whole word
    - "TV" in "TV program" is replaced
    - "TV" in "Latvia" isn't replaced (because it's part of a larger word)
- `false`: Also replaces the text inside other words
    - Useful for suffixes and prefixes

### 5.4 Spelling dictionary (spelling.json)

The spelling dictionary defines how individual characters are pronounced when the screen reader spells text (reads it character by character). It's useful for:

- **Numbers** - for example, pronouncing "5" as "pet"
- **Punctuation** - for example, pronouncing "." as "točka"
- **Special characters** - for example, pronouncing "@" as "at"
- **Letters of the alphabet** - if you want a letter to have a different name than the one Laprdus gives it, for example, "W" as "dvostruko ve"

Laprdus names the letters of the alphabet itself, in the selected language (see [4.7](#47-spelling)), so the built-in dictionary doesn't contain them; your entry for a letter takes precedence over the built-in name. When spelling by sounds is on, an entry that is only a letter's name is ignored, and any other entry applies.

#### File format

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

#### Built-in character pronunciations

Laprdus comes with a built-in spelling dictionary of numbers, punctuation and symbols (the names are Croatian). Letters are named as follows:

**Letters of the alphabet** (built into Laprdus, not into the dictionary):

| Letter | Croatian and Bosnian | Serbian | Letter | Croatian and Bosnian | Serbian |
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

Cyrillic letters are named like their Latin counterparts, and uppercase and lowercase letters are named the same.

**Numbers:**

| Character | Pronunciation |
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

**Common punctuation:**

| Character | Pronunciation |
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

**Special characters:**

| Character | Pronunciation |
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

### 5.5 Emoji dictionary (emoji.json)

The emoji dictionary converts emoji symbols to spoken text.

#### Turning on emoji reading

**Windows (Laprdus Configurator):**

1. Open the Laprdus Configurator (Start > Laprdus > Laprdus Configurator)
2. Press Tab to find the "Speak emoji" option
3. Select the check box
4. Press Tab to select "OK" and press Enter

**NVDA:**

1. Open the NVDA menu (NVDA+N) > Laprdus submenu > Laprdus Configurator
2. Press Tab to find the "Speak emoji" option
3. Select the check box
4. Press Tab to select "OK" and press Enter

**Linux (Linda, Speech Dispatcher):**

1. Open the file `~/.config/Laprdus/settings.json` in a text editor. If it isn't there, create it with this content:

        {
            "speech": {
                "emoji": true
            }
        }

2. If the file is there, set `"emoji"` to `true` in its `speech` section and save it
3. For Speech Dispatcher, restart it; Linda uses the change from the next text it speaks

**Android:**

1. Open the Laprdus app
2. Tap "Laprdus Settings"
3. Find the "Enable emoji reading" switch and turn it on

#### File format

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

#### Built-in emoji

Laprdus comes with an extensive built-in emoji dictionary that contains over 1,100 emoji with Croatian descriptions. Here are a few examples:

| Emoji | Description |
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

### 5.6 Editing dictionaries on Windows (Laprdus Configurator)

The Laprdus Configurator provides a graphical interface for managing dictionaries easily. This is the **recommended method** if you prefer a graphical interface.

**How to open the Configurator:**

- **From the Start menu:** Start > Laprdus > Laprdus Configurator
- **From the NVDA menu:** NVDA+N > Laprdus submenu > Laprdus Configurator

**Editing dictionaries:**

1. In the Laprdus Configurator, use Tab or Shift+Tab to find the **"Dictionaries..."** button and press Enter
2. The Dictionary Management window opens
3. At the top of the window is a drop-down list for choosing the type of dictionary you want to customize:
    - **Main user dictionary** - for replacing words and phrases
    - **Spelling dictionary** - for the pronunciation of individual characters
    - **Emoji dictionary** - for converting emoji to text
    - **Accent dictionary** - for the stress, length and tone of a word, for all its forms at once (notation in [5.11](#511-accent-dictionary-accentsjson))
4. Use the Down Arrow key to select the dictionary type you want
5. Next to it, the **Language** list chooses the file: *All languages* edits the dictionary for every language, and Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish or English the dictionary of that language alone, English one for its three accents (see [5.1](#51-types-of-dictionaries)). When you change the type or the language, the Configurator first saves the dictionary you were editing

**Adding a new entry:**

1. Click the **"Add"** button
2. The entry dialog opens:
    - **Original string:** Type the text you want to replace
    - **Replacement string:** Type how you want the text pronounced
    - **Case sensitive:** Select this if an exact match matters
    - **Whole word only:** Select this if you don't want replacements inside other words
    - **Comment:** An optional description of the entry
3. Press Enter, or press Tab to find the **"OK"** button and press Enter, to save the entry

**Editing an existing entry:**

1. Select the entry in the list with the Down or Up Arrow key
2. Press Tab to find the **"Edit"** button; if you use a mouse, you can also double-click the entry
3. Change the values you want
4. Press Enter, or press Tab to find the **"OK"** button and press Enter

**Deleting an entry:**

1. Select the entry in the list with the Up or Down Arrow key
2. Press Tab to find the **"Delete"** button and press Enter

**Duplicating an entry:**

1. Select the entry you want to duplicate
2. Press Tab to find the **"Duplicate"** button and press Enter
3. A new entry with the copied values is added to the list
4. Edit the duplicated entry as needed

**Accent dictionary entries:**

When the accent dictionary is selected, the entry dialog has different fields:

- **Entry:** a word, stem, list of forms or verb with accent marks, in the notation from [5.11](#511-accent-dictionary-accentsjson), for example, `kontr'o:l*` or `ur'e:d=i<p`
- **Kind of entry:** *Word* (a word, a stem with `*` or forms with `|`) or *Verb* (a whole stem with the `=` sign and the class, or a root with a long *ije*)
- **Language:** *All languages*, or Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish or English if the entry applies to only one language; in the accent dictionary of one language, the field shows that language and can't be changed
- **Comment:** an optional note, for example, the forms the entry covers

A short reminder of the marks appears below the fields. The entry is checked with the same rules Laprdus reads it by: the Configurator rejects an entry with no accent mark, with two accents or with an unknown verb class and tells you what's wrong, so an entry that would be skipped at load time can't get into the file. Duplicating doesn't change the text of the entry.

### 5.7 Editing dictionaries on Android

The Android app provides a built-in interface for managing dictionaries.

**Step 1: Open the dictionaries**

1. Open the Laprdus app from the app drawer
2. Tap the **"Laprdus Settings"** button
3. Tap the **"Manage dictionaries"** button

**Step 2: Choose the dictionary type**

At the top of the screen is a drop-down list for choosing the dictionary type:

- **Main Dictionary** - for replacing words and phrases
- **Spelling Dictionary** - for pronouncing characters
- **Emoji Dictionary** - for converting emoji
- **Accent Dictionary** - for word stress (notation in [5.11](#511-accent-dictionary-accentsjson))

Tap the drop-down list and select the type you want.

**Step 3: Add a new entry**

1. Tap the **"+"** (plus) button in the lower-right corner of the screen
2. The entry screen opens:
    - **Original text:** Type the word or phrase you want to replace
    - **Replacement pronunciation:** Type how you want it pronounced
    - **Case sensitive:** Turn this on if an exact match matters
    - **Match whole word only:** Turn this on if you don't want replacements inside other words
    - **Comment (optional):** A description of the entry (for example, "Social network")
3. Tap the **"Save"** button at the bottom of the screen

For the accent dictionary, the entry screen has the fields **Entry** (a word, stem, forms or verb with its accent, for example, `kontr'o:l*`), **Kind of entry** (word or verb), **Language** (all languages or one of the seven) and **Comment (optional)**, with a reminder of the marks below them. The app rejects an entry that isn't valid and shows the reason below the field.

**Step 4: Edit an existing entry**

1. Find the entry in the list
2. Tap it and choose **"Edit"**
3. Change the values you want
4. Tap **"Save"**

**Step 5: Delete an entry**

1. Find the entry in the list
2. Tap it and choose **"Delete"**
3. Confirm the deletion

The same menu has **"Duplicate"**, which makes another entry like this one.

**Note for TalkBack users:**

- Use the standard TalkBack gestures to navigate
- Double-tap to activate buttons
- Double-tap an entry to open the menu with "Edit", "Duplicate" and "Delete"

### 5.8 Editing JSON files by hand (advanced)

This method is for **advanced users** who want to edit the JSON dictionary files directly. For most users, we recommend the Laprdus Configurator (Windows) or the interface of the Android app.

**Benefits of editing by hand:**

- Faster bulk adding and editing of a large number of entries
- You can share dictionaries with other users
- You can make backup copies of your dictionaries

**Step 1: Open the dictionaries folder**

**Windows:**

1. Press Windows+R
2. Type: `%APPDATA%\Laprdus`
3. Press Enter

**Linux:**

1. Open a file manager
2. Open the hidden `.config` folder in your home folder
3. Open the `Laprdus` folder
    - Or in a terminal: `cd ~/.config/Laprdus`

**Step 2: Open or create the file**

- If the file already exists, open it in a text editor (Windows: Notepad, Linux: gedit, nano, vim)
- If the file doesn't exist, create a new text file with the matching name:
    - `user.json` for the main dictionary
    - `spelling.json` for the spelling dictionary
    - `emoji.json` for the emoji dictionary
    - `accents.json` for the accent dictionary (notation in [5.11](#511-accent-dictionary-accentsjson))
    - the same names with a language's code for a dictionary of one language, for example `user_sl.json` or `accents_hr.json` (see [5.1](#51-types-of-dictionaries))

**Step 3: Edit the content**

Use the JSON format described in the previous sections (5.3, 5.4, 5.5). Example for `user.json`:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "YouTube",
            "phoneme": "Jutjub",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Video platform"
        },
        {
            "grapheme": "Google",
            "phoneme": "Gugl",
            "caseSensitive": false,
            "wholeWord": true,
            "comment": "Search engine"
        }
    ]
}
```

**IMPORTANT - JSON syntax rules:**

- All keys and text values must be inside double quotation marks `"`
- Commas `,` between entries, BUT NOT after the last entry
- Curly braces `{}` around each entry
- Square brackets `[]` around the list of entries

**Step 4: Save the file**

- You **must** save the file with **UTF-8 encoding** (to support Croatian characters)
- **Windows Notepad:** File > Save As > Encoding: UTF-8
- **Linux:** Most editors use UTF-8 automatically

**Step 5: Apply the changes**

- **Windows SAPI5:** Nothing to do: Laprdus notices a changed, new or deleted dictionary before the program's next sentence
- **NVDA:** Nothing to do: the add-on notices a changed, new or deleted dictionary before NVDA speaks again; if you don't hear the change, switch to another synthesizer and then back to Laprdus
- **Linux:** Restart the app or Speech Dispatcher: `systemctl --user restart speech-dispatcher`

**Note:** If you edit a dictionary while the Android app is running, the changes don't appear until you refresh the list or reopen the app.

### 5.9 Practical examples

#### Example 1: Foreign companies and brands

Many foreign companies and brands are pronounced differently from how they're written:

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

#### Example 2: Abbreviations

Abbreviations you want read letter by letter:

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
    "comment": "Abbreviation for Croatia"
}
```

```json
{
    "grapheme": "EU",
    "phoneme": "E U",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "European Union"
}
```

#### Example 3: Technical terms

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

#### Example 4: Names with an unusual pronunciation

```json
{
    "grapheme": "Sean",
    "phoneme": "Šon",
    "caseSensitive": false,
    "wholeWord": true,
    "comment": "Irish name"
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

#### Example 5: Replacing inside a word (wholeWord: false)

To replace a suffix or prefix, set `wholeWord` to `false`:

```json
{
    "grapheme": "tion",
    "phoneme": "šen",
    "caseSensitive": false,
    "wholeWord": false,
    "comment": "English suffix -tion"
}
```

With this entry, words such as "information" contain the pronunciation "šen" instead of "tion".

### 5.10 Troubleshooting dictionaries

#### Problem: Dictionary changes don't apply

**Possible causes and solutions:**

1. **Applying user dictionaries is turned off**
    - Turn on the **"Apply user dictionaries"** option in the Laprdus Configurator (Windows) or in Laprdus Settings (Android)

2. **Syntax error in the JSON file**
    - Check that all quotation marks are closed correctly
    - Check that the commas are in the right places
    - Use an online JSON validator to check the syntax

3. **The file wasn't saved with UTF-8 encoding**
    - In Notepad: File > Save As > Encoding: UTF-8
    - In other editors: check the encoding settings

4. **The synthesizer wasn't restarted** (Linux; SAPI5 and NVDA read a changed dictionary by themselves)
    - Close and reopen the app
    - Or restart Speech Dispatcher: `systemctl --user restart speech-dispatcher`

5. **The file is in the wrong location**
    - Windows: `%APPDATA%\Laprdus\`
    - Linux: `~/.config/Laprdus/`

6. **The entry is in the file of another language**
    - An entry in `user_sl.json` applies only while Laprdus speaks Slovenian, one in `user_en.json` while it speaks English in any of its three accents; entries for every language belong in `user.json`
    - In the Configurator, check the Language list next to the dictionary type

#### Problem: A word is replaced in the wrong places

**Solution:** Turn on the **"Whole word only"** option for the entry that causes the problem, or set `wholeWord: true` for that entry by hand in the configuration file

Example of the problem: The entry for "TV" also replaces part of "Latvia" because it contains "TV".

```json
{
    "grapheme": "TV",
    "phoneme": "Te Ve",
    "wholeWord": true
}
```

#### Problem: Replacement doesn't work for uppercase or lowercase letters

**Solution:** Check the **"Case sensitive"** option for the entry that causes the problem, or check the `caseSensitive` value for that entry in the configuration file

- To replace regardless of case: `caseSensitive: false`, that is, off
- For an exact match: `caseSensitive: true`, that is, on

#### Problem: JSON syntax error

Common errors in the JSON format:

**Missing comma:**

```json
// WRONG:
{
    "grapheme": "test"
    "phoneme": "test"
}

// CORRECT:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

**Trailing comma:**

```json
// WRONG:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" },
    ]
}

// CORRECT:
{
    "entries": [
        { "grapheme": "a", "phoneme": "b" }
    ]
}
```

**Missing curly braces:**

```json
// WRONG:
"grapheme": "test",
"phoneme": "test"

// CORRECT:
{
    "grapheme": "test",
    "phoneme": "test"
}
```

#### Problem: Emoji aren't read

**Solution:** Check that emoji reading is turned on

1. Open the Laprdus Configurator or the Android settings
2. Find the "Speak emoji" option ("Enable emoji reading" on Android)
3. Turn the option on
4. Save the settings

---

### 5.11 Accent dictionary (accents.json)

The formant voices (Zvonko, Stojan, Mirsad and the singing voices) work out the position of the stress and the length and tone of every word themselves: first from accent marks in the text, then from the built-in lexicon, then by rules for endings and word types (loanwords and derived words with a long last stem syllable, prefixed verbs, verbs in -ovati), and if nothing matches, the stress goes on the first syllable. You can correct a word that comes out wrong in the accent dictionary, and not just one of its forms: an entry can cover a whole stem, a list of forms or a whole verb with all its persons and tenses. The recorded voices (Josip and the derived voices) determine stress the same way and use the same dictionary; the dictionary applies to the selected language, whichever voice is speaking.

The `accents.json` file is next to the other dictionaries (`%APPDATA%\Laprdus` on Windows, `~/.config/Laprdus` on Linux) and is loaded with them when user dictionaries are on. It's loaded once, at startup and when the file changes, so it doesn't slow speech down at all. An accent dictionary of one language (`accents_sl.json`, `accents_hr.json` ...) holds entries of that language without the `language` field; an entry in it that names another language is skipped. For the same word or verb, the entry of the language's file wins over the one in `accents.json`.

#### Notation

Entries are written in the notation of the built-in lexicon:

| Mark | Meaning |
|------|----------|
| `'` | before the stressed vowel (or syllabic r); the tone is chosen automatically |
| `^` | before the stressed vowel: falling accent |
| `/` | before the stressed vowel: rising accent |
| `:` | after a long vowel |
| `*` | at the end: a stem, which also covers forms with up to three more letters (kontróla, kontróle, kontrólom) |
| `\|` | `osnova\|nastavak\|nastavak` (stem, then endings): one exact form for each ending; an empty ending is the stem itself |

Example file:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "kontr'o:l*", "comment": "kontróla, kontróle, kontrólom" },
        { "word": "sign'a:l|a|u|om|e|i|ima", "comment": "signála, signálu...; sìgnal stays as it is" },
        { "word": "p^oruk*", "comment": "pȍruka: falling accent on the first syllable" },
        { "word": "dir'ektor*", "language": "sr", "comment": "Serbian only, with any voice" },
        { "verb": "ur'e:d=i<p", "comment": "uréditi, urédim, urédio, uređen" },
        { "verb": "dijel:i", "comment": "podijeliti, raspodijeliti, podijelim, podijeljen" }
    ]
}
```

- `word`: a word, stem (`*`) or list of forms (`|`).
- `verb`: a verb. Write the whole stem with the accent of the infinitive, the `=` sign and the class: `i` for verbs in -iti/-im, `a` for -ati/-am, `u` for -nuti/-nem, `t` for -ati with a different stem in the present tense and `e` for that stem (`pok'a:z=t` and `pok'a:ž=e`). Markers can follow the class: `<` moves the accent one syllable back in the present tense, `p` also in the passive participle (*ùključim, ùključen*), the same in Croatian, Serbian and Bosnian, and `n` is for an imperative that is the same as a form of a noun (potvrdi, uredi), so it's read as a verb only at the start of a sentence. A verb with a long *ije* in its root is written as `korijen:vrsta` (root:class) and applies with every prefix.
- `language`: `hr`, `sr`, `bs`, `sl`, `pl`, `es` or `en` limits the entry to that language (`en` is English in its three accents, `en_us`, `en_gb` and `en_au` one accent alone), whichever voice is speaking; without it, the entry applies to all languages but Spanish and English (to Slovenian and Polish when it reads in their notation), which use only entries that name them (in Spanish, words alone, with one apostrophe before the stressed vowel: `v'ideo`). A Slovenian entry is written in the notation of Slovenian dictionaries (`mésto`, `člôvek`, `p'əs`, `d'é:la*`): an acute for a long stressed vowel (close é, ó), a circumflex for long open ê, ô, a grave for a short stressed vowel, `ə` for the schwa and `w` for an l pronounced like u (bíw). A Polish entry is always a word (there are no verb entries in Polish) and is written in its own notation: `'` before the stressed vowel (`matem'atyka`, `men'u`); `-` between two letters that are two sounds where the rules would read one (`mar-znąć`: r and z, not rz; `pod-ziemny`; `s-inus`: a hard s; `ne-utralny`: two vowels, not a diphthong); the spelling, an equals sign and the reading where the letters are read differently from how they're written (`jury=ż'iri`); a `*` at the end makes the entry a stem for every word that begins with its letters (`mar-zn*`: marznąć, marzniesz). English entries are described below.
- `comment`: a note for you; Laprdus doesn't read it.

An exact form takes precedence over a stem, a longer stem over a shorter one, and your entry over a built-in one. Accent marks written in the text itself, or in a main dictionary replacement (`telèfon`), take precedence over everything.

An invalid entry (no accent mark, two accents, an unknown letter or an unknown verb class) is skipped, and the others apply. On the command line, `laprdus -w` prints how many entries were accepted and what was wrong with the first one rejected; the NVDA add-on writes this to its log. You can hear the result right away:

```bash
laprdus -v zvonko "kontrola, signala, uredio"
```

**English.** English is corrected by entries for whole words, in `accents_en.json` or with the `language` field; verbs, stems and lists of forms don't apply to English. An English entry is the word, the `=` sign and how it's said, one character for each sound, with `'` before the stressed vowel and `%` before a vowel with a secondary stress. The vowels are named after the words of J. C. Wells's lexical sets (*Accents of English*, 1982), so that one entry serves the three accents: Laprdus makes each accent's own vowels from it, and an `r` written where American English has one is silent in British and Australian English when no vowel follows it. START is written `Ar`, NORTH and FORCE `Or`, NURSE `3r`, the ending of *letter* `@r`. An entry without `'`, or with a sign the notation doesn't have, is skipped; you can hear an entry with `laprdus -L en-US "tomato"`. A word whose accents differ in a way the sets don't capture gets an entry for one accent:

```json
{
    "version": "1.0",
    "entries": [
        { "word": "tomato=t@m'Ato", "language": "en", "comment": "PALM, as in British and Australian English" },
        { "word": "tomato=t@m'eto", "language": "en_us", "comment": "FACE in American English" }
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

**Editing:** you edit the accent dictionary like the other dictionaries: in the Laprdus Configurator on Windows (**Dictionaries...** button, dictionary type *Accent dictionary*, see [5.6](#56-editing-dictionaries-on-windows-laprdus-configurator)), in the Android app ([5.7](#57-editing-dictionaries-on-android)) and in the app for iPhone, iPad and Mac (Dictionaries tab, type *Accent Dictionary*). Every entry has the fields Entry, Kind of entry (word or verb), Language and Comment, and the editor checks it with the same rules Laprdus reads it by, so an invalid entry can't be saved. You can still edit the file by hand ([5.8](#58-editing-json-files-by-hand-advanced)); the apps on Android and Apple read it from the same folder as the other dictionaries when user dictionaries are on.

## 6. Voices

### 6.1 Available voices

Laprdus includes seventeen voices - one base, three derived, three formant and ten singing. **A voice speaks the languages it has a name in.** The formant voices Zvonko, Stojan and Mirsad speak all seven languages, English in each of its three accents, and have a name of their own in each (the "Languages and names" column), the singing voices speak all but Spanish and English under the same names, and the base and derived voices speak Croatian, Serbian and Bosnian; where a voice is asked for a language it doesn't speak (a Slovenian, Polish or English text with Josip), Zvonko speaks that text. The voice determines only the sound; the language (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish or English) determines the pronunciation rules, the accent dictionary, the number words (*tisuća* / *hiljada* / *tisoč* / *tysiąc* / *thousand*) and the letter names when spelling, and you choose it separately from the voice, in a different way on each platform (see [6.3](#63-choosing-a-voice)). *Native language* in the table is the language a voice speaks when nothing else is requested. Spanish is Latin American Spanish in its first version, which native speakers have not yet reviewed. **The default voice is Zvonko**, on all platforms and for all languages. The voice ID (in the ID column) is the same in every language and is written without diacritics on purpose, so that voices register safely on every platform; IDs from earlier versions (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) still work in saved settings and scripts. Vlado, a voice of earlier versions, has been removed: where he was chosen (`vlado`), Josip speaks.

| Voice | ID | Type | Native language | Languages and names | Description |
|------|--------|-------|---------------|------|------|
| **Josip** | `josip` | Base | Croatian | Croatian, Serbian, Bosnian | Male voice of normal pitch. |
| **Detence** | `detence` | Derived | Croatian | Croatian, Serbian, Bosnian | Child's voice. Derived from the Josip voice with a raised pitch. |
| **Baba** | `baba` | Derived | Croatian | Croatian, Serbian, Bosnian | Older female voice. Derived from the Josip voice with a slightly raised pitch. |
| **Đedo** | `djedo` | Derived | Serbian | Croatian, Serbian, Bosnian | Older male voice. Derived from the Josip voice with a lowered pitch. |
| **Zvonko** | `zvonko` | Formant | Croatian | Croatian *Zvonko*, Serbian *Milorad*, Bosnian *Senad*, Slovenian *Boštjan*, Polish *Janusz*, Spanish *Mateo*, English *Michael* | Male voice. Speech is generated by rule, without recordings. Default voice. |
| **Stojan** | `stojan` | Formant | Serbian | Croatian *Krešimir*, Serbian *Stojan*, Bosnian *Enes*, Slovenian *Matjaž*, Polish *Franciszek*, Spanish *Gabriel*, English *John* | Male voice, deeper and darker. Speech is generated by rule, without recordings. |
| **Mirsad** | `mirsad` | Formant | Bosnian | Croatian *Ante*, Serbian *Aleksandar*, Bosnian *Mirsad*, Slovenian *Jernej*, Polish *Piotr*, Spanish *Rafael*, English *Chris* | Male voice, higher and more melodic. Speech is generated by rule, without recordings. |
| **Orguljaš - Vila Velebita** | `orguljas` | Singing | Croatian | all but Spanish and English, the same name | Zvonko at the organ: sings *Vila Velebita*. |
| **Dalmacija Klapa** | `dalmacija_klapa` | Singing | Croatian | all but Spanish and English, the same name | Zvonko as a whole klapa: sings *Vila Velebita*. |
| **Lika Velebit** | `lika_velebit` | Singing | Croatian | all but Spanish and English, the same name | Zvonko sings in his own voice, at his own pitch: *Vila Velebita*. |
| **Trubač - Kreće se lađa francuska** | `trubac` | Singing | Serbian | all but Spanish and English, the same name | Stojan as a trumpet: sings *Kreće se lađa francuska*. |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Singing | Serbian | all but Spanish and English, the same name | Stojan as an accordion: sings *Kreće se lađa francuska*. |
| **Solunac** | `solunac` | Singing | Serbian | all but Spanish and English, the same name | Stojan sings in his own voice: *Kreće se lađa francuska*. |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Singing | Bosnian | all but Spanish and English, the same name | Mirsad sings sevdah: *Kad ja pođoh na Bembašu*. |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Singing | Bosnian | all but Spanish and English, the same name | Mirsad as a saz: sings *Kad ja pođoh na Bembašu*. |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Singing | Bosnian | all but Spanish and English, the same name | Mirsad sings in his own voice: *Kad ja pođoh na Bembašu*. |
| **Bećarac** | `becarac` | Singing | Croatian | all but Spanish and English, the same name | Zvonko sings a bećarac in his own voice: every ten-syllable couplet fits the tune. |

### 6.2 Base and derived voices

**The base voice** (Josip) uses physical phoneme recordings: real sound recordings of a speaker.

**Derived voices** (Detence, Baba, Đedo) use the same sound recordings as the base voice, but with an adjusted pitch:

- **Detence** uses Josip's phonemes at a pitch of 1.5x (higher voice)
- **Baba** uses Josip's phonemes at a pitch of 1.2x (slightly higher voice)
- **Đedo** uses Josip's phonemes at a pitch of 0.75x (lower voice)

Base and derived voices speak Croatian, Serbian and Bosnian: Josip says *hiljada* and spells *lje* in Serbian, Đedo says *tisuća* and *elj* in Croatian. They are not meant for Slovenian, Polish, Spanish or English: when one of those is chosen, Zvonko (Boštjan in Slovenian, Janusz in Polish, Mateo in Spanish, Michael in English) speaks in their place.

**Formant voices** (Zvonko, Stojan, Mirsad) use no recordings. Speech is computed entirely by rule, as with classic formant synthesizers: the sounds, stress and sentence intonation are worked out from the text, and then a formant synthesizer generates the audio. As a result, these voices:

- don't need voice data files
- stay clean and intelligible at very high rates, because rate and pitch don't come from audio processing after the fact
- have sentence intonation (statement, question, comma, exclamation)
- say numbers, like all voices, according to the selected language (Croatian: *tisuća*, *milijun*; Serbian: *hiljada*, *milion*, *dvesta*; Bosnian: *hiljada*, *milion*, *dvjesto*; Slovenian: *tisoč*, *milijon*, *enaindvajset*; Polish: *tysiąc*, *milion*, *dwadzieścia jeden*; Spanish: *mil*, *millón*, *veintiuno*; English: *thousand*, *million*, and in British and Australian English *one hundred and five*)

If a formant voice stresses a word on the wrong syllable, you can set the stress in the pronunciation dictionary with the usual accent marks, for example, `telèfon`, `gláva`, `kȕća` or `grȃd`.

**Singing voices** (Orguljaš - Vila Velebita, Dalmacija Klapa, Lika Velebit and Bećarac in Zvonko's voice; Trubač - Kreće se lađa francuska, Harmonikaš - Kreće se lađa francuska and Solunac in Stojan's; Sevdalija - Kad ja pođoh na Bembašu, Sazlija - Kad ja pođoh na Bembašu and Sarajevo Bembaša in Mirsad's) are formant voices that sing text instead of speaking it, as the singing voices of classic synthesizers and desktop computers did. Each syllable gets one note of a folk song (Zvonko's voices sing *Vila Velebita*, Stojan's *Kreće se lađa francuska*, Mirsad's *Kad ja pođoh na Bembašu*), in whichever of their five languages (Croatian, Serbian, Bosnian, Slovenian, Polish) is selected; the first verse of the song fits the melody exactly, and any other text is sung to the same melody, syllable by syllable, starting over with each new sentence the program sends. Speech rate sets the tempo, pitch transposes the song, and inflection sets the vibrato depth (0% turns it off). Instead of a larynx, each voice has its own "instrument": an organ with church reverb, a klapa of several voices with a bass an octave lower, a trumpet, two accordion reeds tuned a few cents apart, a sevdah singer's voice with a wide vibrato, and a saz with tremolo. Lika Velebit, Solunac and Sarajevo Bembaša sing in the ordinary voices of Zvonko, Stojan and Mirsad, with no instrument or reverb, and their song is transposed to the pitch at which they normally speak.

### 6.3 Choosing a voice

#### Windows SAPI5

SAPI5 offers each Laprdus voice once for every language it speaks, 89 voices, each named Laprdus, then the voice's name in that language and the language: Laprdus Zvonko - Croatian, Laprdus Krešimir - Croatian (Stojan), Laprdus Boštjan - Slovenian (Zvonko), Laprdus Janusz - Polish (Zvonko), Laprdus Michael - English (United Kingdom) (Zvonko), Laprdus Đedo - Serbian and so on. The SAPI5 voice chooses both the voice and the language; the Laprdus Configurator has no voice selection, and its settings apply to all of them. The default voice is Zvonko.

1. Open Control Panel
2. Select "Ease of Access" > "Speech Recognition" > "Text to Speech"
3. In the "Voice selection" drop-down list, select the voice and the language you want, for example Laprdus Krešimir - Croatian or Laprdus Boštjan - Slovenian
4. Click "Apply"

#### NVDA

In NVDA you choose the language and the voice separately (see [3.3](#33-nvda-settings)); the voice list shows the voices of the selected language, under their names in it. The default voice is Zvonko.

**Method 1: Speech settings**

1. Open the NVDA menu (NVDA+N)
2. Select Preferences > Settings > Speech
3. In the "Language" drop-down list, select Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish or one of the three Englishes (English (United States), English (United Kingdom), English (Australia))
4. In the "Voice" drop-down list, select the voice you want (the voices of that language: 17 in Croatian, Serbian and Bosnian, 13 in Slovenian and in Polish, 3 in Spanish, 3 in each English)
5. Press "OK" or "Apply"

**Method 2: Synth settings ring**

1. Press Ctrl+NVDA+Left Arrow or Right Arrow until you reach the "Voice" or "Language" setting, then use the Up or Down Arrow key to change the value
2. Or press Ctrl+NVDA+V to open the voice selection dialog

If NVDA's "Automatic language switching (when supported)" option is on, Laprdus switches among Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish and the three Englishes on its own, according to the language of the text, without changing the voice; where the voice doesn't speak that language, Zvonko speaks that text.

#### Linux (Speech Dispatcher)

Speech Dispatcher lists every voice for each language it speaks, under its name in that language (Stojan is listed as Krešimir under Croatian), and a voice can be chosen by any of its names. The language of the request (`-l`) sets the language, and the voice (`-y`) stays the one you chose; with no voice chosen, Zvonko speaks, in every language. English is three languages, `en-US`, `en-GB` and `en-AU`; `-l en` alone is the English set as `english` under `voice` in `settings.json`, else the accent of the system's region when that's the US, the United Kingdom or Australia, else American English. The symbolic voices are the same for all languages: MALE1 is Zvonko, MALE2 Josip, MALE3 Đedo, FEMALE1 Baba, CHILD_MALE Detence; in Slovenian, Polish, Spanish and English, which the recorded voices don't speak, Zvonko speaks for them.

```bash
# List the available voices
spd-say -o laprdus -L

# Use a specific voice (it speaks its native language)
spd-say -o laprdus -y Josip "Tekst na hrvatskom"
spd-say -o laprdus -y Đedo "Tekst na srpskom"

# A voice in another language it speaks
spd-say -o laprdus -l sr -y Zvonko "Zvonko govori srpski"
spd-say -o laprdus -l hr -y Đedo "Đedo govori hrvatski"
spd-say -o laprdus -l bs "Zvonko govori bosanski"
spd-say -o laprdus -l sl "Zvonko govori slovensko"
spd-say -o laprdus -l pl "Zvonko mówi po polsku"
spd-say -o laprdus -l en-GB -y John "John speaks British English"
```

To make a permanent change in the Orca screen reader:

1. Open the Orca settings (Insert+Spacebar)
2. On the "Voice" tab, select the voice you want from the drop-down list; the language Orca requests determines the language it speaks

#### Android

Laprdus offers the system every voice under each language it speaks (89 system voices: Josip and the voices derived from him aren't offered under Slovenian, Polish, Spanish and English, nor the singing voices under Spanish and English). The language requested by TalkBack or another app sets the language, and the voice stays the one selected in the app (where it doesn't speak that language, Zvonko speaks); the default is Zvonko.

1. Open the Laprdus app
2. Tap "Laprdus Settings"
3. In the "Voice" section, tap the **"Voice"** drop-down list
4. Select the voice you want from the list (it shows the voices of the language spoken, under their names in it; choosing a language the voice doesn't speak switches it to Zvonko)
5. In the **"Language"** menu, select the language for speech in the app itself; with "Force language" on, that language is also used when apps request another one

To change the default voice in the system:

1. Open Settings > Accessibility > Text-to-speech output
2. Tap the gear icon next to "Laprdus TTS"
3. Select the voice you want

#### Apple (iPhone, iPad and Mac)

In Spoken Content (iOS: Settings > Accessibility > Spoken Content > Voices; macOS: System Settings > Accessibility > Spoken Content > System voice > Manage Voices) and in VoiceOver's voice settings, every Laprdus voice is listed under each language it speaks, under its name in that language; the item you select chooses both the voice and the language. In the Laprdus app, the "Language" menu chooses the language for speech in the app itself and the "Voice" menu the voice, from the voices of that language. The default voice is Zvonko.

---

## 7. Troubleshooting

### 7.1 Common problems

#### No sound

1. Check that Laprdus is selected as the active synthesizer
2. Check that the volume isn't set to 0
3. Check the computer's system volume
4. Restart the program you're using

#### Speech is too fast or too slow

Adjust the speech rate:

- In NVDA: NVDA+N > Preferences > Settings > Speech > Rate
- On Android: Open the Laprdus app and adjust the rate slider in Laprdus Settings
- In the command-line program: use the `-r` option

#### NVDA can't find Laprdus

1. Check that the add-on is installed correctly (NVDA menu > Tools > Add-on store...)
2. Restart NVDA
3. Check that the add-on isn't disabled

#### Speech Dispatcher doesn't work on Linux

1. Check that the Laprdus module is installed:

        spd-say -O

2. Check the configuration:

        grep laprdus /etc/speech-dispatcher/speechd.conf

3. Restart Speech Dispatcher:

        systemctl --user restart speech-dispatcher

### 7.2 Diagnostic logs

#### NVDA add-on

To turn on diagnostic logs for the NVDA add-on:

1. Create an empty file named `laprdus_debug` in the temporary folder
    - Windows: `%TEMP%\laprdus_debug`
2. Restart NVDA
3. Logs are saved to `%TEMP%\laprdus_debug.log`

The log holds the beginning of every text NVDA speaks and every character it spells, so it can contain personal information: messages, names, addresses. Read it before you send it to anyone, remove what is private, and send it by email rather than attaching it to a public report. When you are done, delete `laprdus_debug` and `laprdus_debug.log` and restart NVDA.

#### Linux

Use the `-w` option for verbose output:

```bash
laprdus -w "Test"
```

### 7.3 Contact and support

For help and support:

- **Email:** hrvojekatic@gmail.com
- **Website:** https://hrvojekatic.com/laprdus
- **Source code:** https://github.com/hkatic/laprdus

When you report a problem, please include:

- Your Laprdus version
- Your operating system
- The screen reader you use (if applicable)
- A description of the problem
- The steps to reproduce the problem

Please don't put personal information, yours or anyone else's, in a public report.

---

Last updated: November 2026.

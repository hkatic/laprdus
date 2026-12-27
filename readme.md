# Laprdus

A Retro-type speech synthesizer for Croatian, Serbian, Bosnian and Slovenian languages using concatenative and formant synthesis.

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

## About

Laprdus is a text-to-speech (TTS) synthesizer for Croatian, Serbian, Bosnian and Slovenian languages. Its original voices use concatenative synthesis technology, joining pre-recorded phoneme units to produce speech output. Its formant voices are synthesized entirely by rule, in the tradition of synthesizer A and synthesizer C, and need no recordings at all. While not matching modern neural TTS quality, Laprdus offers high performance and minimal memory usage.

Laprdus was developed to provide screen reader users with simple and fast access to computers and mobile devices in their native language, for free.

Laprdus, started as my personal hobby project, is also meant to be experimental, allowing me to see how far I can go with it.

## Who is Laprdus for?

Laprdus is not intended for everyone. It's a good choice for those who enjoy the nostalgic sound of retro speech synthesizers from the 1980s and 1990s.

It may not suit users accustomed to the high voice quality of modern synthesizers that use AI and neural networks. However, Laprdus could be ideal for those who prioritize performance and minimal resource consumption over voice quality.

In short: modern synthesizers offer quality at the cost of resources; Laprdus offers performance at the cost of quality.

## Supported Platforms

- **Windows 7 SP1, 8, 8.1, 10 and 11** - via Microsoft SAPI5 standard, works with Narrator, NVDA, JAWS, and other SAPI5-compatible applications
- **[NVDA](https://github.com/nvaccess/nvda) Screen Reader** - dedicated addon for the free and open-source NVDA screen reader
- **Linux** - via Speech Dispatcher for Orca screen reader, plus command-line interface
- **Android** - built-in TTS engine for Android devices
- **Apple (iOS, iPadOS, macOS, visionOS)** - SwiftUI app with a speech synthesis provider extension that makes Laprdus voices available system-wide to VoiceOver and Spoken Content

## Features

- Croatian, Serbian, Bosnian and Slovenian speech synthesis (Latin and Cyrillic scripts)
- Seventeen voices (one recorded, three derived from it, three formant, ten singing presets): the formant and singing voices speak all four languages, the recorded and derived ones Croatian, Serbian and Bosnian
- Adjustable speech rate, pitch, and volume; voice quality, bass, midrange and treble for every voice
- Every slider of the settings screens in percent, the same on screen and from the screen reader (50 % is normal)
- Natural inflection based on punctuation
- Number reading as words (up to centillions) or digit-by-digit
- Configurable pause durations for punctuation marks and between words
- SSML on every platform, with nothing to turn on, and optional voice tags in the text (a backquote and a short code, after Eloquence) for the rate, pitch, voice, language and pauses
- Custom pronunciation dictionaries for words, symbols, and emoji, for every language or for one

## Voices

A voice speaks the languages it has a name in. Zvonko, Stojan and Mirsad speak all four languages under a name of each (Zvonko is Milorad in Serbian, Senad in Bosnian and Boštjan in Slovenian; Stojan is Krešimir in Croatian, Enes in Bosnian and Matjaž in Slovenian; Mirsad is Ante in Croatian, Aleksandar in Serbian and Jernej in Slovenian), the singing voices all four under one name, and Josip, Detence, Baba and Đedo Croatian, Serbian and Bosnian; in a language a voice does not speak, Zvonko speaks for it. The voice chooses the sound; the language (Croatian, Serbian, Bosnian or Slovenian) chooses the pronunciation rules, the accent lexicon, the number words (*tisuća* / *hiljada* / *tisoč*) and the letter names used for spelling, and is set separately on each platform: the **Language** setting of the NVDA add-on, whose voice list then shows the voices of that language (it also follows NVDA's automatic language switching), the SAPI5 voices, one for every voice in every language it speaks (*Laprdus Zvonko - Croatian*, *Laprdus Krešimir - Croatian*, *Laprdus Boštjan - Slovenian*), the language of the system voice on Android and Apple (every voice is listed under each language it speaks), `-L hr|sr|bs|sl` on the command line and `spd-say -l` with Speech Dispatcher. A voice's *native language* in the table is what it speaks when nothing else is asked for; no voice is natively Slovenian. **Zvonko is the default voice** on every platform and for every language.

| Voice | ID | Type | Native language | Description |
|-------|----|------|-----------------|-------------|
| **Josip** | `josip` | Recorded | Croatian | Adult male |
| **Detence** | `detence` | Derived | Croatian | Child voice (higher pitch) |
| **Baba** | `baba` | Derived | Croatian | Grandmother voice (slightly higher pitch) |
| **Đedo** | `djedo` | Derived | Serbian | Grandfather voice (lower pitch; made of Josip's recordings) |
| **Zvonko** | `zvonko` | Formant | Croatian | Adult male, synthesized by rule; the default voice |
| **Stojan** | `stojan` | Formant | Serbian | Adult male, lower and darker, synthesized by rule |
| **Mirsad** | `mirsad` | Formant | Bosnian | Adult male, higher and more melodic, synthesized by rule |
| **Orguljaš - Vila Velebita** | `orguljas` | Singing | Croatian | Zvonko at the pipe organ, sings *Vila Velebita* |
| **Dalmacija Klapa** | `dalmacija_klapa` | Singing | Croatian | Zvonko as a whole klapa (a Dalmatian a cappella group), sings *Vila Velebita* |
| **Trubač - Kreće se lađa francuska** | `trubac` | Singing | Serbian | Stojan as a trumpet, sings *Kreće se lađa francuska* |
| **Harmonikaš - Kreće se lađa francuska** | `harmonikas` | Singing | Serbian | Stojan as an accordion, sings *Kreće se lađa francuska* |
| **Sevdalija - Kad ja pođoh na Bembašu** | `sevdalija` | Singing | Bosnian | Mirsad singing sevdah, sings *Kad ja pođoh na Bembašu* |
| **Sazlija - Kad ja pođoh na Bembašu** | `sazlija` | Singing | Bosnian | Mirsad as a saz, sings *Kad ja pođoh na Bembašu* |
| **Lika Velebit** | `lika_velebit` | Singing | Croatian | Zvonko singing with his own voice, at his own pitch, *Vila Velebita* |
| **Solunac** | `solunac` | Singing | Serbian | Stojan singing with his own voice, *Kreće se lađa francuska* |
| **Sarajevo Bembaša** | `sarajevo_bembasa` | Singing | Bosnian | Mirsad singing with his own voice, *Kad ja pođoh na Bembašu* |
| **Bećarac** | `becarac` | Singing | Croatian | Zvonko singing a bećarac, the two-line song of Slavonia, with his own voice |

The IDs are plain ASCII without diacritics on purpose, so that they register safely on every platform. The IDs of earlier versions (`djed`, `klapa`, `pjevac`, `pevac`, `solist`) are still accepted in settings files and scripts and resolve to the renamed voices.

### Formant voices

Zvonko, Stojan and Mirsad do not play back recordings. A text front end turns the text into sounds (letter-to-sound rules, stress placement, clitics, voicing assimilation, the *ije* diphthong, syllabic *r*), a rule system turns the sounds into formant movements, durations and intonation, and a Klatt-style cascade/parallel synthesizer turns those into audio.

- No voice data files: the voices work wherever the library does
- Rate and pitch are applied at the source, so speech stays clean at any speed
- Sentence intonation for statements, questions, commas and exclamations

### Singing presets

In the tradition of the singing voices of classic synthesizers and desktop computers (pipe organ, cellos and the like), each formant voice also comes as two singing presets. A preset sings whatever text it is given, one syllable per note, to a folk song of its country that is in the public domain, and starts the song over with every utterance; the first stanza of the song fits its tune syllable for syllable. The voice's vocal tract is kept, so the words stay understandable, and only the "larynx" is replaced: a pipe organ with a sub-octave stop and a church reverb, a small choir of detuned voices with a bass an octave down, a trumpet that gets brighter the louder it plays, two accordion reeds tuned a few cents apart, a sung voice with a wide slow vibrato and a singer's formant, and a plucked saz with tremolo picking.

| Preset | ID | Sings | Song |
|--------|----|-------|------|
| Orguljaš - Vila Velebita | `orguljas` | pipe organ (Zvonko) | Vila Velebita (anonymous, 1882) |
| Dalmacija Klapa | `dalmacija_klapa` | one-man klapa (Zvonko) | Vila Velebita |
| Trubač - Kreće se lađa francuska | `trubac` | trumpet (Stojan) | Kreće se lađa francuska (Milosavljević) |
| Harmonikaš - Kreće se lađa francuska | `harmonikas` | accordion (Stojan) | Kreće se lađa francuska |
| Sevdalija - Kad ja pođoh na Bembašu | `sevdalija` | sevdah singer (Mirsad) | Kad ja pođoh na Bembašu (traditional) |
| Sazlija - Kad ja pođoh na Bembašu | `sazlija` | saz (Mirsad) | Kad ja pođoh na Bembašu |
| Lika Velebit | `lika_velebit` | Zvonko's own voice, at his own pitch | Vila Velebita |
| Solunac | `solunac` | Stojan's own voice | Kreće se lađa francuska |
| Sarajevo Bembaša | `sarajevo_bembasa` | Mirsad's own voice | Kad ja pođoh na Bembašu |
| Bećarac | `becarac` | Zvonko's own voice | the bećarac tune (traditional, Slavonia); any ten-syllable couplet fits |

The rate slider sets the tempo, the pitch slider transposes the song, and the inflection setting sets the depth of the vibrato (0% switches it off). Like every other voice, a preset sings in whichever of the four languages is chosen; its native language is that of its song.

```bash
laprdus -v dalmacija_klapa "Oj ti vilo, vilo Velebita, ti našeg roda diko, tvoja slava jeste nama sveta, tebi Hrvat kliko."
laprdus -v harmonikas -r 1.2 "Kreće se lađa francuska sa pristaništa solunska."
laprdus -v sevdalija "Kad ja pođoh na Bembašu, na Bembašu, na vodu."
laprdus -v becarac "U mog strica osam kobasica, sedam prži, osmu strina drži."
```
- Number words follow the chosen language, for every voice (*tisuća* / *hiljada*, *milijun* / *milion*, *dvjesto* / *dvesta*)
- Stress can be written in the text or in a pronunciation dictionary with the usual accent marks (`telèfon`, `gláva`, `kȕća`, `grȃd`)

Tuning notes and the measurements the voices are based on are in [docs/formant.md](docs/formant.md).

## Installation

### Windows SAPI5

1. Download `Laprdus_SAPI5_Setup.exe` from the [releases page](https://github.com/hkatic/laprdus/releases)
2. Run the installer (recommended: Run as Administrator)
3. The Laprdus voices appear in Windows TTS settings, one for every voice in every language it speaks, 64 in all: **Laprdus Zvonko - Croatian**, **Laprdus Krešimir - Croatian**, **Laprdus Boštjan - Slovenian** and so on. The SAPI5 voice chooses both the voice and the language. The installer removes the voices registered by earlier versions on install, upgrade and repair.

### NVDA Addon

1. Download `laprdus-*.nvda-addon` from the [releases page](https://github.com/hkatic/laprdus/releases)
2. Double-click the file to install
3. Restart NVDA when prompted
4. Select Laprdus in NVDA Settings > Speech; the **Language** list chooses Croatian, Serbian, Bosnian or Slovenian and the **Voice** list holds the voices of that language (17 in Croatian, Serbian and Bosnian, 13 in Slovenian; NVDA's automatic language switching also switches among the four)

### Linux

**Debian/Ubuntu:**
```bash
sudo dpkg -i laprdus_amd64.deb
systemctl --user restart speech-dispatcher
```

**Fedora:**
```bash
sudo rpm -i laprdus.x86_64.rpm
```

**Arch Linux:**
```bash
makepkg -si
```

**From tarball:**
```bash
tar xf laprdus-linux-x86_64.tar.xz
cd laprdus-linux-x86_64
sudo ./install.sh
```

### Android

1. Download and install the APK file
2. Go to Settings > Accessibility > Text-to-speech
3. Select "Laprdus TTS" as the preferred engine

### Apple (iOS, iPadOS, macOS, visionOS)

Laprdus for Apple platforms is currently distributed as source code only — it is not yet on the App Store or TestFlight. Build and install it with Xcode as described in [Apple (iOS / iPadOS / macOS / visionOS)](#apple-ios--ipados--macos--visionos) below.

After the app has been launched once, the Laprdus voices become available system-wide:

- **iOS/iPadOS**: Settings > Accessibility > Spoken Content > Voices > Others
- **macOS**: System Settings > Accessibility > Spoken Content > System voice > Manage Voices
- VoiceOver users can select the voices in the VoiceOver speech settings

## Command Line Usage

```bash
# Speak text
laprdus "Dobar dan!"

# Use a different voice (it speaks its native language, Serbian for Đedo)
laprdus -v djedo "Zdravo svete!"

# A voice in another language it speaks: Zvonko speaking Serbian, Đedo speaking Croatian
laprdus -L sr "Zdravo svete!"
laprdus -v djedo -L hr "Dobar dan svima!"

# Adjust rate and pitch
laprdus -r 1.5 -p 1.2 "Brži i viši govor"

# Output to WAV file
laprdus -o output.wav "Text to save"

# Read from file
laprdus -i document.txt

# List available voices
laprdus -l
```

### CLI Options

| Option | Description |
|--------|-------------|
| `-v, --voice` | Voice (zvonko (default), stojan, mirsad, josip, detence, baba, djedo, or a singing preset: orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac) |
| `-L, --language` | Language: `hr`, `sr`, `bs` or `sl`, of those the voice speaks; without this option a voice speaks its native language |
| `-r, --speech-rate` | Speech rate (0.5-2.0, default: 1.0; the formant voices accept 0.25-4.0) |
| `-p, --speech-pitch` | Speech pitch (0.5-2.0, default: 1.0; the formant voices accept 0.25-4.0) |
| `-I, --inflection` | Inflection of the formant voices, 0-100% (default: 50; 0 is a monotone, 100 the widest melody) |
| `-a, --acceleration` | Rate multiplier of the formant voices, 0.5-3.0 (default: 1.0) |
| `-V, --speech-volume` | Volume (0.0-1.0, default: 1.0) |
| `-B, --volume-boost` | Louder speech through a peak limiter, for noisy places |
| `--head-size`, `--breathiness`, `--roughness`, `--brightness` | Voice quality, 0-100 each (default: 50 = the voice as it is) |
| `--bass`, `--mid`, `--treble` | Bass below 200 Hz, midrange around 1 kHz (500 Hz to 2 kHz) and treble above 4 kHz, 0-100: -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is) |
| `-d, --numbers-digits` | Read numbers digit-by-digit |
| `-c, --comma-pauses` | Comma pause duration in ms |
| `-e, --period-pauses` | Period pause duration in ms |
| `--word-pauses` | Pause duration between words in ms (default: 0 = none) |
| `--voice-tags` | Follow the voice tags in the text (listed in `docs/laprdus.md`, 4.10); without it they are read out |
| `--plain` | Read an SSML document as it is written; without it a text that is a whole `<speak>` document is followed |
| `-o, --output-file` | Output to WAV file |
| `-i, --input-file` | Read text from file |
| `-l, --list-voices` | List available voices with their native language |
| `-h, --help` | Show help |

### Inflection, acceleration, voice quality, bass, midrange and treble

Every voice has these settings, on every platform:

- **Inflection** (0-100%, default 50%): how much the pitch moves. 0% is a monotone, 50% the melody measured on real speech, 100% twice that.
- **Acceleration** (0.5x-3.0x, default 1.0x; on the settings screens 0-100 %, default 50 %): multiplies the speech rate, so the top of the rate slider of your screen reader or app reaches a higher (or lower) rate. The setting shows, after its percentage, the rate the top of the slider then reaches in words per minute (Zvonko speaks about 175 words per minute at the normal rate, so 2.0x acceleration takes the slider's top from 350 to 700 words per minute).
- **Voice quality** (each 0-100, default 50 = the voice as it is), after the voice-parameter model of a classic formant synthesizer: **Head size** (the length of the vocal tract: 0 40 % longer with every formant x0.7, 100 30 % shorter with x1.4; every voice), **Breathiness** (from a pressed, hard voice without breath at 0 to a whisper at 100) and **Roughness** (the voice's jitter and shimmer from none, a perfectly steady voice, to eight times, above 50 also a rasp; both for Zvonko, Stojan, Mirsad and the singing presets) and **Brightness** (the tone from dull to sharp, a tilt of the whole sound, so 0 also softens s and š and takes the edge off a phone's speaker at full volume). The Windows Configurator has them behind the "Voice quality..." button, Android and the Apple app as sliders under the volume, the CLIs as `--head-size`, `--breathiness`, `--roughness`, `--brightness`. Under NVDA they are sliders of NVDA's own voice settings (the Configurator's values are for SAPI5).
- **Bass**, **Midrange** and **Treble** (each 0-100, default 50 = the sound exactly as it is): a shelf below 200 Hz, a peak around 1 kHz (500 Hz to 2 kHz) and a shelf above 4 kHz on the whole sound of every voice, each from -12 dB at 0 to +12 dB at 100; a limiter holds what they raise, so nothing is clipped. In the Configurator's "Voice quality..." dialog, in NVDA's voice settings and in the CLI as `--bass`, `--mid`, `--treble`; the Android and Apple apps have them as well. In Croatian and Serbian they are "Niski tonovi", "Srednji tonovi" and "Visoki tonovi", in Slovenian "Nizki toni", "Srednji toni" and "Visoki toni".

The rate and pitch sliders of the formant voices also go further than those of the recorded voices: 0.25x to 4.0x instead of 0.5x to 2.0x.

**Every slider in percent.** The settings screens (the Windows Configurator, Android, the Apple app) show every slider as a percentage, and the screen reader says the same percentage, never an internal value; only the pauses stay in milliseconds. For the rate, the pitch and the acceleration 50 % is the normal 1.0x, 0 % the lowest and 100 % the highest value, and every step changes the value by the same ratio: on a formant voice 25 % is 0.5x, 75 % 2.0x and 100 % 4.0x; on a recorded voice 0 % is 0.5x and 100 % 2.0x; the acceleration runs from 0.5x at 0 % to 3.0x at 100 %. The settings themselves are stored as before, so nothing you set is lost (a saved rate of 1.5x shows as 65 %), and the CLI and `settings.json` keep the multipliers.

## Configuration and Dictionaries

Laprdus stores user settings and custom dictionaries in platform-specific locations:

| Platform | Location |
|----------|----------|
| Windows | `%APPDATA%\Laprdus\` |
| Linux | `~/.config/Laprdus/` |
| Android | Managed through the app interface |
| Apple | Managed through the app interface (stored in the app group container, shared with the speech extension) |

### Configuration Files

| File | Purpose |
|------|---------|
| `settings.json` | User preferences (voice, rate, pitch, volume, pauses, inflection level and acceleration of the formant voices, etc.) |
| `user.json` | Custom pronunciation dictionary for words and phrases |
| `spelling.json` | Character pronunciations for spelling mode |
| `emoji.json` | Emoji-to-text mappings for emoji reading |
| `accents.json` | Accent lexicon: word stress, length and tone, as words, stems, paradigms or whole verbs in the notation of the built-in lexicon (`{ "word": "kontr'o:l*" }`, `{ "verb": "ur'e:d=i<p" }`); an optional `"language"` limits an entry to Croatian, Serbian, Bosnian or Slovenian (a Slovenian entry is the word spelled as pronounced with the dictionaries' accent marks: `{ "word": "člôvek", "language": "sl" }`); parsed once at load, so it costs nothing per utterance; edited as the Accent dictionary in the Windows Configurator and the Android and Apple apps |

Every dictionary may also have a file for one language next to the file for every language, named with the language's code: `user_sl.json`, `spelling_hr.json`, `emoji_sr.json`, `accents_bs.json`. While a language is spoken, its own file's entries come first, and your entries come before the bundled ones (so your entry for a word the bundled dictionary also has is the one used). The dictionary editors of the Windows Configurator, the Android app and the Apple app have a language choice next to the dictionary type. The bundled dictionaries work the same way (`internal.json`, `spelling.json`, `emoji.json` and, for example, `emoji_sl.json`).

### Dictionary Format

Dictionaries use JSON format. Example `user.json` entry:

```json
{
    "version": "1.0",
    "entries": [
        {
            "grapheme": "GitHub",
            "phoneme": "Githab",
            "caseSensitive": false,
            "wholeWord": true
        }
    ]
}
```

For detailed dictionary documentation, see the [User Guide (Croatian language only)](docs/laprdus.md#5-rječnici).

## Building from Source

### Prerequisites

| Requirement | Purpose |
|-------------|---------|
| Rust 1.85+ (rustup) | The engine and every program; Cargo is the build system |
| MSVC build tools | Windows: linker for the `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc` targets |
| SCons, Python 3.9+ | NVDA addon build only (`pip install scons`) |
| InnoSetup 6+ | Windows installer |
| Android SDK/NDK, cargo-ndk | Android build |
| libasound2-dev, pkg-config | Linux audio (ALSA; the CLI plays through it) |
| Xcode 26+ (on macOS) | Apple build (iOS, iPadOS, macOS) |

`cargo xtask <step>` runs the build steps Cargo does not do by itself: `data`, `windows`, `build`, `install`, `dist` (`cargo xtask` without a step lists them).

### Voice Data Generation

Laprdus voices are stored as packed binary files (`.bin`) containing pre-recorded phoneme WAV samples. The build system automatically generates these from source phoneme recordings.

**Source structure:**
```
data/
├── hr/
│   ├── Josip/          # Croatian voice phonemes (WAV files)
│   │   ├── A.wav
│   │   └── ...
│   ├── dictionary.json # Pronunciation dictionary
│   ├── spelling.json
│   └── emoji.json
└── sl/
    └── emoji.json      # Slovenian emoji names
```

**Generate voice data:**
```bash
cargo xtask data
```

**Output:**
- `data/voices/Josip.bin` - Packed Croatian voice data
- `data/dictionary/` - `internal.json`, `spelling.json`, `emoji.json` (for every language, from `data/hr/`) and the dictionaries of single languages, `internal_<code>.json`, `spelling_<code>.json`, `emoji_<code>.json` from `data/<code>/` (today `emoji_sl.json`)

All platform builds (SAPI5, NVDA, Linux, Android, Apple) source voice data from `data/voices/` and the dictionaries from `data/dictionary/`. Both folders are generated and not checked in.

**Note:** `cargo xtask build`, `install` and `dist` and the Android Gradle build run this step themselves.

### Quick Build (Recommended)

Use the master build script which handles all dependencies automatically:

**Linux/macOS/WSL:**
```bash
./scripts/build-all.sh all          # Build all platforms
./scripts/build-all.sh sapi5        # Windows SAPI5 + installer
./scripts/build-all.sh nvda         # NVDA addon
./scripts/build-all.sh linux        # Linux components
./scripts/build-all.sh android      # Android APK
./scripts/build-all.sh macos        # macOS library and CLI
./scripts/build-all.sh macos-release # macOS release: notarized app DMG + CLI tarball (needs a Developer ID)
./scripts/build-all.sh voice-data   # Generate voice data only
```

**Windows (CMD or PowerShell):**
```cmd
scripts\build-all.cmd all           # Build all platforms
scripts\build-all.cmd sapi5         # Windows SAPI5 + installer
scripts\build-all.cmd nvda          # NVDA addon
scripts\build-all.cmd android       # Android APK
scripts\build-all.cmd voice-data    # Generate voice data only
```

> **Note:** Windows users should use the `.cmd` scripts. The `.sh` scripts require a Unix shell (Linux, macOS, or WSL).

### Manual Build Commands

#### Windows SAPI5, CLI and Configurator

```bash
# Voice data and dictionaries
cargo xtask data

# SAPI5 DLLs, laprdus.exe and laprdgui.exe for both architectures
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
cargo xtask windows
cargo xtask windows-legacy   # the same for Windows 7 SP1, 8 and 8.1 (dist/windows-legacy-*)

# Build installer (requires InnoSetup)
iscc installers/windows/laprdus_sapi5.iss
```

Output: `dist/windows-x64/` (`laprd64.dll`, `laprdus.exe`, `laprdgui.exe`), `dist/windows-x86/` (`laprd32.dll`, `laprdus.exe`, `laprdgui.exe`), `installers/windows/Output/Laprdus_SAPI5_Setup_2.1.0.exe`

#### NVDA Addon

```bash
# Build prerequisites first
cargo xtask data
cargo xtask windows
cargo xtask windows-legacy   # the same for Windows 7 SP1, 8 and 8.1 (dist/windows-legacy-*)

# Build addon (automatically copies DLLs, voice data, dictionaries)
cd src/platform/windows/nvda && scons
```

Output: `src/platform/windows/nvda/laprdus-*.nvda-addon`

**Important:** Always use SCons to build the NVDA addon. Never manually create the archive or edit generated files like `manifest.ini`.

#### Linux

```bash
# Install dependencies (Debian/Ubuntu)
sudo apt install pkg-config libasound2-dev

# Voice data, CLI, Speech Dispatcher module and the C API library
cargo xtask build

# Install (default prefix /usr/local; --destdir stages for a package)
sudo cargo xtask install --prefix /usr

# Release tarball with install.sh
cargo xtask dist
```

Output:
- `target/release/laprdus`
- `target/release/sd_laprdus`
- `target/release/liblaprdus_capi.so` (installed as `liblaprdus.so.2.1.0` with the links `liblaprdus.so.2` and `liblaprdus.so`)
- `dist/linux-<arch>/laprdus-<version>-linux-<arch>.tar.xz`

#### macOS (CLI and C API library)

```bash
cargo xtask build                 # host architecture
cargo xtask dist --universal      # Apple Silicon + Intel tarball in dist/macos-universal/
```

#### Android

```bash
cd src/platform/android
./gradlew assembleDebug    # Debug build
./gradlew assembleRelease  # Release build
```

Output: `src/platform/android/app/build/outputs/apk/*/app-*.apk`

#### Apple (iOS / iPadOS / macOS / visionOS)

The Apple port lives in `src/platform/apple/Laprdus/Laprdus.xcodeproj` and contains three targets:

| Target | Purpose |
|--------|---------|
| `Laprdus` | Multiplatform SwiftUI app (main screen, settings, dictionaries, about) |
| `LaprdusVoices` | Speech synthesis provider extension — registers the voices with the system for VoiceOver/Spoken Content |
| `LaprdusTests` | Unit tests |

##### Prerequisites

1. A Mac with **Xcode 26 or newer**. For visionOS, also install the visionOS platform in Xcode > Settings > Components.
2. An **Apple ID** signed into Xcode (Xcode > Settings > Accounts). A free account is enough for development on your own devices; a paid Apple Developer Program membership is only needed for App Store/TestFlight distribution and removes the 7-day provisioning expiry of free accounts.
3. **Voice data**. The packed voice files (`data/voices/*.bin`) are generated, not checked in. On a fresh checkout, generate them once from the repository root:

   ```bash
   cargo xtask data
   # or: ./scripts/build-all.sh voice-data
   ```

   The Xcode project references `data/voices/Josip.bin` and the dictionaries in `data/dictionary/` directly, so this step must happen before the first build.
4. **Rust** (rustup) with the targets of the platforms you build: the engine is a Rust static library that a build phase of the Xcode project compiles (`src/platform/apple/build-rust-engine.sh`):

   ```bash
   rustup target add aarch64-apple-darwin x86_64-apple-darwin \
       aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```

##### Code signing setup (first time only)

1. Open `src/platform/apple/Laprdus/Laprdus.xcodeproj` in Xcode.
2. Select the project in the navigator, then for **each** of the `Laprdus` and `LaprdusVoices` targets, open **Signing & Capabilities** and pick your team under **Team**. Signing is automatic.
3. If Xcode reports that the bundle identifier is already in use (it is registered to the original author), change the bundle identifiers to your own reverse-DNS prefix. Keep the pattern: the extension identifier must be prefixed by the app identifier (e.g. `com.example.Laprdus` and `com.example.Laprdus.voices`).
4. The app and the extension share settings and user dictionaries through the app group `group.com.hrvojekatic.laprdus`. If you changed the bundle identifiers, also change the app group identifier in both targets' Signing & Capabilities and in `Shared/AppGroup.swift` so they match. The app still works without a valid app group — it falls back to local storage — but then the extension cannot see settings and dictionaries saved by the app.

##### Running on a Mac

1. In Xcode's run destination chooser (toolbar, next to the scheme), select **My Mac**.
2. Press **Run** (Cmd+R). The app launches with the debugger attached.
3. Or from the command line:

   ```bash
   cd src/platform/apple/Laprdus
   xcodebuild -scheme Laprdus -destination 'platform=macOS' build -allowProvisioningUpdates
   ```

4. On the first launch macOS may ask you to confirm opening an app from an identified developer — allow it in System Settings > Privacy & Security if prompted.
5. After the first launch, the voices appear in System Settings > Accessibility > Spoken Content > System voice > Manage Voices, and in VoiceOver's voice settings.

##### Preparing a physical iPhone or iPad

1. **Pair the device with Xcode first**: connect the iPhone/iPad to the Mac with a cable (the first pairing is much more reliable over USB than over Wi-Fi). Unlock the device, tap **Trust This Computer** and enter the passcode. In Xcode, open Window > Devices and Simulators and wait until the device shows as ready — the first-time preparation copies debug symbols and can take several minutes.
2. **Enable Developer Mode on the device** (required since iOS 16): Settings > Privacy & Security > Developer Mode > on. The device restarts and asks you to confirm.

   **If the Developer Mode item is not visible** in Settings > Privacy & Security: iOS hides it until the device has been paired with Xcode or has received a development-signed app. Complete step 1 first, then check again. If it still does not appear:
   - try pressing **Run** in Xcode once anyway — the install attempt itself usually makes the option appear, or
   - reboot the device while it is still connected to the Mac, or
   - run `xcrun devmodectl streaming` on the Mac with the device plugged in — it prompts the device to offer Developer Mode.
3. Optional — **wireless debugging**: in Window > Devices and Simulators, select the device and check **Connect via network**. After that, the cable is only needed for the initial pairing.
4. **Select the right scheme and destination**: in the Xcode toolbar, make sure the **Laprdus** scheme is selected (Product > Scheme > Laprdus), then select your device as the run destination next to it, and press **Run** (Cmd+R).

   > **Note:** If Xcode asks you to "choose an app to run", the **LaprdusVoices** scheme is selected instead of **Laprdus**. LaprdusVoices is an app extension, which cannot run on its own, so Xcode asks for a host app. Switch to the Laprdus scheme (that dialog is only useful when deliberately debugging the extension — see [Debugging](#debugging)).
5. **Free (personal team) accounts only**: the first install fails to launch until you trust the developer certificate on the device: Settings > General > VPN & Device Management > select your developer certificate > Trust. Then launch again. Apps signed with a free account expire after 7 days — just run from Xcode again to refresh.
6. After the first launch of the app, the LaprdusVoices extension registers with the system. Enable the voices: Settings > Accessibility > Spoken Content > Voices > Others > Laprdus. VoiceOver users: VoiceOver Settings > Speech > Voice.

Command-line build for a connected device:

```bash
cd src/platform/apple/Laprdus
xcodebuild -scheme Laprdus -destination 'generic/platform=iOS' build -allowProvisioningUpdates
```

##### Preparing an Apple Vision Pro

1. Install the visionOS platform in Xcode > Settings > Components.
2. On the headset, enable Developer Mode: Settings > Privacy & Security > Developer Mode.
3. Pair over Wi-Fi: both devices on the same network, then Xcode > Window > Devices and Simulators > Discovered, select the Vision Pro and enter the pairing code shown in the headset.
4. Select the Vision Pro as the run destination and press **Run**.

##### Debugging

- **App**: run from Xcode (Cmd+R); breakpoints, the console, and the memory/thread debugger work as usual. The engine is the Rust static library `liblaprdus_capi.a`, which a script phase of the project builds (`src/platform/apple/build-rust-engine.sh`) and both targets link; the Swift code and the engine run in the same process. (The Apple build has not yet been run on a Mac since the engine moved to Rust.)
- **Speech extension**: the `LaprdusVoices` extension runs in its own process, started on demand by the system. To debug it, use the `LaprdusVoices` scheme (Run > it asks for a host app — choose Settings on iOS or any speech client on macOS), or attach to the running process via Debug > Attach to Process when a client (e.g. VoiceOver or Spoken Content) is using a Laprdus voice.
- **Logs**: the extension's `os_log`/`print` output is visible in Console.app — filter by process `LaprdusVoices` (on iOS, select the device in Console.app's sidebar).
- **Unit tests**: Product > Test in Xcode, or:

  ```bash
  cd src/platform/apple/Laprdus
  xcodebuild test -scheme Laprdus -destination 'platform=macOS'
  ```

  The tests exercise real synthesis through the engine, the dictionary store, and the settings store.
- **After changing the engine or voices**: if you change a voice's phoneme recordings, regenerate voice data (see prerequisites) and rebuild — the `.bin` files are copied into the app and extension bundles at build time. Engine changes are picked up by the next build: the script phase runs Cargo again and both targets link the new library.

##### Testing checklist for Apple

- [ ] App builds and launches on macOS and on a physical iPhone/iPad
- [ ] Speak/Stop works on the main screen with each voice and in each of the four languages
- [ ] Settings changes (rate, pitch, volume, pauses) are audible in the app
- [ ] Dictionary entries affect pronunciation
- [ ] Laprdus voices appear in the system voice list after the first app launch
- [ ] VoiceOver can read with a Laprdus voice, including character-by-character (spelling) navigation
- [ ] UI is fully usable with VoiceOver on iOS and macOS

### Build Output Locations

| Platform | Output |
|----------|--------|
| Windows SAPI5 x64 | `dist/windows-x64/laprd64.dll` |
| Windows SAPI5 x86 | `dist/windows-x86/laprd32.dll` |
| Windows Installer | `installers/windows/Output/Laprdus_SAPI5_Setup_2.1.0.exe` |
| Windows CLI | `dist/windows-x64/laprdus.exe`, `dist/windows-x86/laprdus.exe` |
| NVDA Addon | `src/platform/windows/nvda/laprdus-*.nvda-addon` |
| Linux Library | `target/release/liblaprdus_capi.so` |
| Linux CLI | `target/release/laprdus` |
| Linux Speech Dispatcher | `target/release/sd_laprdus` |
| Linux / macOS tarball | `dist/<os>-<arch>/laprdus-<version>-<os>-<arch>.tar.xz` |
| Android APK | `src/platform/android/app/build/outputs/apk/*/app-*.apk` |
| Apple app + extension | Xcode DerivedData (`Laprdus.app` with embedded `LaprdusVoices.appex`); use Product > Archive for distributable builds |

### Clean Build

```bash
cargo clean                                 # Everything Cargo built (target/)
```

The staged files in `dist/`, `data/voices/` and `data/dictionary/` are rebuilt by `cargo xtask`; delete them by hand for a from-scratch build.

```bash
rm -rf dist data/voices data/dictionary
```

## Documentation

- **[User Guide (Croatian)](docs/laprdus.md)** - Complete user manual
- **[Developer Documentation](docs/dev.md)** - Technical documentation for contributors
- **[CLAUDE.md](CLAUDE.md)** - AI assistant context and build reference

## License

GNU General Public License v3.0 - see [LICENSE](LICENSE) for details.

The stress of English words (`src/common/languages/{hr,sr,bs}/tables/english.txt`) is derived from the
[CMU Pronouncing Dictionary](https://github.com/cmusphinx/cmudict), Copyright (C) 1993-2015
Carnegie Mellon University, under a BSD-style licence; its full notice is in `english.rs` next to those tables and in
section 8.4 of the [user guide](docs/laprdus.md).

The stress of Slovenian words (`src/common/languages/sl/tables/`) is derived from two Slovenian dictionaries, both
under CC BY-SA 4.0: [Sloleks 3.1](http://hdl.handle.net/11356/2080) (CJVT, University of Ljubljana; CLARIN.SI) and
OptiLEX, Slovar izgovarjav (Jerneja Žganec Gros, Tanja Mirtič, Miroslav Romih, Kozma Ahačič; ZRC SAZU, Ljubljana 2022,
DOI [10.3986/9789610506720](https://doi.org/10.3986/9789610506720)). How the tables are made is described in
"4a. Slovenian" of [docs/formant.md](docs/formant.md).

Which ekavian or ikavian spelling stands for which ijekavian word (`src/common/languages/{hr,sr,bs}/tables/jat.txt`) is
derived from hrLex 1.3 and srLex 1.3 (Nikola Ljubešić; CLARIN.SI, [11356/1232](http://hdl.handle.net/11356/1232) and
[11356/1233](http://hdl.handle.net/11356/1233)), both under CC BY-SA 4.0. `tools/formant/jat_words.py` makes the table.

The stress of common Croatian, Serbian and Bosnian words (`src/common/languages/{hr,sr,bs}/tables/stress.txt`) is derived
from [ParlaSpeech 3.0](http://hdl.handle.net/11356/1833) (Nikola Ljubešić, Peter Rupnik, Ivan
Porupski, Taja Kuzman Pungeršek, Danijel Koržinek, Matyáš Kopp; CLARIN.SI), hrLex 1.3 and srLex 1.3, and the Serbo-Croatian entries of the English
[Wiktionary](https://en.wiktionary.org) as extracted by [kaikki.org](https://kaikki.org/dictionary/Serbo-Croatian/)
(Tatu Ylonen), all under CC BY-SA 4.0, and was compared with *Školski rječnik hrvatskoga jezika* (rjecnik.hr) and
*Hrvatski jezični portal* (hjp.znanje.hr). The table is under CC BY-SA 4.0. `tools/formant/stress_words.py` makes it.

## Author

**Hrvoje Katić**

- **Email**: [hrvojekatic@gmail.com](mailto:hrvojekatic@gmail.com)
- **Website**: https://hrvojekatic.com/laprdus (alternative download location)

## Links

- **Source Code**: https://github.com/hkatic/laprdus
- **Releases**: https://github.com/hkatic/laprdus/releases

## Contributing

Contributions are welcome. Please read [CLAUDE.md](CLAUDE.md) for technical details before submitting pull requests.

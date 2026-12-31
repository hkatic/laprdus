---
paths:
  - "src/platform/cli/**"
---
# The command-line program

Moved from `CLAUDE.md` on 2026-11-23, unchanged. Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

## The CLI on Windows

#### Windows CLI

There is one command-line program, `laprdus` (`src/platform/cli`, crate `laprdus-cli`), for Windows, Linux and macOS. It plays through the system's audio device with the `rodio` crate (WASAPI on Windows).

```bash
cargo xtask windows                    # both architectures, staged in dist/
cargo xtask windows-legacy   # the same for Windows 7 SP1, 8 and 8.1 (dist/windows-legacy-*)
cargo build --release -p laprdus-cli   # the host architecture only
```

Output:
- `dist/windows-x64/laprdus.exe` (64-bit)
- `dist/windows-x86/laprdus.exe` (32-bit)
- `target/release/laprdus.exe` (the host architecture, from `cargo build`)

The CLI is automatically included in the SAPI5 installer. For standalone use:
```bash
# Show help
laprdus.exe -h

# List available voices (each with its native language and its names in the
# languages it speaks: Krešimir (hr), Stojan (sr), Enes (bs), Matjaž (sl))
laprdus.exe -l

# Speak text to audio device (Zvonko, Croatian)
laprdus.exe "Dobar dan!"

# A voice in another language it speaks (the recorded voices speak hr, sr, bs;
# -v josip -L sl is refused and lists the voices of Slovenian)
laprdus.exe -v djedo -L hr "Dobar dan svima!"
laprdus.exe -L sr "Zdravo svete!"

# Output to WAV file
laprdus.exe -o output.wav "Text to speak"

# Use specific voice with options
laprdus.exe -v djedo -r 1.5 -p 1.2 "Zdravo svete!"

# Read from file
laprdus.exe -i input.txt -o output.wav

# Read from stdin
echo "Text" | laprdus.exe -o output.wav
```

**CLI Options:**
| Option | Description |
|--------|-------------|
| `-v, --voice` | Select voice (zvonko (default), stojan, mirsad, josip, detence, baba, djedo, or a singing preset; old ids accepted, `vlado` as josip) |
| `-L, --language` | Language hr, sr, bs, sl or pl, of those the voice speaks (a voice named with `-v` in another one is refused; one from `settings.json` is spoken for by Zvonko); without it a voice speaks its native language |
| `-r, --speech-rate` | Speech rate 0.5-2.0 (default: 1.0); formant voices 0.25-4.0 |
| `-p, --speech-pitch` | Speech pitch 0.5-2.0 (default: 1.0); formant voices 0.25-4.0 |
| `-I, --inflection` | Inflection level 0-100 (default: 50; 0 is a monotone) |
| `-a, --acceleration` | Rate multiplier 0.5-3.0 (default: 1.0) |
| `--head-size` | Voice quality: vocal tract length 0-100 (default: 50 = the voice as it is; 0 40 % longer, formants x0.71, a deeper voice; 100 30 % shorter, x1.4, a higher voice) |
| `--breathiness` | Breath 0-100: 0 a tense voice, 100 a whisper (default: 50; formant voices) |
| `--roughness` | Roughness 0-100: 0 perfectly steady, above 50 a rasp (default: 50; formant voices) |
| `--brightness` | Tone 0-100 (default: 50; 0 dull, with softer s and š, 100 sharp) |
| `--bass` | Bass 0-100: a shelf below 200 Hz, -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is; every voice) |
| `--mid` | Midrange 0-100: a peak at 1 kHz (500 Hz to 2 kHz), -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is; every voice) |
| `--treble` | Treble 0-100: a shelf above 4 kHz, -12 dB at 0, +12 dB at 100 (default: 50 = the sound as it is; every voice) |
| `-V, --speech-volume` | Volume 0.0-1.0 (default: 1.0) |
| `-B, --volume-boost PERCENT` | Volume boost 0-100: 0 is 12 dB quieter, 75 the loudest without distortion (what the option without a value was until 2026-12-31), 100 the loudest, distorted (default: 50 = the level as it is) |
| `-d, --numbers-digits` | Speak numbers as digits |
| `--voice-tags` | Follow the voice tags in the text (`` `vs75 ``, `` `v2 ``, `` `p500 ``: `docs/laprdus.md`); without it, unless `speech.voice_tags` of `settings.json` is on, they are read out |
| `--plain` | Read a `<speak>` document (SSML) out as it is written; without it a text that is a whole such document is followed |
| `-s, --spell` | Spell the text character by character |
| `-S, --spelling-speed` | Spelling cadence 0-100; lower adds longer pauses (default: 50) |
| `-m, --spelling-mode` | `sounds` (b, c, d; default) or `names` (be, ce, de); Polish is spelled by names in both |
| `-c, --comma-pauses` | Comma pause duration in ms |
| `-e, --period-pauses` | Pause after a sentence (`.`, `!`, `?`) in ms |
| `--word-pauses` | Pause between words in ms (0-2000; default: 0, none) |
| `-o, --output-file` | Output to WAV file |
| `-i, --input-file` | Read text from file |
| `-D, --data-dir` | Voice data directory |
| `-l, --list-voices` | List available voices |
| `-w, --verbose` | Enable verbose output |
| `-h, --help` | Show help message |

## The CLI on Linux

### Command-Line Interface Usage

```bash
# Basic usage
laprdus "Dobar dan!"

# Select voice (speaks its native language, Serbian for Đedo)
laprdus -v djedo "Zdravo svete!"

# Select the language separately, of those the voice speaks
laprdus -v djedo -L hr "Dobar dan svima!"
laprdus -L bs "Dobar dan!"

# Adjust parameters
laprdus -r 1.5 -p 1.2 -V 0.8 "Brzo i visoko"

# Output to WAV file
laprdus -o output.wav "Text to save"

# Read from file
laprdus -i input.txt -o speech.wav

# Pipe from stdin
echo "Tekst" | laprdus

# List available voices
laprdus -l
```

#### CLI Options

| Option | Long Form | Description |
|--------|-----------|-------------|
| `-v` | `--voice` | Select voice (zvonko (default), stojan, mirsad, josip, detence, baba, djedo, or a singing preset; old ids accepted, `vlado` as josip) |
| `-L` | `--language` | Language hr, sr, bs, sl or pl, of those the voice speaks (`laprdus -l` names them); without it a voice speaks its native language |
| `-r` | `--speech-rate` | Speech rate (0.5-2.0, default 1.0; formant voices 0.25-4.0) |
| `-p` | `--speech-pitch` | Speech pitch (0.5-2.0, default 1.0; formant voices 0.25-4.0) |
| `-I` | `--inflection` | Inflection level (0-100, default 50) |
| `-a` | `--acceleration` | Rate multiplier (0.5-3.0, default 1.0) |
| | `--head-size` | Voice quality: vocal tract length 0-100 (default 50 = the voice as it is) |
| | `--breathiness` | Breath 0-100: 0 a tense voice, 100 a whisper (default 50; formant voices) |
| | `--roughness` | Roughness 0-100: 0 perfectly steady, above 50 a rasp (default 50; formant voices) |
| | `--brightness` | Tone 0-100 (default 50; 0 dull, with softer s and š, 100 sharp) |
| | `--bass` | Bass 0-100: below 200 Hz, -12 dB at 0, +12 dB at 100 (default 50 = the sound as it is) |
| | `--mid` | Midrange 0-100: around 1 kHz (500 Hz to 2 kHz), -12 dB at 0, +12 dB at 100 (default 50 = the sound as it is) |
| | `--treble` | Treble 0-100: above 4 kHz, -12 dB at 0, +12 dB at 100 (default 50 = the sound as it is) |
| `-V` | `--speech-volume` | Volume (0.0-1.0, default 1.0) |
| `-B` | `--volume-boost` | Volume boost 0-100 (default 50 = the level as it is; 0 quieter, 75 the loudest without distortion, 100 the loudest, distorted) |
| `-d` | `--numbers-digits` | Speak numbers as digits |
| | `--voice-tags` | Follow the voice tags in the text (off by default) |
| | `--plain` | Read a `<speak>` document (SSML) out as it is written |
| `-s` | `--spell` | Spell the text character by character |
| `-S` | `--spelling-speed` | Spelling cadence 0-100; lower adds longer pauses (default: 50) |
| `-m` | `--spelling-mode` | `sounds` (default) or `names`; Polish is spelled by names in both |
| `-c` | `--comma-pauses` | Comma pause duration in ms |
| `-e` | `--period-pauses` | Pause after a sentence (`.`, `!`, `?`) in ms (default 100) |
| `-x` | `--exclamationmark-pauses` | Accepted and without effect: `-e` holds |
| `-q` | `--questionmark-pauses` | Accepted and without effect: `-e` holds |
| `-n` | `--newline-pauses` | Newline pause duration in ms |
| | `--word-pauses` | Pause between words in ms (0-2000, default 0: none) |
| `-o` | `--output-file` | Output to WAV file |
| `-i` | `--input-file` | Read text from file |
| `-h` | `--help` | Show help |

## Arguments that are not UTF-8

`main()` reads `args_os()` (2026-12-25, I-133; `args()` panics at such an
argument): the values of `-i`, `-o` and `-D`, attached or not, stay the name the
system gave (`value_from()`), everything else is read with U+FFFD for what is not
UTF-8. Test: `cli_takes_arguments_that_are_not_utf8` (Linux alone).

## Playing the sound

`play()` closes the stream when the system has taken the last sample, and what the
device has not played by then is thrown away, so a short silence goes behind the
sound (`LAST_SILENCE_MS`, less what the sound ends with; 2026-12-29, I-310). The
sound goes straight to the mixer of the stream: `rodio::Sink` plays the first 512
samples at 48 kHz whatever their rate. `println!` of this crate does not panic where
nobody reads the output (`laprdus -l | head -5`).

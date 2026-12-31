//! `laprdus`: speak text or write it to a WAV file from the command line.

use laprdus::config::{UserConfig, UserSettings};
use laprdus::engine::Engine;
use laprdus::language::Language;
use laprdus::markup::{Markup, TextOptions};
use laprdus::params::{NumberMode, SpellingMode, VoiceParams};
use laprdus::voice::{self, Age, DEFAULT_VOICE_ID, VOICES, Voice};
use rodio::Source;
use std::ffi::{OsStr, OsString};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// In place of the standard library's, which panics where nobody reads the
/// output any more (`laprdus -w "..." | head -1`; ISSUES.md I-310): what cannot
/// be printed is lost, and the text is spoken all the same.
macro_rules! println {
    ($($line:tt)*) => {
        let _ = writeln!(std::io::stdout(), $($line)*);
    };
}

/// Where the packages install the voices and dictionaries on Unix.
const DATA_DIRECTORIES: [&str; 2] = ["/usr/share/laprdus", "/usr/local/share/laprdus"];

/// What the command line asks for; the user's settings give the defaults.
struct Options {
    text: String,
    voice: String,
    /// The voice was named with -v (not taken from the user's settings).
    voice_given: bool,
    /// hr, sr, bs, sl or pl; `None`: the voice's native language.
    language: Option<String>,
    params: VoiceParams,
    spell: bool,
    /// A <speak> document is read out as it is written.
    plain: bool,
    output_file: Option<PathBuf>,
    input_file: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    verbose: bool,
}

/// What the program is to do.
enum Command {
    Speak(Box<Options>),
    Help,
    ListVoices,
}

fn directory_of_program() -> PathBuf {
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_owned)).unwrap_or_default()
}

/// The voice data directory when `-D` does not name one: `voices` next to
/// the program (Windows), `../share/laprdus` (a tarball), or where the
/// packages install it.
fn default_data_dir() -> PathBuf {
    let program = directory_of_program();
    let candidates = [program.join("voices"), program.join("../share/laprdus"), program.clone()];
    candidates
        .into_iter()
        .chain(DATA_DIRECTORIES.map(PathBuf::from))
        .find(|dir| dir.join("Josip.bin").is_file())
        .unwrap_or_else(|| if cfg!(windows) { program.join("voices") } else { DATA_DIRECTORIES[0].into() })
}

/// The directory of the bundled dictionaries: the data directory (Unix) or
/// `dictionaries` next to the program (Windows), the first that has the
/// pronunciation dictionary under either of its names.
fn bundled_dictionaries(data_dir: &Path) -> Option<PathBuf> {
    [data_dir.to_owned(), directory_of_program().join("dictionaries")]
        .into_iter()
        .find(|dir| ["internal.json", "dictionary.json"].iter().any(|name| dir.join(name).is_file()))
}

fn help(program: &str) -> String {
    format!(
        "LaprdusTTS - Croatian/Serbian/Bosnian/Slovenian/Polish/Spanish Text-to-Speech Engine
Version {version}

Usage:
  {program} [OPTIONS] \"Text to speak\"
  {program} [OPTIONS] -i input.txt
  echo \"Text\" | {program} [OPTIONS]

Options:
  -v, --voice ID             Select voice (default: {DEFAULT_VOICE_ID})
                             Available: the voices and singing presets
                             listed below
  -L, --language CODE        Language to speak: hr (Croatian), sr (Serbian),
                             bs (Bosnian), sl (Slovenian), pl (Polish), es
                             (Latin American Spanish, es-419), or English in
                             one of three accents: en-US (General American),
                             en-GB (Southern British), en-AU (Australian);
                             hr-HR and the like are accepted. en alone is
                             the accent of voice.english in settings.json,
                             else that of the system's region, else en-US.
                             Without -L the voice speaks its native
                             language (-l lists it)
  -r, --speech-rate RATE     Speech rate 0.5-2.0 (default: 1.0);
                             formant voices accept 0.25-4.0
  -p, --speech-pitch PITCH   Speech pitch 0.5-2.0 (default: 1.0);
                             formant voices accept 0.25-4.0
  -V, --speech-volume VOL    Volume 0.0-1.0 (default: 1.0)
  -B, --volume-boost PERCENT Louder or quieter speech 0-100 (default: 50 =
                             the level as it is; 0 quieter, 75 the loudest
                             without distortion, 100 the loudest, distorted)
  -I, --inflection PERCENT   Inflection 0-100 (default: 50; 0 is a monotone)
  -a, --acceleration FACTOR  Rate multiplier 0.5-3.0 (default: 1.0)
      --head-size PERCENT    Voice quality: vocal tract length 0-100
                             (default: 50 = the voice as it is; 0 40% longer,
                             formants x0.7; 100 30% shorter, x1.4)
      --breathiness PERCENT  Breath 0-100: 0 a tense voice, 100 a whisper
                             (default: 50 = the voice as it is; formant voices)
      --roughness PERCENT    Roughness 0-100: 0 perfectly steady, above 50 a rasp
                             (default: 50; formant voices)
      --brightness PERCENT   Tone 0-100 (default: 50; 0 dull, with softer s and
                             sh, 100 sharp)
      --bass PERCENT         Bass 0-100: below 200 Hz, -12 dB at 0, +12 dB at 100
                             (default: 50 = the sound as it is)
      --mid PERCENT          Midrange 0-100: around 1 kHz (500 Hz to 2 kHz),
                             -12 dB at 0, +12 dB at 100 (default: 50)
      --treble PERCENT       Treble 0-100: above 4 kHz, -12 dB at 0, +12 dB at 100
                             (default: 50 = the sound as it is)
  -d, --numbers-digits       Speak numbers as digits (jedan-dva-tri)
      --voice-tags           Follow voice tags in the text: a backquote with a
                             code, such as vs75 (rate), vb60 (pitch), v2 (voice)
                             or p500 (pause); off, they are read out
      --plain                Read a <speak> document (SSML) out as it is
                             written, instead of following it
  -s, --spell                Spell the text character by character
  -S, --spelling-speed PERCENT
                             Spelling cadence 0-100 (default: 50); lower
                             adds longer pauses, speech rate unchanged
  -m, --spelling-mode MODE   How letters are spelled: sounds (b, c, d;
                             default) or names (be, ce, de); Polish is
                             spelled by names in both modes
  -c, --comma-pauses MS      Pause duration for commas (default: 100)
  -e, --period-pauses MS     Pause duration for periods (default: 100)
  -x, --exclamationmark-pauses MS
                             Accepted; exclamation marks use the period pause
  -q, --questionmark-pauses MS
                             Accepted; question marks use the period pause
  -n, --newline-pauses MS    Pause duration for newlines (default: 100)
      --word-pauses MS       Pause duration between words (default: 0 = none)
  -o, --output-file FILE     Output to WAV file instead of speakers
  -i, --input-file FILE      Read text from file (- for stdin)
  -D, --data-dir DIR         Voice data directory (default: {data_dir})
  -l, --list-voices          List available voices
  -w, --verbose              Enable verbose output
  -h, --help                 Show this help message

Examples:
  {program} \"Dobar dan!\"
  {program} -v djedo -L hr -r 1.5 \"Dobar dan svima!\"
  {program} -v zvonko -L bs \"Dobar dan, kako ste?\"
  {program} -L sl \"Dober dan, kako ste?\"
  {program} -L pl \"Dzień dobry, jak się masz?\"
  {program} -L es \"¿Cómo está usted?\"
  {program} -L en-GB \"Good morning, how are you?\"
  {program} -v stojan -L en-AU \"John speaks Australian English.\"
  {program} -i document.txt -o speech.wav
  echo \"Jedan, dva, tri\" | {program}

Voices, with their names in the languages they speak:
{voices}
Singing presets (formant voices that sing the text to a folk song, in hr,
sr, bs, sl and pl, under one name; -r sets the tempo, -p transposes, -I
sets the vibrato):
{presets}",
        version = Engine::version(),
        data_dir = default_data_dir().display(),
        voices = speaking_voice_lines(),
        presets = preset_lines(),
    )
}

/// The code -L takes for a language, as the help and the lists write it:
/// "hr", "sl", and for English, whose region is its accent, "en-GB".
fn option_code(language: Language) -> &'static str {
    if language.is_english() { language.code() } else { language.short_code() }
}

/// A voice's names in the languages it speaks, the languages that share a
/// name together: "Krešimir (hr), Stojan (sr), Enes (bs), Matjaž (sl),
/// Franciszek (pl), Gabriel (es), John (en-US, en-GB, en-AU)", "Josip (hr, sr,
/// bs)".
fn names_of(voice: &Voice) -> String {
    let mut names: Vec<(&str, Vec<&str>)> = Vec::new();
    for language in voice.languages() {
        let name = voice.name_in(language).unwrap_or(voice.display_name);
        match names.iter_mut().find(|(known, _)| *known == name) {
            Some((_, codes)) => codes.push(option_code(language)),
            None => names.push((name, vec![option_code(language)])),
        }
    }
    let names: Vec<String> = names.iter().map(|(name, codes)| format!("{name} ({})", codes.join(", "))).collect();
    names.join(", ")
}

/// The speaking voices of the help, from the registry.
fn speaking_voice_lines() -> String {
    let mut lines = String::new();
    // The formant voices first, the default among them, then the recorded ones
    let speaking = VOICES.iter().filter(|voice| !(voice.is_formant() && voice.base_voice_id.is_some()));
    let (formant, recorded): (Vec<&&Voice>, Vec<&&Voice>) = speaking.partition(|voice| voice.is_formant());
    for voice in formant.into_iter().chain(recorded) {
        let kind = match (voice.is_formant(), voice.base_voice_id) {
            (true, _) if voice.id == DEFAULT_VOICE_ID => "formant synthesis, the default voice".to_owned(),
            (true, _) => "formant synthesis".to_owned(),
            (false, None) => "recorded".to_owned(),
            (false, Some(_)) => match voice.age {
                Age::Child => "recorded, child".to_owned(),
                age => format!("recorded, {} {}", voice.gender.as_str(), age.as_str()).to_lowercase(),
            },
        };
        lines += &format!("  {:<8} - {}\n             ({kind})\n", voice.id, names_of(voice));
    }
    lines
}

/// The singing presets of the help, from the registry, with what they play.
fn preset_lines() -> String {
    let mut lines = String::new();
    for voice in VOICES.iter().filter(|voice| voice.is_formant() && voice.base_voice_id.is_some()) {
        let base = voice.base_voice_id.unwrap_or_default();
        let what = match voice.id {
            "orguljas" => format!("{base} at the pipe organ"),
            "dalmacija_klapa" => format!("{base} as a whole klapa"),
            "trubac" => format!("{base} on the trumpet"),
            "harmonikas" => format!("{base} on the accordion"),
            "sevdalija" => format!("{base} singing sevdah"),
            "sazlija" => format!("{base} on the saz"),
            "becarac" => format!("{base} singing a bećarac"),
            _ => format!("{base} singing as himself"),
        };
        lines += &format!("  {:<16} - {}\n                     ({what})\n", voice.id, voice.display_name);
    }
    lines
}

/// The language codes for -L: "hr|sr|bs|sl|pl|es|en-US|en-GB|en-AU".
fn language_codes() -> String {
    Language::ALL.map(option_code).join("|")
}

fn list_voices() -> String {
    let mut list = String::from(
        "Available voices:\n\n\
         ID                Native lang  Gender    Age       Names\n\
         ----------------  -----------  --------  --------  -------------------------\n",
    );
    for voice in VOICES {
        list += &format!(
            "{:<16}  {:<11}  {:<8}  {:<8}  {}\n",
            voice.id,
            voice.language.code(),
            voice.gender.as_str(),
            voice.age.as_str(),
            names_of(voice)
        );
    }
    list + &format!(
        "\nA voice speaks the languages it is named in: choose one with -L {}.\n\
         The singing presets speak hr, sr, bs, sl and pl.\n",
        language_codes()
    )
}

/// The options with their short letters; `true`: takes a value.
const OPTIONS: [(&str, char, bool); 34] = [
    ("voice", 'v', true),
    ("language", 'L', true),
    ("speech-rate", 'r', true),
    ("speech-pitch", 'p', true),
    ("speech-volume", 'V', true),
    ("volume-boost", 'B', true),
    ("inflection", 'I', true),
    ("acceleration", 'a', true),
    ("head-size", '1', true),
    ("breathiness", '2', true),
    ("roughness", '3', true),
    ("brightness", '4', true),
    ("bass", '5', true),
    ("mid", '7', true),
    ("treble", '6', true),
    ("numbers-digits", 'd', false),
    ("voice-tags", '8', false),
    ("plain", '9', false),
    ("spell", 's', false),
    ("spelling-speed", 'S', true),
    ("spelling-mode", 'm', true),
    ("comma-pauses", 'c', true),
    ("period-pauses", 'e', true),
    ("exclamationmark-pauses", 'x', true),
    ("questionmark-pauses", 'q', true),
    ("newline-pauses", 'n', true),
    ("word-pauses", '0', true),
    ("output-file", 'o', true),
    ("input-file", 'i', true),
    ("data-dir", 'D', true),
    ("help", 'h', false),
    ("list-voices", 'l', false),
    ("list", 'l', false),
    ("verbose", 'w', false),
];

/// (Option letter, value) pairs and the words of the text.
type Arguments = (Vec<(char, OsString)>, Vec<String>);

/// The value attached to an option: what stands in `argument` from `at`, which
/// is behind the option's own letters and so behind ASCII alone. A file's name
/// need not be UTF-8 (one unpacked from an old archive on Linux), and is kept
/// as it is (ISSUES.md I-133).
fn value_from(argument: &OsStr, at: usize) -> OsString {
    if let Some(text) = argument.to_str() {
        return text[at..].into();
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        OsStr::from_bytes(&argument.as_bytes()[at..]).to_owned()
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        OsString::from_wide(&argument.encode_wide().skip(at).collect::<Vec<_>>())
    }
}

/// The command line as (option letter, value) pairs and the words of the
/// text: options may be bundled (`-dB`), take their value attached or as the
/// next argument, and stand before or after the text; `--` ends them.
fn split_arguments(arguments: &[OsString]) -> Result<Arguments, String> {
    let (mut options, mut words) = (Vec::new(), Vec::new());
    let mut rest = arguments.iter();
    let spoken = |word: &OsString| word.to_string_lossy().into_owned();
    while let Some(whole) = rest.next() {
        let argument = &*whole.to_string_lossy();
        // `attached`: where in the argument its value begins
        let mut value_for = |letter: char, attached: Option<usize>, name: &str| match attached {
            Some(at) => Ok((letter, value_from(whole, at))),
            None => rest.next().map(|value| (letter, value.clone())).ok_or(format!("option {name} needs a value")),
        };
        if argument == "--" {
            words.extend(rest.by_ref().map(spoken));
        } else if let Some(long) = argument.strip_prefix("--") {
            let (name, attached) =
                long.split_once('=').map_or((long, None), |(name, _)| (name, Some("--".len() + name.len() + 1)));
            let &(_, letter, takes_value) =
                OPTIONS.iter().find(|(known, ..)| *known == name).ok_or(format!("unknown option --{name}"))?;
            options.push(if takes_value { value_for(letter, attached, argument)? } else { (letter, OsString::new()) });
        } else if let Some(letters) = argument.strip_prefix('-').filter(|letters| !letters.is_empty()) {
            for (at, letter) in letters.char_indices() {
                let &(_, _, takes_value) = OPTIONS
                    .iter()
                    .find(|&&(_, known, _)| known == letter && !letter.is_ascii_digit())
                    .ok_or(format!("unknown option -{letter}"))?;
                if takes_value {
                    let begin = "-".len() + at + letter.len_utf8();
                    let attached = Some(begin).filter(|&begin| begin < argument.len());
                    options.push(value_for(letter, attached, &format!("-{letter}"))?);
                    break;
                }
                options.push((letter, OsString::new()));
            }
        } else {
            words.push(argument.to_owned());
        }
    }
    Ok((options, words))
}

/// An option as a message names it: `-r`, and by its long name where its letter
/// is a digit, which only stands for it in the table (`--head-size`, where the
/// messages said `-1`; ISSUES.md I-310).
fn name_of(letter: char) -> String {
    match OPTIONS.iter().find(|&&(_, known, _)| known == letter && letter.is_ascii_digit()) {
        Some((long, ..)) => format!("--{long}"),
        None => format!("-{letter}"),
    }
}

fn number<T: std::str::FromStr>(value: &str, letter: char) -> Result<T, String> {
    value.trim().parse().map_err(|_| format!("option {}: '{value}' is not a number", name_of(letter)))
}

fn parse(arguments: &[OsString], settings: &UserSettings) -> Result<Command, String> {
    let mut options = Options {
        text: String::new(),
        voice: match settings.default_voice.as_str() {
            "" => DEFAULT_VOICE_ID.into(),
            voice => voice.to_owned(),
        },
        voice_given: false,
        language: None,
        params: settings.to_voice_params(),
        spell: false,
        plain: false,
        output_file: None,
        input_file: None,
        data_dir: None,
        verbose: false,
    };
    let (given, words) = split_arguments(arguments)?;
    for (letter, given) in given {
        let value = given.to_string_lossy().into_owned();
        let params = &mut options.params;
        // The engine narrows the rate and pitch for the recorded voices.
        match letter {
            'v' => {
                options.voice = value;
                options.voice_given = true;
            }
            'L' => options.language = Some(value),
            'r' => params.speed = number::<f32>(&value, letter)?.clamp(0.25, 4.0),
            'p' => params.user_pitch = number::<f32>(&value, letter)?.clamp(0.25, 4.0),
            'V' => params.volume = number::<f32>(&value, letter)?.clamp(0.0, 1.0),
            'B' => params.volume_boost = number::<i32>(&value, letter)?.clamp(0, 100),
            'I' => params.inflection_level = (number::<f32>(&value, letter)? / 100.0).clamp(0.0, 1.0),
            'a' => params.acceleration = number::<f32>(&value, letter)?.clamp(0.5, 3.0),
            '1' => params.head_size = number::<i32>(&value, letter)?.clamp(0, 100),
            '2' => params.breathiness = number::<i32>(&value, letter)?.clamp(0, 100),
            '3' => params.roughness = number::<i32>(&value, letter)?.clamp(0, 100),
            '4' => params.brightness = number::<i32>(&value, letter)?.clamp(0, 100),
            '5' => params.bass = number::<i32>(&value, letter)?.clamp(0, 100),
            '7' => params.mid = number::<i32>(&value, letter)?.clamp(0, 100),
            '6' => params.treble = number::<i32>(&value, letter)?.clamp(0, 100),
            'd' => params.number_mode = NumberMode::DigitByDigit,
            '8' => params.voice_tags = true,
            '9' => options.plain = true,
            's' => options.spell = true,
            'S' => params.spelling_speed = number::<i32>(&value, letter)?.clamp(0, 100),
            'm' => {
                params.spelling_mode = match value.as_str() {
                    "sounds" => SpellingMode::LetterSounds,
                    "names" => SpellingMode::LetterNames,
                    _ => return Err(format!("spelling mode must be 'sounds' or 'names', not '{value}'")),
                }
            }
            'c' => params.pause_settings.comma_pause_ms = number(&value, letter)?,
            'e' => params.pause_settings.sentence_pause_ms = number(&value, letter)?,
            // Exclamation and question marks use the period pause.
            'x' | 'q' => drop(number::<u32>(&value, letter)?),
            'n' => params.pause_settings.newline_pause_ms = number(&value, letter)?,
            '0' => params.pause_settings.word_pause_ms = number(&value, letter)?,
            'o' => options.output_file = Some(given.into()),
            'i' => options.input_file = Some(given.into()),
            'D' => options.data_dir = Some(given.into()),
            'h' => return Ok(Command::Help),
            'l' => return Ok(Command::ListVoices),
            'w' => options.verbose = true,
            _ => return Err(format!("unknown option -{letter}")),
        }
    }
    options.text = words.join(" ");
    Ok(Command::Speak(Box::new(options)))
}

fn read_stdin() -> String {
    let mut bytes = Vec::new();
    // What could be read is spoken.
    let _ = std::io::stdin().read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A 16-bit PCM mono WAV file.
fn wav(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_size = (samples.len() * 2) as u32;
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
    file.extend(b"RIFF");
    file.extend((36 + data_size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend(1u16.to_le_bytes()); // PCM
    file.extend(1u16.to_le_bytes()); // channels
    file.extend(sample_rate.to_le_bytes());
    file.extend((sample_rate * 2).to_le_bytes()); // bytes per second
    file.extend(2u16.to_le_bytes()); // block align
    file.extend(16u16.to_le_bytes()); // bits per sample
    file.extend(b"data");
    file.extend(data_size.to_le_bytes());
    file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    file
}

/// The silence behind a sound that is played, in milliseconds. The stream is
/// closed when the system has taken the last sample, and what the device has
/// not played by then is thrown away: on Linux 100 ms of buffer, the 25 ms that
/// are being written and what the sound server holds, on Windows and macOS
/// their smaller buffers. Until 2026-12-29 that was the end of the speech
/// (*Dobar da*), unless a period or a line break had put a pause behind it
/// (ISSUES.md I-310).
const LAST_SILENCE_MS: u32 = if cfg!(target_os = "linux") { 200 } else { 100 };

/// How many samples of silence `samples` need behind them, less the ones they
/// end with already: more would only keep the user waiting.
fn silence_behind(samples: &[i16], sample_rate: u32) -> usize {
    let needed = (sample_rate * LAST_SILENCE_MS / 1000) as usize;
    needed - samples.iter().rev().take(needed).take_while(|&&sample| sample == 0).count()
}

/// Hands the mixer of a stream a sound with the silence it needs. The mixer
/// drops the sound once it has taken all of it, and with it the sender, which
/// ends the wait of whoever has the receiver. (Not through a rodio::Sink: it
/// plays the first 512 samples it is given at 48 kHz, so the first 23 ms of
/// every text were played in 11.)
fn hand_over(mixer: &rodio::mixer::Mixer, samples: Vec<i16>, sample_rate: u32) -> Receiver<()> {
    let silence = silence_behind(&samples, sample_rate);
    let sound = samples.into_iter().chain(std::iter::repeat_n(0, silence));
    let sound: Vec<f32> = sound.map(|sample| f32::from(sample) / 32768.0).collect();
    let sound = rodio::buffer::SamplesBuffer::new(1, sample_rate, sound);
    let (playing, ended) = channel();
    mixer.add(sound.periodic_access(Duration::from_secs(1), move |_| _ = &playing));
    ended
}

fn play(samples: Vec<i16>, sample_rate: u32) -> Result<(), String> {
    let mut stream =
        rodio::OutputStreamBuilder::open_default_stream().map_err(|error| format!("no audio device: {error}"))?;
    // It would say on standard error, after every text, that it was dropped.
    stream.log_on_drop(false);
    let _ = hand_over(stream.mixer(), samples, sample_rate).recv();
    Ok(())
}

/// Prints the help or the list of voices. A reader that has seen enough
/// (`laprdus -l | head -5`) is no error; `print!` panics at it.
fn show(text: &str) -> ExitCode {
    let mut out = std::io::stdout();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

fn speak(mut options: Options, config: &UserConfig) -> Result<(), String> {
    if let Some(input) = &options.input_file {
        let standard_input = input.as_os_str() == "-";
        options.text = if standard_input {
            read_stdin()
        } else {
            std::fs::read(input)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .map_err(|_| format!("Cannot open file: {}", input.display()))?
        };
        if options.text.is_empty() {
            let name = if standard_input { "the standard input".into() } else { input.display().to_string() };
            return Err(format!("No text to speak: {name} is empty"));
        }
    }
    if options.text.is_empty() && !std::io::stdin().is_terminal() {
        options.text = read_stdin();
    }
    if options.text.is_empty() {
        return Err("No text to speak. Provide text as argument, use -i, or pipe to stdin.\nUse -h for help.".into());
    }

    let params = options.params;
    if options.verbose {
        println!("Voice: {}", options.voice);
        println!("Rate: {}", params.speed);
        println!("Pitch: {}", params.user_pitch);
        println!("Volume: {}, volume boost {}", params.volume, params.volume_boost);
        println!("Inflection: {}%", (params.inflection_level * 100.0).round());
        println!("Acceleration: {}", params.acceleration);
        println!(
            "Voice quality: head size {}, breathiness {}, roughness {}, brightness {}",
            params.head_size, params.breathiness, params.roughness, params.brightness
        );
        println!("Bass: {}, midrange: {}, treble: {}", params.bass, params.mid, params.treble);
        println!("Voice tags: {}", if params.voice_tags { "on" } else { "off" });
        println!("Text length: {} characters", options.text.chars().count());
    }

    let data_dir = options.data_dir.clone().unwrap_or_else(default_data_dir);
    let mut engine = Engine::new();
    engine
        .set_voice(&options.voice, &data_dir)
        .map_err(|error| format!("Failed to set voice '{}': {error}", options.voice))?;
    if let Some(tag) = &options.language {
        // English without a region is the user's choice (`voice.english`),
        // else that of the system's region, else American
        let chosen = Language::parse(&config.settings.english);
        let language = Language::resolve(tag, chosen, Language::system_region().as_deref())
            .ok_or(format!("Unknown language '{tag}' (use {})", language_codes().replace('|', ", ")))?;
        // A voice named on the command line in a language it does not speak
        // is refused; one from the user's settings is spoken for by Zvonko,
        // as on every other platform.
        if let Some(voice) = engine.voice().filter(|voice| options.voice_given && !voice.speaks(language)) {
            let voices: Vec<String> = voice::voices_for(language)
                .filter(|other| !(other.is_formant() && other.base_voice_id.is_some()))
                .map(|other| format!("{} ({})", other.id, other.name_in(language).unwrap_or(other.display_name)))
                .collect();
            let presets = voice::voices_for(language).any(|other| other.is_formant() && other.base_voice_id.is_some());
            return Err(format!(
                "{} does not speak {}; the voices of {}: {}{}",
                voice.id,
                language.english_name(),
                language.english_name(),
                voices.join(", "),
                if presets { " and the singing presets" } else { "" }
            ));
        }
        engine.set_language(Some(language));
    }
    if options.verbose {
        println!("Language: {}", engine.language().code());
        if let Some(speaking) = engine.speaking_voice() {
            println!("Speaking: {} ({})", speaking.id, speaking.name_in(engine.language()).unwrap_or_default());
        }
    }

    // The bundled dictionaries (each with the files of single languages next
    // to it, internal_sl.json), then the user's, which extend and override them.
    if let Some(directory) = bundled_dictionaries(&data_dir) {
        engine.load_bundled_dictionaries(&directory);
    }
    // As every platform loads them: pronunciation, spelling, emoji and the
    // accent lexicon (word stress, length, tone), unless switched off.
    engine.load_user_dictionaries(config);
    let accents = UserConfig::dictionary_files().into_iter().filter(|name| name.starts_with("accents"));
    if options.verbose
        && config.settings.user_dictionaries_enabled
        && accents.into_iter().any(|name| config.exists(&name))
    {
        eprintln!("Accent lexicon: {}", engine.accent_lexicon_report());
    }
    // A file that a hand edit left short of JSON keeps the entries that
    // can be read; which file, and how many
    if options.verbose && !engine.user_dictionary_report().is_empty() {
        eprintln!("User dictionaries: {}", engine.user_dictionary_report());
    }

    // The voice has its own character pitch; everything else is the user's.
    let pitch = engine.params().pitch;
    engine.set_params(&VoiceParams { pitch, ..params });
    engine.set_pause_settings(&params.pause_settings);
    engine.set_host_locks(config.settings.host_locks());

    let audio = if options.spell {
        engine.synthesize_spelled(&options.text, true).map(|(audio, _)| audio)
    } else {
        let markup = if options.plain { Markup::Plain } else { Markup::Auto };
        engine.synthesize_with(&options.text, TextOptions::new(markup))
    };
    let audio = audio.ok().filter(|audio| !audio.is_empty()).ok_or("Synthesis failed")?;
    let sample_rate = engine.sample_rate();
    if options.verbose {
        println!("Synthesized {} samples ({sample_rate} Hz, 16 bit, 1 ch)", audio.len());
    }

    match &options.output_file {
        Some(file) => {
            std::fs::write(file, wav(&audio, sample_rate))
                .map_err(|_| format!("Cannot create output file: {}", file.display()))?;
            if options.verbose {
                println!("Wrote {}", file.display());
            }
            Ok(())
        }
        None => play(audio, sample_rate).map_err(|error| format!("{error}. Use -o to write a WAV file.")),
    }
}

fn main() -> ExitCode {
    // (args() panics at an argument that is not UTF-8)
    let mut arguments = std::env::args_os();
    let program = arguments.next().map_or_else(|| "laprdus".into(), |name| name.to_string_lossy().into_owned());
    let arguments: Vec<OsString> = arguments.collect();

    // The user's configuration gives the defaults; the command line overrides
    // them. Where there is no settings.json and none can be written, the
    // settings are the defaults and the user's dictionaries are read all the
    // same (until 2026-12-15 they were left out then, I-69).
    let mut config = UserConfig::new();
    config.load_settings();
    let config = &config;

    match parse(&arguments, &config.settings) {
        Err(message) => {
            eprintln!("Error: {message}\nUse -h for help.");
            ExitCode::FAILURE
        }
        Ok(Command::Help) => show(&help(&program)),
        Ok(Command::ListVoices) => show(&list_voices()),
        Ok(Command::Speak(options)) => match speak(*options, config) {
            Ok(()) => {
                // A closed pipe is not an error worth reporting.
                let _ = std::io::stdout().flush();
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("Error: {message}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::TryRecvError;

    /// What is thrown away with the stream is silence, and no more of it is
    /// played than that takes (ISSUES.md I-310).
    #[test]
    fn a_sound_ends_with_the_silence_it_needs() {
        let needed = (22050 * LAST_SILENCE_MS / 1000) as usize;
        let sound = |own: usize| [vec![0; 9000], vec![5, -3], vec![0; own]].concat();
        for (own, more) in [(0, needed), (1, needed - 1), (2205, needed - 2205), (needed, 0), (needed + 9000, 0)] {
            assert_eq!(silence_behind(&sound(own), 22050), more, "{own} samples of its own");
        }
        assert_eq!((silence_behind(&[0; 10], 22050), silence_behind(&[], 22050)), (needed - 10, needed));
    }

    /// The device gets the sound sample for sample, its beginning too, then the
    /// silence, and the wait for it ends when it has all of that.
    #[test]
    fn a_sound_is_handed_over_whole() {
        let samples: Vec<i16> = (0..3000).map(|at| (at % 251 * 100 - 9000) as i16).collect();
        let whole = samples.len() + silence_behind(&samples, 22050);
        let (mixer, mut device) = rodio::mixer::mixer(1, 22050);
        let ended = hand_over(&mixer, samples.clone(), 22050);
        let mut taken = Vec::new();
        while ended.try_recv() != Err(TryRecvError::Disconnected) {
            assert!(taken.len() <= whole, "the end is not told");
            taken.push(device.next().map_or(0, |sample| (sample * 32768.0) as i16));
        }
        taken.truncate(whole);
        assert!(taken[..samples.len()] == samples && taken[samples.len()..].iter().all(|&sample| sample == 0));
        assert_eq!(taken.len(), whole);
    }
}

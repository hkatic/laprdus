//! The command-line program: its options, its listings and the WAV files it
//! writes.
//!
//! Run with `cargo test --release -p laprdus-cli --test cli` (the recorded
//! voices render slowly unoptimized). The recorded voices need the packed
//! voice files: `LAPRDUS_DATA` names their directory, else `data/voices` of
//! the repository, which `cargo xtask data` fills.
//!
//! Nothing here plays sound: every run that reaches synthesis writes a WAV
//! file (`-o`) into a temporary directory, and the standard input is closed.
//! The program reads the user's `settings.json` and dictionaries, and writes
//! a default `settings.json` when there is none; the tests point it at a
//! configuration directory of their own, so the user's is neither read nor
//! touched.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The directory of `Josip.bin`.
fn data_dir() -> PathBuf {
    let dir = std::env::var_os("LAPRDUS_DATA")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/voices"), PathBuf::from);
    for file in ["Josip.bin"] {
        assert!(
            dir.join(file).is_file(),
            "{} is missing: run `cargo xtask data` first, or point LAPRDUS_DATA at the packed voices",
            dir.join(file).display()
        );
    }
    dir
}

/// A directory of one test's files, removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("laprdus_cli_test_{}_{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config")).expect("a temporary directory");
        Self(dir)
    }

    /// The path of a file in the directory; an old one of that name is removed.
    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    /// The program with `-D <data directory>` before the arguments.
    fn command<S: AsRef<std::ffi::OsStr>>(&self, arguments: &[S]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_laprdus"));
        command.arg("-D").arg(data_dir()).args(arguments);
        // A configuration directory of the test's own.
        command.env("APPDATA", self.0.join("config")).env("XDG_CONFIG_HOME", self.0.join("config"));
        command.stdin(Stdio::null()).stderr(Stdio::piped());
        command
    }

    /// Runs the program and returns its exit code and what it printed,
    /// standard output and standard error together.
    fn run<S: AsRef<std::ffi::OsStr>>(&self, arguments: &[S]) -> (i32, String) {
        self.run_in("C", arguments)
    }

    /// [`run`](Self::run) on a system whose locale is `locale`
    /// ("en_AU.UTF-8"): its region chooses the accent of an English that
    /// names none.
    fn run_in<S: AsRef<std::ffi::OsStr>>(&self, locale: &str, arguments: &[S]) -> (i32, String) {
        let output = self
            .command(arguments)
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env("LANG", locale)
            .stdout(Stdio::piped())
            .output()
            .expect("the laprdus program runs");
        let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
        (output.status.code().unwrap_or(-1), text)
    }

    /// Runs the program writing a WAV file: `<arguments> -o <file> <text>`.
    fn write(&self, arguments: &[&str], file: &Path, text: &str) -> (i32, String) {
        let mut all: Vec<&std::ffi::OsStr> = arguments.iter().map(AsRef::as_ref).collect();
        all.extend([std::ffi::OsStr::new("-o"), file.as_os_str(), std::ffi::OsStr::new(text)]);
        self.run(&all)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).unwrap_or_else(|error| panic!("{}: {error}", path.display())).len()
}

// =============================================================================
// Argument parsing
// =============================================================================

/// CLI displays help with -h
#[test]
fn cli_displays_help_with_h() {
    let scratch = Scratch::new("help_h");
    let (exit_code, output) = scratch.run(&["-h"]);

    assert_eq!(exit_code, 0, "{output}");
    for expected in ["LaprdusTTS", "Usage", "--voice", "--language", "--speech-rate"] {
        assert!(output.contains(expected), "{expected:?} is missing in:\n{output}");
    }
    // The voices are listed by their current ids, the old ones are gone
    for expected in ["djedo", "dalmacija_klapa", "sarajevo_bembasa"] {
        assert!(output.contains(expected), "{expected:?} is missing in:\n{output}");
    }
    assert!(!output.contains(" djed,"), "{output}");
    assert!(!output.contains("pjevac"), "{output}");
}

/// CLI displays help with --help
#[test]
fn cli_displays_help_with_help() {
    let scratch = Scratch::new("help_long");
    let (exit_code, output) = scratch.run(&["--help"]);
    // A screen reader with the voice tags on would carry one out
    assert!(!laprdus::markup::tags::has_tag(&output));

    assert_eq!(exit_code, 0, "{output}");
    assert!(output.contains("LaprdusTTS"), "{output}");
}

/// CLI lists voices with -l
#[test]
fn cli_lists_voices_with_l() {
    let scratch = Scratch::new("list");
    let (exit_code, output) = scratch.run(&["-l"]);

    assert_eq!(exit_code, 0, "{output}");
    // Every voice by id with its native language, in registry order
    const IDS: [&str; 17] = [
        "josip",
        "detence",
        "baba",
        "djedo",
        "zvonko",
        "stojan",
        "mirsad",
        "orguljas",
        "dalmacija_klapa",
        "trubac",
        "harmonikas",
        "sevdalija",
        "sazlija",
        "lika_velebit",
        "solunac",
        "sarajevo_bembasa",
        "becarac",
    ];
    let mut previous = 0;
    for id in IDS {
        let at = output.find(&format!("\n{id} ")).unwrap_or_else(|| panic!("{id} is not listed in:\n{output}"));
        assert!(at > previous, "{id} is out of order in:\n{output}");
        previous = at;
    }
    for code in ["hr-HR", "sr-RS", "bs-BA"] {
        assert!(output.contains(code), "{code} is missing in:\n{output}");
    }
    // No voice is natively Slovenian: the language is chosen with -L
    // Names from the registry, UTF-8, in each language a voice speaks
    assert!(output.contains("Đedo (hr, sr, bs)"), "{output}");
    assert!(output.contains("Dalmacija Klapa (hr, sr, bs, sl, pl)"), "{output}");
    assert!(
        output.contains("Zvonko (hr), Milorad (sr), Senad (bs), Boštjan (sl), Janusz (pl), Mateo (es)"),
        "{output}"
    );
    assert!(
        output.contains("Krešimir (hr), Stojan (sr), Enes (bs), Matjaž (sl), Franciszek (pl), Gabriel (es)"),
        "{output}"
    );
    assert!(
        output.contains("Ante (hr), Aleksandar (sr), Mirsad (bs), Jernej (sl), Piotr (pl), Rafael (es)"),
        "{output}"
    );
    assert!(output.contains("Dalmacija Klapa (hr, sr, bs, sl, pl)\n"), "{output}");
    // ... and the note that the language is chosen apart from the voice
    assert!(output.contains("A voice speaks the languages it is named in"), "{output}");
    assert!(output.contains("-L hr|sr|bs|sl|pl|es|en-US|en-GB|en-AU"), "{output}");
    // English: the three formant voices under one name in the three accents,
    // and no recorded voice or singing preset
    assert!(output.contains("Mateo (es), Michael (en-US, en-GB, en-AU)"), "{output}");
    assert!(output.contains("Gabriel (es), John (en-US, en-GB, en-AU)"), "{output}");
    assert!(output.contains("Rafael (es), Chris (en-US, en-GB, en-AU)"), "{output}");
    assert_eq!(output.matches("en-GB").count(), 4, "{output}");
    // --list is the same listing; -L is the language now
    let (list_code, list_output) = scratch.run(&["--list"]);
    assert_eq!(list_code, 0, "{list_output}");
    assert_eq!(list_output, output);
}

/// CLI chooses the language with -L
#[test]
fn cli_chooses_the_language_with_l() {
    let scratch = Scratch::new("language");
    let output_file = scratch.file("language.wav");

    // Every language with the default voice
    for language in
        ["hr", "sr", "bs", "sl", "pl", "es", "sr-RS", "HR_HR", "bos", "slv", "sl-SI", "pol", "pl-PL", "es-419", "es-PA"]
    {
        let _ = std::fs::remove_file(&output_file);
        let (exit_code, output) = scratch.write(&["-L", language], &output_file, "1000");
        assert_eq!(exit_code, 0, "{language}: {output}");
        assert!(output_file.is_file(), "{language}: no file written");
    }

    // The language changes the words, the voice stays
    let (hr_code, hr_output) = scratch.write(&["-v", "djedo", "-L", "hr"], &output_file, "1000");
    assert_eq!(hr_code, 0, "{hr_output}");
    let croatian = file_size(&output_file);
    let (sr_code, sr_output) = scratch.write(&["-v", "djedo", "-L", "sr"], &output_file, "1000");
    assert_eq!(sr_code, 0, "{sr_output}");
    let serbian = file_size(&output_file);
    let (native_code, native_output) = scratch.write(&["-v", "djedo"], &output_file, "1000");
    assert_eq!(native_code, 0, "{native_output}");
    // tisuću and hiljadu differ; Đedo's native language is Serbian
    assert_ne!(croatian, serbian);
    assert_eq!(file_size(&output_file), serbian);
    let (sl_code, sl_output) = scratch.write(&["-v", "stojan", "-L", "sl"], &output_file, "1000");
    assert_eq!(sl_code, 0, "{sl_output}");
    let stojan_slovenian = file_size(&output_file);
    let (sr_code, sr_output) = scratch.write(&["-v", "stojan", "-L", "sr"], &output_file, "1000");
    assert_eq!(sr_code, 0, "{sr_output}");
    assert_ne!(file_size(&output_file), stojan_slovenian, "Slovenian 1000 is tisoč"); // tisoč

    // A recorded voice named with -v in a language it does not speak is
    // refused, with the voices of that language (2026-12-01)
    let (refused_code, refused) = scratch.write(&["-v", "djedo", "-L", "sl"], &output_file, "1000");
    assert_ne!(refused_code, 0, "{refused}");
    assert!(refused.contains("djedo does not speak Slovenian"), "{refused}");
    assert!(refused.contains("zvonko (Boštjan)") && !refused.contains("josip"), "{refused}");
    let (refused_code, refused) = scratch.write(&["-v", "josip", "-L", "pl"], &output_file, "1000");
    assert_ne!(refused_code, 0, "{refused}");
    assert!(refused.contains("josip does not speak Polish"), "{refused}");
    assert!(refused.contains("zvonko (Janusz)") && refused.contains("stojan (Franciszek)"), "{refused}");

    // Spanish has the formant voices alone, and the presets are not among them
    let (refused_code, refused) = scratch.write(&["-v", "josip", "-L", "es-419"], &output_file, "Hola");
    assert_ne!(refused_code, 0, "{refused}");
    assert!(refused.contains("josip does not speak Spanish"), "{refused}");
    assert!(refused.contains("zvonko (Mateo), stojan (Gabriel), mirsad (Rafael)"), "{refused}");
    assert!(!refused.contains("singing presets"), "{refused}");
    let (refused_code, _) = scratch.write(&["-v", "orguljas", "-L", "es"], &output_file, "Hola");
    assert_ne!(refused_code, 0);
    let (exit_code, output) = scratch.write(&["-w", "-v", "zvonko", "-L", "es"], &output_file, "¿Cómo está Rafael?");
    assert_eq!(exit_code, 0, "{output}");
    assert!(output.contains("Language: es-419") && file_size(&output_file) > 20_000, "{output}");

    // Verbose output names the language in use
    let (exit_code, output) = scratch.write(&["-w", "-v", "josip", "-L", "bs"], &output_file, "Test");
    assert_eq!(exit_code, 0, "{output}");
    assert!(output.contains("Language: bs-BA"), "{output}");
    let (native_code, native_output) = scratch.write(&["-w", "-v", "josip"], &output_file, "Test");
    assert_eq!(native_code, 0, "{native_output}");
    assert!(native_output.contains("Language: hr-HR"), "{native_output}");

    // A recorded voice from the user's settings: Zvonko speaks Slovenian
    // for it, as on every other platform
    let settings = scratch.0.join("config").join("Laprdus");
    std::fs::create_dir_all(&settings).expect("the settings directory");
    std::fs::write(settings.join("settings.json"), r#"{ "voice": { "default": "josip" } }"#).expect("settings.json");
    let (exit_code, output) = scratch.write(&["-w", "-L", "sl"], &output_file, "Test");
    assert_eq!(exit_code, 0, "{output}");
    assert!(output.contains("Voice: josip") && output.contains("Speaking: zvonko (Boštjan)"), "{output}");
    let (exit_code, output) = scratch.write(&["-w", "-L", "pl"], &output_file, "Test");
    assert_eq!(exit_code, 0, "{output}");
    assert!(output.contains("Voice: josip") && output.contains("Speaking: zvonko (Janusz)"), "{output}");

    // An unknown language is refused
    let (exit_code, output) = scratch.write(&["-L", "de"], &output_file, "Test");
    assert_ne!(exit_code, 0, "{output}");
    assert!(output.contains("Unknown language"), "{output}");
}

/// English is three languages: the region is the accent, and English alone
/// is the user's choice, then the system's region, then American
#[test]
fn cli_speaks_english_in_three_accents() {
    let scratch = Scratch::new("english");
    let output_file = scratch.file("english.wav");
    let language_of = |output: &str| -> String {
        let line = output.lines().find(|line| line.starts_with("Language: ")).unwrap_or_default();
        line.trim_start_matches("Language: ").to_owned()
    };

    // The region chooses the accent, in any spelling of the tag
    for (tag, code) in [
        ("en-US", "en-US"),
        ("en_GB", "en-GB"),
        ("EN-au", "en-AU"),
        ("en_gb", "en-GB"),
        ("en-NZ", "en-AU"),
        ("en-IE", "en-GB"),
        ("en-CA", "en-US"),
    ] {
        let (exit_code, output) = scratch.write(&["-w", "-L", tag], &output_file, "The car is hard to start.");
        assert_eq!(exit_code, 0, "{tag}: {output}");
        assert_eq!(language_of(&output), code, "{tag}: {output}");
    }

    // The three accents say the same text three ways, and none as Croatian
    let mut sizes = Vec::new();
    for tag in ["hr", "en-US", "en-GB", "en-AU"] {
        let (exit_code, output) = scratch.write(&["-L", tag], &output_file, "Water, bath, 105.");
        assert_eq!(exit_code, 0, "{tag}: {output}");
        sizes.push(std::fs::read(&output_file).expect("the file written"));
    }
    for (i, first) in sizes.iter().enumerate() {
        assert!(sizes[i + 1..].iter().all(|second| first != second), "two languages gave the same audio");
    }

    // English alone: American where nothing says otherwise ...
    let english = |locale: &str| -> String {
        let all: Vec<&std::ffi::OsStr> = ["-w", "-L", "en", "-o"]
            .iter()
            .map(AsRef::as_ref)
            .chain([output_file.as_os_str(), "Test".as_ref()])
            .collect();
        let (exit_code, output) = scratch.run_in(locale, &all);
        assert_eq!(exit_code, 0, "{locale}: {output}");
        language_of(&output)
    };
    assert_eq!(english("C"), "en-US");
    assert_eq!(english("hr_HR.UTF-8"), "en-US");
    // ... the accent of the system's region where that is one of the three ...
    assert_eq!(english("en_AU.UTF-8"), "en-AU");
    assert_eq!(english("en_GB.UTF-8"), "en-GB");
    assert_eq!(english("en_US.UTF-8"), "en-US");
    // (New Zealand is no reference accent: a region that names none is American)
    assert_eq!(english("en_NZ.UTF-8"), "en-US");
    // ... and the user's own choice before the system's
    let settings = scratch.0.join("config").join("Laprdus");
    std::fs::create_dir_all(&settings).expect("the settings directory");
    std::fs::write(settings.join("settings.json"), r#"{ "voice": { "english": "en-GB" } }"#).expect("settings.json");
    assert_eq!(english("en_AU.UTF-8"), "en-GB");
    assert_eq!(english("C"), "en-GB");

    // Michael, John and Chris speak English; a recorded voice or a singing
    // preset named with -v is refused, with the three and no presets
    for (voice, name) in [("zvonko", "Michael"), ("stojan", "John"), ("mirsad", "Chris")] {
        let (exit_code, output) = scratch.write(&["-w", "-v", voice, "-L", "en-AU"], &output_file, "Test");
        assert_eq!(exit_code, 0, "{voice}: {output}");
        assert!(!output.contains("Speaking:") || output.contains(&format!("({name})")), "{voice}: {output}");
    }
    for voice in ["josip", "baba", "becarac", "dalmacija_klapa"] {
        let (exit_code, output) = scratch.write(&["-v", voice, "-L", "en-GB"], &output_file, "Test");
        assert_ne!(exit_code, 0, "{voice}: {output}");
        assert!(output.contains(&format!("{voice} does not speak English (United Kingdom)")), "{output}");
        assert!(output.contains("zvonko (Michael), stojan (John), mirsad (Chris)"), "{output}");
        assert!(!output.contains("singing presets"), "{output}");
    }
}

/// CLI fails gracefully without text
#[test]
fn cli_fails_gracefully_without_text() {
    // Nothing on the command line and nothing on the (closed) standard
    // input: the program stops before it loads a voice.
    let scratch = Scratch::new("no_text");
    let (exit_code, output) = scratch.run::<&str>(&[]);

    assert_ne!(exit_code, 0, "{output}");
    assert!(output.contains("No text"), "{output}");
}

/// An input file with nothing in it is named; until 2026-12-29 the program
/// ended without a word (ISSUES.md I-310).
#[test]
fn cli_says_that_the_input_is_empty() {
    let scratch = Scratch::new("empty_input");
    let empty = scratch.file("empty.txt");
    std::fs::write(&empty, "").expect("the input file");
    let output_file = scratch.file("empty.wav");
    // The standard input of the tests is closed, so it is empty too
    for (input, name) in [(empty.as_os_str(), "empty.txt"), (std::ffi::OsStr::new("-"), "the standard input")] {
        let output = ["-i".as_ref(), input, "-o".as_ref(), output_file.as_os_str()];
        let (exit_code, output) = scratch.run(&output);
        assert_eq!(exit_code, 1, "{output}");
        assert!(output.contains("No text to speak") && output.contains(name), "{output}");
    }
}

/// A message names an option as the user wrote it: `--head-size` was
/// `option -1`, a letter the table alone has (ISSUES.md I-310).
#[test]
fn cli_names_the_option_a_message_is_about() {
    let scratch = Scratch::new("option_names");
    for (option, named) in [
        ("--head-size", "option --head-size: 'abc'"),
        ("--bass", "option --bass: 'abc'"),
        ("--volume-boost", "option -B: 'abc'"),
        ("--word-pauses", "option --word-pauses: 'abc'"),
        ("--speech-rate", "option -r: 'abc'"),
        ("-c", "option -c: 'abc'"),
    ] {
        let (exit_code, output) = scratch.run(&[option, "abc", "Test"]);
        assert_eq!(exit_code, 1, "{output}");
        assert!(output.contains(named), "{output}");
    }
}

/// A reader of the output that has gone (`laprdus -l | head -5`) is no error:
/// until 2026-12-29 the program panicked there (ISSUES.md I-310).
#[test]
fn cli_takes_a_reader_that_has_gone() {
    let scratch = Scratch::new("closed_output");
    let output_file = scratch.file("closed.wav");
    let speak = ["-w".as_ref(), "-o".as_ref(), output_file.as_os_str(), "Test".as_ref()];
    for arguments in [vec!["-l".as_ref()], vec!["-h".as_ref()], speak.to_vec()] {
        let mut program = scratch.command(&arguments).stdout(Stdio::piped()).spawn().expect("the laprdus program runs");
        // Closed long before the program has loaded its settings
        drop(program.stdout.take());
        let output = program.wait_with_output().expect("the laprdus program ends");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success() && errors.is_empty(), "{arguments:?}: {} {errors}", output.status);
    }
    assert!(output_file.is_file(), "the text is spoken all the same");
}

/// CLI rejects invalid voice
#[test]
fn cli_rejects_invalid_voice() {
    // The original gave no output file: the voice is refused before anything
    // is synthesized. The file is named here all the same, so that a program
    // that wrongly went on would write it and not play.
    let scratch = Scratch::new("invalid_voice");
    let output_file = scratch.file("invalid_voice.wav");
    let (exit_code, output) = scratch.write(&["-v", "invalid_voice"], &output_file, "Test");

    assert_ne!(exit_code, 0, "{output}");
    assert!(output.contains("Failed"), "{output}");
    assert!(!output_file.exists(), "nothing is written for a voice that does not exist");
}

// =============================================================================
// Output
// =============================================================================

/// CLI generates WAV file with -o
#[test]
fn cli_generates_wav_file_with_o() {
    let scratch = Scratch::new("output");
    let test_file = scratch.file("output.wav");

    let (exit_code, output) = scratch.write(&[], &test_file, "Test");

    assert_eq!(exit_code, 0, "{output}");
    assert!(test_file.is_file());

    // Check WAV file has content
    assert!(file_size(&test_file) > 44); // WAV header is 44 bytes minimum

    // Check WAV header
    let wav = std::fs::read(&test_file).expect("the WAV file");
    assert_eq!(&wav[..4], b"RIFF");
}

/// CLI reads from input file with -i
#[test]
fn cli_reads_from_input_file_with_i() {
    let scratch = Scratch::new("input");
    let input_file = scratch.file("input.txt");
    let output_file = scratch.file("output2.wav");
    std::fs::write(&input_file, "Dobar dan!").expect("the input file");

    let (exit_code, output) = scratch.run(&[
        std::ffi::OsStr::new("-i"),
        input_file.as_os_str(),
        std::ffi::OsStr::new("-o"),
        output_file.as_os_str(),
    ]);

    assert_eq!(exit_code, 0, "{output}");
    assert!(output_file.is_file());
    assert!(file_size(&output_file) > 44);
}

// =============================================================================
// Parameters
// =============================================================================

/// CLI accepts valid speech rate
#[test]
fn cli_accepts_valid_speech_rate() {
    let scratch = Scratch::new("rate");
    let output_file = scratch.file("rate.wav");
    // Slow, normal, fast
    for rate in ["0.5", "1.0", "2.0"] {
        let (exit_code, output) = scratch.write(&["-r", rate], &output_file, "Test");
        assert_eq!(exit_code, 0, "rate {rate}: {output}");
    }
}

/// CLI accepts valid pitch
#[test]
fn cli_accepts_valid_pitch() {
    let scratch = Scratch::new("pitch");
    let output_file = scratch.file("pitch.wav");
    // Low, high
    for pitch in ["0.5", "2.0"] {
        let (exit_code, output) = scratch.write(&["-p", pitch], &output_file, "Test");
        assert_eq!(exit_code, 0, "pitch {pitch}: {output}");
    }
}

/// CLI accepts valid volume
#[test]
fn cli_accepts_valid_volume() {
    let scratch = Scratch::new("volume");
    let output_file = scratch.file("volume.wav");
    // Silent, full
    for volume in ["0.0", "1.0"] {
        let (exit_code, output) = scratch.write(&["-V", volume], &output_file, "Test");
        assert_eq!(exit_code, 0, "volume {volume}: {output}");
    }
}

/// CLI accepts number mode flag
#[test]
fn cli_accepts_number_mode_flag() {
    let scratch = Scratch::new("digits");
    let output_file = scratch.file("digits.wav");

    let (exit_code, output) = scratch.write(&["-d"], &output_file, "123");
    assert_eq!(exit_code, 0, "{output}");
    assert!(output_file.is_file());
}

/// CLI accepts pause settings
#[test]
fn cli_accepts_pause_settings() {
    let scratch = Scratch::new("pauses");
    let output_file = scratch.file("pauses.wav");

    // The \n is a backslash and an n, as the shell handed it over.
    let (exit_code, output) = scratch.write(
        &["-c", "100", "-e", "200", "-x", "150", "-q", "120", "-n", "300"],
        &output_file,
        "Test, test. Test! Test? Test\\nTest",
    );

    assert_eq!(exit_code, 0, "{output}");
    assert!(output_file.is_file());
}

// =============================================================================
// Voice selection
// =============================================================================

/// CLI synthesizes with different voices
#[test]
fn cli_synthesizes_with_different_voices() {
    let scratch = Scratch::new("voices");
    // The old id djed still loads Đedo, and vlado Josip
    for voice in ["josip", "detence", "baba", "djedo", "djed", "vlado"] {
        let output_file = scratch.file("voice.wav");

        let (exit_code, output) = scratch.write(&["-v", voice], &output_file, "Test");

        assert_eq!(exit_code, 0, "{voice}: {output}");
        assert!(output_file.is_file(), "{voice}");
        assert!(file_size(&output_file) > 44, "{voice}");
    }
}

/// CLI takes bass and treble (2026-12-01) and midrange (2026-12-02); 50 is
/// the sound as it is
#[test]
fn cli_accepts_bass_midrange_and_treble() {
    let scratch = Scratch::new("tone");
    let file = scratch.file("tone.wav");
    let read = |file: &Path| std::fs::read(file).unwrap_or_default();
    let (code, output) = scratch.write(&[], &file, "Dobar dan.");
    assert_eq!(code, 0, "{output}");
    let plain = read(&file);
    let (code, output) = scratch.write(&["--bass", "50", "--mid", "50", "--treble", "50"], &file, "Dobar dan.");
    assert_eq!(code, 0, "{output}");
    assert!(read(&file) == plain);
    for arguments in [["--bass", "0"], ["--mid", "100"], ["--treble", "100"]] {
        let (code, output) = scratch.write(&arguments, &file, "Dobar dan.");
        assert_eq!(code, 0, "{output}");
        assert!(read(&file) != plain, "{arguments:?}");
    }
    let (code, output) = scratch.run(&["--bass", "-w", "x"]);
    assert_ne!(code, 0, "{output}");
}

/// `--word-pauses` puts a pause between the words
#[test]
fn cli_puts_a_pause_between_words() {
    let scratch = Scratch::new("word-pauses");
    let file = scratch.file("words.wav");
    let size = |arguments: &[&str]| {
        let (code, output) = scratch.write(arguments, &file, "Danas sam vidio more.");
        assert_eq!(code, 0, "{output}");
        file_size(&file)
    };
    let plain = size(&[]);
    assert_eq!(size(&["--word-pauses", "0"]), plain);
    // Two bytes a sample: 400 ms are 17,640
    assert!(size(&["--word-pauses", "400"]) > plain + 3 * 15000);
}

/// A `<speak>` document is followed, `--plain` reads it out, and voice tags
/// wait for `--voice-tags`
#[test]
fn cli_follows_ssml_and_voice_tags() {
    let scratch = Scratch::new("markup");
    let file = scratch.file("markup.wav");
    let size = |arguments: &[&str], text: &str| {
        let (code, output) = scratch.write(arguments, &file, text);
        assert_eq!(code, 0, "{output}");
        file_size(&file)
    };
    let text = size(&[], "Dobar dan.");
    assert_eq!(size(&[], "<speak>Dobar dan.</speak>"), text);
    // 500 ms of 16-bit samples at 22050 Hz
    assert_eq!(size(&[], "<speak>Dobar dan.<break time=\"500ms\"/></speak>"), text + 22050);
    assert!(size(&["--plain"], "<speak>Dobar dan.</speak>") > 2 * text);

    assert!(size(&[], "`vs75 Dobar dan.") > text);
    let fast = size(&["--voice-tags"], "`vs75 Dobar dan.");
    assert!(fast < text);
    assert_eq!(size(&["--voice-tags"], "Dobar dan."), text);
    // Another voice, whose recordings are in the data directory
    assert_eq!(size(&["--voice-tags"], "`v5 Dobar dan."), size(&["-v", "josip"], "Dobar dan."));
}

/// An argument that is not UTF-8 is a file's name as it is, and in the text a
/// character that cannot be read; until 2026-12-25 it ended the program with a
/// panic (ISSUES.md I-133). Linux alone: macOS refuses such a name.
#[cfg(target_os = "linux")]
#[test]
fn cli_takes_arguments_that_are_not_utf8() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let scratch = Scratch::new("not_utf8");
    // pri\u{10d}a.txt in ISO 8859-2
    let named = |prefix: &str, end: &str| {
        let folder = scratch.0.to_str().expect("a temporary directory in UTF-8");
        OsString::from_vec([prefix.as_bytes(), folder.as_bytes(), b"/pri\xe8a", end.as_bytes()].concat())
    };
    std::fs::write(named("", ".txt"), "Dobar dan.").expect("a file with such a name");
    let plain = scratch.file("plain.wav");
    let (code, output) = scratch.write(&[], &plain, "Dobar dan.");
    assert_eq!(code, 0, "{output}");
    let written = named("", ".wav");
    for arguments in [
        vec!["-i".into(), named("", ".txt"), "-o".into(), written.clone()],
        vec![named("-i", ".txt"), named("-o", ".wav")],
        vec![named("--input-file=", ".txt"), named("--output-file=", ".wav")],
    ] {
        let _ = std::fs::remove_file(&written);
        let (code, output) = scratch.run(&arguments);
        assert_eq!(code, 0, "{arguments:?}: {output}");
        assert_eq!(file_size(Path::new(&written)), file_size(&plain), "{arguments:?}");
    }
    // In the text, and where an option is expected
    let text = OsString::from_vec(b"pri\xe8a".to_vec());
    let (code, output) = scratch.run(&["-o".into(), written.clone(), text]);
    assert_eq!(code, 0, "{output}");
    let (code, output) = scratch.run(&[OsString::from_vec(b"--pri\xe8a".to_vec())]);
    assert!(code == 1 && output.contains("unknown option"), "{code} {output}");
}

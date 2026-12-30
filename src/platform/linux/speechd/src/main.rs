//! `sd_laprdus`: the Speech Dispatcher output module.
//!
//! Speech Dispatcher starts the module as a process and talks to it over its
//! standard input and output in the module protocol (the one its own
//! `module_main.c` implements for modules written in C): `INIT`, `SET`,
//! `SPEAK`, `STOP`, `LIST VOICES` ... in, numbered replies and events out.
//! The audio is sent back to the server, which plays it.
//!
//! Every voice is listed for each language it speaks, under its name in that
//! language (stojan is Krešimir in Croatian; Josip and the voices
//! made of them speak Croatian, Serbian and Bosnian); `SET language`
//! switches the language and keeps the voice, and in a language the voice
//! does not speak the engine has Zvonko speak for it. SSIP rate and pitch
//! are relative (0 is normal), so they scale the rate and pitch of the
//! user's `settings.json`.
//!
//! A panic of the engine costs the message it came in, not the module (see
//! `Module::guarded`).

use laprdus::config::UserConfig;
use laprdus::engine::{CancelHandle, Engine, Error};
use laprdus::language::Language;
use laprdus::markup::{Markup, TextOptions, decode_entities};
use laprdus::voice::{self, DEFAULT_VOICE_ID, VOICES};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};

/// Where the packages install the voices and dictionaries.
const DATA_DIRECTORIES: [&str; 2] = ["/usr/share/laprdus", "/usr/local/share/laprdus"];

/// The voices and dictionaries of this module: those of the installation the
/// program belongs to (`share/laprdus` in a folder above it), else those of
/// the packages. So a module in a user's home folder
/// (`~/.local/libexec/speech-dispatcher-modules`, where Speech Dispatcher
/// looks too) needs nothing outside it, and never reads the voices of
/// another version.
fn data_directory(program: Option<&Path>) -> PathBuf {
    let own = program.into_iter().flat_map(Path::ancestors).skip(1).map(|folder| folder.join("share/laprdus"));
    own.chain(DATA_DIRECTORIES.map(PathBuf::from))
        .find(|dir| dir.join("Josip.bin").is_file())
        .unwrap_or_else(|| DATA_DIRECTORIES[0].into())
}

/// Bytes of audio sent to the server at a time; a `STOP` is looked for
/// between two chunks.
const MAX_CHUNK_BYTES: usize = 10_000;

const BAD_SYNTAX: &str = "302 ERROR BAD SYNTAX";
const BAD_PARAMETER: &str = "303 ERROR INVALID PARAMETER OR VALUE";

/// What a message is to the server.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MessageType {
    Text,
    SoundIcon,
    Char,
    Key,
}

/// The speed or pitch factor of an SSIP rate or pitch (-100..100): 0.5 at
/// -100, 1.0 at 0, 2.0 at 100.
fn relative_factor(value: i32) -> f32 {
    1.0 + value as f32 / if value <= 0 { 200.0 } else { 100.0 }
}

/// The volume of an SSIP volume (-100..100): 0.0 to 1.0.
fn volume_of(volume: i32) -> f32 {
    (volume + 100) as f32 / 200.0
}

/// The dictionaries installed with the voices, as every platform loads
/// them: pronunciation, spelling, and the emoji names with the Slovenian,
/// Polish, Spanish and English ones next to them (`emoji_sl.json`,
/// `emoji_pl.json`, `emoji_es.json`, `emoji_en.json`, found by the engine).
fn load_bundled_dictionaries(engine: &mut Engine, data_dir: &Path) {
    // internal.json, spelling.json, emoji.json and the files of single
    // languages next to them (emoji_sl.json)
    engine.load_bundled_dictionaries(data_dir);
}

/// A message as the engine takes it. Speech Dispatcher wraps a text message in
/// `<speak>`, writes its `<`, `>` and `&` as `&lt;`, `&gt;` and `&amp;`
/// (`insert_index_marks()` in its `src/server/index_marking.c`; a client's
/// SSML comes as written) and hands the rest of a paused one over from a mark
/// on, so a text message is always SSML, whole or not. Characters and keys
/// come as they are, so a typed `<` or `&` is spoken; what is `spelled` is
/// spelled without its markup.
fn message_text(text: &str, message_type: MessageType, spelled: bool) -> (Cow<'_, str>, Markup) {
    let markup = text.len() > 1 && text.starts_with('<') && text.ends_with('>');
    match message_type == MessageType::Text || markup {
        true if spelled => (decode_entities(&strip_ssml_tags(text)).into(), Markup::Plain),
        true => match fractions(text) {
            Cow::Borrowed(text) => (equals_signs(text), Markup::Ssml),
            Cow::Owned(text) => (equals_signs(&text).into_owned().into(), Markup::Ssml),
        },
        false => (text.into(), Markup::Plain),
    }
}

/// The text with the equals sign of a subtraction that Speech Dispatcher made a blank of:
/// at the punctuation mode "none" its symbol tables take = + and * out of every text before a
/// module gets it (`insert_symbols()` in its `src/server/symbols.c`), and 5-3=2, here
/// `5-3 2`, was *pet tri dva* (ISSUES.md I-259). The sum itself
/// says that the sign was there: only where the third number, at the end of a clause, is what
/// is left of the first is it put back. A sum or a product leaves no sign at all to go by.
fn equals_signs(text: &str) -> Cow<'_, str> {
    const LONGEST: usize = 12;
    let mut out = String::new();
    let mut copied = 0;
    for (hyphen, sign) in text.char_indices().filter(|&(_, c)| matches!(c, '-' | '\u{2212}')) {
        let (before, after) = (&text[copied.min(hyphen)..hyphen], &text[hyphen + sign.len_utf8()..]);
        let blank = before.ends_with(' ') && after.starts_with(' ');
        let (before, after) = if blank { (&before[..before.len() - 1], &after[1..]) } else { (before, after) };
        let first = &before[before.trim_end_matches(|c: char| c.is_ascii_digit()).len()..];
        let begins = !before[..before.len() - first.len()]
            .ends_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | ',' | '/' | '-' | ':' | '\u{2212}' | '_'));
        let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
        let second = &after[..digits(after)];
        let behind = &after[second.len()..];
        let result = behind.trim_start_matches(' ');
        let blanks = behind.len() - result.len();
        let third = &result[..digits(result)];
        let rest = result[third.len()..].trim_start_matches(' ');
        let ends = match rest.chars().next() {
            Some('.' | ',') => !rest[1..].starts_with(|c: char| c.is_alphanumeric()),
            Some(c) => matches!(c, '<' | ';' | '!' | '?' | ')'),
            None => true,
        };
        let number = |digits: &str| digits.parse::<i64>().ok().filter(|_| digits.len() <= LONGEST);
        let (Some(first), Some(second), Some(third)) = (number(first), number(second), number(third)) else { continue };
        if begins && ends && (1..=3).contains(&blanks) && first - second == third {
            let at = text.len() - behind.len();
            out.push_str(&text[copied..at]);
            out.push_str(" = ");
            copied = at + blanks;
        }
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

/// The text with the fractions that Speech Dispatcher took apart put together again. It
/// normalizes every text (NFKC: 1½ is 11⁄2), and its symbol tables then make a blank of the
/// ⁄ at the punctuation mode "none" and name it above (*podijeljeno sa*, *deljeno*), so that
/// 1½ šalicu arrives as `11 2 šalicu` and was *jedanaest dva šalicu* (ISSUES.md I-275; what
/// arrives was written down with the real server). A blank stands for any sign there, so the
/// fraction is taken only for one of the five common ones before a measure.
fn fractions(text: &str) -> Cow<'_, str> {
    // What stands for the ⁄: a blank, or its name in the tables of the languages
    const BARS: [&str; 7] = [
        " podijeljeno sa ",
        " Podeljeno sa ",
        " deljeno ",
        " podzielone przez ",
        " barra de fracción ",
        " divided by ",
        " ",
    ];
    const SIGNS: [(char, char, char); 5] =
        [('1', '2', '½'), ('1', '4', '¼'), ('3', '4', '¾'), ('1', '3', '⅓'), ('2', '3', '⅔')];
    const LONGEST: usize = 2; // of the whole number: not 2011 2 dana
    let mut out = String::new();
    let mut copied = 0;
    let mut from = 0;
    while let Some(found) = text[from..].find(|c: char| c.is_ascii_digit()) {
        let begin = from + found;
        let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
        let end = begin + digits(&text[begin..]);
        from = end;
        // A number that a sign or a letter stands before is something else: 3,1 2, A11 2
        let apart = !text[..begin].ends_with(|c: char| c.is_alphanumeric() || "-–−.,/:_".contains(c));
        // ... and so is one behind another number: 5 11 2 dana
        let behind_number =
            text[..begin].strip_suffix(' ').is_some_and(|text| text.ends_with(|c: char| c.is_ascii_digit()));
        if !apart || behind_number {
            continue;
        }
        let (mut whole, mut top, mut rest) = (&text[begin..end - 1], &text[end - 1..end], &text[end..]);
        // 1 ½ šalice, 1 1/2 šalice: 1 1 2 šalice
        if let Some(next) = rest.strip_prefix(' ')
            && digits(next) == 1
            && BARS.iter().any(|bar| next[1..].strip_prefix(bar).is_some_and(|text| digits(text) == 1))
        {
            (whole, top, rest) = (&text[begin..end], &next[..1], &next[1..]);
        }
        if whole.len() > LONGEST || whole.starts_with('0') {
            continue;
        }
        let Some(below) = BARS.iter().find_map(|bar| rest.strip_prefix(bar)) else { continue };
        let sign = SIGNS.iter().find(|&&(above, bottom, _)| top.starts_with(above) && below.starts_with(bottom));
        let Some(&(.., sign)) = sign.filter(|_| digits(below) == 1) else { continue };
        let measured = below[1..].trim_start_matches(' ');
        if !is_measure(&measured[..measured.find(|c: char| !c.is_alphabetic()).unwrap_or(measured.len())]) {
            continue;
        }
        out.push_str(&text[copied..begin]);
        out.push_str(whole);
        out.push(sign);
        copied = text.len() - below.len() + 1;
        from = copied;
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

/// Whether a word is what halves and quarters are measured in: šalice, litre, sata, kg, ure.
fn is_measure(word: &str) -> bool {
    #[rustfmt::skip]
    const SHORT: &[&str] = &[
        "h", "min", "s", "g", "dag", "dkg", "kg", "t", "l", "dl", "cl", "ml", "hl", "m", "cm", "mm", "dm", "km",
        "posto", "odsto", "krat", "puta", "let",
        "godz", "dzień", "dni", "lat", "rok", "roku", "razy", "zł", "oz", "lb", "lbs", "tsp", "tbsp", "ft", "feet", "in",
        "yd", "mi", "vez", "veces", "por", "percent", "times",
    ];
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "šalic", "šolj", "žlic", "žličic", "žličk", "kašik", "kašičic", "čaš", "skodelic", "kozarc", "kozarec", "litr", "litar",
        "liter", "decilitr", "decilitar", "deciliter", "kilogram", "kil", "gram", "dekagram", "ton", "metr", "metar",
        "meter", "centimetr", "centimetar", "centimeter", "kilometr", "kilometar", "kilometer", "sat", "ur", "minut",
        "sekund", "dan", "dnev", "tjed", "tjedan", "tjedn", "nedelj", "sedmic", "teden", "tedn", "mjesec", "mesec",
        "godin", "let", "stoljeć", "stoleć", "stoletj", "vijek", "vek", "stranic", "stran", "tablet", "paket",
        "vrećic", "kesic", "vrečk", "šak", "limun", "limon", "jabuk", "jabolk", "luk", "kruh", "hleb", "hljeb",
        "štruc", "porcij", "hektar", "jutr", "inč", "palc", "col", "stop", "milj", "milijun", "milijon", "milion",
        "milijard", "tisuć", "hiljad", "tisoč", "eur", "evr", "dolar", "kun", "dinar", "mark", "krog", "krug",
        "stupanj", "stupnj", "stepen", "stopinj", "postot", "procent", "odstotk", "odstotek", "bod", "poen", "točk",
        // Polish
        "szklan", "szklank", "łyż", "łyżk", "łyżecz", "łyżeczk", "kub", "kubk", "filiżan", "filiżank", "cal", "centymetr",
        "godzin", "tydzień", "tygodni", "miesiąc", "miesięc", "tablet", "tabletk", "pacz", "paczk", "kost", "kostk",
        "cytryn", "cebul", "jabł", "jabłk", "złot", "tysiąc", "tysięc", "punkt", "stopień", "stopni",
        // Spanish
        "taz", "cucharad", "cucharadit", "vas", "kilómetr", "centímetr", "tonelad", "pulgad", "pie", "mill", "hor",
        "segund", "día", "seman", "mes", "año", "sigl", "págin", "pastill", "limón", "limon", "ceboll", "manzan", "pes",
        "dólar", "millón", "millon", "punt", "grad",
        // English
        "cup", "tablespoon", "teaspoon", "glass", "pint", "quart", "gallon", "ounce", "pound", "litre", "metre",
        "kilometre", "centimetre", "tonne", "mile", "yard", "foot", "inch", "hour", "minute", "second", "day", "week",
        "month", "year", "page", "packet", "lemon", "onion", "apple", "dollar", "euro", "million", "billion", "point",
        "degree",
    ];
    #[rustfmt::skip]
    const ENDINGS: &[&str] = &[
        "", "a", "e", "i", "u", "o", "om", "em", "ama", "ima", "ami", "ih", "ah", "ov", "ev", "eva", "ova", "ovi", "ove",
        "evi", "eve", "je", "y", "ę", "ą", "ów", "ek", "ka", "ki", "kę", "ach", "s", "es", "as", "os",
    ];
    SHORT.contains(&word)
        || STEMS.iter().any(|stem| word.strip_prefix(stem).is_some_and(|ending| ENDINGS.contains(&ending)))
}

/// Text without its markup.
fn strip_ssml_tags(text: &str) -> String {
    let mut in_tag = false;
    text.chars()
        .filter(|&c| {
            let tag = in_tag || c == '<';
            in_tag = tag && c != '>';
            !tag
        })
        .collect()
}

/// A key as SSIP names it (`control_x`, `shift_kp-enter`, `f5`), in the two parts
/// it is spoken in: the words of its name, which are read as text, and the sign
/// the name ends with, which is spelled as a character is; either can be empty.
/// The whole name was spelled until 2026-12-29, six seconds for `control_x`
/// (ISSUES.md I-313).
fn key_name(key: &str) -> (String, &str) {
    // The signs that such a name cannot hold as themselves
    let named = [("space", " "), ("underscore", "_"), ("double-quote", "\"")];
    let (words, sign) = named
        .iter()
        .find_map(|(name, sign)| Some((key.strip_suffix(name)?, *sign)))
        .unwrap_or_else(|| key.split_at(key.char_indices().last().map_or(0, |(at, _)| at)));
    // (the last letter of a word is no sign of its own)
    let alone = words.is_empty() || words.ends_with(['_', '-']);
    let (words, sign) = if alone { (words, sign) } else { (key, "") };
    (words.replace(['_', '-'], " ").trim().to_owned(), sign)
}

/// The lines of `LIST VOICES`: every voice in each language it speaks, under
/// its name in that language, the id as the variant; only a language and a
/// variant asked for. English is three languages, "en-US", "en-GB" and
/// "en-AU": "en" lists the voices of the three, a tag with a region those of
/// its accent. The default voice comes first: Orca speaks a page in a language
/// of its own with the first voice listed for it, unless the user has chosen
/// one, and that was Josip (ISSUES.md I-312).
fn voice_list(language: Option<&str>, variant: Option<&str>) -> String {
    let mut voices: Vec<_> = VOICES.iter().collect();
    voices.sort_by_key(|voice| voice.id != DEFAULT_VOICE_ID);
    let mut list = String::new();
    for voice in voices {
        for spoken in voice.languages() {
            let code = spoken.code();
            let wanted = language.is_none_or(|language| {
                language.eq_ignore_ascii_case(code)
                    || language.eq_ignore_ascii_case(spoken.short_code())
                    || language.eq_ignore_ascii_case(spoken.dictionary_code())
                    // One Spanish for every region: es-PA and es-MX are it too
                    || (spoken == Language::Spanish && Language::parse(language) == Some(spoken))
            }) && variant.is_none_or(|variant| variant.eq_ignore_ascii_case(voice.id));
            if let Some(name) = voice.name_in(spoken).filter(|_| wanted) {
                list += &format!("200-{name}\t{code}\t{}\n", voice.id);
            }
        }
    }
    list
}

/// The voice of an SSIP voice type: the same for every language (a client
/// may set the voice before the language). In Slovenian, Polish, Spanish and
/// English, which the recorded voices do not speak, Zvonko speaks for MALE2,
/// MALE3, FEMALE1 and CHILD_MALE.
fn symbolic_voice(voice_type: &str) -> Option<&'static str> {
    match voice_type.to_ascii_lowercase().as_str() {
        "male1" => Some(DEFAULT_VOICE_ID),
        "male2" => Some("josip"),
        "male3" => Some("djedo"),
        "female1" | "female2" | "female3" => Some("baba"),
        "child_male" | "child_female" => Some("detence"),
        _ => None,
    }
}

/// A chunk of samples as the server takes it: a header, the bytes with line
/// feeds and the escape byte escaped, and the closing line.
fn audio_message(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    const ESCAPE: u8 = 0x7d;
    const INVERT: u8 = 1 << 5;
    let mut message = format!(
        "705-bits=16\n705-num_channels=1\n705-sample_rate={sample_rate}\n705-num_samples={}\n705-big_endian={}\n705-AUDIO\0",
        samples.len(),
        i32::from(cfg!(target_endian = "big")),
    )
    .into_bytes();
    for byte in samples.iter().flat_map(|sample| sample.to_ne_bytes()) {
        if byte == ESCAPE || byte == b'\n' {
            message.extend([ESCAPE, byte ^ INVERT]);
        } else {
            message.push(byte);
        }
    }
    message.extend(b"\n705 AUDIO\n");
    message
}

fn number(value: &str) -> i32 {
    value.trim().parse::<i32>().unwrap_or(0).clamp(-100, 100)
}

/// Writes a line to the server's log of this module, its standard error. One
/// that cannot be written, because the disk is full, is lost: `eprintln!` panics
/// there, which ended the module in the middle of a message until 2026-12-29, and
/// from then on Speech Dispatcher spoke with another one (ISSUES.md I-311).
fn write_log(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// Where the replies and the audio go: to the server, on standard output.
struct Out(RefCell<Box<dyn Write>>);

impl Out {
    fn write(&self, bytes: &[u8]) {
        let mut out = self.0.borrow_mut();
        // A server that has gone is noticed when its input ends.
        let _ = out.write_all(bytes).and_then(|()| out.flush());
    }
}

/// The engine's stop request, where the thread that reads the server's lines
/// finds it: an engine made anew after a panic has a request of its own.
#[derive(Clone)]
struct Stop(Arc<Mutex<CancelHandle>>);

impl Stop {
    fn of(engine: &Engine) -> Self {
        Self(Arc::new(Mutex::new(engine.cancel_handle())))
    }

    /// From now on a stop is `engine`'s.
    fn follow(&self, engine: &Engine) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = engine.cancel_handle();
    }

    fn request(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).cancel();
    }
}

struct Module {
    engine: Engine,
    stop: Stop,
    /// The lines the server sends, read by a thread of their own so that a
    /// `STOP` can be seen while audio is going out.
    lines: Receiver<String>,
    /// Lines that came while a message was being spoken and are not its
    /// stop: carried out when it is done.
    deferred: RefCell<VecDeque<String>>,
    out: Out,
    data_dir: PathBuf,
    /// The folder of the user's settings and dictionaries, when it is not
    /// the user's own (`~/.config/Laprdus`).
    config_dir: Option<PathBuf>,
    /// The voice and the language the server asked for last: an engine made
    /// anew speaks with them again.
    voice: &'static str,
    language: Option<Language>,
    // What the server asked for (-100..100 each) ...
    rate: i32,
    pitch: i32,
    pitch_range: i32,
    volume: i32,
    // ... relative to the user's settings.
    configured_speed: f32,
    configured_pitch: f32,
    configured_inflection: f32,
    /// The English the user chose (`voice.english` of settings.json).
    english: Option<Language>,
    spelling_mode: bool,
    debug: bool,
    speaking: bool,
    /// A `STOP` or `PAUSE` came while speaking.
    stop_requested: bool,
    /// A `STOP` or `PAUSE` came: no more audio of this message.
    should_stop: bool,
    quit: bool,
}

/// The server closed its end.
struct BrokenPipe;

impl Module {
    /// A module whose engine has no voice yet (`start_engine`); `stop` is
    /// that engine's.
    fn new(engine: Engine, stop: Stop, lines: Receiver<String>, out: Box<dyn Write>, data_dir: &Path) -> Self {
        Module {
            engine,
            stop,
            lines,
            deferred: RefCell::default(),
            out: Out(RefCell::new(out)),
            data_dir: data_dir.to_owned(),
            config_dir: None,
            voice: DEFAULT_VOICE_ID,
            language: None,
            rate: 0,
            pitch: 0,
            pitch_range: 0,
            volume: 0,
            configured_speed: 1.0,
            configured_pitch: 1.0,
            configured_inflection: 0.5,
            english: None,
            spelling_mode: false,
            debug: false,
            speaking: false,
            stop_requested: false,
            should_stop: false,
            quit: false,
        }
    }

    fn send(&self, reply: &str) {
        self.send_bytes(format!("{reply}\n").as_bytes());
    }

    fn send_bytes(&self, bytes: &[u8]) {
        self.out.write(bytes);
    }

    /// Gives the engine a voice, the dictionaries installed with the voices
    /// and the user's settings from `~/.config/Laprdus`: rate, pitch, pauses,
    /// and the user's dictionaries on top of the bundled ones. The server's
    /// rate and pitch are relative to the user's.
    fn start_engine(&mut self, voice: &str) -> Result<(), Error> {
        self.engine.set_voice(voice, &self.data_dir)?;
        load_bundled_dictionaries(&mut self.engine, &self.data_dir);
        // Whether or not there is a settings file: where there is none and
        // none can be written, the defaults apply and the user's dictionaries
        // of the folder all the same, as `Engine::load_user_config()` has it.
        let mut config = match &self.config_dir {
            Some(folder) => UserConfig::in_directory(folder),
            None => UserConfig::new(),
        };
        config.load_settings();
        self.engine.apply_user_config(&config);
        self.english = Language::parse(&config.settings.english);
        let params = self.engine.params();
        (self.configured_speed, self.configured_pitch, self.configured_inflection) =
            (params.speed, params.user_pitch, params.inflection_level);
        Ok(())
    }

    /// Runs what uses the engine. A panic of it is caught, as the C API, the
    /// Android library and the SAPI5 driver catch one, and is `None`: until
    /// 2026-12-23 it ended the module's process, and with it every message
    /// after the one the fault was in. The panic's own message, with its
    /// place in the sources, is on standard error, in the server's log of the
    /// module.
    ///
    /// The engine is then made anew. It has put the user's voice, language
    /// and settings back by itself before a panic gets here, but what else
    /// the fault left behind in it is not known.
    fn guarded<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        match catch_unwind(AssertUnwindSafe(|| work(self))) {
            Ok(done) => Some(done),
            Err(_) => {
                write_log("[laprdus ERROR] The engine panicked: it is made anew");
                self.restart_engine();
                None
            }
        }
    }

    /// A new engine in place of the one in use, with the voice and the
    /// language the server asked for last and the user's settings as they
    /// are now.
    fn restart_engine(&mut self) {
        self.engine = Engine::new();
        self.stop.follow(&self.engine);
        let voice = self.voice;
        // A voice whose recordings can no longer be read: the default one,
        // which needs none
        if let Err(error) = self.start_engine(voice).or_else(|_| self.start_engine(DEFAULT_VOICE_ID)) {
            write_log(&format!("[laprdus ERROR] Failed to set voice: {voice} ({error})"));
        }
        if self.language.is_some() {
            self.engine.set_language(self.language);
        }
        self.apply_parameters();
    }

    fn log(&self, message: impl FnOnce() -> String) {
        if self.debug {
            write_log(&format!("[laprdus] {}", message()));
        }
    }

    /// The next line from the server; without `block`, only one that has
    /// already come.
    fn read_line(&self, block: bool) -> Option<String> {
        if let Some(line) = self.deferred.borrow_mut().pop_front() {
            return Some(line);
        }
        if block { self.lines.recv().ok() } else { self.lines.try_recv().ok() }
    }

    /// The lines of a block up to the line of a single period.
    fn read_block(&self) -> Option<Vec<String>> {
        let mut block = Vec::new();
        loop {
            match self.read_line(true)? {
                line if line == ".\n" => return Some(block),
                line => block.push(line),
            }
        }
    }

    /// A voice Laprdus does not have, or whose recordings cannot be read, keeps the one in
    /// use. The server throws the whole message away behind a setting that is answered with
    /// `303`, so until 2026-12-29 a client that named such a voice heard nothing more: Orca
    /// sends the first entry of its list, "laprdus default voice", and a voice of another
    /// module once Laprdus is the one for the language (ISSUES.md I-265).
    fn set_voice(&mut self, name: &str) {
        let Some(voice) = voice::by_name(name) else {
            write_log(&format!("[laprdus] No voice {name}: {} goes on", self.voice));
            return;
        };
        match self.engine.set_voice(voice.id, &self.data_dir) {
            Ok(()) => {
                self.voice = voice.id;
                self.log(|| format!("Set voice: {} (language {})", voice.id, self.engine.language().code()));
            }
            Err(error) => write_log(&format!("[laprdus ERROR] Failed to set voice: {} ({error})", voice.id)),
        }
    }

    fn apply_parameters(&mut self) {
        let speed = self.configured_speed * relative_factor(self.rate);
        let user_pitch = self.configured_pitch * relative_factor(self.pitch);
        let volume = volume_of(self.volume);
        // The pitch range scales the configured inflection level: 0 keeps
        // it, 100 doubles it, -100 is a monotone.
        let inflection = (self.configured_inflection * (1.0 + self.pitch_range as f32 / 100.0)).clamp(0.0, 1.0);
        self.engine.update_params(|params| {
            params.speed = speed;
            params.user_pitch = user_pitch;
            params.volume = volume;
            params.inflection_level = inflection;
        });
    }

    /// One setting of a `SET` block; false for a value that cannot be used.
    fn set(&mut self, variable: &str, value: &str) -> bool {
        self.log(|| format!("SET {variable} = {value}"));
        let unset = value == "NULL" || value.is_empty();
        match variable {
            // A voice type (MALE1, FEMALE1 ...) or a voice by name.
            "voice" if !unset => self.set_voice(symbolic_voice(value).unwrap_or(value)),
            // Orca sends the voice's name as it was listed; NULL keeps the voice.
            "synthesis_voice" if !unset => self.set_voice(value),
            // The language is switched and the voice kept (Zvonko speaks for
            // it in a language it does not speak); a language Laprdus does
            // not speak changes nothing.
            // English without a region ("en") is the English the user
            // chose (`voice.english` of settings.json), else that of the
            // system's region, else American.
            "language" if !unset => {
                if let Some(language) = Language::resolve(value, self.english, Language::system_region().as_deref()) {
                    self.language = Some(language);
                    self.engine.set_language(Some(language));
                }
            }
            "rate" => self.rate = number(value),
            "pitch" => self.pitch = number(value),
            "pitch_range" => self.pitch_range = number(value),
            "volume" => self.volume = number(value),
            "spelling_mode" => self.spelling_mode = value == "on",
            _ => return true,
        }
        if matches!(variable, "rate" | "pitch" | "pitch_range" | "volume") {
            self.apply_parameters();
        }
        true
    }

    /// A block of `variable=value` lines; the reply is the last error, or
    /// nothing when every line was taken. A setting the engine panics at is
    /// a value that cannot be used.
    fn settings(&mut self, receiving: &str, mut set: impl FnMut(&mut Self, &str, &str) -> bool) -> Option<bool> {
        self.send(receiving);
        let mut error = None;
        for line in self.read_block()? {
            match line.trim_end_matches('\n').split_once('=').filter(|(_, value)| !value.is_empty()) {
                Some((variable, value)) if self.guarded(|module| set(module, variable, value)) == Some(true) => {}
                Some(_) => error = Some(BAD_PARAMETER),
                None => error = Some(BAD_SYNTAX),
            }
        }
        if let Some(error) = error {
            self.send(error);
        }
        Some(error.is_none())
    }

    fn list_voices(&self, line: &str) {
        let mut requested = line.split([' ', '\n']).filter(|word| !word.is_empty()).skip(2);
        let (language, variant) = (requested.next(), requested.next());
        let mut list = voice_list(language, variant);
        list += if list.is_empty() { "304 CANT LIST VOICES\n" } else { "200 OK VOICE LIST SENT\n" };
        self.send_bytes(list.as_bytes());
    }

    fn debug_command(&mut self, line: &str) {
        let mut words = line.split([' ', '\n']).filter(|word| !word.is_empty()).skip(1);
        match (words.next(), words.next()) {
            (Some("ON"), Some(_file)) => self.debug = true,
            (Some("OFF"), _) => self.debug = false,
            _ => return self.send(BAD_SYNTAX),
        }
        self.send(if self.debug { "200 OK DEBUGGING ON" } else { "200 OK DEBUGGING OFF" });
    }

    fn stop(&mut self, pause: bool) {
        self.should_stop = true;
        if self.speaking {
            self.stop_requested = true;
            if pause {
                self.send("704 PAUSE");
            }
        }
    }

    /// A message from the server: its text block, then the speech.
    fn speak_command(&mut self, message_type: MessageType) {
        self.send("202 OK RECEIVING MESSAGE");
        let Some(lines) = self.read_block() else { return };
        // A line that begins with a period has one more in front of it.
        let mut text: String = lines.iter().map(|line| line.strip_prefix('.').unwrap_or(line)).collect();
        text.pop(); // the last line feed
        if text.is_empty() {
            return self.send("301 ERROR CANT SPEAK");
        }
        if message_type != MessageType::Text && lines.len() > 1 {
            return self.send("305 DATA MORE THAN ONE LINE");
        }
        if matches!(message_type, MessageType::Key | MessageType::Char) && text == "space" {
            text = " ".into();
        }
        self.should_stop = false;
        self.speak(&text, message_type);
    }

    fn speak(&mut self, text: &str, message_type: MessageType) {
        self.stop_requested = false;
        self.speaking = true;
        self.send("200 OK SPEAKING");
        self.guarded(Self::apply_parameters);
        let stopped = !self.speak_text(text, message_type);
        self.speaking = false;
        self.send(if stopped { "703 STOP" } else { "702 END" });
    }

    /// Synthesizes the text and sends its audio, each clause as soon as it is
    /// rendered; false when it was not spoken to the end. A `STOP` ends the
    /// synthesis where it is: the thread that reads the server's lines asks
    /// the engine to stop (see `lines_of_stdin`), and the lines are looked at
    /// before every piece of audio. (The whole text used to be synthesized
    /// before the first look, so the `703` that lets the server go on to the
    /// next message waited for that.) A message the engine panics at is one
    /// that was not spoken to the end: the server gets its `703` and goes on.
    /// One in which nothing has a sound (…, * * *, 漢字) has been spoken to the
    /// end: with `703`, until 2026-12-29, Orca took it for a stopped one and its
    /// Say All ended there (ISSUES.md I-266).
    fn speak_text(&mut self, text: &str, message_type: MessageType) -> bool {
        // Characters and keys are spelled, and everything in spelling mode.
        let spelled = self.spelling_mode || matches!(message_type, MessageType::Char | MessageType::Key);
        // The lines that came meanwhile, and whether one of them is a stop.
        let mut came = Vec::new();
        let mut stop = false;
        let mut began = false;
        let spoken = self.guarded(|module| {
            let (message, markup) = message_text(text, message_type, spelled);
            let (words, text) =
                if message_type == MessageType::Key { key_name(&message) } else { (String::new(), &*message) };
            if text.is_empty() && words.is_empty() {
                return Ok(true);
            }
            let sample_rate = module.engine.sample_rate();
            let cancel = module.engine.cancel_handle();
            let (lines, out) = (&module.lines, &module.out);
            let mut send_audio = |audio: &[i16]| {
                for chunk in audio.chunks(MAX_CHUNK_BYTES / size_of::<i16>()) {
                    while let Ok(line) = lines.try_recv() {
                        stop |= is_stop(&line);
                        came.push(line);
                    }
                    if stop || cancel.is_cancelled() {
                        return ControlFlow::Break(());
                    }
                    if !std::mem::replace(&mut began, true) {
                        out.write(b"701 BEGIN\n");
                    }
                    out.write(&audio_message(chunk, sample_rate));
                }
                ControlFlow::Continue(())
            };
            if !words.is_empty() {
                let options = TextOptions::new(Markup::Plain);
                module.engine.synthesize_streaming_with(&words, options, 0, &mut send_audio)?;
                if text.is_empty() {
                    return Ok(true);
                }
            }
            if spelled {
                module.engine.synthesize_spelled(text, true).map(|(audio, _)| send_audio(&audio).is_continue())
            } else {
                let options = TextOptions::new(markup);
                module.engine.synthesize_streaming_with(text, options, 0, &mut send_audio).map(|()| true)
            }
        });
        // The stop is carried out now (it sets `stop_requested`); anything
        // else waits until this message has been answered.
        for line in came {
            if is_stop(&line) {
                self.command(&line);
            } else {
                self.deferred.borrow_mut().push_back(line);
            }
        }
        let to_the_end = match spoken {
            Some(Ok(to_the_end)) => to_the_end && !self.stop_requested,
            // A character without a sound
            Some(Err(Error::Synthesis(_))) => !self.stop_requested,
            // A panic: `guarded` has said so
            Some(Err(Error::Cancelled)) | None => false,
            Some(Err(error)) => {
                write_log(&format!("[laprdus ERROR] Synthesis failed: {error}"));
                false
            }
        };
        if to_the_end && !began {
            self.send("701 BEGIN");
        }
        to_the_end
    }

    /// Carries out the server's commands: with `block` until it says `QUIT`
    /// or closes its end, without it only one that has already come.
    fn process(&mut self, block: bool) -> Result<(), BrokenPipe> {
        while !self.quit {
            let Some(line) = self.read_line(block) else { return if block { Err(BrokenPipe) } else { Ok(()) } };
            self.command(&line);
            if !block {
                break;
            }
        }
        Ok(())
    }

    /// Carries out one command of the server.
    fn command(&mut self, line: &str) {
        {
            match line {
                "SPEAK\n" => self.speak_command(MessageType::Text),
                "SOUND_ICON\n" => self.speak_command(MessageType::SoundIcon),
                "CHAR\n" => self.speak_command(MessageType::Char),
                "KEY\n" => self.speak_command(MessageType::Key),
                "STOP\n" => self.stop(false),
                "PAUSE\n" => self.stop(true),
                "SET\n" => {
                    if self.settings("203 OK RECEIVING SETTINGS", Self::set) == Some(true) {
                        self.send("203 OK SETTINGS RECEIVED");
                    }
                }
                // The server plays the audio: its settings need nothing here.
                "AUDIO\n" => {
                    if self.settings("207 OK RECEIVING AUDIO SETTINGS", |_, _, _| true) == Some(true) {
                        self.send("203 OK AUDIO INITIALIZED");
                    }
                }
                "LOGLEVEL\n" => {
                    let set = |module: &mut Self, variable: &str, value: &str| {
                        if variable == "log_level" {
                            module.debug = value.trim().parse::<i32>().is_ok_and(|level| level >= 3);
                        }
                        true
                    };
                    if self.settings("207 OK RECEIVING LOGLEVEL SETTINGS", set) == Some(true) {
                        self.send("203 OK LOGLEVEL SET");
                    }
                }
                "QUIT\n" => {
                    self.stop(false);
                    self.quit = true;
                    self.send("210 OK QUIT");
                }
                line if line.starts_with("LIST VOICES") => self.list_voices(line),
                line if line.starts_with("DEBUG") => self.debug_command(line),
                _ => self.send("300 ERR UNKNOWN COMMAND"),
            }
        }
    }
}

/// True for the commands that end the message being spoken.
fn is_stop(line: &str) -> bool {
    matches!(line, "STOP\n" | "PAUSE\n" | "QUIT\n")
}

/// The lines of standard input, each with its line feed, as they come. A
/// stop is also told to the engine at once through `stop`: the main thread
/// may be in the middle of a long clause and would see the line only after
/// it. (A line of a message's text that reads `STOP` does no harm: the text
/// is read before its synthesis begins, and every synthesis begins with the
/// request cleared.)
fn lines_of_stdin(stop: Stop) -> Receiver<String> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        loop {
            let mut line = Vec::new();
            match input.read_until(b'\n', &mut line) {
                Ok(n) if n > 0 => {
                    let line = String::from_utf8_lossy(&line).into_owned();
                    if is_stop(&line) {
                        stop.request();
                    }
                    if sender.send(line).is_err() {
                        break;
                    }
                }
                _ => break,
            }
        }
    });
    receiver
}

fn main() -> ExitCode {
    // The configuration file Speech Dispatcher names is not read: it only says
    // which voice each voice type is.
    let data_dir = data_directory(std::env::current_exe().ok().as_deref());
    let engine = Engine::new();
    let stop = Stop::of(&engine);
    let lines = lines_of_stdin(stop.clone());
    let mut module = Module::new(engine, stop, lines, Box::new(std::io::stdout()), &data_dir);
    if module.lines.recv().ok().as_deref() != Some("INIT\n") {
        write_log("ERROR: Server did not start with INIT");
        return ExitCode::from(3);
    }

    let started = catch_unwind(AssertUnwindSafe(|| module.start_engine(DEFAULT_VOICE_ID)));
    if let Ok(Err(error)) = &started {
        write_log(&format!("[laprdus ERROR] Failed to set voice: {DEFAULT_VOICE_ID} ({error})"));
    }
    if !matches!(started, Ok(Ok(()))) {
        module.send("399-Laprdus could not load its default voice\n399 ERR CANT INIT MODULE");
        return ExitCode::FAILURE;
    }
    module.send("299-Laprdus initialized\n299 OK LOADED SUCCESSFULLY");

    match module.process(true) {
        Ok(()) => ExitCode::SUCCESS,
        Err(BrokenPipe) => {
            write_log("[laprdus ERROR] Broken pipe, exiting...");
            module.send("399 ERR MODULE CLOSED");
            ExitCode::from(255)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::Sender;

    #[test]
    fn rate_pitch_and_volume_mapping() {
        for (value, factor) in [(-100, 0.5), (-50, 0.75), (0, 1.0), (50, 1.5), (100, 2.0)] {
            assert_eq!(relative_factor(value), factor);
        }
        for (volume, level) in [(-100, 0.0), (0, 0.5), (100, 1.0)] {
            assert_eq!(volume_of(volume), level);
        }
        assert_eq!((number("250"), number("-250"), number("x"), number(" 7\n")), (100, -100, 0, 7));
    }

    #[test]
    fn the_voices_are_those_of_the_modules_own_installation() {
        let root = std::env::temp_dir().join(format!("laprdus-installations-{}", std::process::id()));
        let of = |program: &str| data_directory(Some(&root.join(program)));
        let elsewhere = data_directory(None);
        for (program, share) in [
            // The home folder, Arch's folder for modules, Debian's
            ("home/.local/libexec/speech-dispatcher-modules/sd_laprdus", "home/.local/share/laprdus"),
            ("arch/usr/lib/speech-dispatcher/speech-dispatcher-modules/sd_laprdus", "arch/usr/share/laprdus"),
            ("debian/usr/lib/x86_64-linux-gnu/speech-dispatcher-modules/sd_laprdus", "debian/usr/share/laprdus"),
        ] {
            let share = root.join(share);
            std::fs::create_dir_all(&share).unwrap();
            // A folder without the recordings is not an installation's
            assert_eq!(of(program), elsewhere, "{program}");
            std::fs::write(share.join("Josip.bin"), "").unwrap();
            assert_eq!(of(program), share, "{program}");
        }
        std::fs::remove_dir_all(&root).unwrap();
        // Without any, the packages' folder
        assert!(DATA_DIRECTORIES.iter().any(|dir| elsewhere == Path::new(dir)));
    }

    /// The audio of a message, as `speak_text` has the engine make it.
    fn render(engine: &mut Engine, message: &str, message_type: MessageType) -> Vec<i16> {
        let spelled = matches!(message_type, MessageType::Char | MessageType::Key);
        let (text, markup) = message_text(message, message_type, spelled);
        match spelled {
            true => engine.synthesize_spelled(&text, true).unwrap().0,
            false => engine.synthesize_with(&text, TextOptions::new(markup)).unwrap(),
        }
    }

    fn zvonko() -> Engine {
        let mut engine = Engine::new();
        engine.set_voice(DEFAULT_VOICE_ID, Path::new("")).expect("Zvonko needs no data");
        engine
    }

    #[test]
    fn a_text_message_is_read_without_its_markup_and_with_its_entities() {
        let mut engine = zvonko();
        let mut same = |message: &str, text: &str| {
            let wanted = engine.synthesize_with(text, TextOptions::new(Markup::Plain)).unwrap();
            assert!(render(&mut engine, message, MessageType::Text) == wanted, "{message} is not {text}");
        };
        // What the server makes of "Tom & Jerry <3" in a text message
        same("<speak>Tom &amp; Jerry &lt;3</speak>", "Tom & Jerry <3");
        same("<speak>a &gt; b, &quot;c&quot; &apos;d&apos;</speak>", "a > b, \"c\" 'd'");
        same("<speak>&#269;&#x161;&#X17E;</speak>", "čšž");
        // Read once: what was written as &lt; stays that
        same("<speak>&amp;lt;</speak>", "&lt;");
        // Not references, or no characters: as written
        for written in ["&nbsp;", "&#0;", "&#xD800;", "&#;", "&bogus;", "& alone", "&", "a&b", "&#99999999;"] {
            same(&format!("<speak>{written}</speak>"), written);
        }
        // A line break is the user's, and a mark before every word (Orca)
        // changes nothing; the rest of a paused message has no beginning
        same("<speak>Prvi red\nDrugi red</speak>", "Prvi red\nDrugi red");
        same(
            "<speak> S <mark name=\"0\"/>Petrom <mark name=\"1\"/>u <mark name=\"2\"/>12:30, da.</speak>",
            " S Petrom u 12:30, da.",
        );
        same("<mark name=\"3\"/>imam 2 <mark name=\"4\"/>knjige.</speak>", "imam 2 knjige.");
    }

    #[test]
    fn a_clients_ssml_is_followed() {
        let mut engine = zvonko();
        let plain = render(&mut engine, "<speak>Dobar dan.</speak>", MessageType::Text);
        let fast = render(&mut engine, "<speak><prosody rate='x-fast'>Dobar dan.</prosody></speak>", MessageType::Text);
        assert!(fast.len() < plain.len());
        let paused = render(&mut engine, "<speak>Dobar dan.<break time='500ms'/></speak>", MessageType::Text);
        assert_eq!(paused.len(), plain.len() + 11_025);
    }

    /// Speech Dispatcher takes the = of 5-3=2 before the module gets it (ISSUES.md I-259)
    #[test]
    fn the_equals_sign_of_a_subtraction_comes_back() {
        for (text, meant) in [
            ("<speak>5-3 2</speak>", "<speak>5-3 = 2</speak>"),
            ("<speak>5 - 3   2</speak>", "<speak>5 - 3 = 2</speak>"),
            ("<speak>10\u{2212}4 6. 12 - 5   7, da</speak>", "<speak>10\u{2212}4 = 6. 12 - 5 = 7, da</speak>"),
        ] {
            assert_eq!(equals_signs(text), meant);
        }
        for text in [
            "Od 5-3 3",
            "5-3 2 sata",
            "10-5 5.a",
            "a10-5 5",
            "1.10-5 5",
            "8-10 2",
            "3-5 2",
            "10-2-3 5",
            "5- 3 2",
            "5-3    2",
            "98765432109876-1 98765432109875",
            "-",
        ] {
            assert_eq!(equals_signs(text), text);
        }
    }

    /// What the server (0.12.1) really makes of a fraction, written down at the punctuation
    /// modes "none" and "some" (ISSUES.md I-275).
    #[test]
    fn a_fraction_that_the_server_took_apart_is_whole_again() {
        for (text, meant) in [
            ("<speak>Dodaj 11 2 šalicu šećera.</speak>", "<speak>Dodaj 1½ šalicu šećera.</speak>"),
            ("<speak>Dodaj 1 2 šalice.</speak>", "<speak>Dodaj ½ šalice.</speak>"),
            ("<speak>1 1 2 šalice</speak>", "<speak>1½ šalice</speak>"),
            ("<speak>Traje 21 2 sata.</speak>", "<speak>Traje 2½ sata.</speak>"),
            ("<speak>3 4 litre i 11 4 kg</speak>", "<speak>¾ litre i 1¼ kg</speak>"),
            ("<speak>11 2h, 101 2 sati</speak>", "<speak>1½h, 10½ sati</speak>"),
            ("<speak>Dodaj 11 podijeljeno sa 2 šalicu šećera.</speak>", "<speak>Dodaj 1½ šalicu šećera.</speak>"),
            (
                "<speak>Dodaj 1 Podeljeno sa 2 šolje, 21 Podeljeno sa 2 sata</speak>",
                "<speak>Dodaj ½ šolje, 2½ sata</speak>",
            ),
            ("<speak>Traja 11 deljeno 2 ure.</speak>", "<speak>Traja 1½ ure.</speak>"),
            (
                "<speak>Dodaj 11 2 szklanki, 11 podzielone przez 2 łyżki</speak>",
                "<speak>Dodaj 1½ szklanki, 1½ łyżki</speak>",
            ),
            ("<speak>Dura 21 2 horas, 11 barra de fracción 2 tazas</speak>", "<speak>Dura 2½ horas, 1½ tazas</speak>"),
            ("<speak>Add 11 2 cups, wait 21 divided by 2 hours</speak>", "<speak>Add 1½ cups, wait 2½ hours</speak>"),
        ] {
            assert_eq!(message_text(text, MessageType::Text, false), (meant.into(), Markup::Ssml));
        }
        for text in [
            "11 2 je 13",
            "11   2 sata",
            "Soba 11 2",
            "11 2 ljudi",
            "2011 2 dana",
            "5 11 2 dana",
            "3,1 2 sata",
            "A11 2 sata",
            "1 8 litre",
            "1 23 sata",
            "1, 2 dana",
            "01 2 sata",
            "11 2 satelita",
        ] {
            assert_eq!(fractions(text), text);
        }
    }

    #[test]
    fn characters_and_keys_come_as_they_are() {
        for (typed, message_type) in [("<", MessageType::Char), ("&", MessageType::Char), (">", MessageType::Key)] {
            assert_eq!(message_text(typed, message_type, true), (typed.into(), Markup::Plain));
        }
        assert_eq!(message_text("<speak>a</speak>", MessageType::Char, true), ("a".into(), Markup::Plain));
        // Spelling mode
        assert_eq!(message_text("<speak>a &amp; b</speak>", MessageType::Text, true), ("a & b".into(), Markup::Plain));
    }

    #[test]
    fn the_bundled_emoji_names_are_loaded_slovenian_and_polish_too() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../data/dictionary");
        for file in ["emoji_sl.json", "emoji_pl.json"] {
            assert!(data.join(file).is_file(), "{} has no {file}: run cargo xtask data", data.display());
        }
        let mut engine = Engine::new();
        engine.set_voice(DEFAULT_VOICE_ID, Path::new("")).expect("Zvonko needs no data");
        load_bundled_dictionaries(&mut engine, &data);
        engine.update_params(|params| params.emoji_enabled = true);
        // Each language reads the emoji by its own name, as if the name had
        // been written (the names of CLDR's hr, sl and pl annotations).
        for (language, name) in [
            (Language::Croatian, "nasmijano lice"),
            (Language::Slovenian, "režeči obraz"),
            (Language::Polish, "szeroko uśmiechnięta twarz"),
        ] {
            engine.set_language(Some(language));
            let emoji = engine.synthesize("😀").unwrap_or_default();
            assert!(!emoji.is_empty(), "{language:?}");
            assert_eq!(emoji, engine.synthesize(name).unwrap_or_default(), "{language:?}");
        }
    }

    #[test]
    fn the_polish_voices_are_listed_and_polish_is_taken_back() {
        // In Polish the 13 voices that speak it, under their
        // Polish names (the maintainer's of 2026-12-01: Zvonko is Janusz).
        assert_eq!(Language::ALL.len(), 9);
        for language in ["pl", "pl-PL", "PL-pl"] {
            let polish = voice_list(Some(language), None);
            assert_eq!(polish.lines().count(), 13, "{language}: {polish}");
            assert!(polish.lines().all(|voice| voice.split('\t').nth(1) == Some("pl-PL")), "{polish}");
        }
        assert_eq!(voice_list(Some("pl"), Some("zvonko")), "200-Janusz\tpl-PL\tzvonko\n");
        assert_eq!(voice_list(Some("pl"), Some("josip")), "");
        assert_eq!(voice_list(Some("xx"), None), "");
        // What the list names, SET LANGUAGE takes back.
        for spoken in Language::ALL {
            assert_eq!(Language::parse(spoken.code()), Some(spoken));
            assert_eq!(Language::parse(spoken.short_code()), Some(spoken));
        }
        assert_eq!(Language::parse("pl"), Some(Language::Polish));
    }

    #[test]
    fn voices_by_id_old_id_name_and_folded_name() {
        for (name, id) in [
            ("zvonko", "zvonko"),
            ("ZVONKO", "zvonko"),
            ("Zvonko", "zvonko"),
            ("djed", "djedo"),
            ("Djed", "djedo"),
            ("Đedo", "djedo"),
            ("đedo", "djedo"),
            ("Solist", "sarajevo_bembasa"),
            ("Dalmacija Klapa", "dalmacija_klapa"),
            ("Bećarac", "becarac"),
            ("Becarac", "becarac"),
            // Names of other languages (2026-12-01)
            ("Krešimir", "stojan"),
            ("kresimir", "stojan"),
            ("Boštjan", "zvonko"),
            ("Bostjan", "zvonko"),
            ("Milorad", "zvonko"),
            ("Aleksandar", "mirsad"),
            ("MATJAZ", "stojan"),
            ("Janusz", "zvonko"),
            ("franciszek", "stojan"),
            ("Piotr", "mirsad"),
            // English (2026-12-08)
            ("Michael", "zvonko"),
            ("john", "stojan"),
            ("CHRIS", "mirsad"),
        ] {
            assert_eq!(voice::by_name(name).map(|voice| voice.id), Some(id), "{name}");
        }
        assert!(voice::by_name("nobody").is_none() && voice::by_name("").is_none());
        assert_eq!(
            (symbolic_voice("MALE1"), symbolic_voice("child_female"), symbolic_voice("x")),
            (Some("zvonko"), Some("detence"), None)
        );
        // Every voice type of SSIP has a voice
        for kind in ["MALE1", "MALE2", "MALE3", "FEMALE1", "FEMALE2", "FEMALE3", "CHILD_MALE", "CHILD_FEMALE"] {
            assert!(symbolic_voice(kind).is_some(), "{kind}");
        }
    }

    #[test]
    fn the_voice_list_names_each_voice_in_its_languages() {
        let all = voice_list(None, None);
        assert_eq!(all.lines().count(), 89, "{all}");
        // English: Michael, John and Chris alone, in each of the three accents
        let english = voice_list(Some("en"), None);
        assert_eq!(
            english,
            "200-Michael\ten-US\tzvonko\n200-Michael\ten-GB\tzvonko\n200-Michael\ten-AU\tzvonko\n\
             200-John\ten-US\tstojan\n200-John\ten-GB\tstojan\n200-John\ten-AU\tstojan\n\
             200-Chris\ten-US\tmirsad\n200-Chris\ten-GB\tmirsad\n200-Chris\ten-AU\tmirsad\n"
        );
        assert_eq!(
            voice_list(Some("en-GB"), None),
            "200-Michael\ten-GB\tzvonko\n200-John\ten-GB\tstojan\n200-Chris\ten-GB\tmirsad\n"
        );
        assert_eq!(voice_list(Some("en_au"), Some("mirsad")), "200-Chris\ten-AU\tmirsad\n");
        let slovenian = voice_list(Some("sl"), None);
        assert_eq!(slovenian.lines().count(), 13, "{slovenian}");
        assert!(slovenian.contains("200-Boštjan\tsl-SI\tzvonko\n"), "{slovenian}");
        assert!(!slovenian.contains("josip") && !slovenian.contains("djedo"), "{slovenian}");
        assert_eq!(
            voice_list(Some("es"), None),
            "200-Mateo\tes-419\tzvonko\n200-Gabriel\tes-419\tstojan\n200-Rafael\tes-419\tmirsad\n"
        );
        for region in ["es-419", "es-MX", "es-PA", "es_ES"] {
            assert_eq!(voice_list(Some(region), None), voice_list(Some("es"), None), "{region}");
        }
        let croatian = voice_list(Some("hr-HR"), None);
        assert_eq!(croatian.lines().count(), 17, "{croatian}");
        assert!(croatian.contains("200-Krešimir\thr-HR\tstojan\n"), "{croatian}");
        assert!(croatian.contains("200-Đedo\thr-HR\tdjedo\n"), "{croatian}");
        assert_eq!(voice_list(Some("sr"), Some("mirsad")), "200-Aleksandar\tsr-RS\tmirsad\n");
        assert_eq!(voice_list(Some("sl"), Some("josip")), "");
        let polish = voice_list(Some("pl"), None);
        assert_eq!(polish.lines().count(), 13, "{polish}");
        assert!(polish.contains("200-Franciszek\tpl-PL\tstojan\n"), "{polish}");
        assert!(polish.contains("200-Piotr\tpl-PL\tmirsad\n"), "{polish}");
        assert!(!polish.contains("josip") && !polish.contains("djedo"), "{polish}");
        // Zvonko is the first of every language, where Orca takes one by
        // itself, and the others stay in the order they have everywhere
        for (language, first) in [("hr", "Zvonko"), ("sr", "Milorad"), ("bs", "Senad"), ("sl", "Boštjan")] {
            let list = voice_list(Some(language), None);
            assert!(list.starts_with(&format!("200-{first}\t")), "{list}");
        }
        let ids = all.lines().map(|line| line.rsplit('\t').next().unwrap()).collect::<Vec<_>>();
        let order = VOICES.iter().map(|voice| voice.id).filter(|&id| id != DEFAULT_VOICE_ID).collect::<Vec<_>>();
        let mut listed = ids.clone();
        listed.dedup();
        assert_eq!(listed, [&[DEFAULT_VOICE_ID][..], &order].concat());
    }

    /// The names of SSIP, "Key Names" (ISSUES.md I-313).
    #[test]
    fn a_key_is_its_name_and_the_sign_it_ends_with() {
        for (key, words, sign) in [
            ("a", "", "a"),
            ("ž", "", "ž"),
            ("control_x", "control", "x"),
            ("control_alt_delete", "control alt delete", ""),
            ("shift_A", "shift", "A"),
            ("shift_kp-enter", "shift kp enter", ""),
            ("num-lock", "num lock", ""),
            ("f5", "f5", ""),
            ("up", "up", ""),
            ("kp-5", "kp", "5"),
            ("kp--", "kp", "-"),
            // The three signs with a name; a blank comes as itself (`speak_command`)
            (" ", "", " "),
            ("control_space", "control", " "),
            ("underscore", "", "_"),
            ("meta_double-quote", "meta", "\""),
            ("backspace", "backspace", ""),
        ] {
            assert_eq!(key_name(key), (words.to_owned(), sign), "{key}");
        }
    }

    #[test]
    fn the_name_of_a_key_is_spoken_and_its_sign_spelled() {
        let mut served = Served::new();
        let (replies, key) = served.command("KEY", &["control_x"]);
        assert_eq!(replies, SPOKEN);
        let words = served.speak("control").1;
        let sign = served.command("CHAR", &["x"]).1;
        assert!(key == [words, sign].concat());
        let (replies, key) = served.command("KEY", &["page_down"]);
        assert!(replies == SPOKEN && key == served.speak("page down").1);
        // A key that is one sign is spelled as it was, a blank too
        for (key, sign) in [("a", "a"), ("space", "space"), ("underscore", "_")] {
            assert!(served.command("KEY", &[key]) == served.command("CHAR", &[sign]), "{key}");
        }
    }

    /// What a module writes, for the test to read.
    struct Written(Rc<RefCell<Vec<u8>>>);

    impl Write for Written {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A module as it is after `INIT`, with Zvonko, a settings folder of its
    /// own, empty at first, and the server's end in the test's hands: its
    /// lines and what the module writes.
    struct Served {
        module: Module,
        lines: Sender<String>,
        written: Rc<RefCell<Vec<u8>>>,
    }

    impl Drop for Served {
        fn drop(&mut self) {
            if let Some(folder) = &self.module.config_dir {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
    }

    impl Served {
        fn new() -> Self {
            let (lines, received) = channel();
            let written = Rc::new(RefCell::new(Vec::new()));
            let engine = Engine::new();
            let stop = Stop::of(&engine);
            let out = Box::new(Written(written.clone()));
            let mut module = Module::new(engine, stop, received, out, Path::new(""));
            // Not the settings of whoever runs the test
            static FOLDERS: AtomicUsize = AtomicUsize::new(0);
            let folder = format!("laprdus_speechd_{}_{}", std::process::id(), FOLDERS.fetch_add(1, Ordering::Relaxed));
            module.config_dir = Some(std::env::temp_dir().join(folder));
            module.start_engine(DEFAULT_VOICE_ID).expect("Zvonko needs no data");
            Served { module, lines, written }
        }

        /// Sends a command with the lines of its block and returns the
        /// module's replies and events, and the audio it sent, unescaped.
        fn command(&mut self, command: &str, block: &[&str]) -> (Vec<String>, Vec<u8>) {
            for line in block.iter().chain(&["."]) {
                self.lines.send(format!("{line}\n")).expect("the module's end");
            }
            self.module.command(&format!("{command}\n"));
            let (mut replies, mut audio) = (Vec::new(), Vec::new());
            // No line feed inside the audio: it is escaped
            for line in std::mem::take(&mut *self.written.borrow_mut()).split(|&byte| byte == b'\n') {
                if let Some(escaped) = line.strip_prefix(b"705-AUDIO\0") {
                    let mut bytes = escaped.iter();
                    while let Some(&byte) = bytes.next() {
                        audio.push(if byte == 0x7d { bytes.next().expect("an escaped byte") ^ 0x20 } else { byte });
                    }
                } else if !line.is_empty() && !line.starts_with(b"705") {
                    replies.push(String::from_utf8_lossy(line).into_owned());
                }
            }
            (replies, audio)
        }

        fn speak(&mut self, text: &str) -> (Vec<String>, Vec<u8>) {
            self.command("SPEAK", &[text])
        }
    }

    const SPOKEN: [&str; 4] = ["202 OK RECEIVING MESSAGE", "200 OK SPEAKING", "701 BEGIN", "702 END"];

    /// The server throws a message away behind a `303`: a voice that is not here
    /// keeps the one in use (ISSUES.md I-265).
    #[test]
    fn a_voice_laprdus_does_not_have_leaves_the_message_spoken() {
        let mut served = Served::new();
        let taken = ["203 OK RECEIVING SETTINGS", "203 OK SETTINGS RECEIVED"];
        assert_eq!(served.command("SET", &["synthesis_voice=Stojan"]).0, taken);
        let wanted = served.speak("<speak>Dobar dan.</speak>");
        assert_eq!(wanted.0, SPOKEN);
        // (the recordings of Josip are not in the test's folder)
        for name in ["laprdus default voice", "Zadani glas laprdus", "Croatian", "josip"] {
            assert_eq!(served.command("SET", &[&format!("synthesis_voice={name}")]).0, taken, "{name}");
            assert!(served.speak("<speak>Dobar dan.</speak>") == wanted, "{name}");
        }
        assert_eq!(served.command("SET", &["voice=NULL", "voice=nobody"]).0, taken);
        assert!(served.speak("<speak>Dobar dan.</speak>") == wanted);
    }

    /// A message without a sound is no stopped one (ISSUES.md I-266).
    #[test]
    fn a_message_without_a_sound_is_spoken_to_its_end() {
        let mut served = Served::new();
        for text in ["…", "* * *", "漢字", "<speak>—</speak>", "<speak></speak>", "<speak><mark name=\"0\"/></speak>"]
        {
            let (replies, audio) = served.speak(text);
            assert_eq!(replies, SPOKEN, "{text}");
            assert!(audio.iter().all(|&byte| byte == 0), "{text}");
        }
        assert_eq!(served.command("CHAR", &["漢"]).0, SPOKEN);
    }

    /// The engine panics in the middle of a text: at a voice whose
    /// recordings are read by a function that panics. (The panic's message
    /// in this test's output is that one.)
    #[test]
    fn a_panic_of_the_engine_costs_the_message_it_came_in() {
        let mut served = Served::new();
        let settings = ["language=sl", "rate=40", "pitch=-20", "volume=50", "pitch_range=30"];
        assert_eq!(served.command("SET", &settings).0, ["203 OK RECEIVING SETTINGS", "203 OK SETTINGS RECEIVED"]);
        let (replies, wanted) = served.speak("<speak>Imam 2 psa.</speak>");
        assert_eq!(replies, SPOKEN);
        assert!(wanted.len() > 10_000);

        served.module.engine.set_voice_loader(|_| panic!("the recordings cannot be read, says the test"));
        // The first sentence, in another language, is spoken; the panic comes
        // at the voice of the second
        let fault = "<speak><lang xml:lang=\"hr\">Imam 2 psa.</lang> <voice name=\"Baba\">Kako ste?</voice></speak>";
        let (replies, begun) = served.speak(fault);
        assert_eq!(replies, ["202 OK RECEIVING MESSAGE", "200 OK SPEAKING", "701 BEGIN", "703 STOP"]);
        assert!(!begun.is_empty() && begun != wanted);

        // The next message is spoken, in the language and with the rate,
        // pitch and volume the server had set: the engine did not stay where
        // the panic left it, in the other language
        assert!(served.speak("<speak>Imam 2 psa.</speak>") == (SPOKEN.map(String::from).to_vec(), wanted.clone()));
        // and a stop is the new engine's
        served.module.stop.request();
        assert!(served.module.engine.cancel_handle().is_cancelled());
        // Characters and keys too
        let (replies, key) = served.command("KEY", &["a"]);
        assert_eq!(replies, SPOKEN);
        assert!(!key.is_empty());
    }

    /// The English the user chose is read where the engine is set up, so the
    /// module still has it with an engine made anew.
    #[test]
    fn the_users_english_outlives_a_panic() {
        let mut served = Served::new();
        assert_eq!(served.module.english, None);
        let folder = served.module.config_dir.clone().expect("the folder of the test");
        std::fs::write(folder.join("settings.json"), r#"{"voice": {"english": "en-AU"}}"#).expect("settings");
        assert_eq!(served.module.guarded(|_| panic!("the engine panics, says the test")), None::<()>);
        assert_eq!(served.module.english, Some(Language::EnglishAu));
        assert_eq!(
            served.command("SET", &["language=en"]).0.last().map(String::as_str),
            Some("203 OK SETTINGS RECEIVED")
        );
        assert_eq!(served.module.engine.language(), Language::EnglishAu);
        // and after the next panic the module speaks that English again
        assert_eq!(served.module.guarded(|_| panic!("the engine panics, says the test")), None::<()>);
        assert_eq!(served.module.engine.language(), Language::EnglishAu);
    }

    #[test]
    fn a_setting_the_engine_panics_at_is_refused_and_the_rest_are_taken() {
        let mut served = Served::new();
        let wanted = {
            let mut other = Served::new();
            other.command("SET", &["language=sr", "rate=60"]);
            other.speak("<speak>Imam 2 mleka.</speak>").1
        };
        for line in ["language=sr", "voice=MALE1", "rate=60", "."] {
            served.lines.send(format!("{line}\n")).expect("the module's end");
        }
        let faulty = |module: &mut Module, variable: &str, value: &str| match variable {
            "voice" => panic!("a setting panics, says the test"),
            _ => module.set(variable, value),
        };
        assert_eq!(served.module.settings("203 OK RECEIVING SETTINGS", faulty), Some(false));
        let written = String::from_utf8(std::mem::take(&mut *served.written.borrow_mut())).expect("replies");
        assert_eq!(written, format!("203 OK RECEIVING SETTINGS\n{BAD_PARAMETER}\n"));
        // The settings before and after it hold
        assert!(served.speak("<speak>Imam 2 mleka.</speak>") == (SPOKEN.map(String::from).to_vec(), wanted));
    }

    #[test]
    fn markup_and_audio() {
        assert_eq!(strip_ssml_tags("<speak>Dobar <mark name=\"1\"/>dan > noć</speak>"), "Dobar dan > noć");
        let message = audio_message(&[0x0a7d, 1], 22050);
        let (header, rest) = message.split_at(message.iter().position(|&byte| byte == 0).unwrap() + 1);
        assert!(header.starts_with(b"705-bits=16\n705-num_channels=1\n705-sample_rate=22050\n705-num_samples=2\n"));
        assert_eq!(
            rest,
            [0x7d, 0x5d, 0x7d, 0x2a, 1, 0, b'\n', b'7', b'0', b'5', b' ', b'A', b'U', b'D', b'I', b'O', b'\n']
        );
    }
}

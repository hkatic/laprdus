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

use laprdus::config::UserConfig;
use laprdus::engine::{CancelHandle, Engine, Error};
use laprdus::language::Language;
use laprdus::voice::{self, DEFAULT_VOICE_ID, VOICES, Voice};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, channel};

/// Where the packages install the voices and dictionaries.
const DATA_DIRECTORIES: [&str; 2] = ["/usr/share/laprdus", "/usr/local/share/laprdus"];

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

/// The text of a message to speak. Speech Dispatcher wraps a text message in
/// `<speak>` and writes its `<`, `>` and `&` as `&lt;`, `&gt;` and `&amp;`
/// (`insert_index_marks()` in its `src/server/index_marking.c`; a client's
/// SSML comes as written): the markup goes and the entities are read.
/// Characters and keys come as they are, so a typed `<` or `&` is spoken.
fn message_text(text: &str, message_type: MessageType) -> String {
    let markup = text.len() > 1 && text.starts_with('<') && text.ends_with('>');
    if message_type == MessageType::Text || markup { decode_entities(&strip_ssml_tags(text)) } else { text.to_owned() }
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

/// Text with its character references read, in one pass: the five named
/// ones of XML (Speech Dispatcher's own `module_strip_ssml()` reads them)
/// and the numeric ones (`&#269;`, `&#x161;`). Anything else is left as it
/// is written, and `&amp;lt;` is `&lt;`.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match entity(rest) {
            Some((character, length)) => {
                out.push(character);
                rest = &rest[length..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The character of the reference `text` begins with, and its length.
fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.char_indices().take(12).find(|&(_, c)| c == ';')?.0;
    let character = match &text[1..end] {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        name => {
            let number = name.strip_prefix('#')?;
            let value = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(value).filter(|&c| c != '\0')?
        }
    };
    Some((character, end + 1))
}

/// A name in lower case with č, ć, đ, š, ž as c, c, dj, s, z: the way voice
/// ids are written.
fn ascii_fold(name: &str) -> String {
    name.chars()
        .flat_map(|c| match c {
            'Č' | 'č' | 'Ć' | 'ć' => vec!['c'],
            'Đ' | 'đ' => vec!['d', 'j'],
            'Š' | 'š' => vec!['s'],
            'Ž' | 'ž' => vec!['z'],
            _ => vec![c.to_ascii_lowercase()],
        })
        .collect()
}

/// The voice a client names: by id, an id of an earlier version, its name in
/// any language it speaks, or either without diacritics and in any case
/// ("Djed", "Solist", "Đedo", "ZVONKO", "Krešimir", "bostjan"). No two
/// voices share a name.
fn find_voice(name: &str) -> Option<&'static Voice> {
    let wanted = ascii_fold(name);
    voice::find(name).or_else(|| voice::find(&wanted)).or_else(|| {
        VOICES.iter().copied().find(|voice| {
            voice.id.eq_ignore_ascii_case(name)
                || voice
                    .languages()
                    .filter_map(|language| voice.name_in(language))
                    .any(|known| known.to_lowercase() == name.to_lowercase() || ascii_fold(known) == wanted)
        })
    })
}

/// The lines of `LIST VOICES`: every voice in each language it speaks, under
/// its name in that language, the id as the variant; only a language and a
/// variant asked for. English is three languages, "en-US", "en-GB" and
/// "en-AU": "en" lists the voices of the three, a tag with a region those of
/// its accent.
fn voice_list(language: Option<&str>, variant: Option<&str>) -> String {
    let mut list = String::new();
    for voice in VOICES {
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
        "female1" | "female3" => Some("baba"),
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

struct Module {
    engine: Engine,
    /// The lines the server sends, read by a thread of their own so that a
    /// `STOP` can be seen while audio is going out.
    lines: Receiver<String>,
    /// Lines that came while a message was being spoken and are not its
    /// stop: carried out when it is done.
    deferred: RefCell<VecDeque<String>>,
    data_dir: PathBuf,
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
    fn send(&self, reply: &str) {
        self.send_bytes(format!("{reply}\n").as_bytes());
    }

    fn send_bytes(&self, bytes: &[u8]) {
        write_out(bytes);
    }

    fn log(&self, message: impl FnOnce() -> String) {
        if self.debug {
            eprintln!("[laprdus] {}", message());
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

    fn set_voice(&mut self, name: &str) -> bool {
        let Some(voice) = find_voice(name) else {
            eprintln!("[laprdus ERROR] Voice not found: {name}");
            return false;
        };
        match self.engine.set_voice(voice.id, &self.data_dir) {
            Ok(()) => {
                self.log(|| format!("Set voice: {} (language {})", voice.id, self.engine.language().code()));
                true
            }
            Err(error) => {
                eprintln!("[laprdus ERROR] Failed to set voice: {} ({error})", voice.id);
                false
            }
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
            "voice" => return self.set_voice(symbolic_voice(value).unwrap_or(value)),
            // Orca sends the voice's name as it was listed; NULL keeps the voice.
            "synthesis_voice" if !unset => return self.set_voice(value),
            // The language is switched and the voice kept (Zvonko speaks for
            // it in a language it does not speak); a language Laprdus does
            // not speak changes nothing.
            // English without a region ("en") is the English the user
            // chose (`voice.english` of settings.json), else that of the
            // system's region, else American.
            "language" if !unset => {
                if let Some(language) = Language::resolve(value, self.english, Language::system_region().as_deref()) {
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
    /// nothing when every line was taken.
    fn settings(&mut self, receiving: &str, mut set: impl FnMut(&mut Self, &str, &str) -> bool) -> Option<bool> {
        self.send(receiving);
        let mut error = None;
        for line in self.read_block()? {
            match line.trim_end_matches('\n').split_once('=').filter(|(_, value)| !value.is_empty()) {
                Some((variable, value)) if set(self, variable, value) => {}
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
        self.apply_parameters();
        let stopped = !self.speak_text(&message_text(text, message_type), message_type);
        self.speaking = false;
        self.send(if stopped { "703 STOP" } else { "702 END" });
    }

    /// Synthesizes the text and sends its audio, each clause as soon as it is
    /// rendered; false when nothing was spoken to the end. A `STOP` ends the
    /// synthesis where it is: the thread that reads the server's lines asks
    /// the engine to stop (see `lines_of_stdin`), and the lines are looked at
    /// before every piece of audio. (The whole text used to be synthesized
    /// before the first look, so the `703` that lets the server go on to the
    /// next message waited for that.)
    fn speak_text(&mut self, text: &str, message_type: MessageType) -> bool {
        if text.is_empty() {
            return false;
        }
        // Characters and keys are spelled, and everything in spelling mode.
        let spelled = self.spelling_mode || matches!(message_type, MessageType::Char | MessageType::Key);
        let sample_rate = self.engine.sample_rate();
        let cancel = self.engine.cancel_handle();
        let lines = &self.lines;
        // The lines that came meanwhile, and whether one of them is a stop.
        let mut came = Vec::new();
        let mut stop = false;
        let mut began = false;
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
                    write_out(b"701 BEGIN\n");
                }
                write_out(&audio_message(chunk, sample_rate));
            }
            ControlFlow::Continue(())
        };
        let spoken = if spelled {
            self.engine.synthesize_spelled(text, true).map(|(audio, _)| send_audio(&audio).is_continue())
        } else {
            self.engine.synthesize_streaming(text, 0, &mut send_audio).map(|()| true)
        };
        // The stop is carried out now (it sets `stop_requested`); anything
        // else waits until this message has been answered.
        for line in came {
            if is_stop(&line) {
                self.command(&line);
            } else {
                self.deferred.borrow_mut().push_back(line);
            }
        }
        match spoken {
            Ok(to_the_end) => to_the_end && began && !self.stop_requested,
            Err(Error::Cancelled) => false,
            Err(error) => {
                eprintln!("[laprdus ERROR] Synthesis failed: {error}");
                false
            }
        }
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

fn write_out(bytes: &[u8]) {
    let mut out = std::io::stdout().lock();
    // A server that has gone is noticed when its input ends.
    let _ = out.write_all(bytes).and_then(|()| out.flush());
}

/// The lines of standard input, each with its line feed, as they come. A
/// stop is also told to the engine at once through `cancel`: the main thread
/// may be in the middle of a long clause and would see the line only after
/// it. (A line of a message's text that reads `STOP` does no harm: the text
/// is read before its synthesis begins, and every synthesis begins with the
/// request cleared.)
fn lines_of_stdin(cancel: CancelHandle) -> Receiver<String> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        loop {
            let mut line = Vec::new();
            match input.read_until(b'\n', &mut line) {
                Ok(n) if n > 0 => {
                    let line = String::from_utf8_lossy(&line).into_owned();
                    if is_stop(&line) {
                        cancel.cancel();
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
    // The configuration file Speech Dispatcher names holds only the voice
    // table the server itself reads.
    let engine = Engine::new();
    let lines = lines_of_stdin(engine.cancel_handle());
    if lines.recv().ok().as_deref() != Some("INIT\n") {
        eprintln!("ERROR: Server did not start with INIT");
        return ExitCode::from(3);
    }

    let data_dir = DATA_DIRECTORIES
        .map(Path::new)
        .into_iter()
        .find(|dir| dir.join("Josip.bin").is_file())
        .unwrap_or(Path::new(DATA_DIRECTORIES[0]));
    let mut module = Module {
        engine,
        lines,
        deferred: RefCell::default(),
        data_dir: data_dir.to_owned(),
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
    };
    if !module.set_voice(DEFAULT_VOICE_ID) {
        module.send("399-Laprdus could not load its default voice\n399 ERR CANT INIT MODULE");
        return ExitCode::FAILURE;
    }
    load_bundled_dictionaries(&mut module.engine, data_dir);
    // The user's settings from ~/.config/Laprdus: rate, pitch, pauses,
    // dictionaries on top of the bundled ones. The server's rate and pitch
    // are relative to them.
    // Whether or not there is a settings file: where there is none and none
    // can be written, the defaults apply and the user's dictionaries of the
    // folder all the same, as `Engine::load_user_config()` has it (I-69).
    let mut config = UserConfig::new();
    config.load_settings();
    module.engine.apply_user_config(&config);
    module.english = Language::parse(&config.settings.english);
    let params = module.engine.params();
    (module.configured_speed, module.configured_pitch, module.configured_inflection) =
        (params.speed, params.user_pitch, params.inflection_level);
    module.send("299-Laprdus initialized\n299 OK LOADED SUCCESSFULLY");

    match module.process(true) {
        Ok(()) => ExitCode::SUCCESS,
        Err(BrokenPipe) => {
            eprintln!("[laprdus ERROR] Broken pipe, exiting...");
            module.send("399 ERR MODULE CLOSED");
            ExitCode::from(255)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_text_message_is_read_without_its_markup_and_with_its_entities() {
        // What the server makes of "Tom & Jerry <3" in a text message
        let text = MessageType::Text;
        assert_eq!(message_text("<speak>Tom &amp; Jerry &lt;3</speak>", text), "Tom & Jerry <3");
        assert_eq!(message_text("<speak>a &gt; b, &quot;c&quot; &apos;d&apos;</speak>", text), "a > b, \"c\" 'd'");
        assert_eq!(message_text("<speak>&#269;&#x161;&#X17E;</speak>", text), "čšž");
        // Read once: what was written as &lt; stays that
        assert_eq!(message_text("<speak>&amp;lt;</speak>", text), "&lt;");
        // Not references, or no characters: as written
        for written in ["&nbsp;", "&#0;", "&#xD800;", "&#;", "&bogus;", "& alone", "&", "a&b", "&#99999999;"] {
            assert_eq!(message_text(&format!("<speak>{written}</speak>"), text), written);
        }
        // A typed character or a key comes as it is
        assert_eq!(message_text("<", MessageType::Char), "<");
        assert_eq!(message_text("&", MessageType::Char), "&");
        assert_eq!(message_text(">", MessageType::Key), ">");
        assert_eq!(message_text("<speak>a</speak>", MessageType::Char), "a");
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
            assert_eq!(find_voice(name).map(|voice| voice.id), Some(id), "{name}");
        }
        assert!(find_voice("nobody").is_none() && find_voice("").is_none());
        assert_eq!(
            (symbolic_voice("MALE1"), symbolic_voice("child_female"), symbolic_voice("x")),
            (Some("zvonko"), Some("detence"), None)
        );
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

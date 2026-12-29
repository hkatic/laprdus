//! The engine: text in, 16-bit mono audio at 22050 Hz out.
//!
//! 1. The text is prepared: emoji and pronunciation dictionaries, numbers to
//!    words.
//! 2. It is split into clauses at punctuation and line breaks.
//! 3. The front end of the language spoken turns each clause into phones.
//! 4. The voice renders them: a recorded voice by TD-PSOLA, a formant voice
//!    by rule. Rate, pitch, volume and intonation are applied at the source
//!    by both.

use crate::concatenative::synthesizer::ConcatSynthesizer;
use crate::concatenative::voice_data::{VoiceData, VoiceDataError};
use crate::config::UserConfig;
use crate::dictionary::emoji::{EmojiDictionary, replace_emojis};
use crate::dictionary::pronunciation::{DictionaryEntry, PronunciationDictionary};
use crate::dictionary::spelling::SpellingDictionary;
use crate::dictionary::{Kind, Layered, language_file};
use crate::formant::synthesizer::FormantSynthesizer;
use crate::language::Language;
use crate::languages::{self, Announcements};
use crate::markup::passage::{Passage, Step};
use crate::markup::tags::{self, TagState};
use crate::markup::{Emphasis, HostLocks, Markup, Piece, Spelling, Style, TextOptions, passage, ssml};
use crate::params::{NumberMode, PauseSettings, SpellingMode, VoiceParams, spelling_rate_factor};
use crate::prosody::Delivery;
use crate::text::characters::{compose, normalize};
use crate::text::clauses::{Clause, split_clauses};
use crate::text::frontend::{LanguageWords, UserLexicon, is_letter_name, letter_name, spelling_letter};
use crate::text::numbers::{NumberReader, restore_carried_signs, versioned_programs};
use crate::text::{Punctuation, marks};
use crate::voice::{self, Synthesis, Voice};
use crate::{SAMPLE_RATE, samples_in, silence};
use std::borrow::Cow;
use std::fmt;
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Why the engine could not do what was asked.
#[derive(Debug)]
pub enum Error {
    /// No voice is loaded.
    NotInitialized,
    /// No voice has this id.
    VoiceNotFound(String),
    /// The recordings of a voice could not be loaded from this path.
    VoiceData(PathBuf, VoiceDataError),
    /// Nothing could be synthesized.
    Synthesis(String),
    /// The synthesis was stopped: by a [`CancelHandle`], or by the callback
    /// of a streaming synthesis.
    Cancelled,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInitialized => f.write_str("Engine not initialized"),
            Self::VoiceNotFound(id) => write!(f, "Voice not found: {id}"),
            Self::VoiceData(path, error) => write!(f, "Failed to load phoneme data: {} ({error})", path.display()),
            Self::Synthesis(message) => f.write_str(message),
            Self::Cancelled => f.write_str("Synthesis cancelled"),
        }
    }
}

impl std::error::Error for Error {}

/// Stops a synthesis from another thread: a screen reader's "stop speaking"
/// arrives while the engine is busy with the text it should stop. A handle
/// belongs to one engine ([`Engine::cancel_handle`]) and can be cloned and
/// sent anywhere. [`cancel`](Self::cancel) makes the synthesis under way
/// return [`Error::Cancelled`] at its next check: between clauses, breath
/// groups, spelled characters and about every second of rendered sound.
/// Every synthesis call starts with the request cleared, so a stop that comes
/// before a call begins is the host's to remember.
#[derive(Clone, Debug, Default)]
pub struct CancelHandle(Arc<AtomicBool>);

impl CancelHandle {
    /// Asks the synthesis under way to stop.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn clear(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// The synthesizer of the voice in use.
enum Backend {
    None,
    Recorded(Box<ConcatSynthesizer>),
    Formant(Box<FormantSynthesizer>),
}

/// The synthesizer that speaks now: the voice's own, or the stand-in.
enum Renderer<'a> {
    None,
    Recorded(&'a mut ConcatSynthesizer),
    Formant(&'a mut FormantSynthesizer),
}

impl<'a> Renderer<'a> {
    /// The stand-in while `standing_in`, else the voice's own synthesizer.
    fn of(backend: &'a mut Backend, stand_in: &'a mut Option<Box<FormantSynthesizer>>, standing_in: bool) -> Self {
        match (standing_in, stand_in, backend) {
            (true, Some(synthesizer), _) | (false, _, Backend::Formant(synthesizer)) => Self::Formant(synthesizer),
            (false, _, Backend::Recorded(synthesizer)) => Self::Recorded(synthesizer),
            _ => Self::None,
        }
    }
}

/// Receives the audio of a streaming synthesis, clause by clause.
struct Sink<'a> {
    callback: &'a mut dyn FnMut(&[i16]) -> ControlFlow<()>,
    /// Samples per chunk; 0 hands every clause over whole.
    chunk: usize,
}

/// Where the audio goes: to a sink as it is rendered, or into one piece.
#[derive(Default)]
struct Output<'a> {
    sink: Option<Sink<'a>>,
    audio: Vec<i16>,
}

impl Output<'_> {
    fn push(&mut self, mut audio: Vec<i16>) -> Result<(), Error> {
        let Some(sink) = &mut self.sink else {
            self.audio.append(&mut audio);
            return Ok(());
        };
        let chunk = if sink.chunk > 0 { sink.chunk } else { audio.len().max(1) };
        if audio.chunks(chunk).try_for_each(&mut *sink.callback).is_break() { Err(Error::Cancelled) } else { Ok(()) }
    }

    fn push_silence(&mut self, duration_ms: u32) -> Result<(), Error> {
        if duration_ms == 0 { Ok(()) } else { self.push(silence(duration_ms).collect()) }
    }
}

/// How a text is delivered: the styles of its parts, and what stands around
/// it.
#[derive(Clone, Copy)]
struct Manner<'a> {
    /// One for a text without marks, one more for every `STYLE_MARK` in it.
    styles: &'a [Style],
    /// Goes on in the middle of a phrase another voice or language began.
    continued: bool,
    /// Another voice or language goes on with the phrase.
    unfinished: bool,
    /// A part of a text whose beginning has begun the song of a singing
    /// preset: it goes on.
    sings_on: bool,
}

const PLAIN: Manner<'static> =
    Manner { styles: &[Style::DEFAULT], continued: false, unfinished: false, sings_on: false };

/// What the markup of a text changes for as long as the text is spoken.
struct Own {
    voice: Option<&'static Voice>,
    base_pitch: f32,
    language: Language,
    params: VoiceParams,
}

/// Reads the data file of a recorded voice by its name.
type VoiceLoader = Box<dyn FnMut(&str) -> Option<Vec<u8>> + Send>;

/// A text-to-speech engine with one voice loaded.
pub struct Engine {
    backend: Backend,
    /// The voice in use, when it was chosen by id.
    voice: Option<&'static Voice>,
    /// Speaks a language the voice in use does not (a recorded voice in
    /// Slovenian): `voice::stand_in()`, made when first needed and kept, as
    /// the voice's recordings are, so that nothing is loaded again when a
    /// language the voice speaks comes back.
    stand_in: Option<Box<FormantSynthesizer>>,
    /// The voices a text has spoken with besides the voice in use (`<voice>`,
    /// a voice tag), by their ids, kept for the next time.
    others: Vec<(Option<&'static str>, Backend)>,
    /// Reads their recordings where there is no data directory.
    voice_loader: Option<VoiceLoader>,
    /// The language spoken now ...
    language: Language,
    /// ... and the one the host asked for, which outlives a change of voice.
    chosen_language: Option<Language>,
    frontend: languages::Frontend,
    numbers: NumberReader,
    data_directory: PathBuf,
    /// Base pitch of the voice in use (a child, a grandmother) ...
    voice_base_pitch: f32,
    /// ... and the character pitch the host set on top of it.
    character_pitch: f32,
    /// Every setting, the pauses after clauses among them: those follow the
    /// pause setters, not [`set_params`](Self::set_params).
    params: VoiceParams,
    /// The values of SSML the user's settings overrule.
    locks: HostLocks,
    /// What the voice tags of this utterance have set so far.
    tag_state: TagState,
    /// The pause after the words said last (ms), which the user's pause
    /// between words is measured against when more words follow; `None` when
    /// nothing was said, or where the text set the pause itself.
    last_pause: Option<u32>,

    // Every dictionary has a layer for every language and one for each
    // language that has a file of its own (`internal_sl.json`, `user_sl.json`;
    // 2026-12-01): while a language is spoken its layer comes before the one
    // for every language, and the user's layers before the bundled ones.
    /// Bundled pronunciation entries (`internal.json`).
    dictionary: Layered<PronunciationDictionary>,
    /// The user's pronunciation entries from the configuration directory
    /// (`user.json`), applied before the bundled ones and replaced, not
    /// added to, when the configuration is applied again.
    user_dictionary: Layered<PronunciationDictionary>,
    /// Bundled: digits, punctuation, symbols.
    spelling: Layered<SpellingDictionary>,
    /// The user's: wins over everything.
    user_spelling: Layered<SpellingDictionary>,
    /// Bundled: Croatian names for every language, and a language's own
    /// (`emoji_sl.json`).
    emoji: Layered<EmojiDictionary>,
    /// The user's entries.
    user_emoji: Layered<EmojiDictionary>,

    /// The user's accent entries, kept across voice and language changes.
    user_lexicon: Option<Arc<UserLexicon>>,
    user_lexicon_report: String,
    /// The user's dictionary files that were not JSON, with what was wrong
    /// and how much of each was read ([`Engine::user_dictionary_report`]).
    user_dictionary_report: String,

    /// Stops the synthesis under way; the synthesizers hold clones.
    cancel: CancelHandle,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        let language = Language::default();
        Self {
            backend: Backend::None,
            voice: None,
            stand_in: None,
            others: Vec::new(),
            voice_loader: None,
            language,
            chosen_language: None,
            frontend: languages::Frontend::new(language),
            numbers: NumberReader::new(language),
            data_directory: PathBuf::new(),
            voice_base_pitch: 1.0,
            character_pitch: 1.0,
            params: VoiceParams::default(),
            locks: HostLocks::default(),
            tag_state: TagState::default(),
            last_pause: None,
            dictionary: Layered::default(),
            user_dictionary: Layered::default(),
            spelling: Layered::default(),
            user_spelling: Layered::default(),
            emoji: Layered::default(),
            user_emoji: Layered::default(),
            user_lexicon: None,
            user_lexicon_report: String::new(),
            user_dictionary_report: String::new(),
            cancel: CancelHandle::default(),
        }
    }

    /// The handle that stops this engine's synthesis from another thread.
    pub fn cancel_handle(&self) -> CancelHandle {
        self.cancel.clone()
    }

    /// The engine's version.
    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    // -------------------------------------------------------------------------
    // Voice and language
    // -------------------------------------------------------------------------

    /// Switches to a voice by its id (ids of earlier versions are accepted).
    /// A recorded voice loads its data file from `data_directory`; a formant
    /// voice needs none. The voice speaks the language the host chose with
    /// [`set_language`](Self::set_language), else its own, and gets its base
    /// pitch, so a derived voice sounds like itself without a pitch call
    /// after every change of voice. In a chosen language the voice does not
    /// speak, the stand-in speaks for it (see
    /// [`speaking_voice`](Self::speaking_voice)).
    pub fn set_voice(&mut self, id: &str, data_directory: &Path) -> Result<(), Error> {
        let same_directory = self.data_directory == data_directory;
        self.set_voice_with(id, same_directory, |data_file| {
            let path = data_directory.join(data_file);
            let data = if path.is_file() { VoiceData::from_file(&path, &[]) } else { VoiceData::from_directory(&path) };
            data.map_err(|error| Error::VoiceData(path, error))
        })?;
        self.data_directory = data_directory.to_owned();
        Ok(())
    }

    /// Switches to a voice whose data file, if it has one, `load` reads by
    /// its name: from the assets of an application, say.
    pub fn set_voice_from(&mut self, id: &str, load: impl FnOnce(&str) -> Option<Vec<u8>>) -> Result<(), Error> {
        self.set_voice_with(id, false, |data_file| {
            let error = |error| Error::VoiceData(data_file.into(), error);
            let packed =
                load(data_file).ok_or_else(|| error(VoiceDataError::Io(std::io::ErrorKind::NotFound.into())))?;
            VoiceData::from_packed(&packed, &[]).map_err(error)
        })
    }

    /// `reuse`: recordings already loaded for the same data file may stay.
    fn set_voice_with(
        &mut self,
        id: &str,
        reuse: bool,
        load: impl FnOnce(&'static str) -> Result<VoiceData, Error>,
    ) -> Result<(), Error> {
        let voice = voice::find(id).ok_or_else(|| Error::VoiceNotFound(id.to_owned()))?;
        match voice.synthesis {
            Synthesis::Formant(speaker) => {
                if self.voice != Some(voice) || !self.is_formant() {
                    let mut synthesizer = FormantSynthesizer::new(speaker);
                    synthesizer.set_cancel_handle(self.cancel.clone());
                    self.backend = Backend::Formant(Box::new(synthesizer));
                }
            }
            Synthesis::Concatenative { data_file, .. } => {
                let loaded = matches!(self.backend, Backend::Recorded(_))
                    && self.voice.is_some_and(|current| current.data_file() == Some(data_file));
                if !(reuse && loaded) {
                    self.use_recordings(load(data_file)?);
                }
            }
        }
        self.others.retain(|(id, _)| *id != Some(voice.id));
        self.voice = Some(voice);
        self.voice_base_pitch = voice.base_pitch;
        self.speak(self.chosen_language.unwrap_or(voice.language));
        self.apply_character_pitch();
        Ok(())
    }

    /// Loads the recordings of a voice from a packed file or a directory of
    /// WAV files, without choosing a voice by id: from then on no voice of the
    /// registry is in use (a child's base pitch and a missing language stayed
    /// with them until 2026-12-29; I-296). The voice in use stays when they
    /// cannot be loaded.
    pub fn load_recordings(&mut self, path: &Path, key: &[u8]) -> Result<(), Error> {
        let data = if path.is_file() { VoiceData::from_file(path, key) } else { VoiceData::from_directory(path) };
        self.use_recordings(data.map_err(|error| Error::VoiceData(path.to_owned(), error))?);
        self.forget_voice();
        Ok(())
    }

    /// Loads the recordings of a voice from a packed file in memory.
    pub fn load_recordings_from_memory(&mut self, data: &[u8], key: &[u8]) -> Result<(), Error> {
        let data = VoiceData::from_packed(data, key).map_err(|error| Error::VoiceData(PathBuf::new(), error))?;
        self.use_recordings(data);
        self.forget_voice();
        Ok(())
    }

    fn forget_voice(&mut self) {
        self.voice = None;
        self.voice_base_pitch = 1.0;
        if self.chosen_language.is_none() {
            self.speak(Language::default());
        }
        self.apply_character_pitch();
    }

    fn use_recordings(&mut self, data: VoiceData) {
        let mut synthesizer = ConcatSynthesizer::deferred(data);
        synthesizer.set_cancel_handle(self.cancel.clone());
        synthesizer.set_voice_params(&self.params);
        self.backend = Backend::Recorded(Box::new(synthesizer));
        // Recordings of the same voice may have come from elsewhere
        self.others.clear();
    }

    /// How the recordings of a voice a text asks for are read, by the name of
    /// their data file. Without it they come from the data directory of
    /// [`set_voice`](Self::set_voice).
    pub fn set_voice_loader(&mut self, load: impl FnMut(&str) -> Option<Vec<u8>> + Send + 'static) {
        self.voice_loader = Some(Box::new(load));
    }

    /// Puts another voice in the place of the voice in use, for a part of a
    /// text, and keeps the one that was there. False, with nothing changed,
    /// where its recordings cannot be read.
    fn swap_voice(&mut self, voice: Option<&'static Voice>) -> bool {
        let id = voice.map(|voice| voice.id);
        let now = self.voice.map(|voice| voice.id);
        if id == now {
            return true;
        }
        let backend = match self.others.iter().position(|(other, _)| *other == id) {
            Some(at) => self.others.swap_remove(at).1,
            None => match voice.and_then(|voice| self.make_backend(voice)) {
                Some(backend) => backend,
                None => return false,
            },
        };
        self.others.push((now, std::mem::replace(&mut self.backend, backend)));
        self.voice = voice;
        self.voice_base_pitch = voice.map_or(1.0, |voice| voice.base_pitch);
        self.apply_character_pitch();
        true
    }

    /// The synthesizer of a voice. Voices made of the same recordings share
    /// them.
    fn make_backend(&mut self, voice: &'static Voice) -> Option<Backend> {
        let data_file = match voice.synthesis {
            Synthesis::Formant(speaker) => {
                let mut synthesizer = FormantSynthesizer::new(speaker);
                synthesizer.set_cancel_handle(self.cancel.clone());
                return Some(Backend::Formant(Box::new(synthesizer)));
            }
            Synthesis::Concatenative { data_file, .. } => data_file,
        };
        let loaded = std::iter::once((self.voice.map(|voice| voice.id), &self.backend))
            .chain(self.others.iter().map(|(id, backend)| (*id, backend)))
            .find_map(|(id, backend)| match backend {
                Backend::Recorded(synthesizer) if voice::find(id?)?.data_file() == Some(data_file) => {
                    Some(synthesizer.data().clone())
                }
                _ => None,
            });
        let data = match (loaded, &mut self.voice_loader) {
            (Some(data), _) => data,
            (None, Some(load)) => Arc::new(VoiceData::from_packed(&load(data_file)?, &[]).ok()?),
            (None, None) => {
                let path = self.data_directory.join(data_file);
                let data =
                    if path.is_dir() { VoiceData::from_directory(&path) } else { VoiceData::from_file(&path, &[]) };
                Arc::new(data.ok()?)
            }
        };
        let mut synthesizer = ConcatSynthesizer::deferred(data);
        synthesizer.set_cancel_handle(self.cancel.clone());
        Some(Backend::Recorded(Box::new(synthesizer)))
    }

    /// The voice in use, when it was chosen by id.
    pub fn voice(&self) -> Option<&'static Voice> {
        self.voice
    }

    /// The voice that speaks now: the voice in use, or, in a language it does
    /// not speak (a recorded voice in Slovenian), the voice that stands in
    /// for it, Zvonko (`voice::stand_in()`). The voice in use comes back with
    /// a language it speaks.
    pub fn speaking_voice(&self) -> Option<&'static Voice> {
        if self.standing_in() { Some(voice::stand_in(self.language)) } else { self.voice }
    }

    /// Whether the voice in use does not speak the language spoken now.
    /// Recordings loaded without a voice id speak every language whose sounds
    /// recordings have: not one with a realization of its own
    /// (`Rules::realization()`), whose phones are the formant voices'.
    fn standing_in(&self) -> bool {
        match self.voice {
            Some(voice) => !voice.speaks(self.language),
            None => {
                matches!(self.backend, Backend::Recorded(_)) && languages::rules(self.language).realization().is_some()
            }
        }
    }

    /// The parameters the synthesizer speaking now gets: the stand-in has the
    /// host's character pitch but not the base pitch of a derived voice (a
    /// child's, a grandmother's).
    fn rendering_params(&self, standing_in: bool) -> VoiceParams {
        let mut params = self.params;
        if standing_in {
            params.pitch = self.character_pitch.clamp(0.25, 4.0);
        }
        params
    }

    pub fn is_initialized(&self) -> bool {
        !matches!(self.backend, Backend::None)
    }

    pub fn is_formant(&self) -> bool {
        matches!(self.backend, Backend::Formant(_))
    }

    /// Chooses the language spoken from now on, by this voice and later ones;
    /// `None` goes back to the native language of the voice in use (and of
    /// later ones). A voice that does not speak the language (a recorded
    /// voice in Slovenian) keeps its place: Zvonko speaks for it until a
    /// language it speaks is chosen again.
    pub fn set_language(&mut self, language: Option<Language>) {
        self.chosen_language = language;
        if let Some(language) = language.or(self.voice.map(|voice| voice.language)) {
            self.speak(language);
        }
    }

    /// The language spoken now.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Speaks a language: the text front end is rebuilt with that language's
    /// rules and lexicon (the user's accent entries are kept) and the number
    /// words follow. The voice itself is unchanged.
    fn speak(&mut self, language: Language) {
        if language != self.language {
            self.language = language;
            self.frontend = languages::Frontend::new(language);
            self.frontend.set_user_lexicon(self.user_lexicon.clone());
            self.numbers = NumberReader::new(language);
        }
    }

    // -------------------------------------------------------------------------
    // Voice parameters
    // -------------------------------------------------------------------------

    pub fn params(&self) -> &VoiceParams {
        &self.params
    }

    /// Sets every parameter at once; values are brought into their ranges.
    /// The pauses after a sentence, a comma and a new line are not taken:
    /// they follow the pause setters ([`set_pause_settings`](Self::set_pause_settings),
    /// [`update_pauses`](Self::update_pauses)), so that a host which sets its
    /// other parameters in one call keeps the pauses it set. Of the pauses
    /// given here the spelling pause alone is taken. Until 2026-12-16 the
    /// others were stored all the same, beside the ones that were spoken:
    /// [`params`](Self::params) then answered pauses that were not spoken,
    /// and the next pause setter spoke them (I-74).
    pub fn set_params(&mut self, params: &VoiceParams) {
        let pause_settings =
            PauseSettings { spelling_pause_ms: params.pause_settings.spelling_pause_ms, ..self.params.pause_settings };
        self.params = VoiceParams { pause_settings, ..*params };
        self.params.clamp();
        if let Backend::Recorded(synthesizer) = &mut self.backend {
            synthesizer.set_voice_params(&self.params);
        }
    }

    /// Changes some parameters.
    pub fn update_params(&mut self, change: impl FnOnce(&mut VoiceParams)) {
        let mut params = self.params;
        change(&mut params);
        self.set_params(&params);
    }

    /// Sets the voice character pitch on top of the voice's own base pitch.
    /// On the recorded voices it shifts the formants too.
    pub fn set_character_pitch(&mut self, pitch: f32) {
        self.character_pitch = if pitch.is_finite() { pitch } else { 1.0 };
        self.apply_character_pitch();
    }

    fn apply_character_pitch(&mut self) {
        let pitch = (self.voice_base_pitch * self.character_pitch).clamp(0.25, 4.0);
        self.update_params(|params| params.pitch = pitch);
    }

    /// The pauses after clauses and between spelled characters.
    pub fn set_pause_settings(&mut self, pauses: &PauseSettings) {
        self.params.pause_settings = *pauses;
        self.params.pause_settings.clamp();
    }

    /// Changes some pauses.
    pub fn update_pauses(&mut self, change: impl FnOnce(&mut PauseSettings)) {
        let mut pauses = self.params.pause_settings;
        change(&mut pauses);
        self.set_pause_settings(&pauses);
    }

    /// The pause between spelled characters alone (ms).
    pub fn set_spelling_pause(&mut self, pause_ms: u32) {
        self.params.pause_settings.spelling_pause_ms = pause_ms.min(PauseSettings::MAX_MS);
    }

    /// Sample rate of the audio.
    pub fn sample_rate(&self) -> u32 {
        match &self.backend {
            Backend::Recorded(synthesizer) if !self.standing_in() => synthesizer.data().sample_rate(),
            _ => SAMPLE_RATE,
        }
    }

    /// Bytes of recordings held.
    pub fn memory_usage(&self) -> usize {
        match &self.backend {
            Backend::Recorded(synthesizer) => synthesizer.data().memory_usage(),
            _ => 0,
        }
    }

    // -------------------------------------------------------------------------
    // Synthesis
    // -------------------------------------------------------------------------

    /// Synthesizes text: a whole `<speak>` document as SSML, any other text as
    /// it is written, with its voice tags where the user has them on.
    pub fn synthesize(&mut self, text: &str) -> Result<Vec<i16>, Error> {
        self.synthesize_with(text, TextOptions::default())
    }

    /// Synthesizes text of which the host knows what it is.
    pub fn synthesize_with(&mut self, text: &str, options: TextOptions) -> Result<Vec<i16>, Error> {
        self.guarded(|engine| {
            let mut out = Output::default();
            engine.speak_request(text, options, &mut out)?;
            Ok(out.audio)
        })
    }

    /// Synthesizes text and hands the audio over clause by clause, in chunks
    /// of `chunk_ms` (0: every clause whole), as soon as each clause is
    /// rendered: the first sound of a long text does not wait for the rest.
    /// A callback that returns `Break` stops the synthesis, which then
    /// returns [`Error::Cancelled`], as it does when the engine's
    /// [`CancelHandle`] is used.
    pub fn synthesize_streaming(
        &mut self,
        text: &str,
        chunk_ms: u32,
        callback: impl FnMut(&[i16]) -> ControlFlow<()>,
    ) -> Result<(), Error> {
        self.synthesize_streaming_with(text, TextOptions::default(), chunk_ms, callback)
    }

    /// [`synthesize_streaming`](Self::synthesize_streaming) of a text of which
    /// the host knows what it is.
    pub fn synthesize_streaming_with(
        &mut self,
        text: &str,
        options: TextOptions,
        chunk_ms: u32,
        mut callback: impl FnMut(&[i16]) -> ControlFlow<()>,
    ) -> Result<(), Error> {
        let text = &*self.frontend.normalize(text);
        let chunk = samples_in(chunk_ms);
        let mut out = Output { sink: Some(Sink { callback: &mut callback, chunk }), audio: Vec::new() };
        self.guarded(|engine| engine.speak_request(text, options, &mut out))
    }

    /// [`synthesize_streaming`](Self::synthesize_streaming) of a text whose
    /// markup the host has read itself (SAPI hands its engines the pieces of a
    /// document): the texts are plain, each in its style, and those that
    /// belong to one sentence are spoken as one. `continues` as in
    /// [`TextOptions`].
    pub fn synthesize_pieces_streaming(
        &mut self,
        pieces: Vec<Piece>,
        continues: bool,
        chunk_ms: u32,
        mut callback: impl FnMut(&[i16]) -> ControlFlow<()>,
    ) -> Result<(), Error> {
        let chunk = samples_in(chunk_ms);
        let mut out = Output { sink: Some(Sink { callback: &mut callback, chunk }), audio: Vec::new() };
        self.guarded(|engine| engine.speak_pieces(pieces, continues, &mut out))
    }

    /// Runs a synthesis: every one begins here, with the request to stop
    /// cleared. A panic goes on to the host, but the engine is itself again
    /// first. The hosts catch it at their own boundary (the C API, the SAPI5
    /// driver, the Android library) and go on with this engine, and until
    /// 2026-12-24 a panic in the middle of a text with markup left it in that
    /// text's voice and language for every text after it, and at its rate
    /// where the text was being spelled: what puts the user's own back was
    /// never reached, and a host that remembers which language it set does
    /// not set it again.
    fn guarded<T>(&mut self, synthesis: impl FnOnce(&mut Self) -> T) -> T {
        self.cancel.clear();
        let own = self.own();
        // Not a guard that is dropped: what it would run may panic too, and a
        // panic while another unwinds ends the process.
        catch_unwind(AssertUnwindSafe(|| synthesis(self))).unwrap_or_else(|panic| {
            self.give_back(&own);
            self.last_pause = None; // how much was said is not known
            resume_unwind(panic)
        })
    }

    fn own(&self) -> Own {
        Own { voice: self.voice, base_pitch: self.voice_base_pitch, language: self.language, params: self.params }
    }

    /// The voice, the language and the settings are the user's again.
    fn give_back(&mut self, own: &Own) {
        self.swap_voice(own.voice);
        self.voice_base_pitch = own.base_pitch;
        self.speak(own.language);
        self.params.pause_settings = own.params.pause_settings;
        self.set_params(&own.params);
    }

    /// The values of SSML that the user's settings overrule.
    /// [`apply_user_config`](Self::apply_user_config) takes those of the rate,
    /// the pitch and the volume from the force switches.
    pub fn set_host_locks(&mut self, locks: HostLocks) {
        self.locks = locks;
    }

    pub fn host_locks(&self) -> HostLocks {
        self.locks
    }

    /// The host plays a silence of its own now, between the last text and one
    /// that goes on the same utterance, so the user's pause between words is
    /// not to be added to it. `None`: it is as long as it has to be, as a
    /// `<break>` of SSML is. Otherwise its length (ms): a longer pause between
    /// words is still kept, and the next text brings what is missing.
    pub fn note_host_pause(&mut self, length_ms: Option<u32>) {
        self.last_pause = self.last_pause.zip(length_ms).map(|(before, pause)| before.saturating_add(pause));
    }

    /// A host's text: read as it is written, or as pieces where it has markup.
    fn speak_request(&mut self, text: &str, options: TextOptions, out: &mut Output<'_>) -> Result<(), Error> {
        let is_ssml = match options.markup {
            Markup::Auto => ssml::is_document(text),
            Markup::Plain => false,
            Markup::Ssml => true,
        };
        if !is_ssml {
            let whole = Piece::Text { text: text.to_owned(), style: Style::DEFAULT };
            return self.speak_pieces(vec![whole], options.continues, out);
        }
        let mut state = self.tags_so_far(options.continues);
        let pieces = ssml::parse(
            text,
            &mut ssml::Context {
                language: self.language,
                voice: self.voice,
                locks: self.locks,
                keep_lines: options.markup == Markup::Ssml,
                tags: self.params.voice_tags.then_some(&mut state),
            },
        );
        self.tag_state = state;
        self.speak_styled(pieces, out)
    }

    /// Pieces whose texts are plain, each in its style; voice tags in them
    /// are followed when the user has them on.
    fn speak_pieces(&mut self, pieces: Vec<Piece>, continues: bool, out: &mut Output<'_>) -> Result<(), Error> {
        let mut state = self.tags_so_far(continues);
        let is_plain = |piece: &Piece| {
            matches!(piece, Piece::Text { text, style } if *style == Style::DEFAULT
                && !(self.params.voice_tags && tags::has_tag(text)))
        };
        if state.is_default() && pieces.iter().all(is_plain) {
            let texts =
                pieces.iter().map(|piece| if let Piece::Text { text, .. } = piece { text.as_str() } else { "" });
            return self.speak_text(&texts.collect::<String>(), &PLAIN, out);
        }
        let mut read = Vec::with_capacity(pieces.len());
        for piece in pieces {
            match piece {
                Piece::Text { text, style } if self.params.voice_tags => {
                    tags::expand(&text, &mut state, &style, &mut read);
                }
                other => read.push(other),
            }
        }
        self.tag_state = state;
        self.speak_styled(read, out)
    }

    /// What the voice tags before this text have set. A text that begins an
    /// utterance has nothing before it, no words either.
    fn tags_so_far(&mut self, continues: bool) -> TagState {
        if !continues {
            self.last_pause = None;
        }
        if !continues || !self.params.voice_tags {
            self.tag_state = TagState::default();
        }
        self.tag_state
    }

    fn speak_styled(&mut self, mut pieces: Vec<Piece>, out: &mut Output<'_>) -> Result<(), Error> {
        let mut in_word = false; // the text before ends in the middle of a word
        for piece in &mut pieces {
            let Piece::Text { text, style } = piece else {
                in_word = false;
                continue;
            };
            // What is in use already is no change
            style.voice = style.voice.filter(|voice| self.voice.is_none_or(|now| now.id != voice.id));
            style.language = style.language.filter(|&language| language != self.language);
            let ends_in_word = text.chars().next_back().map_or(in_word, char::is_alphanumeric);
            let english = style.language.unwrap_or(self.language).is_english();
            if english && style.emphasis > Emphasis::Normal && style.spelling == Spelling::None {
                // English puts its main accent on the word that is
                // emphasized; the sentence stays as it is otherwise
                style.emphasis = Emphasis::Normal;
                *text = marks::mark_focus_after(text, in_word);
            }
            in_word = ends_in_word;
        }
        self.speak_steps(&passage::steps(pieces), out)
    }

    /// Speaks a text in its parts. However it ends, the voice, the language
    /// and the settings are the user's again afterwards ([`guarded`](Self::guarded)
    /// sees to it after a panic).
    fn speak_steps(&mut self, steps: &[Step], out: &mut Output<'_>) -> Result<(), Error> {
        self.make_ready()?;
        self.rewind_songs();
        let own = self.own();
        let spoken = self.speak_each(steps, own.voice, own.language, out);
        self.give_back(&own);
        spoken
    }

    fn speak_each(
        &mut self,
        steps: &[Step],
        own_voice: Option<&'static Voice>,
        own_language: Language,
        out: &mut Output<'_>,
    ) -> Result<(), Error> {
        // The pause after a spelled character, owed to what follows it: text
        // gets it, a pause of the markup replaces it, as Apple's extension
        // and the NVDA add-on time it.
        let mut owed = 0;
        for step in steps {
            if self.cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            let passage = match step {
                Step::Pause(ms) => {
                    owed = 0;
                    self.note_host_pause(None);
                    out.push_silence(*ms)?;
                    continue;
                }
                Step::Boundary => {
                    let pause = self.params.pause_settings.comma_pause_ms;
                    self.last_pause = self.last_pause.map(|before| before.saturating_sub(std::mem::take(&mut owed)));
                    self.note_host_pause(Some(pause));
                    out.push_silence(pause)?;
                    continue;
                }
                Step::Passage(passage) => passage,
            };
            out.push_silence(std::mem::take(&mut owed))?;
            let style = passage.styles[0];
            if !self.swap_voice(style.voice.or(own_voice)) {
                self.swap_voice(own_voice); // its recordings are not there
            }
            self.speak(style.language.unwrap_or(own_language));
            owed = self.speak_passage(passage, out)?;
        }
        out.push_silence(owed)
    }

    /// Speaks a passage with the voice and language in use; returns the pause
    /// it leaves to what follows (ms).
    fn speak_passage(&mut self, passage: &Passage, out: &mut Output<'_>) -> Result<u32, Error> {
        let style = passage.styles[0];
        if style.spelling != Spelling::None {
            let own = self.params;
            self.set_params(&style.apply(&own));
            let every = style.spelling == Spelling::Characters;
            let text = passage.text.as_str();
            let text = if passage.continued { text } else { text.trim_start() };
            let text = if passage.unfinished { text } else { text.trim_end() };
            let text: String = text.chars().filter(|c| every || c.is_alphanumeric()).collect();
            // What is spelled stands among the words as one of them
            let before = self.last_pause;
            let spelled = self.spell(&text, false);
            self.set_params(&own);
            self.last_pause = before;
            return match spelled {
                Ok((audio, pause)) if !audio.is_empty() => {
                    if !passage.continued {
                        self.push_word_gap(out)?;
                    }
                    self.last_pause = Some(pause);
                    out.push(audio).map(|()| pause)
                }
                Ok(_) | Err(Error::Synthesis(_)) => Ok(0), // nothing in it has a sound
                Err(error) => Err(error),
            };
        }
        let manner = Manner {
            styles: &passage.styles,
            continued: passage.continued,
            unfinished: passage.unfinished,
            sings_on: true,
        };
        self.speak_text(&passage.text, &manner, out)?;
        Ok(0)
    }

    /// Two words never stand closer than the user's pause between words, also
    /// where a shorter pause of a comma is between them or the host sent the
    /// text in parts. A song has none.
    fn push_word_gap(&mut self, out: &mut Output<'_>) -> Result<(), Error> {
        let standing_in = self.standing_in();
        let singing = matches!(
            Renderer::of(&mut self.backend, &mut self.stand_in, standing_in),
            Renderer::Formant(synthesizer) if synthesizer.is_singing()
        );
        let word_pause = if singing { 0 } else { self.params.pause_settings.word_pause_ms };
        out.push_silence(self.last_pause.map_or(0, |pause| word_pause.saturating_sub(pause)))
    }

    /// Every singing preset starts its song over.
    fn rewind_songs(&mut self) {
        let others = self.others.iter_mut().map(|(_, backend)| backend);
        for backend in std::iter::once(&mut self.backend).chain(others) {
            if let Backend::Formant(synthesizer) = backend {
                synthesizer.rewind_song();
            }
        }
    }

    /// A singing preset starts its song over with every utterance.
    fn begin_utterance(&mut self) -> Result<(), Error> {
        self.make_ready()?;
        if let Backend::Formant(synthesizer) = &mut self.backend {
            synthesizer.rewind_song();
        }
        Ok(())
    }

    /// In a language the voice does not speak, the stand-in is made ready (it
    /// sings no song).
    fn make_ready(&mut self) -> Result<(), Error> {
        if self.standing_in() {
            if self.stand_in.is_none() {
                let speaker = voice::stand_in(self.language).speaker().ok_or(Error::NotInitialized)?;
                let mut synthesizer = FormantSynthesizer::new(speaker);
                synthesizer.set_cancel_handle(self.cancel.clone());
                self.stand_in = Some(Box::new(synthesizer));
            }
            return Ok(());
        }
        if matches!(self.backend, Backend::None) { Err(Error::NotInitialized) } else { Ok(()) }
    }

    /// A host's text: an announcement of a character
    /// ([`synthesize_announcement`](Self::synthesize_announcement)), or text.
    fn speak_text(&mut self, text: &str, manner: &Manner<'_>, out: &mut Output<'_>) -> Result<(), Error> {
        if let [style] = manner.styles
            && let Some(announcement) = Announcement::of(&self.frontend.normalize(&normalize(text)), &self.frontend)
        {
            // Short: synthesized whole, then handed over in chunks.
            self.begin_utterance()?;
            let own = self.params;
            if *style != Style::DEFAULT {
                self.set_params(&style.apply(&own));
            }
            let audio = self.synthesize_announcement(&announcement);
            if *style != Style::DEFAULT {
                self.set_params(&own);
            }
            return out.push(audio?);
        }
        self.speak_plain(text, manner, out)
    }

    /// Text as it stands, never taken for an announcement. Whatever the
    /// engine speaks for itself goes this way: the words of an announcement
    /// and what a spelled character is called. A user's spelling entry that
    /// reads like an announcement of its own character (A: "veliko A") was
    /// taken for one until 2026-12-15, spelled the character, found the entry
    /// again, and so on until the stack ran out, which no host survives
    /// (I-67): a stack overflow is not a panic that can be caught. For the
    /// same reason nothing here looks for markup.
    fn speak_plain(&mut self, text: &str, manner: &Manner<'_>, out: &mut Output<'_>) -> Result<(), Error> {
        if manner.sings_on {
            self.make_ready()?
        } else {
            self.begin_utterance()?
        }
        // Letters in one piece, and nothing invisible inside the words, before
        // anything reads them: the dictionaries, the numbers, the front end
        let text = &*normalize(text);
        if text.is_empty() {
            return Ok(()); // valid, just no audio
        }
        let digits = manner.styles.first().is_some_and(|style| style.digits);
        // The language's own reading of the text is made here, not in
        // `speak_text()` alone: what a spelled character is called comes this
        // way without passing it
        let clauses = if manner.styles.len() > 1 {
            // The words are read as if there were no change of style
            let (bare, places) = passage::without_marks(text);
            let read = |part: &str| self.preprocess(&self.frontend.normalize(part), digits);
            let marked = passage::with_marks(&read(&bare), &bare, &places, &read);
            self.segment(&marked.unwrap_or_else(|| read(text)))
        } else {
            self.segment(&self.preprocess(&self.frontend.normalize(text), digits))
        };
        self.synthesize_clauses(&clauses, manner, out)
    }

    /// The audio of words of the engine's own.
    fn words(&mut self, text: &str) -> Result<Vec<i16>, Error> {
        // (the name of a character is one thing: no pause between its words)
        let word_pause_ms = std::mem::take(&mut self.params.pause_settings.word_pause_ms);
        let mut out = Output::default();
        // (whoever spells or announces has begun the song already)
        let spoken = self.speak_plain(text, &Manner { sings_on: true, ..PLAIN }, &mut out);
        self.params.pause_settings.word_pause_ms = word_pause_ms;
        self.last_pause = None;
        spoken.map(|()| out.audio)
    }

    /// A character as a screen reader announces it (a capital letter, a
    /// deleted character): the words around it as text and the character
    /// spelled, so the spelling mode, spelling speed and the user's spelling
    /// entries apply.
    fn synthesize_announcement(&mut self, announcement: &Announcement) -> Result<Vec<i16>, Error> {
        let mut audio = Vec::new();
        if !announcement.before.is_empty() {
            audio = self.words(&announcement.before)?;
        }
        audio.extend(self.spell(&announcement.character, true)?.0);
        if !announcement.after.is_empty() {
            audio.extend(self.words(&announcement.after)?);
        }
        Ok(audio)
    }

    /// Emoji and pronunciation dictionaries, then numbers to words.
    fn preprocess(&self, text: &str, digits: bool) -> String {
        // The signs of a number that a host carried as others (the NVDA
        // add-on, past NVDA's symbol tables) are themselves again before
        // anything reads the text.
        let mut text = restore_carried_signs(text).into_owned();
        let shared = self.frontend.uses_shared_dictionaries();
        // The user's emoji entries, of the language spoken and for every
        // language, then the bundled ones in the same order.
        if self.params.emoji_enabled {
            let layers: Vec<&EmojiDictionary> = self
                .user_emoji
                .layers(self.language)
                .chain(self.emoji.layers_shared(self.language, shared))
                .filter(|layer| !layer.is_empty())
                .collect();
            text = replace_emojis(&text, &layers);
        }
        // The rules apply one after another, and the first that matches a
        // stretch of text changes it, so the user's entries go first, and in
        // each the language's own before those for every language: the
        // user's entry wins over a bundled one for the same text (the
        // maintainer's decision of 2026-12-01; the bundled ones went first
        // until then, and such a user entry never applied). An entry marked
        // for some languages (`DictionaryEntry::languages`) applies, in any
        // layer, only while one of them is spoken.
        let rewrite = |text: &str| {
            let bundled = self.dictionary.layers_shared(self.language, shared);
            let layers = self.user_dictionary.layers(self.language).chain(bundled);
            layers
                .filter(|layer| !layer.is_empty())
                .fold(text.to_owned(), |text, layer| layer.apply_in(&text, self.language))
        };
        // The names of programs whose version stands behind them, as the
        // entries leave them: the number reader has to know them again
        let programs = versioned_programs(&text, rewrite);
        text = rewrite(&text);
        // What the language reads in its own way: Polish and Spanish
        // abbreviations, Polish Roman numerals
        if let Cow::Owned(rewritten) = self.frontend.rewrite_text(&text) {
            text = rewritten;
        }
        match self.params.number_mode {
            NumberMode::WholeNumbers if !digits => self.numbers.convert_numbers_with(&text, &programs),
            _ => self.numbers.convert_digits_with(&text, &programs),
        }
    }

    /// The clauses of prepared text. Some readings are told by what the
    /// front end, which sees one clause at a time, does not see; a language
    /// may mark its clauses for that.
    fn segment(&self, text: &str) -> Vec<Clause> {
        let mut clauses = split_clauses(&text.chars().collect::<Vec<_>>());
        self.frontend.mark_clauses(&mut clauses);
        clauses
    }

    fn synthesize_clauses(
        &mut self,
        clauses: &[Clause],
        manner: &Manner<'_>,
        out: &mut Output<'_>,
    ) -> Result<(), Error> {
        let standing_in = self.standing_in();
        let params = self.rendering_params(standing_in);
        let styles: Vec<VoiceParams> = manner.styles.iter().map(|style| style.apply(&params)).collect();
        let last = clauses.iter().rposition(|clause| !clause.text.is_empty());
        let mut delivery = Delivery {
            styles: &styles,
            first_style: 0,
            // A clause after a comma, semicolon or colon goes on the sentence
            // and starts lower than one that opens a sentence.
            sentence_initial: !manner.continued,
            continued: manner.continued,
            unfinished: false,
            comma_pause_ms: self.params.pause_settings.after(Punctuation::Comma),
            word_pause_ms: self.params.pause_settings.word_pause_ms,
        };
        for (i, clause) in clauses.iter().enumerate().filter(|(_, clause)| !clause.text.is_empty()) {
            if self.cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            delivery.unfinished = manner.unfinished && Some(i) == last && clause.punct == Punctuation::None;
            let mut audio = match Renderer::of(&mut self.backend, &mut self.stand_in, standing_in) {
                Renderer::Formant(synthesizer) => {
                    synthesizer.synthesize_clause(&self.frontend, &clause.text, clause.punct, &delivery)
                }
                Renderer::Recorded(synthesizer) => {
                    synthesizer.synthesize_clause(&self.frontend, &clause.text, clause.punct, &delivery)
                }
                Renderer::None => Vec::new(),
            };
            delivery.first_style += marks::style_changes(&clause.text);
            delivery.sentence_initial =
                !matches!(clause.punct, Punctuation::Comma | Punctuation::Semicolon | Punctuation::Colon);
            // A clause cut short by a stop is not handed over.
            if self.cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            if audio.is_empty() {
                continue;
            }
            delivery.continued = false;
            self.push_word_gap(out)?;
            let pause = self.params.pause_settings.after(clause.punct);
            self.last_pause = Some(pause);
            audio.extend(silence(pause));
            out.push(audio)?;
        }
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Spelling
    // -------------------------------------------------------------------------

    /// Reads text character by character, at the normal speech rate, with a
    /// pause after every character. The spelling speed stretches each
    /// character's time slot by adding silence after it, on top of the
    /// spelling pause. The last character gets the same pause, so a word
    /// spelled in one call has the spacing of individual character calls,
    /// unless `final_pause` is false: then that last pause is left out and
    /// its length (ms) returned, for a host that times the gap itself.
    pub fn synthesize_spelled(&mut self, text: &str, final_pause: bool) -> Result<(Vec<i16>, u32), Error> {
        self.guarded(|engine| {
            engine.begin_utterance()?;
            let spelled = engine.spell(text, final_pause);
            engine.last_pause = None; // the spelling has pauses of its own
            spelled
        })
    }

    fn spell(&mut self, text: &str, final_pause: bool) -> Result<(Vec<i16>, u32), Error> {
        self.make_ready()?; // (the song of a text around the letters goes on)
        let text = &*compose(text); // one letter, not a letter and its caron
        let pause_samples = samples_in(self.params.pause_settings.spelling_pause_ms);
        let extra_pause_factor = 1.0 / f64::from(spelling_rate_factor(self.params.spelling_speed)) - 1.0;

        let mut audio = Vec::new();
        let mut final_pause_ms = 0;
        let mut rest = &*self.frontend.normalize(text);
        while !rest.is_empty() {
            let character;
            (character, rest) = rest.split_at(self.character_length(rest));
            // A character that cannot be synthesized is skipped.
            let samples = match self.spell_character(character) {
                Ok(samples) if !self.cancel.is_cancelled() => samples,
                Ok(_) | Err(Error::Cancelled) => return Err(Error::Cancelled),
                Err(_) => continue,
            };
            let pause = pause_samples + (samples.len() as f64 * extra_pause_factor).round() as usize;
            audio.extend(samples);
            let last = rest.is_empty();
            if !last || final_pause {
                audio.resize(audio.len() + pause, 0);
            }
            if last {
                final_pause_ms = ((pause * 1000 + SAMPLE_RATE as usize / 2) / SAMPLE_RATE as usize) as u32;
            }
        }
        if text.is_empty() || !audio.is_empty() {
            Ok((audio, final_pause_ms))
        } else {
            Err(Error::Synthesis(String::new()))
        }
    }

    /// The length of the first character of `text` in bytes. An emoji of several code points
    /// that has a name is one: the flag 🇭🇷, 🏳️‍🌈, 👍🏽. Taken apart, a flag was silent and the
    /// others were read by their parts (ISSUES.md I-274).
    fn character_length(&self, text: &str) -> usize {
        let single = text.chars().next().map_or(0, char::len_utf8);
        if !self.params.emoji_enabled {
            return single;
        }
        let layers = self.user_emoji.layers(self.language).chain(self.emoji.layers(self.language));
        let longest = layers.map(|layer| layer.longest(text)).max().unwrap_or(single);
        // (an entry of the user's of letters, xD, is spelled)
        if longest > single && !text[..longest].is_ascii() { longest } else { single }
    }

    /// One character: a letter by its sound or its name in the language
    /// spoken, anything else by its spelling entry, or as text when it has
    /// none. The user's spelling entries win, except that in sound mode an
    /// entry that is merely a letter's name gives way to the sound.
    fn spell_character(&mut self, character: &str) -> Result<Vec<i16>, Error> {
        let language = self.language;
        let user = self.user_spelling.layers(language).find_map(|layer| layer.find(character)).map(str::to_owned);
        if !self.frontend.uses_shared_dictionaries() {
            // Spanish: names alone, in both modes, and the language's own for
            // every letter; the folding and the names below are those of the
            // other languages. (Polish has no letter sounds either, but reads
            // its letters below.)
            let text = user
                .or_else(|| self.frontend.spelled_name(character).map(str::to_owned))
                .or_else(|| {
                    let mut bundled = self.spelling.layers_shared(language, false);
                    bundled.find_map(|layer| layer.find(character)).map(str::to_owned)
                })
                .unwrap_or_else(|| character.to_owned());
            // As text: an entry that reads like an announcement is not one
            return self.words(&text);
        }
        let words = self.frontend.words();
        let alphabet = words.alphabet();
        let letter = character.chars().next().map(|c| letter_of(c, words)).unwrap_or_default();
        let user_is_a_letter_name =
            || user.as_deref().is_some_and(|user| is_letter_name(&letter, &user.chars().collect::<Vec<_>>(), language));
        // The letters of other alphabets (q, x and y in Croatian) are named
        // in both modes. So is w where it is foreign, but its name ends in
        // another letter, and that follows the mode. A language whose
        // spelling is not phonemic (Polish) names every letter in both modes.
        let sound_mode = self.params.spelling_mode == SpellingMode::LetterSounds && self.frontend.letter_sounds();
        let sounds = sound_mode && !alphabet.is_foreign(&letter);

        let text = if letter.is_empty() {
            // The bundled spelling dictionary has Croatian names; a
            // language's own names come before it, the user's before both.
            user.or_else(|| self.frontend.spelled_name(character).map(str::to_owned))
                .or_else(|| {
                    self.spelling.layers(self.language).find_map(|layer| layer.find(character)).map(str::to_owned)
                })
                .unwrap_or_else(|| character.to_owned())
        } else if sounds {
            if (user.is_none() || user_is_a_letter_name())
                && let Some(text) = self.frontend.spelled_by_sound(&letter)
            {
                // A letter the language does not have, by sounds: the
                // front end reads the lone letter in it by its sound
                // (Slovenian ć: mehki ć)
                return self.words(text);
            }
            if user.is_none() || user_is_a_letter_name() {
                self.make_ready()?;
                let standing_in = self.standing_in();
                let params = self.rendering_params(standing_in);
                return Ok(match Renderer::of(&mut self.backend, &mut self.stand_in, standing_in) {
                    Renderer::Formant(synthesizer) => {
                        synthesizer.synthesize_letter_sound(&self.frontend, &letter, &params)
                    }
                    Renderer::Recorded(synthesizer) => synthesizer.synthesize_letter_sound(&self.frontend, &letter),
                    Renderer::None => Vec::new(),
                });
            }
            user.unwrap_or_default()
        } else if letter == ['w']
            && !alphabet.w_is_a_letter()
            && (user.is_none() || (sound_mode && user_is_a_letter_name()))
        {
            // The front end's reading: dvojni ve by names, dvojni və by sounds.
            "w".to_owned()
        } else {
            user.unwrap_or_else(|| letter_name(&letter, self.language).into_iter().collect())
        };
        // As text: an entry that reads like an announcement is not one
        self.words(&text)
    }

    // -------------------------------------------------------------------------
    // Dictionaries
    // -------------------------------------------------------------------------

    /// The bundled pronunciation dictionary for every language: word-level
    /// replacements.
    pub fn dictionary(&mut self) -> &mut PronunciationDictionary {
        &mut self.dictionary.global
    }

    /// Replaces the bundled pronunciation dictionaries, those of single languages
    /// too, by a JSON file's content.
    pub fn load_dictionary(&mut self, json: &str) -> bool {
        self.dictionary.clear();
        self.dictionary.global.load(json)
    }

    /// Removes every pronunciation entry, the user's and those of single languages
    /// too, as [`clear_spelling_dictionary`](Self::clear_spelling_dictionary) does.
    pub fn clear_dictionary(&mut self) {
        self.dictionary.clear();
        self.user_dictionary.clear();
    }

    /// Adds an entry to the bundled pronunciation dictionary for every
    /// language.
    pub fn add_pronunciation(&mut self, grapheme: &str, phoneme: &str, case_sensitive: bool, whole_word: bool) {
        self.dictionary.global.add(DictionaryEntry {
            grapheme: grapheme.to_owned(),
            phoneme: phoneme.to_owned(),
            case_sensitive,
            whole_word,
            languages: None,
        });
    }

    /// Loads the bundled pronunciation dictionary from a file, and with it
    /// the files of single languages next to it (`internal_sl.json` next to
    /// `internal.json`), replacing the bundled entries; they stay when there is
    /// no such file.
    pub fn load_dictionary_file(&mut self, path: &Path) -> bool {
        let mut read = Layered::default();
        let loaded = read.load_files(path, PronunciationDictionary::load);
        if loaded {
            self.dictionary = read;
        }
        loaded
    }

    /// Every bundled dictionary of a directory: `internal.json` (or, in an
    /// installation of an earlier version, `dictionary.json`),
    /// `spelling.json` and `emoji.json`, each with the files of single
    /// languages next to it (`internal_sl.json`, `emoji_sl.json`). They
    /// replace the bundled entries and leave the user's alone. False when
    /// one of the three is missing.
    pub fn load_bundled_dictionaries(&mut self, directory: &Path) -> bool {
        self.load_bundled_dictionaries_with(|name| crate::dictionary::read(&directory.join(name)))
    }

    /// [`load_bundled_dictionaries`](Self::load_bundled_dictionaries) from
    /// files `read` gives by name (an app's assets).
    pub fn load_bundled_dictionaries_with(&mut self, mut read: impl FnMut(&str) -> Option<String>) -> bool {
        let pronunciation = Kind::Pronunciation.bundled_file().unwrap_or_default();
        let mut pronunciation_files = |name: &str| match read(name) {
            None if name == pronunciation => read("dictionary.json"),
            found => found,
        };
        let mut loaded =
            self.dictionary.load_with(pronunciation, &mut pronunciation_files, PronunciationDictionary::load);
        let spelling = Kind::Spelling.bundled_file().unwrap_or_default();
        loaded &= self.spelling.load_with(spelling, &mut read, SpellingDictionary::load);
        let emoji = Kind::Emoji.bundled_file().unwrap_or_default();
        loaded &= self.emoji.load_with(emoji, &mut read, EmojiDictionary::load);
        loaded
    }

    /// Replaces the bundled spelling dictionary by a JSON file's content and
    /// clears the user's entries, so "load the bundled one, then add the
    /// user's" keeps working.
    pub fn load_spelling_dictionary(&mut self, json: &str) -> bool {
        self.user_spelling.clear();
        self.spelling.clear();
        self.spelling.global.load(json)
    }

    /// The same from a file, with the files of single languages next to it
    /// (`spelling_sl.json`).
    pub fn load_spelling_dictionary_file(&mut self, path: &Path) -> bool {
        let mut read = Layered::default();
        let loaded = read.load_files(path, SpellingDictionary::load);
        if loaded {
            self.user_spelling.clear();
            self.spelling = read;
        }
        loaded
    }

    /// Adds the user's spelling entries for every language, which win over
    /// the bundled ones.
    pub fn append_spelling_dictionary(&mut self, json: &str) -> bool {
        self.user_spelling.global.append(json)
    }

    pub fn add_spelling_entry(&mut self, character: &str, pronunciation: &str) {
        self.user_spelling.global.add(character, pronunciation);
    }

    pub fn clear_spelling_dictionary(&mut self) {
        self.spelling.clear();
        self.user_spelling.clear();
    }

    /// Replaces the bundled emoji dictionary (Croatian names, used for hr, sr
    /// and bs) by a JSON file's content; the dictionaries of single languages
    /// and the user's entries are cleared.
    pub fn load_emoji_dictionary(&mut self, json: &str) -> bool {
        self.emoji.clear();
        self.user_emoji.clear();
        self.emoji.global.load(json)
    }

    /// Loads the bundled emoji dictionary from a file, and with it the
    /// dictionaries of the other languages that lie next to it:
    /// `emoji_sl.json` next to `emoji.json`. The user's entries are cleared.
    pub fn load_emoji_dictionary_file(&mut self, path: &Path) -> bool {
        let mut read = Layered::default();
        let loaded = read.load_files(path, EmojiDictionary::load);
        if loaded {
            self.user_emoji.clear();
            self.emoji = read;
        }
        loaded
    }

    /// Loads the bundled emoji names of one language, used while it is
    /// spoken.
    pub fn load_language_emoji_dictionary(&mut self, language: Language, json: &str) -> bool {
        let mut dictionary = EmojiDictionary::default();
        let loaded = dictionary.load(json);
        if loaded {
            self.emoji.languages.insert(language, dictionary);
        }
        loaded
    }

    /// Adds the user's emoji entries for every language, which win over the
    /// bundled ones.
    pub fn append_emoji_dictionary(&mut self, json: &str) -> bool {
        self.user_emoji.global.append(json)
    }

    pub fn add_emoji_entry(&mut self, emoji: &str, text: &str) {
        self.user_emoji.global.add(emoji, text);
    }

    pub fn clear_emoji_dictionary(&mut self) {
        self.emoji.clear();
        self.user_emoji.clear();
    }

    /// Loads the user's accent lexicon (the content of `accents.json`). The
    /// entries are kept across voice and language changes. False when none
    /// was accepted; [`accent_lexicon_report`](Self::accent_lexicon_report)
    /// says what was read.
    pub fn load_accent_lexicon(&mut self, json: &str) -> bool {
        self.load_accent_lexicon_files(&[(Kind::Accents.user_file(), json, None)])
    }

    /// Loads the user's accent lexicon from its files: `(name, content,
    /// language)`, the file for every language first, then those of single
    /// languages (`accents_sl.json`), whose entries are of that language
    /// (`UserLexicon::parse_files`).
    pub fn load_accent_lexicon_files(&mut self, files: &[(&str, &str, Option<Language>)]) -> bool {
        let (lexicon, report) = UserLexicon::parse_files(files);
        self.user_lexicon_report = format!("{} words, {} verbs", report.words, report.verbs);
        if report.rejected > 0 {
            self.user_lexicon_report += &format!("; {} rejected (first: {})", report.rejected, report.first_error);
        }
        let accepted = !lexicon.is_empty();
        self.user_lexicon = accepted.then_some(lexicon);
        self.frontend.set_user_lexicon(self.user_lexicon.clone());
        accepted
    }

    pub fn load_accent_lexicon_file(&mut self, path: &Path) -> bool {
        match crate::dictionary::read(path) {
            Some(json) => self.load_accent_lexicon(&json),
            None => {
                self.user_lexicon_report = format!("cannot open {}", path.display());
                false
            }
        }
    }

    pub fn clear_accent_lexicon(&mut self) {
        self.user_lexicon = None;
        self.user_lexicon_report.clear();
        self.frontend.set_user_lexicon(None);
    }

    /// What the last accent lexicon load read: "12 words, 3 verbs; 1 rejected
    /// (first: ...)".
    pub fn accent_lexicon_report(&self) -> &str {
        &self.user_lexicon_report
    }

    // -------------------------------------------------------------------------
    // The user's configuration
    // -------------------------------------------------------------------------

    /// Applies the user's `settings.json` and, unless the user switched them
    /// off, the user's dictionaries from the configuration directory. False
    /// when a missing settings file could not be created: the defaults are
    /// applied then, and the user's dictionaries are loaded all the same.
    ///
    /// Call it after loading the bundled dictionaries: the user's entries go
    /// on top of them. Called again, it replaces the user's entries of the
    /// last call.
    pub fn load_user_config(&mut self) -> bool {
        self.load_config(UserConfig::new())
    }

    /// [`load_user_config`](Self::load_user_config) for a configuration
    /// that has not been read yet. A folder that cannot be written to, with
    /// no `settings.json` in it, may still hold the user's dictionaries:
    /// until 2026-12-15 they were not loaded then (I-69).
    fn load_config(&mut self, mut config: UserConfig) -> bool {
        let loaded = config.load_settings();
        self.apply_user_config(&config);
        loaded
    }

    /// Applies a configuration that has been read: every setting, the
    /// clause pauses too (which [`set_params`](Self::set_params) leaves
    /// alone), and the user's dictionaries
    /// ([`load_user_dictionaries`](Self::load_user_dictionaries)). Every
    /// host that reads `settings.json` itself applies it this way, so the
    /// settings and dictionaries mean the same on every platform.
    pub fn apply_user_config(&mut self, config: &UserConfig) {
        let mut params = VoiceParams { pitch: self.params.pitch, ..config.settings.to_voice_params() };
        params.clamp();
        self.set_params(&params);
        self.set_pause_settings(&params.pause_settings);
        self.locks = HostLocks { language: self.locks.language, ..config.settings.host_locks() };
        self.load_user_dictionaries(config);
    }

    /// The user's dictionaries of a configuration directory, on top of the
    /// bundled ones: pronunciation (`user.json`), spelling, emoji and the
    /// accent lexicon, each with the files of single languages
    /// (`user_sl.json`, `accents_sl.json`). They replace the user's entries
    /// loaded before; when the settings switch the user's dictionaries off,
    /// there are none.
    pub fn load_user_dictionaries(&mut self, config: &UserConfig) {
        match config.dir().filter(|_| config.settings.user_dictionaries_enabled) {
            Some(directory) => self.load_user_dictionaries_from(directory),
            None => self.clear_user_dictionaries(),
        }
    }

    /// The user's dictionaries of a directory (every kind, every language),
    /// whatever the settings say about them.
    pub fn load_user_dictionaries_from(&mut self, directory: &Path) {
        self.load_user_dictionaries_with(|name| crate::dictionary::read(&directory.join(name)));
    }

    /// [`load_user_dictionaries_from`](Self::load_user_dictionaries_from)
    /// with files `read` gives by name. A pronunciation, spelling or emoji
    /// file that a hand edit left short of JSON keeps the entries that can
    /// be read (`dictionary::parse()`), and
    /// [`user_dictionary_report`](Self::user_dictionary_report) names it.
    pub fn load_user_dictionaries_with(&mut self, mut read: impl FnMut(&str) -> Option<String>) {
        let mut problems = Vec::new();
        let mut checked = |name: &str| {
            let json = read(name)?;
            problems.extend(crate::dictionary::problem(&json).map(|problem| format!("{name}: {problem}")));
            Some(json)
        };
        self.user_dictionary.load_with(
            Kind::Pronunciation.user_file(),
            &mut checked,
            PronunciationDictionary::append_plain,
        );
        self.user_spelling.load_with(Kind::Spelling.user_file(), &mut checked, SpellingDictionary::append);
        self.user_emoji.load_with(Kind::Emoji.user_file(), &mut checked, EmojiDictionary::append);
        self.user_dictionary_report = problems.join("; ");
        let mut accents = Vec::new();
        for language in std::iter::once(None).chain(Language::DICTIONARIES.map(Some)) {
            let name = language_file(Kind::Accents.user_file(), language);
            if let Some(json) = read(&name) {
                accents.push((name, json.trim_start_matches('\u{FEFF}').to_owned(), language));
            }
        }
        if accents.is_empty() {
            self.clear_accent_lexicon();
        } else {
            let files: Vec<(&str, &str, Option<Language>)> =
                accents.iter().map(|(name, json, language)| (name.as_str(), json.as_str(), *language)).collect();
            self.load_accent_lexicon_files(&files);
        }
    }

    /// No user dictionaries: the bundled ones alone.
    pub fn clear_user_dictionaries(&mut self) {
        self.user_dictionary.clear();
        self.user_spelling.clear();
        self.user_emoji.clear();
        self.user_dictionary_report.clear();
        self.clear_accent_lexicon();
    }

    /// The user's pronunciation, spelling and emoji files of the last load
    /// that were not JSON, each with what the parser stopped at and how many
    /// of its entries were read: `user.json: expected `,` or `]` at line 7
    /// column 9; 12 of 13 entries read`, several joined by `; `. Empty when
    /// every file was read whole; trailing commas and comments alone are
    /// forgiven and not named. The accent lexicon has its own report
    /// ([`accent_lexicon_report`](Self::accent_lexicon_report)).
    pub fn user_dictionary_report(&self) -> &str {
        &self.user_dictionary_report
    }
}

/// A character a screen reader announces in words: the words before it,
/// the character, the words after it.
#[derive(Debug, PartialEq, Eq)]
struct Announcement {
    before: String,
    character: String,
    after: String,
}

impl Announcement {
    /// A capital letter or a deleted character announced in words, in the
    /// words of the shared lists or of the language spoken.
    fn of(text: &str, frontend: &languages::Frontend) -> Option<Self> {
        let (words, own) = (frontend.words(), frontend.announcements());
        split_capital_announcement(text, words, own).or_else(|| split_deletion_announcement(text, words, own))
    }
}

/// The words of an announcement, without the end of a sentence.
fn announcement_tokens(text: &str) -> Vec<&str> {
    const SPACE: [char; 4] = [' ', '\t', '\n', '\r'];
    let text = text.trim_end_matches(SPACE);
    let mut trimmed = text.trim_end_matches([' ', '\t', '\n', '\r', '.']);
    // After Samsung's "Izbrisano:" a period is the deleted character
    if trimmed.ends_with(':') && trimmed.len() < text.len() {
        trimmed = &text[..text[trimmed.len()..].find('.').map_or(text.len(), |k| trimmed.len() + k + 1)];
    }
    trimmed.split(SPACE).filter(|token| !token.is_empty()).collect()
}

/// The letter a character stands for in the language spoken (Cyrillic in
/// Latin letters, lowercased), empty for anything but a letter.
fn letter_of(c: char, words: &dyn LanguageWords) -> Vec<char> {
    words.spelling_letter(c).unwrap_or_else(|| spelling_letter(c))
}

/// A word lowercased, Cyrillic in Latin letters, in the letters of the
/// language spoken; None for anything but letters.
fn plain_word(word: &str, words: &dyn LanguageWords) -> Option<String> {
    let letters: Vec<Vec<char>> = word.chars().map(|c| letter_of(c, words)).collect();
    (!letters.iter().any(Vec::is_empty)).then(|| letters.concat().into_iter().collect::<String>())
}

/// A quotation mark of the four languages or of English.
fn is_quote(c: char) -> bool {
    matches!(c, '»' | '«' | '„' | '“' | '”' | '‚' | '‘' | '’' | '"' | '\'')
}

/// A screen reader announces a capital letter as a word or two and the
/// letter: NVDA "veliko N" (Croatian, Serbian, Bosnian) and "cap N", TalkBack
/// "veliko slovo N" (Croatian), "велико Н" (Serbian), "veliko N" (Serbian
/// Latin, Bosnian) and "capital N", VoiceOver "veliko početno slovo N"
/// (Croatian) and "cap N". They send it as text, not as a spelled character,
/// so without this the letter is read by its name in every spelling mode, and
/// at the speech rate.
fn split_capital_announcement(text: &str, language: &dyn LanguageWords, own: &Announcements) -> Option<Announcement> {
    const FIRST: [&str; 3] = ["veliko", "cap", "capital"];
    const MORE: [&str; 3] = ["slovo", "početno", "letter"];
    let tokens = announcement_tokens(text);
    let (letter, words) = tokens.split_last().filter(|_| (2..=4).contains(&tokens.len()))?;
    let mut letters = letter.chars();
    if letters.next().is_none_or(|c| letter_of(c, language).is_empty()) || letters.next().is_some() {
        return None;
    }
    // The shared words, then the language's own
    let known = [(&FIRST[..], &MORE[..]), (own.capital_first, own.capital_more)].iter().any(|&(first, more)| {
        !first.is_empty()
            && words.iter().enumerate().all(|(i, word)| {
                plain_word(word, language)
                    .is_some_and(|word| if i == 0 { first } else { more }.contains(&word.as_str()))
            })
    });
    known.then(|| Announcement { before: words.join(" "), character: (*letter).to_owned(), after: String::new() })
}

/// TalkBack's message for a deleted character (its `template_text_removed`,
/// filled in with the deleted text; a symbol arrives as its name, a letter
/// as itself, its case kept): "Tekst %1$s izbrisan" (Croatian; a phone has
/// "Tekst w je izbrisan", so the je is optional), "Текст %1$s је избрисан"
/// and "Tekst %1$s je izbrisan" (Serbian), "%1$s je izbrisan" (Bosnian),
/// "Besedilo %1$s je izbrisano" (Slovenian), "%1$s deleted" (English), in
/// TalkBack's `strings_compositor.xml`; Samsung's TalkBack (16.0.01.0, the
/// strings of its APK) has these and its own `read_out_deleted`: "Izbrisano:
/// %s" (Croatian, Serbian Latin, Bosnian), "Избрисано: %s" (Serbian),
/// "Besedilo »%s« je izbrisano" (Slovenian), "%s deleted". The maintainer's report of
/// 2026-11-25: the character was read as running text ("Tekst w je
/// izbrisan" with the w as duplo ve at the speech rate, a deleted a as the
/// conjunction), and must sound as when spelling or typing. Only one
/// character: a deleted word stays text.
fn split_deletion_announcement(text: &str, language: &dyn LanguageWords, own: &Announcements) -> Option<Announcement> {
    // The words before and after the character, lowercased, Cyrillic in Latin
    const TEMPLATES: [(&[&str], &[&str]); 7] = [
        (&["tekst"], &["izbrisan"]),
        (&["tekst"], &["je", "izbrisan"]),
        (&[], &["je", "izbrisan"]),
        (&["besedilo"], &["je", "izbrisano"]),
        (&["izbrisano:"], &[]),
        (&[], &["deleted"]),
        (&["text"], &["deleted"]),
    ];
    let tokens = announcement_tokens(text);
    // The shared templates, then the language's own
    TEMPLATES.iter().chain(own.deleted).find_map(|&(before, after)| {
        if tokens.len() != before.len() + 1 + after.len() {
            return None;
        }
        // The character, without the quotation marks around it (»w«)
        let token = tokens[before.len()];
        let quoted: Vec<char> = token.chars().collect();
        let character = match quoted[..] {
            [open, ref inner @ .., close] if !inner.is_empty() && is_quote(open) && is_quote(close) => {
                &token[open.len_utf8()..token.len() - close.len_utf8()]
            }
            _ => token,
        };
        let mut chars = character.chars();
        if chars.next().is_none() || chars.next().is_some() {
            return None;
        }
        // A word, with its colon where the template has one (Izbrisano: w;
        // Izbrisano m is text with a lone letter in it)
        let words_match = |words: &[&str], expected: &[&str]| {
            words.iter().zip(expected).all(|(word, expected)| match expected.strip_suffix(':') {
                Some(expected) => word
                    .strip_suffix(':')
                    .and_then(|word| plain_word(word, language))
                    .is_some_and(|word| word == expected),
                None => plain_word(word, language).is_some_and(|word| word == *expected),
            })
        };
        (words_match(&tokens[..before.len()], before) && words_match(&tokens[before.len() + 1..], after)).then(|| {
            Announcement {
                before: tokens[..before.len()].join(" "),
                character: character.to_owned(),
                after: tokens[before.len() + 1..].join(" "),
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn announcement(before: &str, character: &str, after: &str) -> Option<Announcement> {
        Some(Announcement { before: before.to_owned(), character: character.to_owned(), after: after.to_owned() })
    }

    /// TalkBack's message for a deleted character in its four languages
    /// and English, with the character spelled; a deleted word, a longer
    /// sentence and the other words are text
    #[test]
    fn talkbacks_deleted_character_is_an_announcement() {
        for (text, expected) in [
            ("Tekst w je izbrisan", announcement("Tekst", "w", "je izbrisan")),
            ("Tekst W izbrisan", announcement("Tekst", "W", "izbrisan")),
            ("Tekst a je izbrisan.", announcement("Tekst", "a", "je izbrisan")),
            ("Tekst č izbrisan  ", announcement("Tekst", "č", "izbrisan")),
            ("Tekst 5 je izbrisan", announcement("Tekst", "5", "je izbrisan")),
            ("Текст ш је избрисан", announcement("Текст", "ш", "је избрисан")),
            ("x je izbrisan", announcement("", "x", "je izbrisan")),
            ("Besedilo č je izbrisano", announcement("Besedilo", "č", "je izbrisano")),
            ("b deleted", announcement("", "b", "deleted")),
            // Samsung's TalkBack
            ("Izbrisano: w", announcement("Izbrisano:", "w", "")),
            ("Избрисано: ш", announcement("Избрисано:", "ш", "")),
            ("Besedilo »č« je izbrisano", announcement("Besedilo", "č", "je izbrisano")),
            ("Besedilo »»« je izbrisano", announcement("Besedilo", "»", "je izbrisano")),
            // A deleted period after the colon is the character
            ("Izbrisano: .", announcement("Izbrisano:", ".", "")),
            ("Izbrisano: ..", announcement("Izbrisano:", ".", "")),
            ("Tekst . je izbrisan.", announcement("Tekst", ".", "je izbrisan")),
            ("Izbrisano: zarez", None),
            ("Izbrisano m", None),
            ("Izbrisano", None),
            ("Besedilo »ab« je izbrisano", None),
            ("Tekst zarez je izbrisan", None),
            ("Tekst ab je izbrisan", None),
            ("Tekst w je izbrisan iz dokumenta", None),
            ("Tekst je izbrisan", None),
            ("Plan B je izbrisan", None),
            ("veliko slovo N", announcement("veliko slovo", "N", "")),
            ("veliko N je slovo", None),
        ] {
            assert_eq!(Announcement::of(text, &languages::Frontend::new(Croatian)), expected, "{text}");
        }
    }

    /// A language's own words of the announcements, in its letters: Polish
    /// "duże A" (NVDA), "wielka litera A" and "Usunięto a" (TalkBack), with
    /// the shared words too; in the other languages they are text
    #[test]
    fn a_languages_own_announcements() {
        let polish = languages::Frontend::new(Language::Polish);
        for (text, expected) in [
            ("duże A", announcement("duże", "A", "")),
            ("Duże Ą", announcement("Duże", "Ą", "")),
            ("duże Ż", announcement("duże", "Ż", "")),
            ("wielka litera B", announcement("wielka litera", "B", "")),
            ("Usunięto a", announcement("Usunięto", "a", "")),
            ("Usunięto ł.", announcement("Usunięto", "ł", "")),
            ("cap A", announcement("cap", "A", "")),
            ("b deleted", announcement("", "b", "deleted")),
            ("duże AB", None),
            ("Usunięto ab", None),
            ("duże litery A", None),
        ] {
            assert_eq!(Announcement::of(text, &polish), expected, "{text}");
        }
        // A letter written with a combining mark is the letter, once the
        // language has normalized the text
        let text = polish.normalize("duże Z\u{307}");
        assert_eq!(Announcement::of(&text, &polish), announcement("duże", "Ż", ""));
        let croatian = languages::Frontend::new(Croatian);
        for text in ["duże A", "Duže A", "wielka litera B", "Usunięto a", "veliko Ą"] {
            assert_eq!(Announcement::of(text, &croatian), None, "{text}");
        }
    }

    use crate::language::Language::{Croatian, Serbian, Slovenian};

    /// A configuration directory of one test with these files in it, read.
    fn configuration(test: &str, files: &[(&str, &str)]) -> UserConfig {
        let dir = std::env::temp_dir().join(format!("laprdus-engine-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a configuration directory");
        for (name, content) in files {
            std::fs::write(dir.join(name), content).expect("a configuration file");
        }
        let mut config = UserConfig::in_directory(&dir);
        assert!(config.load_settings());
        config
    }

    fn zvonko() -> Engine {
        let mut engine = Engine::new();
        engine.set_voice("zvonko", Path::new("")).expect("Zvonko needs no data");
        engine
    }

    const BUNDLED: &str = r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Lapardus"}]}"#;
    const USER: &str = r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}]}"#;

    /// The bundled dictionaries as a host loads them before the user's.
    fn with_bundled(engine: &mut Engine) {
        assert!(engine.dictionary().load(BUNDLED));
        assert!(engine.load_spelling_dictionary(r##"{"entries": [{"character": "#", "pronunciation": "ljestve"}]}"##));
        assert!(engine.load_emoji_dictionary(r#"{"entries": [{"emoji": "😀", "text": "nasmijano lice"}]}"#));
        assert!(
            engine
                .load_language_emoji_dictionary(Slovenian, r#"{"entries": [{"emoji": "😀", "text": "režeči obraz"}]}"#)
        );
    }

    #[test]
    fn the_users_configuration_brings_its_clause_pauses() {
        // SAPI5 and Speech Dispatcher applied settings.json with set_params,
        // which leaves the clause pauses alone: the user's pauses were lost
        let config = configuration(
            "pauses",
            &[(
                "settings.json",
                r#"{"pauses": {"sentence": 700, "comma": 400, "newline": 300, "spelling": 250, "words": 60}}"#,
            )],
        );
        let text = "Dobar dan, kako ste? Dobro.";
        let mut configured = zvonko();
        let before = configured.synthesize(text).unwrap();
        configured.apply_user_config(&config);
        let pauses = PauseSettings {
            sentence_pause_ms: 700,
            comma_pause_ms: 400,
            newline_pause_ms: 300,
            spelling_pause_ms: 250,
            word_pause_ms: 60,
        };
        assert_eq!(configured.params().pause_settings, pauses);
        let mut by_setter = zvonko();
        by_setter.set_pause_settings(&pauses);
        let after = configured.synthesize(text).unwrap();
        assert!(after == by_setter.synthesize(text).unwrap(), "the pauses of the setters");
        assert!(after.len() > before.len() + SAMPLE_RATE as usize / 2, "{} vs {}", after.len(), before.len());
    }

    /// What takes the audio of a streamed text.
    type Callback<'a> = dyn FnMut(&[i16]) -> ControlFlow<()> + 'a;

    /// Runs `call` with a callback that panics at the first audio, as a fault
    /// in the middle of a text would, and catches it as the hosts do.
    fn panicking(engine: &mut Engine, call: impl FnOnce(&mut Engine, &mut Callback<'_>)) {
        let caught = catch_unwind(AssertUnwindSafe(|| call(engine, &mut |_| resume_unwind(Box::new("a fault")))));
        assert_eq!(caught.expect_err("the panic reaches the host").downcast_ref(), Some(&"a fault"));
    }

    #[test]
    fn after_a_panic_the_engine_is_the_users_again() {
        // The panic came in the middle of the text's own voice or language,
        // and every later text was spoken with them: what puts the user's
        // back was passed over
        let text = "Dobar dan, kako ste? Imam 2000 kuna.";
        let mut engine = zvonko();
        engine.set_language(Some(Slovenian));
        engine.set_character_pitch(1.1);
        engine.update_params(|params| {
            params.speed = 1.3;
            params.voice_tags = true;
        });
        engine.update_pauses(|pauses| {
            pauses.comma_pause_ms = 170;
            pauses.word_pause_ms = 40;
        });
        let params = *engine.params();
        let spoken = engine.synthesize(text).unwrap();
        let spelled = engine.synthesize_spelled("ab1", true).unwrap();
        let mut check = |what: &str, call: &dyn Fn(&mut Engine, &mut Callback<'_>)| {
            panicking(&mut engine, call);
            assert_eq!(engine.voice().map(|voice| voice.id), Some("zvonko"), "{what}");
            assert_eq!(engine.language(), Slovenian, "{what}");
            assert_eq!(*engine.params(), params, "{what}");
            assert!(engine.synthesize(text).unwrap() == spoken, "{what}: the next text");
            assert!(engine.synthesize_spelled("ab1", true).unwrap() == spelled, "{what}: the next spelling");
        };
        for document in [
            "<speak><voice name=\"stojan\">Dobar dan.</voice></speak>",
            "<speak><lang xml:lang=\"sr\">Dobar dan.</lang></speak>",
            "<speak><prosody rate=\"200%\" pitch=\"+30%\" volume=\"20%\">Dobar dan.</prosody></speak>",
            "<speak><say-as interpret-as=\"characters\">abc</say-as></speak>",
            "`v2`vs90 Dobar dan.",
            "Dobar dan.",
        ] {
            check(document, &|engine, sink| drop(engine.synthesize_streaming(document, 0, sink)));
        }
        let style = Style { language: Some(Croatian), rate: 2.0, ..Style::DEFAULT };
        check("the host's pieces", &|engine, sink| {
            let piece = Piece::Text { text: "Dobar dan.".to_owned(), style };
            drop(engine.synthesize_pieces_streaming(vec![piece], false, 0, sink));
        });
    }

    #[test]
    fn after_a_panic_in_spelled_text_the_settings_are_back() {
        // Spelled text has the values of its style in the engine's own
        // settings, and the name of a character is said without the pause
        // between words: both are put back after it
        let mut engine = zvonko();
        engine.update_pauses(|pauses| pauses.word_pause_ms = 300);
        let own = engine.own();
        let caught = catch_unwind(AssertUnwindSafe(|| {
            engine.guarded(|engine| {
                let style = Style { rate: 2.0, ..Style::DEFAULT };
                let styled = style.apply(engine.params());
                engine.set_params(&styled);
                assert_ne!(engine.params().speed, own.params.speed);
                engine.params.pause_settings.word_pause_ms = 0;
                engine.last_pause = Some(100);
                resume_unwind(Box::new("a fault"))
            })
        }));
        assert!(caught.is_err());
        assert_eq!(*engine.params(), own.params);
        assert_eq!(engine.last_pause, None);
    }

    #[test]
    fn set_params_leaves_the_clause_pauses_to_their_setters() {
        // Of the pauses set_params is given it takes the spelling pause
        // alone. Until 2026-12-16 the others were kept a second time: what
        // params() answered and update_pauses() started from were the pauses
        // given here, while the pauses set before went on being spoken (I-74)
        let text = "Dobar dan, kako ste? Dobro.\nHvala.";
        let pauses = PauseSettings {
            sentence_pause_ms: 700,
            comma_pause_ms: 500,
            newline_pause_ms: 300,
            spelling_pause_ms: 250,
            word_pause_ms: 60,
        };
        let spelling_pause_ms = PauseSettings::default().spelling_pause_ms;
        let mut engine = zvonko();
        engine.set_pause_settings(&pauses);
        let spoken = engine.synthesize(text).unwrap();
        engine.set_params(&VoiceParams { pitch: engine.params().pitch, ..VoiceParams::default() });
        assert_eq!(engine.params().pause_settings, PauseSettings { spelling_pause_ms, ..pauses });
        assert!(engine.synthesize(text).unwrap() == spoken, "the pauses that are spoken stay");

        // One pause set alone leaves the other two
        engine.update_pauses(|pauses| pauses.sentence_pause_ms = 300);
        let expected = PauseSettings { sentence_pause_ms: 300, spelling_pause_ms, ..pauses };
        assert_eq!(engine.params().pause_settings, expected);
        let mut by_setter = zvonko();
        by_setter.set_pause_settings(&expected);
        assert!(engine.synthesize(text).unwrap() == by_setter.synthesize(text).unwrap(), "the comma pause is kept");

        // A clause pause changed on the way to other parameters is not taken
        engine.update_params(|params| params.pause_settings.comma_pause_ms = 0);
        assert_eq!(engine.params().pause_settings, expected);
        assert!(engine.synthesize(text).unwrap() == by_setter.synthesize(text).unwrap());
    }

    #[test]
    fn the_users_dictionaries_go_on_top_of_the_bundled_ones() {
        let config = configuration(
            "dictionaries",
            &[
                ("settings.json", r#"{"speech": {"emoji": true}}"#),
                ("user.json", USER),
                ("spelling.json", r#"{"entries": [{"character": "@", "pronunciation": "majmunče"}]}"#),
                ("emoji.json", r#"{"entries": [{"emoji": "🐒", "text": "majmunček"}]}"#),
            ],
        );
        let mut engine = zvonko();
        with_bundled(&mut engine);
        engine.apply_user_config(&config);
        // The user's pronunciation and the bundled one
        assert_eq!(engine.preprocess("Laprdus Biokovo", false), "Lapardus Bijokovo");
        // The bundled emoji, the Slovenian ones and the user's
        engine.set_language(Some(Croatian));
        assert_eq!(engine.preprocess("😀 🐒", false), "nasmijano lice majmunček");
        engine.set_language(Some(Slovenian));
        assert_eq!(engine.preprocess("😀 🐒", false), "režeči obraz majmunček");
        // The bundled spelling entry and the user's
        assert_eq!(engine.spelling.global.find("#"), Some("ljestve"));
        assert_eq!(engine.user_spelling.global.find("@"), Some("majmunče"));

        // Applied again, the user's entries replace their earlier copy
        let rules = engine.user_dictionary.global.len();
        engine.apply_user_config(&config);
        assert_eq!(engine.user_dictionary.global.len(), rules);
        assert_eq!(engine.dictionary.global.len(), 1);
        std::fs::write(
            config.path("user.json").unwrap(),
            r#"{"entries": [{"grapheme": "Velebit", "phoneme": "Velebitu"}]}"#,
        )
        .unwrap();
        engine.apply_user_config(&config);
        assert_eq!(engine.preprocess("Laprdus Biokovo Velebit", false), "Lapardus Biokovo Velebitu");
    }

    /// A user's dictionary that a hand edit left short of JSON (I-63). With
    /// trailing commas alone it applies whole and nothing is said; any other
    /// is read entry by entry, and the report names the file. Version 1.0
    /// read such files; from the Rust port until 2026-12-15 one trailing
    /// comma left the dictionary empty, without a word.
    #[test]
    fn a_hand_edited_dictionary_of_the_user_keeps_its_entries() {
        fn files<'a>(user: &'a str, emoji: &'a str) -> impl FnMut(&str) -> Option<String> + 'a {
            move |name| match name {
                "user.json" => Some(user.to_owned()),
                "emoji_sl.json" => Some(emoji.to_owned()),
                _ => None,
            }
        }
        fn monkey(engine: &Engine) -> Option<&str> {
            engine.user_emoji.languages.get(&Slovenian).and_then(|emoji| emoji.find("🐒"))
        }
        let mut engine = zvonko();
        with_bundled(&mut engine);

        engine.load_user_dictionaries_with(files(
            r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo",},],}"#,
            r#"{"entries": [{"emoji": "🐒", "text": "opica"},]}"#,
        ));
        assert_eq!(engine.preprocess("Laprdus Biokovo", false), "Lapardus Bijokovo");
        assert_eq!(monkey(&engine), Some("opica"));
        assert_eq!(engine.user_dictionary_report(), "");

        // A comma forgotten between two entries; an entry broken inside
        engine.load_user_dictionaries_with(files(
            r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}
                            {"grapheme": "Velebit", "phoneme": "Velebitu"}]}"#,
            r#"{"entries": [{"emoji": "😀" "text": "smeh"}, {"emoji": "🐒", "text": "opica"}]}"#,
        ));
        assert_eq!(engine.preprocess("Biokovo Velebit", false), "Bijokovo Velebitu");
        assert_eq!(monkey(&engine), Some("opica"));
        let report = engine.user_dictionary_report().to_owned();
        assert!(
            report.starts_with("user.json: ") && report.contains("2 of 2 entries read; emoji_sl.json: "),
            "{report}"
        );
        assert!(report.ends_with("1 of 2 entries read"), "{report}");

        // Mended, or gone, there is nothing to report
        engine.load_user_dictionaries_with(files(r#"{"entries": []}"#, "{}"));
        assert_eq!(engine.user_dictionary_report(), "");
        engine.load_user_dictionaries_with(files("no json", "{}"));
        assert!(engine.user_dictionary_report().ends_with("0 of 0 entries read"));
        engine.clear_user_dictionaries();
        assert_eq!(engine.user_dictionary_report(), "");
    }

    #[test]
    fn switched_off_the_users_dictionaries_are_gone() {
        let on =
            configuration("on", &[("user.json", USER), ("accents.json", r#"{"entries": [{"word": "kontr'o:l*"}]}"#)]);
        let mut engine = zvonko();
        with_bundled(&mut engine);
        engine.apply_user_config(&on);
        assert_eq!(engine.preprocess("Biokovo", false), "Bijokovo");
        assert!(engine.user_lexicon.is_some(), "{}", engine.accent_lexicon_report());

        let mut off = on.clone();
        off.settings.user_dictionaries_enabled = false;
        engine.apply_user_config(&off);
        assert_eq!(engine.preprocess("Laprdus Biokovo", false), "Lapardus Biokovo");
        assert!(engine.user_lexicon.is_none() && engine.user_dictionary.global.is_empty());
    }

    /// The text of a character spelled with no pause and at the speech
    /// rate, as the speech of `text`.
    fn spells_as(engine: &mut Engine, character: &str, text: &str) -> bool {
        engine.synthesize_spelled(character, false).unwrap().0 == engine.synthesize(text).unwrap()
    }

    /// The maintainer's request of 2026-12-01: every kind of dictionary has a
    /// file for every language and one for each language, the user's and
    /// the bundled ones alike; the language spoken puts its own before those
    /// for every language, and the user's come before the bundled ones.
    #[test]
    fn every_dictionary_has_a_file_for_every_language_and_one_for_each() {
        let config = configuration(
            "languages",
            &[
                ("settings.json", r#"{"speech": {"emoji": true}, "spelling": {"speed": 100}}"#),
                (
                    "user.json",
                    r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Laprdusić"},
                                              {"grapheme": "Biokovo", "phoneme": "Bijokovo"}]}"#,
                ),
                ("user_sl.json", r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bjokovo"}]}"#),
                ("spelling.json", r#"{"entries": [{"character": "@", "pronunciation": "majmunče"}]}"#),
                ("spelling_sr.json", r#"{"entries": [{"character": "@", "pronunciation": "ludo a"}]}"#),
                (
                    "emoji.json",
                    r#"{"entries": [{"emoji": "🐒", "text": "majmunček"},
                                               {"emoji": "😀", "text": "smajlić"}]}"#,
                ),
                ("emoji_sl.json", r#"{"entries": [{"emoji": "🐒", "text": "opica"}]}"#),
                ("accents.json", r#"{"entries": [{"word": "kontr'o:l*"}]}"#),
                ("accents_hr.json", r#"{"entries": [{"word": "k'ontrol*"}, {"verb": "ur'e:d=i<p"}]}"#),
            ],
        );
        let bundled = [
            (
                "internal.json",
                r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Lapardus"},
                                              {"grapheme": "Velebit", "phoneme": "Velebitu"}]}"#,
            ),
            ("internal_sl.json", r#"{"entries": [{"grapheme": "Velebit", "phoneme": "Velebitom"}]}"#),
            ("spelling.json", r##"{"entries": [{"character": "#", "pronunciation": "ljestve"}]}"##),
            ("spelling_hr.json", r##"{"entries": [{"character": "#", "pronunciation": "rešetka"}]}"##),
            (
                "emoji.json",
                r#"{"entries": [{"emoji": "😀", "text": "nasmijano lice"}, {"emoji": "🐒", "text": "majmun"}]}"#,
            ),
            ("emoji_sl.json", r#"{"entries": [{"emoji": "😀", "text": "režeči obraz"}]}"#),
        ];
        let mut engine = zvonko();
        assert!(engine.load_bundled_dictionaries_with(|name| {
            bundled.iter().find(|(file, _)| *file == name).map(|(_, json)| json.to_string())
        }));
        engine.apply_user_config(&config);
        engine.set_pause_settings(&PauseSettings { spelling_pause_ms: 0, ..PauseSettings::default() });

        // Pronunciation: the user's entry wins over the bundled one for the
        // same text, and a language's own over the one for every language
        engine.set_language(Some(Croatian));
        assert_eq!(engine.preprocess("Laprdus Biokovo Velebit", false), "Laprdusić Bijokovo Velebitu");
        engine.set_language(Some(Slovenian));
        assert_eq!(engine.preprocess("Laprdus Biokovo Velebit", false), "Laprdusić Bjokovo Velebitom");

        // Emoji: the user's of the language, the user's for every language,
        // the bundled ones of the language, the bundled ones for every one
        assert_eq!(engine.preprocess("🐒 😀", false), "opica smajlić");
        engine.set_language(Some(Croatian));
        assert_eq!(engine.preprocess("🐒 😀", false), "majmunček smajlić");

        // Spelling: the user's of the language, the user's for every
        // language, the language's own names, the bundled ones of the
        // language, the bundled ones for every language
        assert!(spells_as(&mut engine, "@", "majmunče"));
        assert!(spells_as(&mut engine, "#", "rešetka"));
        engine.set_language(Some(Serbian));
        assert!(spells_as(&mut engine, "@", "ludo a"));
        assert!(spells_as(&mut engine, "#", "ljestve"));

        // Accents: the files of single languages are read too
        assert_eq!(engine.accent_lexicon_report(), "2 words, 1 verbs");
        let lexicon = engine.user_lexicon.clone().expect("a lexicon");
        // The Croatian file's word comes after the one for every language
        // (the last of a spelling is kept), its verb first
        assert_eq!(lexicon.words.len(), 2);
        assert_eq!(lexicon.words[1].languages, crate::text::frontend::user_lexicon::language_bit(Croatian));

        // Switched off, every layer of the user's is gone
        let mut off = config.clone();
        off.settings.user_dictionaries_enabled = false;
        engine.apply_user_config(&off);
        engine.set_language(Some(Slovenian));
        assert_eq!(engine.preprocess("Laprdus Biokovo Velebit 🐒", false), "Lapardus Biokovo Velebitom majmun");
        assert!(engine.user_lexicon.is_none() && engine.user_dictionary.languages.is_empty());
    }

    /// An installation of an earlier version has the bundled pronunciation
    /// dictionary as dictionary.json (SAPI5).
    #[test]
    fn the_bundled_pronunciation_dictionary_may_be_called_dictionary_json() {
        let mut engine = zvonko();
        let loaded = engine.load_bundled_dictionaries_with(|name| match name {
            "dictionary.json" => Some(BUNDLED.to_owned()),
            "spelling.json" => Some(r##"{"entries": [{"character": "#", "pronunciation": "ljestve"}]}"##.to_owned()),
            "emoji.json" => Some(r#"{"entries": [{"emoji": "😀", "text": "nasmijano lice"}]}"#.to_owned()),
            _ => None,
        });
        assert!(loaded);
        assert_eq!(engine.preprocess("Laprdus", false), "Lapardus");
        // Without it the pronunciation dictionary is missing
        assert!(!zvonko().load_bundled_dictionaries_with(|_| None));
    }

    /// A host that watches the configuration sees a dictionary of a language
    /// come and go.
    #[test]
    fn a_dictionary_of_a_language_changes_the_configurations_times() {
        let config = configuration("times", &[("user.json", USER)]);
        let before = config.modified_times();
        assert_eq!(before.len(), UserConfig::files().len());
        assert_eq!(UserConfig::files().len(), 1 + 4 * (1 + Language::DICTIONARIES.len()));
        assert!(UserConfig::files().iter().any(|name| name == "accents_en.json"));
        std::fs::write(config.path("accents_sl.json").unwrap(), r#"{"entries": []}"#).unwrap();
        assert_ne!(config.modified_times(), before);
        std::fs::remove_file(config.path("accents_sl.json").unwrap()).unwrap();
        assert_eq!(config.modified_times(), before);
    }

    /// A folder that cannot be written to, with no settings.json in it: no
    /// default file can be made, and the user's dictionaries of the folder
    /// apply all the same, with the default settings (I-69). Until
    /// 2026-12-15 the engine returned before it loaded them.
    #[cfg(unix)]
    #[test]
    fn the_users_dictionaries_load_where_no_settings_file_can_be_written() {
        use std::os::unix::fs::PermissionsExt;
        let access = |dir: &Path, mode| std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode));
        let dir = std::env::temp_dir().join(format!("laprdus-engine-read-only-{}", std::process::id()));
        let _ = access(&dir, 0o755);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a configuration directory");
        std::fs::write(dir.join("user.json"), USER).expect("user.json");
        access(&dir, 0o555).expect("a directory that cannot be written to");

        let mut engine = zvonko();
        with_bundled(&mut engine);
        engine.update_params(|params| params.speed = 2.0);
        let loaded = engine.load_config(UserConfig::in_directory(&dir));
        let written = dir.join(UserConfig::SETTINGS).exists();
        access(&dir, 0o755).expect("a directory that can be removed");
        let _ = std::fs::remove_dir_all(&dir);

        // An administrator writes to any folder: the file is made then
        assert_eq!(loaded, written);
        assert_eq!(engine.preprocess("Laprdus Biokovo", false), "Lapardus Bijokovo");
        assert_eq!(engine.params().speed, 1.0);
    }

    /// A spelling entry that reads like an announcement is text in Spanish
    /// too, which names every character itself and reads a user's entry on
    /// a way of its own through `spell_character()`: that way led to
    /// `speak_text()` too (I-67).
    #[test]
    fn a_spanish_spelling_entry_that_reads_like_an_announcement_is_text() {
        let mut engine = zvonko();
        engine.set_language(Some(Language::Spanish));
        engine.add_spelling_entry("A", "cap A");
        engine.add_spelling_entry(".", ". deleted");
        let spelled = engine.synthesize_spelled("A", true).unwrap().0;
        assert!(!spelled.is_empty());
        let announced = engine.synthesize("cap A").unwrap();
        assert!(announced.len() > spelled.len() && announced.ends_with(&spelled));
        assert!(!engine.synthesize_spelled(".", true).unwrap().0.is_empty());
        assert!(!engine.synthesize(". deleted").unwrap().is_empty());
    }

    /// A user's spelling entry that reads like the announcement of a
    /// character is spoken as its text (I-67). Until 2026-12-15 the entry
    /// "veliko A" of the letter A was taken for the announcement of a capital
    /// A, which spells the A, whose entry is "veliko A": the stack ran out,
    /// and a host does not survive that.
    #[test]
    fn a_spelling_entry_that_reads_like_an_announcement_is_text() {
        let word = zvonko().words("veliko").unwrap();
        let entry = zvonko().words("veliko A").unwrap();
        assert!(!word.is_empty() && entry.len() > word.len());

        let mut engine = zvonko();
        engine.add_spelling_entry("A", "veliko A");
        // Spelled, the letter is its entry, read as text, and the pause
        let spelled = engine.synthesize_spelled("A", true).unwrap().0;
        assert!(spelled.starts_with(&entry) && spelled.len() > entry.len());
        assert!(spelled[entry.len()..].iter().all(|&sample| sample == 0));
        // Announced, the word and then the letter as when it is spelled
        let announced = engine.synthesize("veliko A").unwrap();
        assert!(announced.starts_with(&word));
        assert!(announced[word.len()..] == spelled[..]);
        assert!(!engine.synthesize("Tekst a je izbrisan").unwrap().is_empty());

        // Two entries that name each other
        engine.add_spelling_entry("B", "veliko C");
        engine.add_spelling_entry("C", "cap B");
        assert!(!engine.synthesize_spelled("BC", true).unwrap().0.is_empty());
        assert!(!engine.synthesize("capital B").unwrap().is_empty());
        // A character whose entry is the message of its own deletion
        engine.add_spelling_entry(".", "Izbrisano: .");
        assert!(!engine.synthesize_spelled(".", true).unwrap().0.is_empty());
        assert!(!engine.synthesize("Izbrisano: .").unwrap().is_empty());
        assert!(!engine.synthesize(". deleted").unwrap().is_empty());
    }

    /// The same in a language that names every character itself and reads a
    /// user's entry on a way of its own through `spell_character()`
    /// (English): that way led to `speak_text()` too.
    #[test]
    fn an_english_spelling_entry_that_reads_like_an_announcement_is_text() {
        let mut engine = zvonko();
        engine.set_language(Some(Language::EnglishUs));
        engine.add_spelling_entry("A", "cap A");
        engine.add_spelling_entry(".", ". deleted");
        let spelled = engine.synthesize_spelled("A", true).unwrap().0;
        assert!(!spelled.is_empty());
        let announced = engine.synthesize("cap A").unwrap();
        assert!(announced.len() > spelled.len() && announced.ends_with(&spelled));
        assert!(!engine.synthesize_spelled(".", true).unwrap().0.is_empty());
        assert!(!engine.synthesize(". deleted").unwrap().is_empty());
    }

    #[test]
    fn a_period_carried_as_a_one_dot_leader_is_a_period() {
        let mut engine = zvonko();
        engine.set_language(Some(Slovenian));
        assert_eq!(engine.preprocess("18\u{2024}11\u{2024}2026", false), engine.preprocess("18.11.2026", false));
        // Before the dictionaries: a user entry with a period matches it
        engine.add_pronunciation("v1.5", "verzija ena pet", true, true);
        assert_eq!(engine.preprocess("v1\u{2024}5", false), "verzija ena pet");
    }

    /// A letter written as its base and a combining mark, and characters
    /// nobody sees inside a word, are the same samples as the plain text
    /// (ISSUES.md I-128, I-129): in text, in a dictionary's word, in an
    /// announcement of a character and spelled.
    #[test]
    fn a_text_sounds_the_same_however_its_letters_are_written() {
        let mut engine = zvonko();
        engine.add_pronunciation("Čakovec", "Čakovac", true, true);
        engine.add_pronunciation("z\u{30C}aba", "krastača", true, true);
        for language in [Croatian, Slovenian] {
            engine.set_language(Some(language));
            for (written, plain) in [
                ("c\u{30C}as\u{30C}a i kuc\u{301}a", "čaša i kuća"),
                ("C\u{30C}akovec", "Čakovec"),
                ("z\u{30C}aba", "žaba"),
                ("raz\u{AD}u\u{AD}mije\u{AD}vanje", "razumijevanje"),
                ("do\u{200B} 7. lis\u{AD}to\u{AD}pada", "do 7. listopada"),
                ("Nazovi \u{202A}+385 91 234 5678\u{202C}", "Nazovi +385 91 234 5678"),
                ("Obrisano c\u{30C}", "Obrisano č"),
            ] {
                assert_eq!(engine.synthesize(written).unwrap(), engine.synthesize(plain).unwrap(), "{plain}");
            }
            let spelled = engine.synthesize_spelled("c\u{30C}", true).unwrap();
            assert_eq!(spelled, engine.synthesize_spelled("č", true).unwrap());
        }
        // Nothing but what cannot be seen: valid, and no audio
        assert!(engine.synthesize("\u{AD}\u{200B}").unwrap().is_empty());
    }

    /// Numbers, dictionary entries and emoji read as in the text without
    /// markup, wherever the style changes: the clauses are the same.
    #[test]
    fn a_change_of_style_does_not_come_between_a_number_and_its_noun() {
        let mut engine = zvonko();
        with_bundled(&mut engine);
        engine.update_params(|params| params.emoji_enabled = true);
        for (language, text) in [
            (
                Language::Croatian,
                "Imam 2 knjige i 21 kunu, a cijena je 25 € danas. Dana 7.10.2026. godine u 12:30 sati.",
            ),
            (Language::Croatian, "Zovi +385 91 123 4567 odmah! Google Play i Facebook 😀 rade."),
            (Language::Serbian, "Imam 2 knjige i 200 dinara, a u 3 sata dolazi 5 ljudi."),
            (Language::Slovenian, "Imam 2 knjigi, s 5 ljudmi, ob 3 uri, pred 2 dnevoma."),
            (Language::Polish, "Mam 2 książki i 5 kotów, a 7 października 2026 o 12:30 jadę do 3 miast."),
            (Language::Spanish, "Tengo 2 libros y 21 casas, son las 12:05 y vivo en el 3 piso."),
            (Language::EnglishUs, "I have 2 books and $21, and on 10/7/2026 at 12:30 I call 555-0123."),
            (Language::EnglishGb, "I have 2 books and £21, and on 7/10/2026 at 12:30 I leave."),
        ] {
            engine.set_language(Some(language));
            let whole = engine.segment(&engine.preprocess(text, false));
            let words: Vec<&str> = text.split(' ').collect();
            for i in 1..words.len() {
                let marked = format!("{} {} {}", words[..i].join(" "), marks::STYLE_MARK, words[i..].join(" "));
                let (bare, places) = passage::without_marks(&marked);
                assert_eq!(bare, text);
                let prepared = passage::with_marks(&engine.preprocess(&bare, false), &bare, &places, &|part| {
                    engine.preprocess(part, false)
                })
                .unwrap();
                let clauses = engine.segment(&prepared);
                let plain = |clauses: &[Clause]| -> Vec<(String, Punctuation)> {
                    clauses
                        .iter()
                        .map(|clause| {
                            let text: String = clause.text.iter().filter(|&&c| c != marks::STYLE_MARK).collect();
                            (text.split_whitespace().collect::<Vec<_>>().join(" "), clause.punct)
                        })
                        .collect()
                };
                assert_eq!(plain(&clauses), plain(&whole), "{marked:?}");
                assert_eq!(clauses.iter().map(|clause| marks::style_changes(&clause.text)).sum::<usize>(), 1);
            }
        }
    }

    #[test]
    fn a_number_is_not_divided_by_a_change_of_style_beside_it() {
        let mut engine = zvonko();
        with_bundled(&mut engine);
        for (language, marked, wanted) in [
            (Language::Croatian, "Cijena je # 25 # € danas.", "Cijena je # dvadeset pet # eura danas."),
            (
                Language::Croatian,
                "Cijena je # 2.150,00 # € danas.",
                "Cijena je # dvije tisuće sto pedeset zarez nula nula # eura danas.",
            ),
            (
                Language::Croatian,
                "Cijena je # 25,50 # € danas.",
                "Cijena je # dvadeset pet zarez pedeset # eura danas.",
            ),
            (Language::Croatian, "Ima 25 i # 30 # kuna.", "Ima dvadeset pet i # trideset # kuna."),
            (Language::Croatian, "To je 2 + # 2 # danas.", "To je dva + # dva # danas."),
            (Language::Croatian, "Ima # 25 # i 30 kuna.", "Ima # dvadeset pet # i trideset kuna."),
            (
                Language::Croatian,
                "Dana 7. # 10. # 2026. godine",
                "Dana sedmog # ~ desetog # ~ dvije tisuće dvadeset šeste godine",
            ),
            (
                Language::Croatian,
                "Dana # 7. # 10. 2026. godine",
                "Dana # sedmog # ~ desetog ~ dvije tisuće dvadeset šeste godine",
            ),
            (
                Language::Croatian,
                "Dana 7. 10. # 2026. # godine",
                "Dana sedmog ~ desetog # ~ dvije tisuće dvadeset šeste # godine",
            ),
            (
                Language::Croatian,
                "Zovi +385 # 91 # 123 4567 odmah",
                "Zovi + tristo osamdeset pet, # devedeset jedan, # sto dvadeset tri, četiri tisuće petsto šezdeset sedam odmah",
            ),
            (
                Language::Serbian,
                "Zovi +381 # 230 # 1234567 odmah",
                "Zovi + trista osamdeset jedan, # dvesta trideset, # sto dvadeset tri, četiri hiljade petsto šezdeset sedam odmah",
            ),
            (
                Language::Croatian,
                "Zovi 091 # 123 # 4567 odmah",
                "Zovi nula devedeset jedan, # sto dvadeset tri, # četiri tisuće petsto šezdeset sedam odmah",
            ),
            (Language::Croatian, "Toplo je # 25 # °C danas", "Toplo je # dvadeset pet # stupnjeva Celzija danas"),
            (Language::Croatian, "Ima # 1 # knjigu i # 2 # knjige", "Ima # jednu # knjigu i # dvije # knjige"),
            (
                Language::Serbian,
                "Ima # 2.000 # dinara i # 21 # knjigu",
                "Ima # dve hiljade # dinara i # dvadeset jednu # knjigu",
            ),
            (Language::Bosnian, "Ima # 200 # KM i 5 # km #", "Ima # dvjesto # KM i pet # km #"),
            (Language::Slovenian, "Ima # 125 # in 130 evrov.", "Ima # sto petindvajset # in sto trideset evrov."),
            (Language::Slovenian, "Ob # 3 # uri s # 5 # ljudmi", "Ob # tretji # uri s # petimi # ljudmi"),
            (Language::Slovenian, "Stane # 25,50 # € danes", "Stane # petindvajset celih petdeset # evra danes"),
        ] {
            engine.set_language(Some(language));
            let read = |text: &str| engine.preprocess(text, false);
            let (bare, places) = passage::without_marks(&marked.replace('#', "\u{FDD5}"));
            let text = passage::with_marks(&read(&bare), &bare, &places, &read).unwrap().replace('\u{FDD5}', "#");
            let text = text.replace(marks::MINOR_BREAK_MARK, "~");
            assert_eq!(text.split_whitespace().collect::<Vec<_>>().join(" "), wanted, "{marked}");
        }
    }

    /// A flag alone, which a screen reader sends to be spelled, was silent: its two characters
    /// have no name of their own (ISSUES.md I-274).
    #[test]
    fn an_emoji_of_several_characters_is_spelled_as_one() {
        let mut engine = zvonko();
        engine.update_params(|params| params.emoji_enabled = true);
        engine.add_emoji_entry("🇭🇷", "zastava Hrvatske");
        engine.add_emoji_entry("🏳️\u{200D}🌈", "dugina zastava");
        engine.add_emoji_entry("👩\u{200D}💻", "programerka");
        for (emoji, name) in [("🇭🇷", None), ("🏳️\u{200D}🌈", None), ("👩\u{200D}💻", Some("programerka"))]
        {
            let spelled = engine.synthesize_spelled(emoji, false).unwrap().0;
            assert!(spelled.iter().any(|&sample| sample.unsigned_abs() > 1000), "{emoji} is silent");
            let text = engine.synthesize(name.unwrap_or(emoji)).unwrap();
            assert!(spelled == text, "{emoji}");
        }
        // A keycap begins with its digit; what the user wrote with letters is spelled
        engine.add_emoji_entry("1\u{FE0F}\u{20E3}", "tipka jedan");
        engine.add_emoji_entry("xD", "smijeh");
        assert_eq!(engine.character_length("1\u{FE0F}\u{20E3}2"), 7);
        assert_eq!((engine.character_length("xDč"), engine.character_length("12")), (1, 1));
        // Without the names an emoji is what it was, and letters are spelled one by one
        engine.update_params(|params| params.emoji_enabled = false);
        assert_eq!(engine.character_length("🇭🇷"), 4);
        assert_eq!((engine.character_length("čaj"), engine.character_length("a")), (2, 1));
    }

    /// The hall of a singing preset fades out before it is cut, behind a letter that the preset
    /// spells and behind a clause that it sings (ISSUES.md I-273).
    #[test]
    fn a_singing_preset_does_not_end_in_a_click() {
        for voice in ["orguljas", "dalmacija_klapa", "sevdalija"] {
            let mut engine = Engine::new();
            engine.set_voice(voice, Path::new("")).unwrap();
            let mut audio = vec![engine.synthesize("Dobar dan").unwrap()];
            audio.extend(["o", "a", "m", "p", "s"].map(|letter| engine.synthesize_spelled(letter, false).unwrap().0));
            for (k, audio) in audio.iter().enumerate() {
                let peak = audio.iter().map(|sample| i32::from(*sample).abs()).max().unwrap_or(0);
                let last = i32::from(*audio.last().unwrap()).abs();
                assert!(peak > 3000 && last < 20, "{voice} {k}: {last} of {peak}");
            }
        }
    }

    /// The mark of another style stands between blanks, which are no border between two items
    /// of a screen reader: Idem s <emphasis>Petrom</emphasis> had the letter es (ISSUES.md
    /// I-269).
    #[test]
    fn a_change_of_style_is_no_border_between_two_items() {
        for (language, plain) in [
            (Language::Croatian, "Idem s # Petrom."),
            (Language::Croatian, "Dolazim k # tebi."),
            (Language::Croatian, "Port koji se # koristi."),
            (Language::Slovenian, "Grem v # mesto."),
        ] {
            let frontend = languages::Frontend::new(language);
            let sounds = |text: &str| {
                let text: Vec<char> = text.chars().collect();
                let read = crate::text::Frontend::process(&frontend, &text, Punctuation::Period, true);
                read.phones.iter().map(|phone| (phone.ph, phone.stressed, phone.accent)).collect::<Vec<_>>()
            };
            let marked = sounds(&plain.replace("# ", " \u{FDD3} "));
            assert_eq!(marked, sounds(&plain.replace("# ", "")), "{plain}");
        }
    }

    /// A long clause without punctuation is not cut behind a preposition of one letter, which
    /// was the name of the letter there (ISSUES.md I-272).
    #[test]
    fn a_breath_group_does_not_end_in_a_word_of_one_letter() {
        let words = |count: usize| "riječ ".repeat(count);
        for (text, lengths) in [
            (format!("{}s prijateljem iz škole", words(47)), vec![47, 4]),
            (format!("{}prijateljem iz škole", words(47)), vec![48, 2]),
            ("a ".repeat(100), vec![47, 47, 6]),
            (words(3), vec![3]),
        ] {
            let text: Vec<char> = text.chars().collect();
            let groups = crate::text::breath_groups(&text, Punctuation::Period);
            let count = |group: &[char]| group.iter().collect::<String>().split_whitespace().count();
            assert_eq!(groups.map(|(group, ..)| count(group)).collect::<Vec<_>>(), lengths);
        }
    }

    /// A dictionary file that cannot be read leaves the entries there are (ISSUES.md I-296).
    #[test]
    fn a_dictionary_that_cannot_be_read_replaces_nothing() {
        let directory = std::env::temp_dir().join(format!("laprdus-unreadable-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let (good, broken) = (directory.join("good.json"), directory.join("broken.json"));
        std::fs::write(&broken, "{").unwrap();
        let entries = |a: &str, b: &str| format!(r#"{{"entries":[{{"{a}":"kvak","{b}":"žaba"}}]}}"#);
        let mut engine = zvonko();
        engine.update_params(|params| params.emoji_enabled = true);

        std::fs::write(&good, entries("grapheme", "phoneme")).unwrap();
        assert!(engine.load_dictionary_file(&good) && !engine.load_dictionary_file(&broken));
        assert_eq!(engine.preprocess("kvak", false), "žaba");
        std::fs::write(&good, entries("character", "pronunciation").replace("kvak", "§")).unwrap();
        assert!(engine.load_spelling_dictionary_file(&good) && !engine.load_spelling_dictionary_file(&broken));
        assert!(!engine.spelling.global.is_empty());
        std::fs::write(&good, entries("emoji", "text").replace("kvak", "🐸")).unwrap();
        assert!(engine.load_emoji_dictionary_file(&good) && !engine.load_emoji_dictionary_file(&broken));
        assert_eq!(engine.preprocess("🐸", false).trim(), "žaba");
        std::fs::remove_dir_all(&directory).unwrap();
    }
}

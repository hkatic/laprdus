//! The contract of the C API (`include/laprdus/laprdus_api.h`): handles,
//! null arguments, error codes, the ownership of buffers, the info
//! structures, the stream functions and the strings it hands out.
//!
//! What the engine does with text is tested through the safe API in the
//! root package (`tests/formant.rs`, `tests/recorded.rs`); here are the cases
//! of the earlier test programs that are about the boundary to C itself.
//!
//! Run with `cargo test --release -p laprdus-capi --test c_api`. The cases
//! with a recorded voice need the packed voice files: `LAPRDUS_DATA` names
//! their directory, else `data/voices` of the repository, which
//! `cargo xtask data` fills. Nothing here plays sound.

use laprdus::voice::VOICES;
use laprdus_capi::*;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

/// A directory that does not exist: formant voices must not look for files.
const NO_DATA: &str = "/nonexistent/laprdus-data";

/// `LaprdusSpellingMode` and `LaprdusNumberMode` of the header.
const LAPRDUS_SPELLING_LETTER_NAMES: c_int = 0;
const LAPRDUS_SPELLING_LETTER_SOUNDS: c_int = 1;
const LAPRDUS_NUMBER_MODE_WHOLE: c_int = 0;

/// The directory of `Josip.bin`.
fn data_dir() -> String {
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
    dir.to_string_lossy().into_owned()
}

fn c(text: &str) -> CString {
    CString::new(text).expect("text without a NUL")
}

/// A string the API handed out.
fn text(pointer: *const c_char) -> String {
    assert!(!pointer.is_null(), "a string, not NULL");
    // SAFETY: the API returns NUL-terminated strings that outlive the call.
    unsafe { CStr::from_ptr(pointer) }.to_str().expect("UTF-8").to_owned()
}

/// A string of an info structure that may be NULL.
fn optional(pointer: *const c_char) -> Option<String> {
    (!pointer.is_null()).then(|| text(pointer))
}

/// True when a is within the absolute tolerance the earlier tests used.
fn approx(a: f32, b: f32) -> bool {
    (f64::from(a) - f64::from(b)).abs() < 0.00001
}

/// An engine, destroyed when it goes out of scope.
struct Engine(LaprdusHandle);

impl Drop for Engine {
    fn drop(&mut self) {
        // SAFETY: the handle came from laprdus_create and is not used again.
        unsafe { laprdus_destroy(self.0) }
    }
}

impl Engine {
    fn new() -> Self {
        // SAFETY: no arguments.
        let handle = unsafe { laprdus_create() };
        assert!(!handle.is_null());
        Self(handle)
    }

    /// An engine with a formant voice.
    fn formant(voice: &str) -> Self {
        let engine = Self::new();
        assert_eq!(engine.set_voice(voice, NO_DATA), LAPRDUS_OK, "{voice}");
        engine
    }

    fn set_voice(&self, voice: &str, directory: &str) -> LaprdusError {
        // SAFETY: a live handle and two C strings.
        unsafe { laprdus_set_voice(self.0, c(voice).as_ptr(), c(directory).as_ptr()) }
    }

    fn voice(&self) -> String {
        // SAFETY: a live handle.
        text(unsafe { laprdus_get_current_voice(self.0) })
    }

    /// `None` is the NULL tag.
    fn set_language(&self, tag: Option<&str>) -> LaprdusError {
        let tag = tag.map(c);
        // SAFETY: a live handle and a C string or NULL.
        unsafe { laprdus_set_language(self.0, tag.as_ref().map_or(null(), |tag| tag.as_ptr())) }
    }

    fn language(&self) -> String {
        // SAFETY: a live handle.
        text(unsafe { laprdus_get_language(self.0) })
    }

    fn speaking_voice(&self) -> Option<String> {
        // SAFETY: a live handle.
        optional(unsafe { laprdus_get_speaking_voice(self.0) })
    }

    /// Takes over the audio of a synthesis call: checks the format and frees
    /// the buffer.
    fn take(count: i32, samples: *mut i16, format: &LaprdusAudioFormat) -> Vec<i16> {
        let mut audio = Vec::new();
        if count > 0 && !samples.is_null() {
            assert_eq!((format.sample_rate, format.bits_per_sample, format.channels), (22050, 16, 1));
            // SAFETY: the call returned `count` samples at `samples`.
            audio.extend_from_slice(unsafe { std::slice::from_raw_parts(samples, count as usize) });
        }
        // SAFETY: the buffer came from the API (or is NULL) and is freed once.
        unsafe { laprdus_free_buffer(samples) };
        audio
    }

    /// The audio of a text; empty when nothing was synthesized.
    fn speak(&self, text: &str) -> Vec<i16> {
        let mut samples = null_mut();
        let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
        // SAFETY: a live handle, a C string and two valid out pointers.
        let count = unsafe { laprdus_synthesize(self.0, c(text).as_ptr(), &mut samples, &mut format) };
        Self::take(count, samples, &format)
    }

    /// The audio of a text spelled; with `final_pause` false the pause after
    /// the last character is left out. Returns the count the call returned,
    /// the audio and the length of the final pause in ms.
    fn spell(&self, text: &str, final_pause: bool) -> (i32, Vec<i16>, u32) {
        let mut samples = null_mut();
        let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
        let mut pause_ms = 999;
        // SAFETY: a live handle, a C string and three valid out pointers.
        let count = unsafe {
            laprdus_synthesize_spelled_ex(
                self.0,
                c(text).as_ptr(),
                c_int::from(final_pause),
                &mut pause_ms,
                &mut samples,
                &mut format,
            )
        };
        (count, Self::take(count, samples, &format), pause_ms)
    }

    fn load_accent_lexicon_from_memory(&self, json: &str) -> LaprdusError {
        // SAFETY: a live handle and a C string (length 0: NUL-terminated).
        unsafe { laprdus_load_accent_lexicon_from_memory(self.0, c(json).as_ptr(), 0) }
    }

    fn load_accent_lexicon(&self, path: &str) -> LaprdusError {
        // SAFETY: a live handle and a C string.
        unsafe { laprdus_load_accent_lexicon(self.0, c(path).as_ptr()) }
    }

    fn accent_lexicon_report(&self) -> String {
        // SAFETY: a live handle.
        text(unsafe { laprdus_get_accent_lexicon_report(self.0) })
    }

    fn user_dictionary_report(&self) -> String {
        // SAFETY: a live handle.
        text(unsafe { laprdus_get_user_dictionary_report(self.0) })
    }

    /// True when a text and its accented spelling sound the same.
    fn same(&self, plain: &str, accented: &str) -> bool {
        self.speak(plain) == self.speak(accented)
    }
}

fn voice_info(index: u32) -> Result<LaprdusVoiceInfo, LaprdusError> {
    // SAFETY: the structure is pointers, integers and a float: all zero is a
    // valid value, and the call fills it.
    let mut info: LaprdusVoiceInfo = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer.
    match unsafe { laprdus_get_voice_info(index, &mut info) } {
        LAPRDUS_OK => Ok(info),
        error => Err(error),
    }
}

/// `None` is the NULL id.
fn voice_info_by_id(id: Option<&str>) -> Result<LaprdusVoiceInfo, LaprdusError> {
    let id = id.map(c);
    // SAFETY: as in `voice_info`.
    let mut info: LaprdusVoiceInfo = unsafe { std::mem::zeroed() };
    // SAFETY: a C string or NULL and a valid out pointer.
    match unsafe { laprdus_get_voice_info_by_id(id.as_ref().map_or(null(), |id| id.as_ptr()), &mut info) } {
        LAPRDUS_OK => Ok(info),
        error => Err(error),
    }
}

fn default_voice() -> String {
    // SAFETY: no arguments.
    text(unsafe { laprdus_get_default_voice() })
}

/// `None` stands for NULL, in and out.
fn voice_name(id: Option<&str>, language: Option<&str>) -> Option<String> {
    let (id, language) = (id.map(c), language.map(c));
    // SAFETY: C strings or NULL.
    optional(unsafe {
        laprdus_get_voice_name(
            id.as_ref().map_or(null(), |id| id.as_ptr()),
            language.as_ref().map_or(null(), |language| language.as_ptr()),
        )
    })
}

fn voice_speaks(id: Option<&str>, language: Option<&str>) -> c_int {
    let (id, language) = (id.map(c), language.map(c));
    // SAFETY: C strings or NULL.
    unsafe {
        laprdus_voice_speaks(
            id.as_ref().map_or(null(), |id| id.as_ptr()),
            language.as_ref().map_or(null(), |language| language.as_ptr()),
        )
    }
}

// =============================================================================
// The C API cases of the command-line test program
// =============================================================================

/// C API creates engine
#[test]
fn c_api_creates_engine() {
    // SAFETY: no arguments; the handle is destroyed once.
    unsafe {
        let engine = laprdus_create();
        assert!(!engine.is_null());
        laprdus_destroy(engine);
    }
}

/// C API reports version
#[test]
fn c_api_reports_version() {
    // SAFETY: no arguments.
    let version = unsafe { laprdus_get_version() };
    assert!(!version.is_null());
    assert!(!text(version).is_empty());
}

/// C API lists voices
#[test]
fn c_api_lists_voices() {
    // SAFETY: no arguments.
    let count = unsafe { laprdus_get_voice_count() };
    assert_eq!(count, 17); // 4 recorded, 3 formant, 10 singing

    let info = voice_info(0).expect("the first voice");
    assert!(!info.id.is_null());
    assert!(!info.display_name.is_null());
    assert!(!info.language_code.is_null());

    assert_eq!(default_voice(), "zvonko");
    // SAFETY: no arguments.
    assert_eq!(unsafe { laprdus_get_language_count() }, 9);
}

/// C API initializes with voice
#[test]
fn c_api_initializes_with_voice() {
    let data = data_dir();
    // A voice of Croatian (josip) and of Serbian (djedo), both recorded
    for voice in ["josip", "djedo"] {
        let engine = Engine::new();
        assert_eq!(engine.set_voice(voice, &data), LAPRDUS_OK, "{voice}");
        // SAFETY: a live handle.
        assert_ne!(unsafe { laprdus_is_initialized(engine.0) }, 0, "{voice}");
    }

    // Old id (djed) loads the renamed voice
    let engine = Engine::new();
    assert_eq!(engine.set_voice("djed", &data), LAPRDUS_OK);
    assert_eq!(engine.voice(), "djedo");

    // A voice speaks the language asked for
    let engine = Engine::new();
    assert_eq!(engine.set_voice("josip", &data), LAPRDUS_OK);
    assert_eq!(engine.language(), "hr-HR");
    assert_eq!(engine.set_language(Some("sr")), LAPRDUS_OK);
    assert_eq!(engine.language(), "sr-RS");
    assert_eq!(engine.set_language(Some("xx")), LAPRDUS_ERROR_INVALID_PARAMETER);
    assert_eq!(engine.language(), "sr-RS");
}

/// C API synthesizes text
#[test]
fn c_api_synthesizes_text() {
    let engine = Engine::new();
    assert_eq!(engine.set_voice("josip", &data_dir()), LAPRDUS_OK);

    let mut samples = null_mut();
    let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
    // SAFETY: a live handle, a C string and two valid out pointers; the
    // buffer is freed once.
    unsafe {
        let num_samples = laprdus_synthesize(engine.0, c"Dobar dan!".as_ptr(), &mut samples, &mut format);

        assert!(num_samples > 0);
        assert!(!samples.is_null());
        assert_eq!(format.sample_rate, 22050);
        assert_eq!(format.bits_per_sample, 16);
        assert_eq!(format.channels, 1);

        laprdus_free_buffer(samples);
    }
}

/// C API sets parameters
#[test]
fn c_api_sets_parameters() {
    let engine = Engine::new();
    engine.set_voice("josip", &data_dir());

    // SAFETY: a live handle and plain values throughout.
    unsafe {
        // Speed
        for speed in [0.5, 1.0, 2.0] {
            assert_eq!(laprdus_set_speed(engine.0, speed), LAPRDUS_OK);
        }
        // Pitch
        for pitch in [0.5, 1.0, 2.0] {
            assert_eq!(laprdus_set_user_pitch(engine.0, pitch), LAPRDUS_OK);
        }
        // Volume
        for volume in [0.0, 0.5, 1.0] {
            assert_eq!(laprdus_set_volume(engine.0, volume), LAPRDUS_OK);
        }
        // Pauses
        assert_eq!(laprdus_set_sentence_pause(engine.0, 100), LAPRDUS_OK);
        assert_eq!(laprdus_set_comma_pause(engine.0, 50), LAPRDUS_OK);
        assert_eq!(laprdus_set_newline_pause(engine.0, 200), LAPRDUS_OK);
        assert_eq!(laprdus_set_word_pause(engine.0, 80), LAPRDUS_OK);
        // Number mode
        assert_eq!(laprdus_set_number_mode(engine.0, LAPRDUS_NUMBER_MODE_DIGIT), LAPRDUS_OK);
        assert_eq!(laprdus_get_number_mode(engine.0), LAPRDUS_NUMBER_MODE_DIGIT);

        assert_eq!(laprdus_set_number_mode(engine.0, LAPRDUS_NUMBER_MODE_WHOLE), LAPRDUS_OK);
        assert_eq!(laprdus_get_number_mode(engine.0), LAPRDUS_NUMBER_MODE_WHOLE);
    }
}

/// The pause getters answer the pauses that are spoken
///
/// `laprdus_set_voice_params` leaves the pauses after clauses alone. Until
/// 2026-12-16 the getters answered the defaults after it while the pauses set
/// before went on being spoken, and the next pause setter then put the
/// defaults back for the other two (I-74).
#[test]
fn the_pause_getters_answer_the_pauses_that_are_spoken() {
    let text = "Dobar dan, kako ste? Dobro.\nHvala.";
    let engine = Engine::formant("zvonko");
    let params = LaprdusVoiceParams { speed: 1.0, pitch: 1.0, volume: 1.0 };
    let pauses = |engine: &Engine| {
        // SAFETY: a live handle.
        unsafe {
            (
                laprdus_get_sentence_pause(engine.0),
                laprdus_get_comma_pause(engine.0),
                laprdus_get_newline_pause(engine.0),
            )
        }
    };

    // SAFETY: a live handle and plain values.
    unsafe {
        assert_eq!(laprdus_set_comma_pause(engine.0, 500), LAPRDUS_OK);
        assert_eq!(laprdus_set_newline_pause(engine.0, 300), LAPRDUS_OK);
    }
    let spoken = engine.speak(text);
    // SAFETY: a live handle and a valid structure.
    unsafe { assert_eq!(laprdus_set_voice_params(engine.0, &params), LAPRDUS_OK) };
    assert_eq!(pauses(&engine), (100, 500, 300));
    assert!(engine.speak(text) == spoken, "the pauses that are spoken stay");

    // One pause set afterwards leaves the other two
    // SAFETY: a live handle and a plain value.
    unsafe { assert_eq!(laprdus_set_sentence_pause(engine.0, 700), LAPRDUS_OK) };
    assert_eq!(pauses(&engine), (700, 500, 300));
    let by_setters = Engine::formant("zvonko");
    // SAFETY: a live handle and plain values.
    unsafe {
        laprdus_set_sentence_pause(by_setters.0, 700);
        laprdus_set_comma_pause(by_setters.0, 500);
        laprdus_set_newline_pause(by_setters.0, 300);
    }
    assert!(engine.speak(text) == by_setters.speak(text), "the comma and the newline pause are kept");
}

/// C API handles errors gracefully
#[test]
fn c_api_handles_errors_gracefully() {
    // NULL handle
    // SAFETY: NULL is what these calls are asked to refuse.
    unsafe {
        assert_eq!(laprdus_set_speed(null_mut(), 1.0), LAPRDUS_ERROR_INVALID_HANDLE);
        assert!(laprdus_synthesize(null_mut(), c"test".as_ptr(), null_mut(), null_mut()) < 0);
    }

    // Uninitialized engine
    let engine = Engine::new();
    let mut samples = null_mut();
    let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
    // SAFETY: a live handle, a C string and two valid out pointers.
    let result = unsafe { laprdus_synthesize(engine.0, c"test".as_ptr(), &mut samples, &mut format) };
    assert!(result < 0);

    // Invalid voice
    let engine = Engine::new();
    assert_ne!(engine.set_voice("nonexistent", "/usr/share/laprdus"), LAPRDUS_OK);
}

// =============================================================================
// The registry as the info structures give it
// =============================================================================

/// Formant voices are registered
#[test]
fn formant_voices_are_registered() {
    for (id, language, lcid) in [("zvonko", "hr-HR", 0x041A), ("stojan", "sr-RS", 0x081A), ("mirsad", "bs-BA", 0x141A)]
    {
        let info = voice_info_by_id(Some(id)).expect(id);
        assert_eq!(text(info.id), id);
        assert_eq!(text(info.language_code), language);
        assert_eq!(info.language_lcid, lcid);
        assert_eq!(text(info.gender), "Male");
        assert_eq!(text(info.age), "Adult");
        assert_eq!(info.base_pitch, 1.0);
        assert!(info.base_voice_id.is_null());
        assert!(info.data_filename.is_null()); // nothing to load
    }
}

/// Existing voices keep their place in the registry
#[test]
fn existing_voices_keep_their_place_in_the_registry() {
    // The order is a SAPI5 token's rank and part of the 2.0 contract (Vlado,
    // the second voice, was removed on 2026-12-01, before any release).
    const ORDER: [(&str, &str, &str); 17] = [
        ("josip", "Josip", "hr-HR"),
        ("detence", "Detence", "hr-HR"),
        ("baba", "Baba", "hr-HR"),
        ("djedo", "Đedo", "sr-RS"),
        ("zvonko", "Zvonko", "hr-HR"),
        ("stojan", "Stojan", "sr-RS"),
        ("mirsad", "Mirsad", "bs-BA"),
        ("orguljas", "Orguljaš - Vila Velebita", "hr-HR"),
        ("dalmacija_klapa", "Dalmacija Klapa", "hr-HR"),
        ("trubac", "Trubač - Kreće se lađa francuska", "sr-RS"),
        ("harmonikas", "Harmonikaš - Kreće se lađa francuska", "sr-RS"),
        ("sevdalija", "Sevdalija - Kad ja pođoh na Bembašu", "bs-BA"),
        ("sazlija", "Sazlija - Kad ja pođoh na Bembašu", "bs-BA"),
        ("lika_velebit", "Lika Velebit", "hr-HR"),
        ("solunac", "Solunac", "sr-RS"),
        ("sarajevo_bembasa", "Sarajevo Bembaša", "bs-BA"),
        ("becarac", "Bećarac", "hr-HR"),
    ];
    // SAFETY: no arguments.
    assert_eq!(unsafe { laprdus_get_voice_count() }, 17);
    for (i, (id, name, language)) in ORDER.into_iter().enumerate() {
        let info = voice_info(i as u32).expect(id);
        assert_eq!(text(info.id), id);
        assert_eq!(text(info.display_name), name, "{id}");
        assert_eq!(text(info.language_code), language, "{id}");
        // Ids are plain ASCII; names carry no "Laprdus" prefix or language suffix
        assert!(text(info.id).chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{id}");
        assert!(!text(info.display_name).contains("Laprdus"), "{id}");
        assert!(!text(info.display_name).contains('('), "{id}");
    }

    let josip = voice_info_by_id(Some("josip")).expect("josip");
    assert_eq!(text(josip.data_filename), "Josip.bin");
}

/// Every field of every info structure is the registry's, by index and by id.
#[test]
fn voice_info_structures_agree_with_the_registry() {
    for (i, voice) in VOICES.iter().enumerate() {
        for info in [voice_info(i as u32), voice_info_by_id(Some(voice.id))] {
            let info = info.expect(voice.id);
            assert_eq!(text(info.id), voice.id);
            assert_eq!(text(info.display_name), voice.display_name, "{}", voice.id);
            assert_eq!(text(info.language_code), voice.language.code(), "{}", voice.id);
            assert_eq!(info.language_lcid, voice.language.lcid(), "{}", voice.id);
            assert_eq!(text(info.gender), voice.gender.as_str(), "{}", voice.id);
            assert_eq!(text(info.age), voice.age.as_str(), "{}", voice.id);
            assert_eq!(info.base_pitch, voice.base_pitch, "{}", voice.id);
            assert_eq!(optional(info.base_voice_id).as_deref(), voice.base_voice_id, "{}", voice.id);
            assert_eq!(optional(info.data_filename).as_deref(), voice.data_file(), "{}", voice.id);
        }
    }
    assert_eq!(voice_info(VOICES.len() as u32).err(), Some(LAPRDUS_ERROR_INVALID_PARAMETER));
    // SAFETY: a NULL out pointer is what the calls are asked to refuse.
    unsafe {
        assert_eq!(laprdus_get_voice_info(0, null_mut()), LAPRDUS_ERROR_INVALID_PARAMETER);
        assert_eq!(laprdus_get_voice_info_by_id(c"zvonko".as_ptr(), null_mut()), LAPRDUS_ERROR_INVALID_PARAMETER);
    }
}

/// Old voice ids load the renamed voices
#[test]
fn old_voice_ids_load_the_renamed_voices() {
    const ALIASES: [(&str, &str); 8] = [
        ("vlado", "josip"),
        ("djed", "djedo"),
        ("dijete", "detence"),
        ("baka", "baba"),
        ("klapa", "dalmacija_klapa"),
        ("pjevac", "lika_velebit"),
        ("pevac", "solunac"),
        ("solist", "sarajevo_bembasa"),
    ];
    let data = data_dir();
    for (old_id, id) in ALIASES {
        let info = voice_info_by_id(Some(old_id)).expect(old_id);
        assert_eq!(text(info.id), id, "{old_id}");
        // The renamed voice loads under the old id and reports the new one
        let engine = Engine::new();
        let directory = if info.data_filename.is_null() { NO_DATA } else { &data };
        assert_eq!(engine.set_voice(old_id, directory), LAPRDUS_OK, "{old_id}");
        assert_eq!(engine.voice(), id, "{old_id}");
    }

    let djedo = voice_info_by_id(Some("djed")).expect("djed");
    assert_eq!(text(djedo.id), "djedo");
    assert_eq!(text(djedo.display_name), "Đedo");
    assert_eq!(text(djedo.base_voice_id), "josip");
    assert_eq!(text(djedo.gender), "Male");
    assert_eq!(text(djedo.age), "Senior");
    assert!(voice_info_by_id(Some("no_such_voice")).is_err());
    assert!(voice_info_by_id(None).is_err());
}

/// The languages are listed and Zvonko is the default voice
#[test]
fn the_languages_are_listed_and_zvonko_is_the_default_voice() {
    assert_eq!(default_voice(), "zvonko");
    let zvonko = voice_info_by_id(Some(&default_voice())).expect("the default voice");
    assert!(zvonko.data_filename.is_null());

    // SAFETY: no arguments.
    assert_eq!(unsafe { laprdus_get_language_count() }, 9);
    const EXPECTED: [(&str, &str, u16, &str, &str); 9] = [
        ("hr-HR", "hr", 0x041A, "Croatian", "Hrvatski"),
        ("sr-RS", "sr", 0x081A, "Serbian", "Srpski"),
        ("bs-BA", "bs", 0x141A, "Bosnian", "Bosanski"),
        ("sl-SI", "sl", 0x0424, "Slovenian", "Slovenščina"),
        ("pl-PL", "pl", 0x0415, "Polish", "Polski"),
        ("es-419", "es", 0x580A, "Spanish", "Español"),
        ("en-US", "en_us", 0x0409, "English (United States)", "English (United States)"),
        ("en-GB", "en_gb", 0x0809, "English (United Kingdom)", "English (United Kingdom)"),
        ("en-AU", "en_au", 0x0C09, "English (Australia)", "English (Australia)"),
    ];
    // SAFETY: all zero is a valid value of the structure (pointers and an integer).
    let mut info: LaprdusLanguageInfo = unsafe { std::mem::zeroed() };
    for (i, (code, short_code, lcid, english, native)) in EXPECTED.into_iter().enumerate() {
        // SAFETY: a valid out pointer.
        assert_eq!(unsafe { laprdus_get_language_info(i as u32, &mut info) }, LAPRDUS_OK, "{code}");
        assert_eq!(text(info.code), code);
        assert_eq!(text(info.short_code), short_code, "{code}");
        assert_eq!(info.lcid, lcid, "{code}");
        assert_eq!(text(info.english_name), english, "{code}");
        assert_eq!(text(info.native_name), native, "{code}");
    }
    // SAFETY: an index past the end and a NULL out pointer are what the call
    // is asked to refuse.
    unsafe {
        assert_eq!(laprdus_get_language_info(9, &mut info), LAPRDUS_ERROR_INVALID_PARAMETER);
        assert_eq!(laprdus_get_language_info(0, null_mut()), LAPRDUS_ERROR_INVALID_PARAMETER);
    }

    // Every voice's native language is one of the first four: no voice is
    // natively Slovenian, Polish, Spanish or English; the formant voices speak
    // them when asked, the singing presets Slovenian and Polish
    // SAFETY: no arguments.
    for i in 0..unsafe { laprdus_get_voice_count() } {
        let code = text(voice_info(i).expect("a voice").language_code);
        assert!(["hr-HR", "sr-RS", "bs-BA", "sl-SI"].contains(&code.as_str()), "{code}");
    }
}

/// English is three languages: the region chooses the accent, English alone
/// is the user's choice, then the system's region, then American; and only
/// Michael, John and Chris speak it
#[test]
fn english_is_three_accents_and_three_voices() {
    let resolve = |tag: &str, chosen: Option<&str>, region: Option<&str>| -> Option<String> {
        let tag = CString::new(tag).unwrap();
        let chosen = chosen.map(|chosen| CString::new(chosen).unwrap());
        let region = region.map(|region| CString::new(region).unwrap());
        // SAFETY: C strings that live through the call, or NULL.
        let code = unsafe {
            laprdus_resolve_language(
                tag.as_ptr(),
                chosen.as_ref().map_or(std::ptr::null(), |chosen| chosen.as_ptr()),
                region.as_ref().map_or(std::ptr::null(), |region| region.as_ptr()),
            )
        };
        (!code.is_null()).then(|| text(code))
    };
    for (tag, chosen, region, code) in [
        ("en-US", None, None, Some("en-US")),
        ("en_GB", Some("en-AU"), Some("US"), Some("en-GB")),
        ("en-AU", Some("en-US"), Some("GB"), Some("en-AU")),
        ("en", None, None, Some("en-US")),
        ("en", Some("en-GB"), Some("AU"), Some("en-GB")),
        ("en", None, Some("AU"), Some("en-AU")),
        ("English", None, Some("gb"), Some("en-GB")),
        ("en-001", None, Some("DE"), Some("en-US")),
        ("eng", Some("hr"), None, Some("en-US")),
        ("en-NZ", Some("en-US"), None, Some("en-AU")),
        ("en-IE", None, None, Some("en-GB")),
        ("en-CA", Some("en-GB"), None, Some("en-US")),
        ("sl", Some("en-GB"), Some("AU"), Some("sl-SI")),
        ("de", Some("en-GB"), Some("AU"), None),
    ] {
        assert_eq!(resolve(tag, chosen, region).as_deref(), code, "{tag} {chosen:?} {region:?}");
    }
    // SAFETY: NULL is what the call is asked to refuse.
    assert!(unsafe { laprdus_resolve_language(std::ptr::null(), std::ptr::null(), std::ptr::null()) }.is_null());

    // One set of dictionary files for the three accents
    let dictionary = |tag: &str| -> Option<String> {
        let tag = CString::new(tag).unwrap();
        // SAFETY: a C string that lives through the call.
        let code = unsafe { laprdus_get_dictionary_code(tag.as_ptr()) };
        (!code.is_null()).then(|| text(code))
    };
    for (tag, code) in [
        ("en-US", Some("en")),
        ("en_gb", Some("en")),
        ("en-AU", Some("en")),
        ("en", Some("en")),
        ("hr", Some("hr")),
        ("sr-RS", Some("sr")),
        ("bs", Some("bs")),
        ("slv", Some("sl")),
        ("de", None),
        ("", None),
    ] {
        assert_eq!(dictionary(tag).as_deref(), code, "{tag}");
    }
    // SAFETY: NULL is what the call is asked to refuse.
    assert!(unsafe { laprdus_get_dictionary_code(std::ptr::null()) }.is_null());

    let name = |voice: &str, tag: &str| -> Option<String> {
        let (voice, tag) = (CString::new(voice).unwrap(), CString::new(tag).unwrap());
        // SAFETY: C strings that live through the call.
        let name = unsafe { laprdus_get_voice_name(voice.as_ptr(), tag.as_ptr()) };
        (!name.is_null()).then(|| text(name))
    };
    for tag in ["en-US", "en-GB", "en-AU"] {
        assert_eq!(name("zvonko", tag).as_deref(), Some("Michael"), "{tag}");
        assert_eq!(name("stojan", tag).as_deref(), Some("John"), "{tag}");
        assert_eq!(name("mirsad", tag).as_deref(), Some("Chris"), "{tag}");
        for voice in ["josip", "detence", "baba", "djedo", "orguljas", "dalmacija_klapa", "becarac", "solunac"] {
            assert_eq!(name(voice, tag), None, "{voice} {tag}");
        }
    }

    // The language set changes what is said: the same digits, three readings
    let engine = Engine::formant("zvonko");
    let mut heard = Vec::new();
    for tag in ["hr", "en-US", "en-GB", "en-AU"] {
        assert_eq!(engine.set_language(Some(tag)), LAPRDUS_OK, "{tag}");
        heard.push(engine.speak("The car is hard to start: 105."));
    }
    for (i, first) in heard.iter().enumerate() {
        assert!(!first.is_empty());
        for second in &heard[i + 1..] {
            assert!(first != second);
        }
    }
    // A recorded voice does not speak English: Michael speaks for it
    let engine = Engine::new();
    assert_eq!(engine.set_voice("josip", &data_dir()), LAPRDUS_OK);
    assert_eq!(engine.set_language(Some("en-GB")), LAPRDUS_OK);
    assert_eq!(engine.voice(), "josip");
    // SAFETY: a live handle.
    assert_eq!(text(unsafe { laprdus_get_speaking_voice(engine.0) }), "zvonko");
}

// =============================================================================
// Languages by tag
// =============================================================================

/// The language is chosen apart from the voice: the tags a host may pass
#[test]
fn the_language_is_chosen_by_a_tag() {
    let engine = Engine::formant("zvonko");
    assert_eq!(engine.language(), "hr-HR");
    assert_eq!(engine.set_language(Some("bs")), LAPRDUS_OK);
    let zvonko_bosnian = engine.speak("2000");
    assert!(!zvonko_bosnian.is_empty());

    // Tags in other spellings; an unknown one is refused and changes nothing
    for tag in ["HR", "hr-HR", "hr_HR", "hrv", "Croatian", "hrvatski"] {
        assert_eq!(engine.set_language(Some("sr")), LAPRDUS_OK, "{tag}");
        assert_eq!(engine.set_language(Some(tag)), LAPRDUS_OK, "{tag}");
        assert_eq!(engine.language(), "hr-HR", "{tag}");
    }
    for (tags, code) in [
        (&["SR", "sr-RS", "sr_RS", "srp", "sr-Latn-RS", "Serbian", "srpski"][..], "sr-RS"),
        (&["BS", "bs-BA", "bs_BA", "bos", "Bosnian", "bosanski"][..], "bs-BA"),
        (&["sl", "sl-SI", "SL_si", "slv", "Slovenian", "Slovene", "slovenščina"][..], "sl-SI"),
        (&["pl", "pl-PL", "PL_pl", "pol", "Polish", "polski"][..], "pl-PL"),
    ] {
        for tag in tags {
            assert_eq!(engine.set_language(Some(tag)), LAPRDUS_OK, "{tag}");
            assert_eq!(engine.language(), code, "{tag}");
        }
    }
    assert_eq!(engine.set_language(Some("bs")), LAPRDUS_OK);
    assert_eq!(engine.set_language(Some("de")), LAPRDUS_ERROR_INVALID_PARAMETER);
    assert_eq!(engine.set_language(Some("french")), LAPRDUS_ERROR_INVALID_PARAMETER);
    assert_eq!(engine.language(), "bs-BA");
    assert!(engine.speak("2000") == zvonko_bosnian);
    // SAFETY: a NULL handle is what the calls are asked to refuse.
    unsafe {
        assert_eq!(laprdus_set_language(null_mut(), c"hr".as_ptr()), LAPRDUS_ERROR_INVALID_HANDLE);
        assert!(laprdus_get_language(null_mut()).is_null());
    }
}

/// The maintainer's request of 2026-12-01: the formant voices are named in
/// each language (in Polish Janusz, Franciszek, Piotr), the recorded voices
/// speak Croatian, Serbian and Bosnian.
#[test]
fn a_voice_has_a_name_in_each_language_it_speaks() {
    for (id, names) in [
        ("zvonko", ["Zvonko", "Milorad", "Senad", "Boštjan", "Janusz", "Mateo"]),
        ("stojan", ["Krešimir", "Stojan", "Enes", "Matjaž", "Franciszek", "Gabriel"]),
        ("mirsad", ["Ante", "Aleksandar", "Mirsad", "Jernej", "Piotr", "Rafael"]),
    ] {
        for (tag, name) in ["hr", "sr-RS", "bosanski", "sl", "polski", "es-419"].into_iter().zip(names) {
            assert_eq!(voice_name(Some(id), Some(tag)).as_deref(), Some(name), "{id} {tag}");
            assert_eq!(voice_speaks(Some(id), Some(tag)), 1, "{id} {tag}");
        }
    }
    // The native name for NULL or "", as LaprdusVoiceInfo.display_name
    assert_eq!(voice_name(Some("stojan"), None).as_deref(), Some("Stojan"));
    assert_eq!(voice_name(Some("mirsad"), Some("")).as_deref(), Some("Mirsad"));
    // The recorded voices: one name, and not in Slovenian or Polish; old ids
    // are accepted
    for id in ["josip", "vlado", "detence", "baba", "djed"] {
        assert_eq!(voice_speaks(Some(id), Some("bs")), 1, "{id}");
        assert_eq!(voice_speaks(Some(id), Some("sl-SI")), 0, "{id}");
        assert_eq!(voice_name(Some(id), Some("sl")), None, "{id}");
        assert_eq!(voice_speaks(Some(id), Some("pl-PL")), 0, "{id}");
        assert_eq!(voice_name(Some(id), Some("pl")), None, "{id}");
    }
    assert_eq!(voice_name(Some("djed"), Some("hr")).as_deref(), Some("Đedo"));
    // The singing presets: one name, and not in Spanish
    assert_eq!(voice_name(Some("klapa"), Some("sl")).as_deref(), Some("Dalmacija Klapa"));
    assert_eq!(voice_name(Some("klapa"), Some("pl")).as_deref(), Some("Dalmacija Klapa"));
    assert_eq!(voice_speaks(Some("klapa"), Some("es-419")), 0);
    assert_eq!(voice_name(Some("klapa"), Some("es")), None);
    // Unknown voices and languages, and NULL
    assert_eq!(voice_name(Some("nobody"), Some("hr")), None);
    assert_eq!(voice_name(Some("zvonko"), Some("de")), None);
    assert_eq!(voice_name(None, Some("hr")), None);
    for (id, tag) in
        [(None, Some("hr")), (Some("zvonko"), None), (Some("nobody"), Some("hr")), (Some("zvonko"), Some("xx"))]
    {
        assert_eq!(voice_speaks(id, tag), LAPRDUS_ERROR_INVALID_PARAMETER, "{id:?} {tag:?}");
    }
}

/// A recorded voice keeps its place in a language it does not speak:
/// Zvonko speaks for it, and it speaks again with a language it speaks.
#[test]
fn zvonko_speaks_for_a_voice_in_a_language_it_does_not_speak() {
    let text = "Dober dan, kako ste?";
    let zvonko = Engine::formant("zvonko");
    assert_eq!(zvonko.set_language(Some("sl")), LAPRDUS_OK);
    let slovenian = zvonko.speak(text);
    assert!(!slovenian.is_empty());

    let josip = Engine::new();
    assert_eq!(josip.set_voice("josip", &data_dir()), LAPRDUS_OK);
    let croatian = josip.speak(text);
    assert_eq!(josip.speaking_voice().as_deref(), Some("josip"));
    assert_eq!(josip.set_language(Some("sl")), LAPRDUS_OK);
    assert_eq!((josip.voice(), josip.language()), ("josip".to_owned(), "sl-SI".to_owned()));
    assert_eq!(josip.speaking_voice().as_deref(), Some("zvonko"));
    assert!(josip.speak(text) == slovenian);
    assert_eq!(josip.set_language(Some("hr")), LAPRDUS_OK);
    assert_eq!(josip.speaking_voice().as_deref(), Some("josip"));
    assert!(josip.speak(text) == croatian);
    // And in Polish
    let polish_text = "Dzień dobry, jak się masz?";
    assert_eq!(zvonko.set_language(Some("pl")), LAPRDUS_OK);
    let polish = zvonko.speak(polish_text);
    assert_eq!(josip.set_language(Some("pl")), LAPRDUS_OK);
    assert_eq!(josip.speaking_voice().as_deref(), Some("zvonko"));
    assert!(!polish.is_empty() && josip.speak(polish_text) == polish);
    // SAFETY: a NULL handle is what the call is asked to refuse.
    assert!(unsafe { laprdus_get_speaking_voice(null_mut()) }.is_null());
    assert_eq!(Engine::new().speaking_voice(), None);
}

/// A chosen language stays across voice changes until it is cleared: NULL
/// and the empty tag
#[test]
fn a_null_or_empty_tag_returns_to_the_native_language() {
    let engine = Engine::formant("zvonko");
    assert_eq!(engine.set_language(Some("sr")), LAPRDUS_OK);

    // Mirsad, whose own language is Bosnian, keeps speaking Serbian
    assert_eq!(engine.set_voice("mirsad", NO_DATA), LAPRDUS_OK);
    assert_eq!(engine.voice(), "mirsad");
    assert_eq!(engine.language(), "sr-RS");

    // NULL returns to the voice's native language, now and after later changes
    assert_eq!(engine.set_language(None), LAPRDUS_OK);
    assert_eq!(engine.language(), "bs-BA");
    assert_eq!(engine.set_voice("zvonko", NO_DATA), LAPRDUS_OK);
    assert_eq!(engine.language(), "hr-HR");
    assert_eq!(engine.set_voice("stojan", NO_DATA), LAPRDUS_OK);
    assert_eq!(engine.language(), "sr-RS");

    // An empty tag means the same as NULL
    assert_eq!(engine.set_language(Some("bs")), LAPRDUS_OK);
    assert_eq!(engine.set_language(Some("")), LAPRDUS_OK);
    assert_eq!(engine.language(), "sr-RS");

    // A language chosen before the first voice applies to it
    let fresh = Engine::new();
    assert_eq!(fresh.set_language(Some("bs")), LAPRDUS_OK);
    assert_eq!(fresh.set_voice("zvonko", NO_DATA), LAPRDUS_OK);
    assert_eq!(fresh.language(), "bs-BA");

    // The singing presets follow the language too
    assert_eq!(fresh.set_voice("dalmacija_klapa", NO_DATA), LAPRDUS_OK);
    assert_eq!(fresh.language(), "bs-BA");
    assert_eq!(fresh.set_language(None), LAPRDUS_OK);
    assert_eq!(fresh.language(), "hr-HR");
}

// =============================================================================
// Parameters without a handle, and from the user's settings
// =============================================================================

/// What the getters answer without a handle, and the clamps of the setters
#[test]
fn getters_answer_the_defaults_without_a_handle() {
    let engine = Engine::formant("zvonko");
    // SAFETY: a live or a NULL handle and plain values.
    unsafe {
        assert_eq!(laprdus_get_head_size(engine.0), 50);
        assert_eq!(laprdus_get_breathiness(engine.0), 50);
        assert_eq!(laprdus_get_roughness(engine.0), 50);
        assert_eq!(laprdus_get_brightness(engine.0), 50);
        let tone = |handle| (laprdus_get_bass(handle), laprdus_get_mid(handle), laprdus_get_treble(handle));
        assert_eq!(tone(engine.0), (50, 50, 50));
        assert_eq!(laprdus_get_head_size(null_mut()), 50);
        // The volume boost, a switch until 2026-12-31
        assert_eq!((laprdus_get_volume_boost(engine.0), laprdus_get_volume_boost(null_mut())), (50, 50));
        for (value, expected) in [(75, 75), (0, 0), (140, 100), (-5, 0)] {
            assert_eq!(laprdus_set_volume_boost(engine.0, value), LAPRDUS_OK);
            assert_eq!(laprdus_get_volume_boost(engine.0), expected);
        }
        assert_eq!(tone(null_mut()), (50, 50, 50));
        // Bass, midrange and treble are clamped to 0-100
        assert_eq!(laprdus_set_bass(engine.0, 140), LAPRDUS_OK);
        assert_eq!(laprdus_set_mid(engine.0, 120), LAPRDUS_OK);
        assert_eq!(laprdus_set_treble(engine.0, -5), LAPRDUS_OK);
        assert_eq!(tone(engine.0), (100, 100, 0));
        assert_eq!(laprdus_set_mid(engine.0, 35), LAPRDUS_OK);
        assert_eq!(laprdus_get_mid(engine.0), 35);
        assert_eq!(laprdus_set_bass(null_mut(), 60), LAPRDUS_ERROR_INVALID_HANDLE);
        assert_eq!(laprdus_set_mid(null_mut(), 60), LAPRDUS_ERROR_INVALID_HANDLE);

        // Out-of-range values are clamped; no handle reads as the normal rate.
        assert_eq!(laprdus_set_speed(engine.0, 9.0), LAPRDUS_OK);
        assert!(approx(laprdus_get_speed(engine.0), 4.0));
        assert!(approx(laprdus_get_speed(null_mut()), 1.0));
        assert!(approx(laprdus_get_user_pitch(null_mut()), 1.0));
    }
}

/// Nominal words per minute are known for every voice
#[test]
fn nominal_words_per_minute_are_known_for_every_voice() {
    // SAFETY: a C string or NULL.
    let wpm = |id: &CStr| unsafe { laprdus_get_nominal_wpm(id.as_ptr()) };
    assert!(approx(wpm(c"zvonko"), 175.0));
    // SAFETY: NULL stands for the default voice.
    assert!(approx(unsafe { laprdus_get_nominal_wpm(null()) }, 175.0));
    assert!(wpm(c"stojan") > wpm(c"mirsad"));
    assert!(wpm(c"josip") > 0.0);
    assert!(wpm(c"djedo") > 0.0);
    assert_eq!(wpm(c"djed"), wpm(c"djedo")); // old id
    assert_eq!(wpm(c"nobody"), 0.0);
}

/// A settings.json of version 1.0 keeps its meaning
#[test]
fn a_settings_json_of_version_1_0_keeps_its_meaning() {
    // Version 1.0 ignored an unforced speed and pitch and had an inflection
    // switch that no settings screen shows any more; reading such a file
    // must not change the rate or leave the voice monotone for good.
    let dir = std::env::temp_dir().join(format!("laprdus_test_settings_{}", std::process::id()));
    let laprdus_dir = dir.join("Laprdus");
    std::fs::create_dir_all(&laprdus_dir).expect("a temporary configuration directory");
    // The variable the configuration directory is found by.
    let variable = if cfg!(windows) { "APPDATA" } else { "XDG_CONFIG_HOME" };
    let saved = std::env::var_os(variable);
    // SAFETY: this is the only test of this program that reads the user's
    // configuration, so no other thread reads or writes this variable while
    // it is changed here.
    unsafe { std::env::set_var(variable, &dir) };

    let load = |json: &str| {
        std::fs::write(laprdus_dir.join("settings.json"), json).expect("settings.json");
        let engine = Engine::formant("zvonko");
        // SAFETY: a live handle.
        assert_eq!(unsafe { laprdus_load_user_config(engine.0) }, LAPRDUS_OK);
        engine
    };
    let values = |engine: &Engine| {
        // SAFETY: a live handle.
        unsafe {
            [laprdus_get_speed(engine.0), laprdus_get_user_pitch(engine.0), laprdus_get_inflection_level(engine.0)]
        }
    };

    let v1 = values(&load(
        r#"{ "version": "1.0",
        "speech": { "speed": 1.6, "pitch": 1.3, "volume": 1, "inflection": false },
        "force": { "speed": false, "pitch": false, "volume": false } }"#,
    ));
    assert!(approx(v1[0], 1.0));
    assert!(approx(v1[1], 1.0));
    // The 1.0 switch controlled another effect; it does not set the level
    assert!(approx(v1[2], 0.5));

    let forced = values(&load(
        r#"{ "version": "1.0",
        "speech": { "speed": 1.6, "pitch": 1.3, "volume": 1, "inflection": true },
        "force": { "speed": true, "pitch": true, "volume": false } }"#,
    ));
    assert!(approx(forced[0], 1.6));
    assert!(approx(forced[1], 1.3));
    assert!(approx(forced[2], 0.5));

    let v2 = values(&load(
        r#"{ "version": "2.0",
        "speech": { "speed": 1.6, "pitch": 1.3, "volume": 1,
                    "inflection_level": 0.7, "acceleration": 1 },
        "force": { "speed": false, "pitch": false, "volume": false } }"#,
    ));
    assert!(approx(v2[0], 1.6));
    assert!(approx(v2[1], 1.3));
    assert!(approx(v2[2], 0.7));

    // The voice quality keys (November 2026): read as integers, clamped to
    // 0-100, 50 when a file lacks them (v2 above has none).
    let engine = load(
        r#"{ "version": "2.0",
            "speech": { "speed": 1, "pitch": 1, "volume": 1, "inflection_level": 0.5,
                        "acceleration": 1, "head_size": 20, "breathiness": 140,
                        "roughness": 0, "brightness": 70.6, "bass": 30, "mid": 65,
                        "treble": 80 } }"#,
    );
    // SAFETY: a live handle.
    unsafe {
        assert_eq!(laprdus_get_head_size(engine.0), 20);
        assert_eq!(laprdus_get_breathiness(engine.0), 100);
        assert_eq!(laprdus_get_roughness(engine.0), 0);
        assert_eq!(laprdus_get_brightness(engine.0), 71);
        assert_eq!((laprdus_get_bass(engine.0), laprdus_get_mid(engine.0), laprdus_get_treble(engine.0)), (30, 65, 80));
    }

    // The pauses of settings.json are the voice's: the sentence and comma
    // pauses were applied by the setters only, and a host that applied the
    // file the engine's way (SAPI5, Speech Dispatcher) had the defaults
    let text = "Dobar dan, kako ste? Dobro.";
    let paused = load(r#"{ "pauses": { "sentence": 700, "comma": 400, "newline": 300 } }"#);
    let by_setters = Engine::formant("zvonko");
    // SAFETY: a live handle.
    unsafe {
        assert_eq!((laprdus_get_sentence_pause(paused.0), laprdus_get_comma_pause(paused.0)), (700, 400));
        laprdus_set_sentence_pause(by_setters.0, 700);
        laprdus_set_comma_pause(by_setters.0, 400);
        laprdus_set_newline_pause(by_setters.0, 300);
    }
    assert!(paused.speak(text) == by_setters.speak(text));
    assert!(paused.speak(text).len() > Engine::formant("zvonko").speak(text).len() + 11025);

    // The user's pronunciation entries go on top of the bundled ones, also
    // after a second call (that it adds no second copy, the engine's own
    // tests check)
    std::fs::write(laprdus_dir.join("user.json"), r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}]}"#)
        .expect("user.json");
    let bundled = c(r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Lapardus"}]}"#);
    let engine = Engine::formant("zvonko");
    // SAFETY: a live handle and a C string of that length.
    unsafe {
        assert_eq!(
            laprdus_load_dictionary_from_memory(engine.0, bundled.as_ptr(), bundled.as_bytes().len()),
            LAPRDUS_OK
        );
        assert_eq!(laprdus_load_user_config(engine.0), LAPRDUS_OK);
        assert_eq!(laprdus_load_user_config(engine.0), LAPRDUS_OK);
    }
    assert!(engine.speak("Laprdus Biokovo") == Engine::formant("zvonko").speak("Lapardus Bijokovo"));
    let _ = std::fs::remove_file(laprdus_dir.join("user.json"));

    // SAFETY: as above.
    unsafe {
        match saved {
            Some(value) => std::env::set_var(variable, value),
            None => std::env::remove_var(variable),
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// =============================================================================
// Spelling
// =============================================================================

/// Spelling mode works with formant voices
#[test]
fn spelling_mode_works_with_formant_voices() {
    let engine = Engine::formant("zvonko");

    let mut samples = null_mut();
    let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
    // SAFETY: a live handle, a C string and two valid out pointers; the
    // buffer is freed once.
    unsafe {
        let count = laprdus_synthesize_spelled(engine.0, c"abc".as_ptr(), &mut samples, &mut format);
        assert!(count > 0);
        assert!(!samples.is_null());
        laprdus_free_buffer(samples);
    }
}

/// Polish is spelled by the names of its letters in both spelling modes, so
/// the settings screens ask which languages may be spelled by their sounds
#[test]
fn only_a_phonemic_spelling_is_spelled_by_sounds() {
    let spells_by_sound = |tag: Option<&str>| {
        let tag = tag.map(c);
        // SAFETY: a C string or NULL.
        unsafe { laprdus_language_spells_by_sound(tag.as_ref().map_or(null(), |tag| tag.as_ptr())) }
    };
    for tag in ["hr", "sr-Latn-RS", "bs_BA", "sl", "Slovenian"] {
        assert_eq!(spells_by_sound(Some(tag)), 1, "{tag}");
    }
    for tag in ["pl", "pl-PL", "pol", "polski", "es-419", "en", "en-GB", "en_au", "English"] {
        assert_eq!(spells_by_sound(Some(tag)), 0, "{tag}");
    }
    for tag in [None, Some(""), Some("klingon")] {
        assert_eq!(spells_by_sound(tag), LAPRDUS_ERROR_INVALID_PARAMETER, "{tag:?}");
    }

    // In Polish a letter spelled by its sound is its name, as by names
    let spell = |language: &CStr, mode: c_int| {
        let engine = Engine::formant("zvonko");
        let mut samples = null_mut();
        let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
        // SAFETY: a live handle, C strings and two valid out pointers; the
        // buffer is copied and freed once.
        unsafe {
            assert_eq!(laprdus_set_language(engine.0, language.as_ptr()), LAPRDUS_OK);
            assert_eq!(laprdus_set_spelling_mode(engine.0, mode), LAPRDUS_OK);
            let count = laprdus_synthesize_spelled(engine.0, c"z".as_ptr(), &mut samples, &mut format);
            assert!(count > 0);
            let audio = std::slice::from_raw_parts(samples, count as usize).to_vec();
            laprdus_free_buffer(samples);
            // The mode set is kept, whatever the language does with it
            assert_eq!(laprdus_get_spelling_mode(engine.0), mode);
            audio
        }
    };
    assert_eq!(spell(c"pl", LAPRDUS_SPELLING_LETTER_SOUNDS), spell(c"pl", LAPRDUS_SPELLING_LETTER_NAMES));
    assert_ne!(spell(c"hr", LAPRDUS_SPELLING_LETTER_SOUNDS), spell(c"hr", LAPRDUS_SPELLING_LETTER_NAMES));
}

/// A host may leave the final silence of spelled text out and get its length
#[test]
fn spelled_text_may_leave_its_final_pause_to_the_host() {
    let engine = Engine::formant("zvonko");
    // SAFETY: a live handle and plain values.
    unsafe {
        assert_eq!(laprdus_add_spelling_entry(engine.0, c"*".as_ptr(), c"moja zvjezdica".as_ptr()), LAPRDUS_OK);
        assert_eq!(laprdus_set_spelling_pause(engine.0, 0), LAPRDUS_OK);
    }
    for mode in [LAPRDUS_SPELLING_LETTER_NAMES, LAPRDUS_SPELLING_LETTER_SOUNDS] {
        // SAFETY: a live handle and plain values.
        unsafe { assert_eq!(laprdus_set_spelling_mode(engine.0, mode), LAPRDUS_OK) };
        for character in ["b", "Č", "7", "*"] {
            // SAFETY: as above.
            unsafe { assert_eq!(laprdus_set_spelling_speed(engine.0, 100), LAPRDUS_OK) };
            let (count, full, _) = engine.spell(character, true);
            assert!(count > 0, "mode {mode}, character {character}");
            for speed in [50, 20, 0] {
                let context = format!("mode {mode}, character {character}, spelling speed {speed}");
                // SAFETY: as above.
                unsafe { assert_eq!(laprdus_set_spelling_speed(engine.0, speed), LAPRDUS_OK) };
                let (spaced_count, spaced, closed_pause_ms) = engine.spell(character, true);
                assert!(spaced.len() > full.len(), "{context}");
                let added = (spaced.len() - full.len()) as f64;

                let (count, open, final_pause_ms) = engine.spell(character, false);
                assert!(count > 0, "{context}");
                assert!(open == full, "{context}");
                assert_eq!(final_pause_ms, (added * 1000.0 / 22050.0).round() as u32, "{context}");
                assert_eq!(spaced_count as usize, spaced.len(), "{context}");
                assert_eq!(closed_pause_ms, final_pause_ms, "{context}");

                // The length of the pause is optional
                let mut samples = null_mut();
                let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
                // SAFETY: a live handle, a C string, a NULL the call accepts
                // and two valid out pointers; the buffer is freed once.
                unsafe {
                    let count = laprdus_synthesize_spelled_ex(
                        engine.0,
                        c(character).as_ptr(),
                        0,
                        null_mut(),
                        &mut samples,
                        &mut format,
                    );
                    assert_eq!(count as usize, full.len(), "{context}");
                    laprdus_free_buffer(samples);
                }
            }
        }
    }
}

// =============================================================================
// Streams
// =============================================================================

/// Reads a stream to its end in pieces of 1024 samples, as the formant test
/// program did.
fn read_stream(engine: &Engine, text: &str) -> Vec<i16> {
    // SAFETY: a live handle and a C string; the stream is read into a buffer
    // of the size given and destroyed once.
    unsafe {
        let stream = laprdus_stream_begin(engine.0, c(text).as_ptr());
        assert!(!stream.is_null());
        let mut streamed = Vec::new();
        let mut buffer = [0i16; 1024];
        let mut guard = 0;
        while guard < 100_000 && laprdus_stream_is_complete(stream) == 0 {
            let got = laprdus_stream_read(stream, buffer.as_mut_ptr(), 1024);
            if got <= 0 {
                break;
            }
            streamed.extend_from_slice(&buffer[..got as usize]);
            guard += 1;
        }
        laprdus_stream_destroy(stream);
        streamed
    }
}

/// Streaming API works with formant voices
#[test]
fn streaming_api_works_with_formant_voices() {
    let engine = Engine::formant("stojan");

    let whole = engine.speak("Dobar dan. Kako ste?");
    assert!(!whole.is_empty());
    assert!(read_stream(&engine, "Dobar dan. Kako ste?") == whole);
}

/// A capital letter announced by a screen reader is spelled: the streaming
/// API gives the same samples
#[test]
fn a_capital_letter_announcement_streams_the_same_samples() {
    let engine = Engine::formant("zvonko");
    // SAFETY: a live handle and a plain value.
    unsafe { assert_eq!(laprdus_set_spelling_mode(engine.0, LAPRDUS_SPELLING_LETTER_SOUNDS), LAPRDUS_OK) };
    let streamed = read_stream(&engine, "veliko N");
    assert!(!streamed.is_empty());
    assert!(streamed == engine.speak("veliko N"));
}

/// What a callback of `laprdus_synthesize_streaming` is given, and when it
/// asks to stop.
struct Heard {
    audio: Vec<i16>,
    calls: usize,
    stop_after: usize,
}

unsafe extern "system" fn hear(samples: *const i16, count: usize, user_data: *mut c_void) -> c_int {
    // SAFETY: `user_data` is the `Heard` the test passed, and the samples are
    // valid during the call.
    let heard = unsafe { &mut *user_data.cast::<Heard>() };
    heard.audio.extend_from_slice(unsafe { std::slice::from_raw_parts(samples, count) });
    heard.calls += 1;
    c_int::from(heard.calls >= heard.stop_after)
}

/// The callback synthesis hands over the same audio clause by clause, and
/// stops when the callback or laprdus_cancel says so
#[test]
fn the_callback_synthesis_streams_and_can_be_stopped() {
    let engine = Engine::formant("zvonko");
    let text = "Prva rečenica. Druga rečenica. Treća rečenica.";
    let whole = engine.speak(text);
    assert!(!whole.is_empty());
    let stream = |heard: &mut Heard, text: &str, chunk_ms: u32| {
        // SAFETY: a live handle, a C string, and a callback with its data,
        // which outlives the call.
        unsafe {
            laprdus_synthesize_streaming(
                engine.0,
                c(text).as_ptr(),
                chunk_ms,
                Some(hear),
                std::ptr::from_mut(heard).cast(),
            )
        }
    };

    for chunk_ms in [0, 46] {
        let mut heard = Heard { audio: Vec::new(), calls: 0, stop_after: usize::MAX };
        assert_eq!(stream(&mut heard, text, chunk_ms), whole.len() as i32);
        assert!(heard.audio == whole, "chunks of {chunk_ms} ms");
        assert!(heard.calls >= 3);
    }

    // The callback stops it after the first clause
    let mut heard = Heard { audio: Vec::new(), calls: 0, stop_after: 1 };
    assert_eq!(stream(&mut heard, text, 0), LAPRDUS_ERROR_CANCELLED);
    assert_eq!(heard.calls, 1);
    assert!(whole.starts_with(&heard.audio) && heard.audio.len() < whole.len());

    // No callback, no handle
    // SAFETY: a NULL callback and a NULL handle are refused.
    unsafe {
        let text = c(text);
        assert_eq!(
            laprdus_synthesize_streaming(engine.0, text.as_ptr(), 0, None, null_mut()),
            LAPRDUS_ERROR_INVALID_PARAMETER
        );
        assert_eq!(
            laprdus_synthesize_streaming(null_mut(), text.as_ptr(), 0, Some(hear), null_mut()),
            LAPRDUS_ERROR_INVALID_HANDLE
        );
        laprdus_cancel(null_mut());
    }

    // laprdus_cancel from another thread, in the middle of a long text
    let long = "Ovo je jedna duga rečenica bez kraja i konca koja se ponavlja ".repeat(300);
    let finished = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopper = {
        let (handle, finished) = (engine.0 as usize, finished.clone());
        std::thread::spawn(move || {
            while !finished.load(std::sync::atomic::Ordering::Relaxed) {
                // SAFETY: the handle is alive until the thread is joined;
                // laprdus_cancel may be called from another thread.
                unsafe { laprdus_cancel(handle as LaprdusHandle) };
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        })
    };
    let mut samples = null_mut();
    let mut format = LaprdusAudioFormat { sample_rate: 0, bits_per_sample: 0, channels: 0 };
    // SAFETY: a live handle, a C string and two valid out pointers.
    let count = unsafe { laprdus_synthesize(engine.0, c(&long).as_ptr(), &mut samples, &mut format) };
    finished.store(true, std::sync::atomic::Ordering::Relaxed);
    stopper.join().expect("the stopping thread");
    assert_eq!(count, LAPRDUS_ERROR_CANCELLED);
    assert!(samples.is_null());

    // A stop before a synthesis stops nothing, and the next one is whole
    // SAFETY: a live handle.
    unsafe { laprdus_cancel(engine.0) };
    assert!(engine.speak(text) == whole);
}

/// The audio of `laprdus_synthesize_streaming_ex`, or its error.
fn stream_ex(engine: &Engine, text: &str, flags: u32) -> Result<Vec<i16>, i32> {
    let mut heard = Heard { audio: Vec::new(), calls: 0, stop_after: usize::MAX };
    let data = std::ptr::from_mut(&mut heard).cast();
    // SAFETY: a live handle, a C string, and a callback with its data, which
    // outlives the call.
    let count = unsafe { laprdus_synthesize_streaming_ex(engine.0, c(text).as_ptr(), flags, 0, Some(hear), data) };
    if count < 0 { Err(count) } else { Ok(heard.audio) }
}

/// A `<speak>` document is SSML by itself, plain text when the host says so
#[test]
fn a_host_may_say_what_its_text_is() {
    let engine = Engine::formant("zvonko");
    let text = engine.speak("Dobar dan.");
    let document = "<speak>Dobar dan.</speak>";
    assert!(engine.speak(document) == text);
    assert!(stream_ex(&engine, document, LAPRDUS_TEXT_AUTO).unwrap() == text);
    assert!(stream_ex(&engine, document, LAPRDUS_TEXT_SSML).unwrap() == text);
    assert!(stream_ex(&engine, "Dobar <mark name='1'/>dan.", LAPRDUS_TEXT_SSML).unwrap() == text);
    assert!(stream_ex(&engine, document, LAPRDUS_TEXT_PLAIN).unwrap().len() > 2 * text.len());
    assert_eq!(
        stream_ex(&engine, document, LAPRDUS_TEXT_PLAIN | LAPRDUS_TEXT_SSML),
        Err(LAPRDUS_ERROR_INVALID_PARAMETER)
    );

    // The user's own rate overrules the document's
    let slow = "<speak><prosody rate=\"50%\">Dobar dan.</prosody></speak>";
    assert!(engine.speak(slow).len() > text.len() * 3 / 2);
    // SAFETY: a live handle, and NULL, which is refused.
    unsafe {
        assert_eq!(laprdus_set_host_locks(engine.0, 1, 0, 0, 0), LAPRDUS_OK);
        assert_eq!(laprdus_set_host_locks(null_mut(), 1, 0, 0, 0), LAPRDUS_ERROR_INVALID_HANDLE);
    }
    assert!(engine.speak(slow) == text);
}

/// Voice tags are text until they are switched on, and hold for one utterance
#[test]
fn the_pause_between_words_has_a_setter() {
    let text = "Danas sam vidio more.";
    let engine = Engine::formant("zvonko");
    let plain = engine.speak(text);
    let params = LaprdusVoiceParams { speed: 1.0, pitch: 1.0, volume: 1.0 };
    // SAFETY: a live handle or a null one, a valid structure and plain values.
    unsafe {
        assert_eq!(laprdus_get_word_pause(engine.0), 0);
        assert_eq!(laprdus_set_word_pause(engine.0, 300), LAPRDUS_OK);
        assert_eq!(laprdus_get_word_pause(engine.0), 300);
        // Three pauses of 300 ms, less what words said together share
        let paused = engine.speak(text);
        assert!(paused.len() > plain.len() + 3 * 5500, "{} and {}", paused.len(), plain.len());
        // Every pause but the spelling one outlives the other parameters
        assert_eq!(laprdus_set_voice_params(engine.0, &params), LAPRDUS_OK);
        assert_eq!(laprdus_get_word_pause(engine.0), 300);
        // A silence the host plays between two texts is not added to
        let next = LAPRDUS_TEXT_PLAIN | LAPRDUS_TEXT_CONTINUES;
        let alone = stream_ex(&engine, "more", LAPRDUS_TEXT_PLAIN).unwrap();
        assert_eq!(stream_ex(&engine, "more", next).unwrap().len(), alone.len() + 6615);
        assert_eq!(laprdus_note_host_pause(engine.0, -1), LAPRDUS_OK);
        assert!(stream_ex(&engine, "more", next).unwrap() == alone);
        assert_eq!(laprdus_note_host_pause(engine.0, 200), LAPRDUS_OK);
        assert_eq!(stream_ex(&engine, "more", next).unwrap().len(), alone.len() + 2205);
        assert_eq!(laprdus_note_host_pause(null_mut(), -1), LAPRDUS_ERROR_INVALID_HANDLE);
        assert_eq!(laprdus_set_word_pause(engine.0, 9999), LAPRDUS_OK);
        assert_eq!(laprdus_get_word_pause(engine.0), 2000);
        assert_eq!(laprdus_set_word_pause(engine.0, 0), LAPRDUS_OK);
        assert!(engine.speak(text) == plain);
        assert_eq!(laprdus_get_word_pause(null_mut()), 0);
        assert_eq!(laprdus_set_word_pause(null_mut(), 100), LAPRDUS_ERROR_INVALID_HANDLE);
    }
}

#[test]
fn voice_tags_have_a_switch() {
    let engine = Engine::formant("zvonko");
    let text = engine.speak("Dobar dan.");
    let tagged = "`vs75 Dobar dan.";
    let read_out = engine.speak(tagged);
    assert!(read_out.len() > text.len());
    // SAFETY: a live handle, and NULL, which is refused.
    unsafe {
        assert_eq!(laprdus_get_voice_tags(engine.0), 0);
        assert_eq!(laprdus_set_voice_tags(engine.0, 1), LAPRDUS_OK);
        assert_eq!(laprdus_get_voice_tags(engine.0), 1);
        assert_eq!(laprdus_get_voice_tags(null_mut()), 0);
        assert_eq!(laprdus_set_voice_tags(null_mut(), 1), LAPRDUS_ERROR_INVALID_HANDLE);
    }
    let fast = engine.speak(tagged);
    assert!(fast.len() < text.len());
    assert!(stream_ex(&engine, "Dobar dan.", LAPRDUS_TEXT_PLAIN | LAPRDUS_TEXT_CONTINUES).unwrap() == fast);
    assert!(engine.speak("Dobar dan.") == text);
}

/// Streaming gives the same audio as one buffer
#[test]
fn streaming_gives_the_same_audio_as_one_buffer() {
    let engine = Engine::new();
    assert_eq!(engine.set_voice("josip", &data_dir()), LAPRDUS_OK);
    let text = "Prva rečenica. Druga, s zarezom, rečenica!";
    let whole = engine.speak(text);
    assert!(!whole.is_empty());

    let mut streamed = Vec::new();
    // SAFETY: a live handle and a C string; the stream is read into a buffer
    // of the size given and destroyed once.
    unsafe {
        let stream = laprdus_stream_begin(engine.0, c(text).as_ptr());
        assert!(!stream.is_null());
        let mut chunk = [0i16; 1000];
        loop {
            let got = laprdus_stream_read(stream, chunk.as_mut_ptr(), 1000);
            assert!(got >= 0);
            if got == 0 {
                break;
            }
            streamed.extend_from_slice(&chunk[..got as usize]);
        }
        assert_ne!(laprdus_stream_is_complete(stream), 0);
        laprdus_stream_destroy(stream);
    }
    assert!(streamed == whole);
}

// =============================================================================
// Voices
// =============================================================================

/// Switches between formant and concatenative voices
#[test]
fn switches_between_formant_and_concatenative_voices() {
    let data = data_dir();
    let engine = Engine::new();
    assert_eq!(engine.set_voice("josip", &data), LAPRDUS_OK);
    let josip = engine.speak("Dobar dan");
    assert!(!josip.is_empty());

    assert_eq!(engine.set_voice("zvonko", &data), LAPRDUS_OK);
    let zvonko = engine.speak("Dobar dan");
    assert!(!zvonko.is_empty());
    assert!(zvonko != josip);

    // Back again: the recorded voice must be fully restored.
    assert_eq!(engine.set_voice("josip", &data), LAPRDUS_OK);
    assert!(engine.speak("Dobar dan") == josip);

    // A missing data file fails for recorded voices only.
    assert_ne!(engine.set_voice("djedo", NO_DATA), LAPRDUS_OK);
}

/// Unknown voice is rejected
#[test]
fn unknown_voice_is_rejected() {
    let engine = Engine::new();
    assert_ne!(engine.set_voice("zvonimir", NO_DATA), LAPRDUS_OK);
    // SAFETY: a live handle.
    assert_eq!(unsafe { laprdus_is_initialized(engine.0) }, 0);
}

// =============================================================================
// The accent lexicon
// =============================================================================

/// Checks accent lexicon JSON (`None`: NULL) with a message buffer of `size`
/// bytes; returns the number of rejected entries and the message.
fn check_accent_lexicon(json: Option<&str>, size: usize) -> (c_int, String) {
    let json = json.map(c);
    // Filled, so that a message that is not terminated shows.
    let mut message = [b'#' as c_char; 256];
    // SAFETY: a C string or NULL, and a buffer at least `size` bytes long.
    let rejected = unsafe {
        laprdus_check_accent_lexicon(json.as_ref().map_or(null(), |json| json.as_ptr()), 0, message.as_mut_ptr(), size)
    };
    message[255] = 0;
    (rejected, text(message.as_ptr()))
}

/// Accent lexicon entries can be checked without an engine
#[test]
fn accent_lexicon_entries_can_be_checked_without_an_engine() {
    // What the dictionary editors call before saving an entry: the same
    // parser as the load, with the reason of the first rejection.
    let (rejected, message) = check_accent_lexicon(Some(r#"{"entries":[{"word":"kontr'o:l*"}]}"#), 256);
    assert_eq!(rejected, 0);
    assert!(message.is_empty());
    let (rejected, _) =
        check_accent_lexicon(Some(r#"{"entries":[{"verb":"ur'e:d=i<p"},{"verb":"dijel:i","language":"hr"}]}"#), 256);
    assert_eq!(rejected, 0);
    // SAFETY: a C string and no message buffer, which the call accepts.
    assert_eq!(
        unsafe {
            laprdus_check_accent_lexicon(
                c(r#"{"entries":[{"word":"sign'a:l|a|u|om|e|i|ima"}]}"#).as_ptr(),
                0,
                null_mut(),
                0,
            )
        },
        0
    );

    // No stress mark at all
    let (rejected, message) = check_accent_lexicon(Some(r#"{"entries":[{"word":"kontrola"}]}"#), 256);
    assert_eq!(rejected, 1);
    assert!(message.starts_with("kontrola"), "{message}");
    // Unknown language, two bad entries counted
    let (rejected, message) =
        check_accent_lexicon(Some(r#"{"entries":[{"word":"k'ontrola","language":"de"},{"verb":"uredi"}]}"#), 256);
    assert_eq!(rejected, 2);
    assert!(message.contains("language"), "{message}");
    // Neither word nor verb
    let (rejected, _) = check_accent_lexicon(Some(r#"{"entries":[{"comment":"x"}]}"#), 256);
    assert_eq!(rejected, 1);
    // A buffer too small for the reason is cut, never overrun, and stays a string
    let (rejected, message) = check_accent_lexicon(Some(r#"{"entries":[{"word":"kontrola"}]}"#), 4);
    assert_eq!(rejected, 1);
    assert_eq!(message.len(), 3);
    let (rejected, message) = check_accent_lexicon(None, 256);
    assert_eq!(rejected, -1);
    assert!(message.is_empty());
}

/// The user's accent lexicon moves the stress of words and verbs
#[test]
fn the_users_accent_lexicon_moves_the_stress_of_words_and_verbs() {
    // Words the built-in lexicon does not know get the first syllable.
    let engine = Engine::formant("zvonko");
    assert!(!engine.same("balkon", "balkón"));
    assert!(!engine.same("balzama", "balzáma"));
    assert!(!engine.same("zatrubim", "zatrùbim"));

    let json = concat!(
        "{ \"version\": \"1.0\", \"entries\": [\n",
        "  { \"word\": \"balk'o:n*\", \"comment\": \"balk\\u00f3n, balk\\u00f3na\" },\n",
        "  { \"word\": \"balz'a:m|a|u|om\" },\n",
        "  { \"word\": \"kami'o:n*\", \"language\": \"sr\" },\n",
        "  { \"verb\": \"zatr'ub=i\" },\n",
        "  { \"word\": \"kabina\" },\n",
        "  { \"verb\": \"xyz\" }\n",
        "] }"
    );
    assert_eq!(engine.load_accent_lexicon_from_memory(json), LAPRDUS_OK);
    let report = engine.accent_lexicon_report();
    // Two stems and three paradigm forms, one verb; the two malformed
    // entries are reported.
    assert!(report.starts_with("5 words, 1 verbs; 2 rejected (first: kabina: no stress or length mark)"), "{report}");

    // A stem covers the inflected forms, a paradigm only the forms listed.
    assert!(engine.same("balkon", "balkón"));
    assert!(engine.same("balkona", "balkóna"));
    assert!(engine.same("balzama", "balzáma"));
    assert!(engine.same("balzamom", "balzámom"));
    assert!(!engine.same("balzam", "balzám"));
    // A verb stem reaches every form the built-in verbs do.
    assert!(engine.same("zatrubiti", "zatrùbiti"));
    assert!(engine.same("zatrubim", "zatrùbim"));
    assert!(engine.same("zatrubio", "zatrùbio"));
    // An entry for Serbian only leaves Zvonko alone.
    assert!(!engine.same("kamion", "kamión"));
    // Built-in entries, suffix rules and accent marks in the text still apply.
    assert!(engine.same("kontrola", "kontróla"));
    assert!(engine.same("organizacija", "organizácija"));
    assert!(!engine.same("bàlkon", "balkón"));

    // The lexicon survives a voice change, and the Serbian voice gets its entry.
    assert_eq!(engine.set_voice("stojan", NO_DATA), LAPRDUS_OK);
    assert!(engine.same("balkon", "balkón"));
    assert!(engine.same("kamion", "kamión"));
    assert_eq!(engine.set_voice("zvonko", NO_DATA), LAPRDUS_OK);
    assert!(engine.same("balkon", "balkón"));

    // Clearing restores the defaults; so does a file with nothing usable.
    // SAFETY: a live handle.
    unsafe { laprdus_clear_accent_lexicon(engine.0) };
    assert!(!engine.same("balkon", "balkón"));
    assert!(engine.accent_lexicon_report().is_empty());
    assert_eq!(engine.load_accent_lexicon_from_memory(json), LAPRDUS_OK);
    assert!(engine.same("balkon", "balkón"));
    assert_eq!(
        engine.load_accent_lexicon_from_memory("{ \"entries\": [ { \"word\": \"\" } ] }"),
        LAPRDUS_ERROR_LOAD_FAILED
    );
    assert!(!engine.same("balkon", "balkón"));
    assert_eq!(engine.load_accent_lexicon_from_memory("not json at all"), LAPRDUS_ERROR_LOAD_FAILED);
    assert_eq!(engine.load_accent_lexicon("/nonexistent/accents.json"), LAPRDUS_ERROR_LOAD_FAILED);
}

/// The user's accent lexicon is read from a file and reports bad entries
#[test]
fn the_users_accent_lexicon_is_read_from_a_file_and_reports_bad_entries() {
    let path = std::env::temp_dir().join(format!("laprdus_test_accents_{}.json", std::process::id()));
    std::fs::write(
        &path,
        concat!(
            "{ \"entries\": [ { \"word\": \"balk'o:n*\" }, { \"word\": \"bal'k'on\" }, ",
            "{ \"word\": \"balkon:\" }, { \"verb\": \"zam'ol=q\" }, ",
            "{ \"word\": \"x'y\", \"language\": \"de\" } ] }"
        ),
    )
    .expect("the lexicon file");
    let engine = Engine::formant("mirsad");
    assert_eq!(engine.load_accent_lexicon(&path.to_string_lossy()), LAPRDUS_OK);
    let report = engine.accent_lexicon_report();
    assert!(report.starts_with("1 words, 0 verbs; 4 rejected (first: bal'k'on: two stress marks)"), "{report}");
    assert!(engine.same("balkon", "balkón"));
    let _ = std::fs::remove_file(&path);
}

/// A scratch directory of one test with these files in it.
fn scratch(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("laprdus-capi-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    for (name, content) in files {
        std::fs::write(dir.join(name), content).expect("a scratch file");
    }
    dir
}

/// A user's dictionary that a hand edit left short of JSON (2026-12-15):
/// with trailing commas alone it applies whole and is not named; any other
/// keeps the entries that can be read, and the report names the file.
#[test]
fn a_hand_edited_user_dictionary_keeps_its_entries_and_is_reported() {
    let commas =
        scratch("commas", &[("user.json", r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo",},],}"#)]);
    let broken = scratch(
        "broken",
        &[(
            "user.json",
            r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo"} {"grapheme": "Velebit" "phoneme": "Velebitu"}]}"#,
        )],
    );
    let engine = Engine::formant("zvonko");
    let plain = engine.speak("Biokovo");
    let directory = |dir: &PathBuf| c(&dir.to_string_lossy());
    // SAFETY: a live handle and NUL-terminated strings.
    assert_eq!(unsafe { laprdus_load_user_dictionaries(engine.0, directory(&commas).as_ptr()) }, LAPRDUS_OK);
    assert!(engine.speak("Biokovo") == engine.speak("Bijokovo") && engine.speak("Biokovo") != plain);
    assert_eq!(engine.user_dictionary_report(), "");

    // SAFETY: as above.
    assert_eq!(unsafe { laprdus_load_user_dictionaries(engine.0, directory(&broken).as_ptr()) }, LAPRDUS_OK);
    assert!(engine.speak("Biokovo") == engine.speak("Bijokovo") && engine.speak("Biokovo") != plain);
    let report = engine.user_dictionary_report();
    assert!(report.starts_with("user.json: ") && report.ends_with("1 of 2 entries read"), "{report}");

    // SAFETY: a live handle; a NULL one has nothing to report.
    unsafe {
        laprdus_clear_user_dictionaries(engine.0);
        assert_eq!(text(laprdus_get_user_dictionary_report(null_mut())), "");
    }
    assert_eq!(engine.user_dictionary_report(), "");
    assert!(engine.speak("Biokovo") == plain);
    for dir in [commas, broken] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Dictionaries an editor saved in a Windows code page (I-114): the entries
/// in ASCII apply, those with a letter that is not cost themselves alone, and
/// both reports say so. Until 2026-12-24 such a file was passed over whole.
#[test]
fn a_dictionary_in_a_windows_code_page_keeps_its_ascii_entries_and_is_reported() {
    let dir = scratch("windows-1250", &[]);
    // (Č is C8 in Windows-1250)
    let write = |name: &str, before: &str, after: &str| {
        let bytes = [before.as_bytes(), &[0xC8], after.as_bytes()].concat();
        std::fs::write(dir.join(name), bytes).expect("a scratch file");
    };
    write(
        "user.json",
        r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}, {"grapheme": ""#,
        r#"akovec", "phoneme": "Cakovec"}]}"#,
    );
    write("accents.json", r#"{"entries": [{"word": "balk'o:n*"}, {"word": ""#, r#"'akovec"}]}"#);
    write("spelling.json", r#"{"entries": [{"character": "1", "pronunciation": "prvi"}, {"character": ""#, "\"}]}");

    let engine = Engine::formant("mirsad");
    let plain = engine.speak("Biokovo");
    // SAFETY: a live handle and a NUL-terminated string.
    let loaded = unsafe { laprdus_load_user_dictionaries(engine.0, c(&dir.to_string_lossy()).as_ptr()) };
    assert_eq!(loaded, LAPRDUS_OK);
    assert!(engine.speak("Biokovo") == engine.speak("Bijokovo") && engine.speak("Biokovo") != plain);
    assert!(engine.same("balkon", "balkón"));
    let report = engine.user_dictionary_report();
    assert!(report.contains("user.json: not UTF-8 at line 1; 1 of 2 entries read"), "{report}");
    assert!(report.contains("spelling.json: not UTF-8 at line 1; 1 of 2 entries read"), "{report}");
    let report = engine.accent_lexicon_report();
    assert!(report.contains("1 rejected") && report.contains("a character that is not UTF-8"), "{report}");

    // The functions that load a single file read it so too
    let other = Engine::formant("mirsad");
    assert_eq!(other.load_accent_lexicon(&dir.join("accents.json").to_string_lossy()), LAPRDUS_OK);
    assert!(other.same("balkon", "balkón"));
    // SAFETY: as above.
    let added = unsafe {
        laprdus_append_spelling_dictionary(other.0, c(&dir.join("spelling.json").to_string_lossy()).as_ptr())
    };
    assert_eq!(added, LAPRDUS_OK);
    let _ = std::fs::remove_dir_all(dir);
}

/// Every kind of dictionary in layers (2026-12-01): the bundled and the
/// user's files of single languages next to those for every language, the
/// language spoken first, the user's before the bundled ones.
#[test]
fn dictionaries_are_loaded_in_layers_by_language() {
    let bundled = scratch(
        "bundled",
        &[
            (
                "internal.json",
                r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Lapardus"}, {"grapheme": "Velebit", "phoneme": "Velebitu"}]}"#,
            ),
            ("internal_sl.json", r#"{"entries": [{"grapheme": "Velebit", "phoneme": "Velebitom"}]}"#),
            ("spelling.json", r##"{"entries": [{"character": "#", "pronunciation": "ljestve"}]}"##),
            ("emoji.json", r#"{"entries": [{"emoji": "😀", "text": "nasmijano lice"}]}"#),
        ],
    );
    let user = scratch(
        "user",
        &[
            ("user.json", r#"{"entries": [{"grapheme": "Laprdus", "phoneme": "Laprdusić"}]}"#),
            ("user_sl.json", r#"{"entries": [{"grapheme": "Biokovo", "phoneme": "Bjokovo"}]}"#),
            ("accents_hr.json", r#"{"entries": [{"word": "k^ontrol*"}]}"#),
        ],
    );
    let engine = Engine::formant("zvonko");
    let directory = |dir: &PathBuf| c(&dir.to_string_lossy());
    // SAFETY: a live handle and NUL-terminated strings.
    unsafe {
        assert_eq!(laprdus_load_bundled_dictionaries(engine.0, directory(&bundled).as_ptr()), LAPRDUS_OK);
        assert_eq!(laprdus_load_user_dictionaries(engine.0, directory(&user).as_ptr()), LAPRDUS_OK);
    }
    assert_eq!(engine.accent_lexicon_report(), "1 words, 0 verbs");
    for (language, text, expected) in [
        ("hr", "Laprdus Biokovo Velebit", "Laprdusić Biokovo Velebitu"),
        ("sl", "Laprdus Biokovo Velebit", "Laprdusić Bjokovo Velebitom"),
    ] {
        assert_eq!(engine.set_language(Some(language)), LAPRDUS_OK);
        assert!(engine.speak(text) == engine.speak(expected), "{language}");
    }

    // Without the user's: the bundled ones alone
    // SAFETY: a live handle.
    unsafe { laprdus_clear_user_dictionaries(engine.0) };
    assert!(engine.speak("Laprdus Biokovo") == engine.speak("Lapardus Biokovo"));
    assert_eq!(engine.accent_lexicon_report(), "");

    // Every file was JSON: nothing to report
    assert_eq!(engine.user_dictionary_report(), "");

    // A directory without the bundled files, a NULL one, a NULL handle
    let empty = scratch("empty", &[]);
    // SAFETY: a live handle, NUL-terminated strings and the NULLs the calls
    // are asked to refuse.
    unsafe {
        assert_eq!(laprdus_load_bundled_dictionaries(engine.0, directory(&empty).as_ptr()), LAPRDUS_ERROR_LOAD_FAILED);
        assert_eq!(laprdus_load_bundled_dictionaries(engine.0, null()), LAPRDUS_ERROR_INVALID_PATH);
        assert_eq!(laprdus_load_user_dictionaries(engine.0, directory(&empty).as_ptr()), LAPRDUS_OK);
        assert_eq!(laprdus_load_user_dictionaries(null_mut(), null()), LAPRDUS_ERROR_INVALID_HANDLE);
        laprdus_clear_user_dictionaries(null_mut());
    }
    for dir in [bundled, user, empty] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Spanish through the C API (2026-12-03): audio of every voice that has it,
/// one profile behind every tag of Spanish, the voice's other languages as
/// they were, and Zvonko speaking for a recorded voice.
#[test]
fn spanish_is_spoken_through_the_c_api() {
    let text = "¿Cómo está Rafael? El perro corre, pero no salta.";
    let mut said = Vec::new();
    for id in ["zvonko", "stojan", "mirsad"] {
        let engine = Engine::formant(id);
        let croatian = engine.speak("Dobar dan.");
        assert_eq!(engine.set_language(Some("es-419")), LAPRDUS_OK);
        assert_eq!(engine.language(), "es-419");
        assert_eq!(engine.speaking_voice().as_deref(), Some(id));
        let audio = engine.speak(text);
        assert!(audio.len() > 22050 && audio.iter().any(|&sample| sample.abs() > 5000), "{id}");
        assert_eq!(audio, engine.speak(text), "{id} is not deterministic");
        for tag in ["es", "es-MX", "es-PA", "es-ES", "spa", "Spanish", "español"] {
            assert_eq!(engine.set_language(Some(tag)), LAPRDUS_OK, "{tag}");
            assert_eq!(engine.speak(text), audio, "{tag}");
        }
        assert_eq!(engine.set_language(Some("")), LAPRDUS_OK);
        assert_eq!(engine.speak("Dobar dan."), croatian, "{id}");
        said.push(audio);
    }
    assert!(said[0] != said[1] && said[1] != said[2] && said[0] != said[2]);

    let josip = Engine::new();
    assert_eq!(josip.set_voice("josip", &data_dir()), LAPRDUS_OK);
    assert_eq!(josip.set_language(Some("es-419")), LAPRDUS_OK);
    assert_eq!(josip.speaking_voice().as_deref(), Some("zvonko"));
    assert_eq!(josip.speak(text), said[0]);
}

/// What a function sets is in one place, whichever function asks for it or uses it
/// (ISSUES.md I-296).
#[test]
fn what_one_call_sets_the_others_know() {
    let text_of = |pointer: *const c_char| self::text(pointer);
    // Clearing the dictionary clears every layer, as for spelling and emoji
    let folder = std::env::temp_dir().join(format!("laprdus_capi_{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let entry = |word: &str| format!(r#"{{"entries": [{{"grapheme": "{word}", "phoneme": "Osijek"}}]}}"#);
    for (name, word) in [("internal.json", "Zagreb"), ("internal_hr.json", "Split"), ("user.json", "Rijeka")] {
        std::fs::write(folder.join(name), entry(word)).expect("a file");
    }
    let bundled = c(&folder.join("internal.json").to_string_lossy());
    let engine = Engine::formant("zvonko");
    let plain: Vec<_> = ["Zagreb", "Split", "Rijeka"].map(|word| engine.speak(word)).into();
    // SAFETY: a live handle and C strings.
    unsafe {
        assert_eq!(laprdus_load_dictionary(engine.0, bundled.as_ptr()), LAPRDUS_OK);
        assert_eq!(laprdus_load_user_dictionaries(engine.0, c(&folder.to_string_lossy()).as_ptr()), LAPRDUS_OK);
    }
    let osijek = engine.speak("Osijek");
    for word in ["Zagreb", "Split", "Rijeka"] {
        assert!(engine.speak(word) == osijek, "{word}");
    }
    // A file that is not there leaves what was loaded, and says so
    let missing = c(&folder.join("no.json").to_string_lossy());
    // SAFETY: the same.
    unsafe {
        assert_eq!(laprdus_load_dictionary(engine.0, missing.as_ptr()), LAPRDUS_ERROR_LOAD_FAILED);
        assert_eq!(laprdus_append_dictionary(engine.0, missing.as_ptr()), LAPRDUS_ERROR_INVALID_PARAMETER);
        let message = laprdus_get_error_message(engine.0);
        assert!(text_of(message).contains("append"));
        // (what another engine says does not write over it)
        let other = Engine::formant("zvonko");
        assert_eq!(laprdus_append_dictionary(other.0, null()), LAPRDUS_ERROR_INVALID_PARAMETER);
        laprdus_get_error_message(other.0);
        assert!(text_of(message).contains("append"));
    }
    assert!(engine.speak("Zagreb") == osijek);
    // SAFETY: a live handle.
    unsafe { laprdus_clear_dictionary(engine.0) };
    for (word, plain) in ["Zagreb", "Split", "Rijeka"].iter().zip(&plain) {
        assert!(engine.speak(word) == *plain, "{word}");
    }
    std::fs::remove_dir_all(&folder).expect("the folder goes");

    // A report stays where it is until its engine loads another lexicon
    let (one, other) = (Engine::formant("zvonko"), Engine::formant("zvonko"));
    let lexicon = |word: &str| format!(r#"{{"entries": [{{"word": "{word}"}}]}}"#);
    assert_eq!(one.load_accent_lexicon_from_memory(&lexicon("kontr'o:l*")), LAPRDUS_OK);
    assert_eq!(other.load_accent_lexicon_from_memory(&lexicon("kontr'o'la")), LAPRDUS_ERROR_LOAD_FAILED);
    // SAFETY: live handles.
    let (first, second) =
        unsafe { (laprdus_get_accent_lexicon_report(one.0), laprdus_get_accent_lexicon_report(other.0)) };
    assert_ne!(text_of(first), text_of(second));
    assert!(text_of(first).starts_with("1 word"), "{}", text_of(first));
}

/// Recordings without a voice of the registry have neither another voice's pitch nor its
/// language, and speak every language (ISSUES.md I-296).
#[test]
fn recordings_of_no_voice_forget_the_voice_before() {
    let josip = c(&Path::new(&data_dir()).join("Josip.bin").to_string_lossy());
    let load = |engine: &Engine| {
        // SAFETY: a live handle, a C string and no key.
        assert_eq!(unsafe { laprdus_init_from_file(engine.0, josip.as_ptr(), null(), 0) }, LAPRDUS_OK);
    };
    let plain = Engine::new();
    load(&plain);
    let behind = Engine::new();
    for (voice, language) in [("detence", "hr-HR"), ("djedo", "sr-RS")] {
        assert_eq!(behind.set_voice(voice, &data_dir()), LAPRDUS_OK);
        assert_eq!(behind.language(), language);
        load(&behind);
        assert_eq!(behind.language(), "hr-HR");
        assert!(plain.speak("Imam 2000 kuna.") == behind.speak("Imam 2000 kuna."), "{voice}");
    }
    assert_eq!((behind.set_language(Some("sl")), plain.set_language(Some("sl"))), (LAPRDUS_OK, LAPRDUS_OK));
    assert_eq!(behind.speaking_voice(), None);
    assert!(plain.speak("Dober dan.") == behind.speak("Dober dan."));
}

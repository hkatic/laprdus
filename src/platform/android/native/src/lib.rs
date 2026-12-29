//! The native half of `com.hrvojekatic.laprdus.tts.LaprdusTTS`.
//!
//! The app and its TTS service each own an engine: `nativeCreate` returns a
//! handle, every other call takes it, and there is no global engine. A handle
//! is a number that names an engine in a table, never a pointer, so a stale
//! or wrong handle finds nothing instead of touching memory. Voice data and
//! dictionaries are read from the APK's assets through the `AssetManager`. A
//! panic is caught and gives the call's failure value, and so does a call
//! into Java that fails: its exception is logged and cleared ([`or_failure`]),
//! never left pending for the caller. Nothing here may take the process of a
//! screen reader's voice down. The one exception left pending on purpose is
//! the one the `AudioSink` of `nativeSynthesizeStreaming` throws: it is the
//! caller's own, and the service catches it.

#![allow(non_snake_case)]

use engine::dictionary::{Kind, entry_texts, language_file};
use engine::engine::{CancelHandle, Engine, Error};
use engine::language::Language;
use engine::markup::HostLocks;
use engine::params::{NumberMode, PauseSettings, SpellingMode, VoiceParams};
use engine::text::frontend::UserLexicon;
use engine::voice::{self, VOICES};
use jni::objects::{GlobalRef, JByteArray, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint, jlong, jobject, jshortArray, jstring};
use jni::{JNIEnv, JavaVM};
use std::collections::HashMap;
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

const TAG: &str = "LaprdusTTS";

/// The Kotlin class `nativeGetVoiceInfo` returns.
const VOICE_INFO_CLASS: &str = "com/hrvojekatic/laprdus/tts/VoiceInfo";

/// The constructor of `VoiceInfo` that `nativeGetVoiceInfo` calls: id,
/// displayName, languageCode, gender, age, basePitch, baseVoiceId, isFormant,
/// names. It must be the primary constructor of `VoiceInfo.kt` with every
/// parameter (Kotlin makes no shorter constructor for those with defaults):
/// the app's unit test `JniContractTest` checks it. A parameter added there
/// and not here made the app and the speech service crash at every start
/// (2026-12-02, I-10).
const VOICE_INFO_CONSTRUCTOR: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;\
                                      Ljava/lang/String;FLjava/lang/String;ZLjava/util/Map;)V";

/// An engine and what must be reachable while a synthesis holds it: the
/// handle that stops that synthesis (`nativeCancel` comes from another thread
/// in the middle of one) and whether the engine has a voice (asked on the
/// main thread, which must not wait for a synthesis to end).
struct Slot {
    engine: Mutex<Engine>,
    cancel: Mutex<CancelHandle>,
    initialized: AtomicBool,
}

impl Default for Slot {
    fn default() -> Self {
        let engine = Engine::new();
        Self {
            cancel: Mutex::new(engine.cancel_handle()),
            engine: Mutex::new(engine),
            initialized: AtomicBool::new(false),
        }
    }
}

type Shared = Arc<Slot>;

static ENGINES: LazyLock<Mutex<HashMap<jlong, Shared>>> = LazyLock::new(Mutex::default);
static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);

fn engine_of(handle: jlong) -> Option<Shared> {
    ENGINES.lock().unwrap_or_else(PoisonError::into_inner).get(&handle).cloned()
}

/// Makes an engine and gives it a handle: 0, which names none, when that
/// panics, so that every later call with it gives its failure value. A panic
/// let through to Java ends the process of the screen reader's voice; until
/// 2026-12-29 nothing caught one here (ISSUES.md I-302).
fn register(make: impl FnOnce() -> Shared) -> jlong {
    let Ok(slot) = catch_unwind(AssertUnwindSafe(make)) else { return 0 };
    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    ENGINES.lock().unwrap_or_else(PoisonError::into_inner).insert(handle, slot);
    handle
}

/// Runs `call` on the engine behind a handle; `failure` for an unknown
/// handle or a panic.
fn with<T>(handle: jlong, failure: T, call: impl FnOnce(&mut Engine) -> T) -> T {
    let Some(slot) = engine_of(handle) else { return failure };
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut engine = slot.engine.lock().unwrap_or_else(PoisonError::into_inner);
        let value = call(&mut engine);
        // The call may have loaded a voice or put a new engine in place.
        slot.initialized.store(engine.is_initialized(), Ordering::Relaxed);
        *slot.cancel.lock().unwrap_or_else(PoisonError::into_inner) = engine.cancel_handle();
        value
    }));
    result.unwrap_or(failure)
}

/// As [`with`], for an engine that has a voice.
fn with_voice<T>(handle: jlong, failure: T, call: impl FnOnce(&mut Engine) -> T) -> T {
    with(handle, None, |engine| engine.is_initialized().then(|| call(engine))).unwrap_or(failure)
}

fn change(handle: jlong, change: impl FnOnce(&mut VoiceParams)) {
    with(handle, (), |engine| engine.update_params(change));
}

fn pauses(handle: jlong, change: impl FnOnce(&mut PauseSettings)) {
    with(handle, (), |engine| engine.update_pauses(change));
}

/// Clears the Java exception a failed JNI call left pending, after writing it
/// with its stack to the log.
fn clear_pending(env: &mut JNIEnv) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
}

/// The value of a call into Java, or `failure` when it failed. The exception
/// a failed call leaves pending (`NoSuchMethodError` for a constructor or a
/// method that does not match the Kotlin side, `OutOfMemoryError`) is logged
/// and cleared: left pending, it is thrown into the caller as the native
/// method returns, and on a binder thread of the speech service an `Error`
/// ends the process. That is how a constructor that no longer matched made
/// the app and the speech service crash at every start (2026-12-02, I-10).
fn or_failure<T>(env: &mut JNIEnv, what: &str, result: jni::errors::Result<T>, failure: T) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            clear_pending(env);
            log_error(env, &format!("{what}: {error}"));
            failure
        }
    }
}

fn text(env: &mut JNIEnv, string: &JString) -> String {
    if string.is_null() {
        return String::new();
    }
    let result = env.get_string(string).map(Into::into);
    or_failure(env, "Reading a string", result, String::new())
}

fn java_string(env: &mut JNIEnv, text: &str) -> jstring {
    let result = env.new_string(text).map(JString::into_raw);
    or_failure(env, "Making a string", result, std::ptr::null_mut())
}

fn java_samples(env: &mut JNIEnv, samples: &[i16]) -> jshortArray {
    let array = env.new_short_array(samples.len() as i32).and_then(|array| {
        env.set_short_array_region(&array, 0, samples)?;
        Ok(array.into_raw())
    });
    or_failure(env, "Making the audio array", array, std::ptr::null_mut())
}

fn log_error(env: &mut JNIEnv, message: &str) {
    let (Ok(tag), Ok(message)) = (env.new_string(TAG), env.new_string(message)) else { return };
    let arguments = [JValue::Object(&tag), JValue::Object(&message)];
    // Logging must never be the reason a call fails.
    if env.call_static_method("android/util/Log", "e", "(Ljava/lang/String;Ljava/lang/String;)I", &arguments).is_err() {
        let _ = env.exception_clear();
    }
}

/// The bytes of an asset, read through `AssetManager.open()`.
fn asset(env: &mut JNIEnv, manager: &JObject, path: &str) -> Option<Vec<u8>> {
    let read = |env: &mut JNIEnv| -> jni::errors::Result<Vec<u8>> {
        let name = env.new_string(path)?;
        let stream = env
            .call_method(manager, "open", "(Ljava/lang/String;)Ljava/io/InputStream;", &[JValue::Object(&name)])?
            .l()?;
        let buffer: JByteArray = env.new_byte_array(64 * 1024)?;
        let mut bytes = Vec::new();
        loop {
            let count = env.call_method(&stream, "read", "([B)I", &[JValue::Object(&buffer)])?.i()?;
            if count < 0 {
                break;
            }
            let mut chunk = vec![0i8; count as usize];
            env.get_byte_array_region(&buffer, 0, &mut chunk)?;
            bytes.extend(chunk.into_iter().map(|byte| byte as u8));
        }
        env.call_method(&stream, "close", "()V", &[])?;
        Ok(bytes)
    };
    match read(env) {
        Ok(bytes) if !bytes.is_empty() => Some(bytes),
        _ => {
            // A missing asset is an answer, not a pending Java exception.
            let _ = env.exception_clear();
            None
        }
    }
}

/// Reads the recordings of a voice a text speaks with besides the voice in use
/// (`<voice>` in SSML, a voice tag) from the asset `voices/<file>`. It keeps
/// the app's `AssetManager`, and runs inside a synthesis: on the thread that
/// asked for it, which is Java's.
fn voice_loader(env: &mut JNIEnv, manager: &JObject) -> Option<impl FnMut(&str) -> Option<Vec<u8>> + Send + 'static> {
    let keep = |env: &mut JNIEnv| -> jni::errors::Result<(JavaVM, GlobalRef)> {
        Ok((env.get_java_vm()?, env.new_global_ref(manager)?))
    };
    let kept = keep(env).map(Some);
    let (vm, manager) = or_failure(env, "Keeping the asset manager", kept, None)?;
    Some(move |file: &str| asset(&mut vm.get_env().ok()?, manager.as_obj(), &format!("voices/{file}")))
}

/// The bundled dictionary files the engine may ask for, in the asset folder
/// `dictionaries/`: the file of each kind for every language and the files
/// of single languages next to it (`internal.json`, `internal_sl.json`,
/// `spelling.json`, `emoji_sl.json`). The engine also asks for
/// `dictionary.json` when `internal.json` is missing, a name of earlier
/// Windows installations that no APK has.
fn bundled_dictionary_names() -> impl Iterator<Item = String> {
    Kind::ALL.into_iter().filter_map(Kind::bundled_file).flat_map(|name| {
        std::iter::once(None).chain(Language::DICTIONARIES.map(Some)).map(move |language| language_file(name, language))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetVersion(
    mut env: JNIEnv,
    _class: JObject,
) -> jstring {
    java_string(&mut env, Engine::version())
}

/// The reason the first rejected entry of an accent lexicon was rejected, or
/// null when every entry is accepted.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeCheckAccentLexicon(
    mut env: JNIEnv,
    _class: JObject,
    json: JString,
) -> jstring {
    let json = text(&mut env, &json);
    match catch_unwind(|| UserLexicon::parse(&json).1) {
        Ok(report) if report.rejected > 0 => java_string(&mut env, &report.first_error),
        _ => std::ptr::null_mut(),
    }
}

/// Whether the engine can spell a language ("hr", "pl" ...) by the sounds of
/// its letters: only a language spelled phonemically. Polish is spelled by
/// the letter names whatever the switch says (the maintainer's rule of
/// 2026-12-02), and the settings screen does not show the switch then. A
/// tag the engine does not know shows the switch, as before.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeLanguageSpellsBySound(
    mut env: JNIEnv,
    _class: JObject,
    tag: JString,
) -> jboolean {
    let tag = text(&mut env, &tag);
    let by_sound = catch_unwind(|| Language::parse(&tag).is_none_or(Language::spells_by_sound)).unwrap_or(true);
    jboolean::from(by_sound)
}

/// The entries of a dictionary file as the engine finds them, whatever slips it
/// has, each as the text of an object without its comments, with U+001E between
/// them, a character that no JSON text holds as itself.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeDictionaryEntries(
    mut env: JNIEnv,
    _class: JObject,
    json: JString,
) -> jstring {
    let json = text(&mut env, &json);
    match catch_unwind(|| entry_texts(&json).join("\u{1E}")) {
        Ok(entries) => java_string(&mut env, &entries),
        Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeCreate(_env: JNIEnv, _this: JObject) -> jlong {
    register(Shared::default)
}

/// Back to an engine without a voice; the handle stays valid.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeShutdown(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    with(handle, (), |engine| *engine = Engine::new());
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeIsInitialized(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jboolean {
    // Without the engine's lock: a synthesis may hold it for as long as the
    // text plays.
    jboolean::from(engine_of(handle).is_some_and(|slot| slot.initialized.load(Ordering::Relaxed)))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSynthesize(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    text_in: JString,
) -> jshortArray {
    let text = text(&mut env, &text_in);
    let failure = || Err(("java/lang/RuntimeException", "Synthesis failed".to_owned()));
    let audio = with(handle, failure(), |engine| {
        if !engine.is_initialized() {
            return Err(("java/lang/IllegalStateException", "Engine not initialized".to_owned()));
        }
        match engine.synthesize(&text) {
            // Stopped by nativeCancel: no audio, and no error either.
            Err(Error::Cancelled) => Ok(None),
            Err(error) => Err(("java/lang/RuntimeException", error.to_string())),
            Ok(audio) => Ok(Some(audio)),
        }
    });
    match audio {
        Ok(Some(audio)) => java_samples(&mut env, &audio),
        Ok(None) => std::ptr::null_mut(),
        Err((class, message)) => {
            log_error(&mut env, &message);
            let _ = env.throw_new(class, message);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSynthesizeSpelled(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    text_in: JString,
) -> jshortArray {
    let text = text(&mut env, &text_in);
    match with_voice(handle, None, |engine| engine.synthesize_spelled(&text, true).ok()) {
        Some((audio, _)) => java_samples(&mut env, &audio),
        None => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetSpeed(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    speed: jfloat,
) {
    change(handle, |params| params.speed = speed);
}

/// The voice character pitch as it is, in place of the voice's base pitch.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetPitch(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pitch: jfloat,
) {
    change(handle, |params| params.pitch = pitch);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetUserPitch(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pitch: jfloat,
) {
    change(handle, |params| params.user_pitch = pitch);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetVolume(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    volume: jfloat,
) {
    change(handle, |params| params.volume = volume);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetVolumeBoost(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    enabled: jboolean,
) {
    change(handle, |params| params.volume_boost = enabled != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetInflectionLevel(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    level: jfloat,
) {
    change(handle, |params| params.inflection_level = level);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetAcceleration(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    acceleration: jfloat,
) {
    change(handle, |params| params.acceleration = acceleration);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetHeadSize(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.head_size = value);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetBreathiness(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.breathiness = value);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetRoughness(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.roughness = value);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetBrightness(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.brightness = value);
}

/// Bass, 0-100: a shelf below 200 Hz, -12 dB at 0 to +12 dB at 100, 50 the
/// sound as it is. Every voice.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetBass(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.bass = value);
}

/// Midrange, 0-100: a peak at 1 kHz (half of it at 500 Hz and 2 kHz), -12 dB
/// at 0 to +12 dB at 100, 50 the sound as it is. Every voice.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetMid(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.mid = value);
}

/// Treble, 0-100: a shelf above 4 kHz, -12 dB at 0 to +12 dB at 100, 50 the
/// sound as it is. Every voice.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetTreble(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    value: jint,
) {
    change(handle, |params| params.treble = value);
}

/// Voice tags in the text (a backquote and a code), off by default.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetVoiceTags(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    enabled: jboolean,
) {
    change(handle, |params| params.voice_tags = enabled != 0);
}

/// Which values of an application's SSML the user's settings overrule: those
/// of the "Force" switches.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetHostLocks(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    rate: jboolean,
    pitch: jboolean,
    volume: jboolean,
    language: jboolean,
) {
    let locks = HostLocks { rate: rate != 0, pitch: pitch != 0, volume: volume != 0, language: language != 0 };
    with(handle, (), |engine| engine.set_host_locks(locks));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetNominalWpm(
    mut env: JNIEnv,
    _this: JObject,
    voice_id: JString,
) -> jfloat {
    let id = text(&mut env, &voice_id);
    catch_unwind(|| voice::find(&id).map_or(0.0, |voice| voice.nominal_wpm())).unwrap_or(0.0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetSampleRate(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 0, |engine| engine.sample_rate() as jint)
}

/// Stops the synthesis the engine is busy with (`onStop` of the TTS service
/// comes on another thread while `onSynthesizeText` is inside the engine). It
/// does not wait for the engine: the next request used to wait until the
/// stopped text had been synthesized to its end.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeCancel(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    if let Some(slot) = engine_of(handle) {
        slot.cancel.lock().unwrap_or_else(PoisonError::into_inner).cancel();
    }
}

/// Synthesizes text (spelled when `spelled`) and hands the audio to
/// `sink.onAudio(byte[])` clause by clause, in pieces of `chunk_ms`, as
/// 16-bit little-endian PCM, as soon as each clause is rendered. The sink
/// returns false to stop. Returns 0 when the whole text was handed over, 1
/// when the sink or `nativeCancel` stopped it, -1 when nothing could be
/// synthesized or the engine has no voice. The sink is called with the engine
/// held: it must not call the engine.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSynthesizeStreaming(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    text_in: JString,
    chunk_ms: jint,
    spelled: jboolean,
    sink: JObject,
) -> jint {
    const DONE: jint = 0;
    const STOPPED: jint = 1;
    const FAILED: jint = -1;
    let text = text(&mut env, &text_in);
    let chunk_ms = chunk_ms.max(0) as u32;
    let mut hand_over = |chunk: &[i16]| {
        let bytes: Vec<u8> = chunk.iter().flat_map(|sample| sample.to_le_bytes()).collect();
        let go_on = env.byte_array_from_slice(&bytes).and_then(|array| {
            let go_on = env.call_method(&sink, "onAudio", "([B)Z", &[JValue::Object(&array)])?.z();
            // One native call hands over many pieces: their references must
            // not pile up until it returns.
            env.delete_local_ref(array)?;
            go_on
        });
        // A failed call (an exception of the sink is left pending for the
        // caller) stops the synthesis as a false result does.
        if go_on.unwrap_or(false) { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
    };
    with(handle, FAILED, |engine| {
        if !engine.is_initialized() {
            return FAILED;
        }
        let done = if spelled != 0 {
            engine.synthesize_spelled(&text, true).and_then(|(audio, _)| {
                let chunk = engine::samples_in(chunk_ms);
                let handed =
                    audio.chunks(if chunk > 0 { chunk } else { audio.len().max(1) }).try_for_each(&mut hand_over);
                if handed.is_break() { Err(Error::Cancelled) } else { Ok(()) }
            })
        } else {
            engine.synthesize_streaming(&text, chunk_ms, &mut hand_over)
        };
        match done {
            Ok(()) => DONE,
            Err(Error::Cancelled) => STOPPED,
            Err(_) => FAILED,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetVoiceCount(
    _env: JNIEnv,
    _this: JObject,
) -> jint {
    VOICES.len() as jint
}

/// A `VoiceInfo(id, displayName, languageCode, gender, age, basePitch,
/// baseVoiceId, isFormant, names)`, or null for an index past the list. The
/// names are those of the languages the voice speaks, by short code ("hr" to
/// "Krešimir"; 2026-12-01: the formant voices are named in each language, the
/// recorded voices speak hr, sr and bs).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetVoiceInfo(
    mut env: JNIEnv,
    _this: JObject,
    index: jint,
) -> jobject {
    let Some(voice) = usize::try_from(index).ok().and_then(|index| VOICES.get(index)) else {
        return std::ptr::null_mut();
    };
    let build = |env: &mut JNIEnv| -> jni::errors::Result<jobject> {
        fn string<'a>(env: &mut JNIEnv<'a>, text: &str) -> jni::errors::Result<JObject<'a>> {
            env.new_string(text).map(JObject::from)
        }
        let id = string(env, voice.id)?;
        let name = string(env, voice.display_name)?;
        let language = string(env, voice.language.code())?;
        let gender = string(env, voice.gender.as_str())?;
        let age = string(env, voice.age.as_str())?;
        let base = match voice.base_voice_id {
            Some(base) => string(env, base)?,
            None => JObject::null(),
        };
        let names = env.new_object("java/util/HashMap", "()V", &[])?;
        for spoken in voice.languages() {
            let code = string(env, spoken.short_code())?;
            let named = string(env, voice.name_in(spoken).unwrap_or(voice.display_name))?;
            let put = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
            env.call_method(&names, "put", put, &[JValue::Object(&code), JValue::Object(&named)])?;
        }
        let arguments = [
            JValue::Object(&id),
            JValue::Object(&name),
            JValue::Object(&language),
            JValue::Object(&gender),
            JValue::Object(&age),
            JValue::Float(voice.base_pitch),
            JValue::Object(&base),
            JValue::Bool(jboolean::from(voice.is_formant())),
            JValue::Object(&names),
        ];
        Ok(env.new_object(VOICE_INFO_CLASS, VOICE_INFO_CONSTRUCTOR, &arguments)?.into_raw())
    };
    match catch_unwind(AssertUnwindSafe(|| build(&mut env))) {
        Ok(result) => or_failure(&mut env, "Building a VoiceInfo", result, std::ptr::null_mut()),
        Err(_) => {
            clear_pending(&mut env);
            std::ptr::null_mut()
        }
    }
}

/// Switches the voice; a recorded voice is read from the asset
/// `voices/<file>`. Returns the voice's canonical id, or null when it could
/// not be set.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetVoice(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    voice_id: JString,
    asset_manager: JObject,
) -> jstring {
    let id = text(&mut env, &voice_id);
    let Some(voice) = catch_unwind(|| voice::find(&id)).ok().flatten() else {
        log_error(&mut env, &format!("Voice not found: {id}"));
        return std::ptr::null_mut();
    };
    // The asset is read before the engine is locked: reading calls into Java.
    let data = voice.data_file().and_then(|file| asset(&mut env, &asset_manager, &format!("voices/{file}")));
    let loader = voice_loader(&mut env, &asset_manager);
    let set = |engine: &mut Engine| {
        if let Some(loader) = loader {
            engine.set_voice_loader(loader);
        }
        Some(engine.set_voice_from(voice.id, |_| data))
    };
    match with(handle, None, set) {
        Some(Ok(())) => java_string(&mut env, voice.id),
        Some(Err(error)) => {
            log_error(&mut env, &error.to_string());
            std::ptr::null_mut()
        }
        None => std::ptr::null_mut(),
    }
}

/// Chooses the language; null or empty goes back to the voice's own. False
/// for a language the engine does not speak.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetLanguage(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    tag: JString,
) -> jboolean {
    let tag = text(&mut env, &tag);
    let language = if tag.is_empty() { None } else { catch_unwind(|| Language::parse(&tag)).ok().flatten() };
    if language.is_none() && !tag.is_empty() {
        log_error(&mut env, &format!("Unknown language: {tag}"));
        return 0;
    }
    jboolean::from(with(handle, false, |engine| {
        engine.set_language(language);
        true
    }))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetLanguage(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    let language = with(handle, Language::default(), |engine| engine.language());
    java_string(&mut env, language.code())
}

/// Every bundled dictionary (pronunciation, spelling, emoji; for every
/// language and for single languages) from the assets `dictionaries/<name>`,
/// in place of the bundled entries the engine had; the user's stay. False
/// when `internal.json`, `spelling.json` or `emoji.json` is missing.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeLoadBundledDictionaries(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    asset_manager: JObject,
) -> jboolean {
    // The assets are read before the engine is locked: reading calls into Java.
    let files: HashMap<String, String> = bundled_dictionary_names()
        .filter_map(|name| {
            let bytes = asset(&mut env, &asset_manager, &format!("dictionaries/{name}"))?;
            Some((name, String::from_utf8_lossy(&bytes).into_owned()))
        })
        .collect();
    jboolean::from(with(handle, false, |engine| engine.load_bundled_dictionaries_with(|name| files.get(name).cloned())))
}

/// The user's dictionaries of a folder, every kind and language (`user.json`,
/// `user_sl.json`, `spelling_hr.json`, `emoji.json`, `accents_bs.json`, ...),
/// in place of the user's entries loaded before. Returns what the engine read
/// of the accent lexicon ("12 words, 3 verbs; 1 rejected (first: ...)"), empty
/// when there is none.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeLoadUserDictionaries(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    dir: JString,
) -> jstring {
    let dir = text(&mut env, &dir);
    let report = with(handle, String::new(), |engine| {
        if dir.is_empty() {
            engine.clear_user_dictionaries();
        } else {
            engine.load_user_dictionaries_from(Path::new(&dir));
        }
        engine.accent_lexicon_report().to_owned()
    });
    java_string(&mut env, &report)
}

/// No user dictionaries: the bundled ones alone.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeClearUserDictionaries(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    with(handle, (), |engine| engine.clear_user_dictionaries());
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetEmojiEnabled(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    enabled: jboolean,
) {
    change(handle, |params| params.emoji_enabled = enabled != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeIsEmojiEnabled(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jboolean {
    jboolean::from(with(handle, false, |engine| engine.params().emoji_enabled))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetSentencePause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pause_ms: jint,
) {
    pauses(handle, |pauses| pauses.sentence_pause_ms = pause_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetCommaPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pause_ms: jint,
) {
    pauses(handle, |pauses| pauses.comma_pause_ms = pause_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetNewlinePause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pause_ms: jint,
) {
    pauses(handle, |pauses| pauses.newline_pause_ms = pause_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetSpellingPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pause_ms: jint,
) {
    with(handle, (), |engine| engine.set_spelling_pause(pause_ms.max(0) as u32));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetSentencePause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 100, |engine| engine.params().pause_settings.sentence_pause_ms as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetCommaPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 100, |engine| engine.params().pause_settings.comma_pause_ms as jint)
}

/// The pause between words, 0 for none.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetWordPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    pause_ms: jint,
) {
    pauses(handle, |pauses| pauses.word_pause_ms = pause_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetWordPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 0, |engine| engine.params().pause_settings.word_pause_ms as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetNewlinePause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 100, |engine| engine.params().pause_settings.newline_pause_ms as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetSpellingPause(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 200, |engine| engine.params().pause_settings.spelling_pause_ms as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetSpellingSpeed(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    percent: jint,
) {
    change(handle, |params| params.spelling_speed = percent);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetSpellingSpeed(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 50, |engine| engine.params().spelling_speed)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetLetterSounds(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    enabled: jboolean,
) {
    change(handle, |params| {
        params.spelling_mode = if enabled != 0 { SpellingMode::LetterSounds } else { SpellingMode::LetterNames }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetLetterSounds(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jboolean {
    jboolean::from(with(handle, true, |engine| engine.params().spelling_mode == SpellingMode::LetterSounds))
}

/// 0 whole numbers, 1 digit by digit.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeSetNumberMode(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
    mode: jint,
) {
    change(handle, |params| {
        params.number_mode = if mode == 1 { NumberMode::DigitByDigit } else { NumberMode::WholeNumbers }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_nativeGetNumberMode(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jint {
    with(handle, 0, |engine| jint::from(engine.params().number_mode == NumberMode::DigitByDigit))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A panic while an engine is made gives the handle that names none, and
    /// a call with that handle its failure value (ISSUES.md I-302).
    #[test]
    fn a_panic_while_an_engine_is_made_gives_no_handle() {
        assert_eq!(register(|| panic!("the engine could not be made")), 0);
        assert!(engine_of(0).is_none());
        assert_eq!(with(0, -1, |_| 1), -1);

        // The next one is made all the same
        let handle = register(Shared::default);
        assert!(handle > 0);
        assert_eq!(with(handle, -1, |engine| i32::from(engine.is_initialized())), 0);
    }
}

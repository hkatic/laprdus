//! The SAPI5 driver: `laprd64.dll` and `laprd32.dll`.
//!
//! SAPI creates the engine object for a voice token and calls `Speak` with
//! the text as a list of fragments. The library's registration writes one
//! token for every voice in every language it speaks ("Laprdus Krešimir -
//! Croatian"; `tokens.rs`); the token's `VoiceId` and `Language` choose the
//! voice and the language. A `<lang>` tag of a language the voice does not
//! speak, when SAPI keeps the voice for it, is spoken by Zvonko (the
//! engine's stand-in). The settings and the user's dictionaries are applied
//! by `Engine::apply_user_config()`, as on the other platforms; a changed
//! `settings.json`, `user.json`, `spelling.json`, `emoji.json` or
//! `accents.json` is picked up at the next `Speak`, without a restart of the
//! application.
//!
//! The rate, volume and pitch SAPI's XML asks for (`<rate>`, `<volume>`,
//! `<pitch>`, as NVDA writes them around a capital letter) are applied per
//! fragment, on top of the voice's rate and volume.
//!
//! SAPI itself reads SSML and its own XML and hands the engine what they ask
//! for with each fragment (`runs.rs`), so a fragment's text is never looked
//! through for markup: a `<speak>` in it is text the user reads. The user's
//! voice tags are followed when `speech.voice_tags` is on, over all the
//! fragments of one `Speak`.
//!
//! The library also exports the C API (`laprdus_*`): the NVDA add-on loads it
//! for that.
#![cfg(windows)]
// The linker would have the COM entry points exported PRIVATE, which only
// keeps them out of an import library nobody uses.
#![allow(linker_messages)]

// Linked for its exported functions.
use laprdus_capi as _;
// The build for Windows 7, 8 and 8.1 answers the loader's request for
// combase.dll with ole32.dll: see src/platform/windows/legacy.
#[cfg(target_vendor = "win7")]
use laprdus_win7 as _;

mod runs;
mod tokens;

use laprdus::config::{UserConfig, UserSettings};
use laprdus::engine::{Engine, Error};
use laprdus::language::Language;
use laprdus::markup::Piece;
use laprdus::{SAMPLE_RATE, samples_in, silence};
use runs::{Prosody, Run, runs_of};
use std::cell::Cell;
use std::ffi::c_void;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_INVALIDARG, E_POINTER, HMODULE, LPARAM, S_FALSE, S_OK,
    WPARAM,
};
use windows::Win32::Media::Audio::{WAVE_FORMAT_PCM, WAVEFORMATEX};
use windows::Win32::Media::Speech::{
    ISpObjectToken, ISpObjectWithToken, ISpObjectWithToken_Impl, ISpTTSEngine, ISpTTSEngine_Impl, ISpTTSEngineSite,
    SPEI_TTS_BOOKMARK, SPET_LPARAM_IS_STRING, SPEVENT, SPVES_ABORT, SPVTEXTFRAG,
};
use windows::Win32::System::Com::{CoTaskMemAlloc, CoTaskMemFree, IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
    GetModuleHandleExW,
};
use windows_core::{BOOL, GUID, HRESULT, IUnknown, Interface, PCWSTR, PWSTR, Ref, Result, implement, w};

/// `{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}`: the class the voice tokens name.
const CLSID_LAPRDUS: GUID = GUID::from_u128(0xD4B5A4E1_8B5C_4C5D_9E6F_1A2B3C4D5E6F);
const CLSID_KEY: &str = r"CLSID\{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}";
const PROG_ID: &str = "Laprdus.TTSEngine.1";

/// `SPDFID_WaveFormatEx`: the output is described by a `WAVEFORMATEX`.
const SPDFID_WAVE_FORMAT_EX: GUID = GUID::from_u128(0xC31ADBAE_527F_4FF5_A230_F62BB61FF70C);

/// Audio goes to the site in pieces of this many samples, so a stop is seen
/// between two of them.
const CHUNK_SAMPLES: usize = 4096;

/// The path of this library.
fn module_path() -> Option<PathBuf> {
    static ANCHOR: u8 = 0;
    let mut module = HMODULE::default();
    let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    let mut path = [0u16; 1024];
    // SAFETY: the address is one inside this module, and the buffer is as
    // long as the call is told.
    let length = unsafe {
        GetModuleHandleExW(flags, PCWSTR((&raw const ANCHOR).cast()), &mut module).ok()?;
        GetModuleFileNameW(Some(module), &mut path) as usize
    };
    (length > 0).then(|| String::from_utf16_lossy(&path[..length]).into())
}

/// A string value of a token or one of its keys, when it has one.
fn string_value(value: Result<PWSTR>) -> Option<String> {
    let value = value.ok().filter(|value| !value.is_null())?;
    // SAFETY: SAPI returned a NUL-terminated string allocated for the caller
    // to free.
    unsafe {
        let text = value.to_string().ok();
        CoTaskMemFree(Some(value.as_ptr().cast()));
        text
    }
}

/// The language of a token: its `Language` value as a tag (the tokens the
/// registration writes), else the language id among its attributes.
fn token_language(token: &ISpObjectToken) -> Language {
    // SAFETY: plain calls on a valid interface.
    let (tag, lcid) = unsafe {
        let attributes = token.OpenKey(w!("Attributes")).ok();
        (
            string_value(token.GetStringValue(w!("Language"))),
            attributes.and_then(|key| string_value(key.GetStringValue(w!("Language")))),
        )
    };
    // The first of the attribute's identifiers (81A;241A;...)
    let by_lcid = || {
        let first = lcid.as_deref()?.split(';').next()?.trim();
        Language::from_lcid((u32::from_str_radix(first, 16).ok()? & 0xFFFF) as u16)
    };
    match tag {
        Some(tag) => Language::parse(&tag).unwrap_or_default(),
        None => by_lcid().unwrap_or_default(),
    }
}

/// The voice's rate and volume, which a fragment's prosody is relative to.
#[derive(Clone, Copy)]
struct Base {
    rate: i32,
    volume: Option<u16>,
}

fn should_stop(site: &ISpTTSEngineSite) -> bool {
    // SAFETY: a plain call on a valid interface.
    unsafe { site.GetActions() & SPVES_ABORT.0 as u32 != 0 }
}

/// Hands silence to `write` in the pieces speech goes out in. SAPI itself cuts
/// a `<silence>` or a `<break>` at 65.535 seconds, but the field has 32 bits
/// of milliseconds, weeks of it, for a host that calls the engine without
/// SAPI: neither may be made at once nor keep a stop waiting.
fn write_silence(duration_ms: u32, mut write: impl FnMut(&[i16]) -> ControlFlow<()>) -> ControlFlow<()> {
    let mut left = samples_in(duration_ms);
    while left > 0 {
        let piece = left.min(CHUNK_SAMPLES);
        write(&[0; CHUNK_SAMPLES][..piece])?;
        left -= piece;
    }
    ControlFlow::Continue(())
}

/// The number a bookmark's text begins with, as C's `_wtol` reads it: what a
/// host gets as the bookmark's id.
fn bookmark_id(mark: &[u16]) -> i32 {
    let text = String::from_utf16_lossy(mark);
    let text = text.trim_start();
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    let value = digits[..end].parse::<i64>().map_or(0, |value| value.min(i64::from(i32::MAX)) as i32);
    if text.starts_with('-') { -value } else { value }
}

/// Tells SAPI that the bookmark was reached after `offset` bytes of this
/// call's audio. A screen reader waits for this event before it sends its
/// next utterance (NVDA 2023.3, the last for Windows 7, has nothing else to
/// go by: without it only the first utterance of several was spoken).
fn bookmark_reached(site: &ISpTTSEngineSite, mark: &[u16], offset: u64) {
    let event = SPEVENT {
        // The event's id in the low 16 bits, the kind of `lParam` above them.
        _bitfield: SPEI_TTS_BOOKMARK.0 | (SPET_LPARAM_IS_STRING.0 << 16),
        ulStreamNum: 0,
        ullAudioStreamOffset: offset,
        wParam: WPARAM(bookmark_id(mark) as isize as usize),
        lParam: LPARAM(mark.as_ptr() as isize),
    };
    // SAFETY: one event, whose string is NUL-terminated and outlives the
    // call; SAPI copies it. An event SAPI does not take costs no speech.
    let _ = unsafe { site.AddEvents(&event, 1) };
}

/// The engine of one voice token with the user's settings.
struct Voice {
    engine: Engine,
    settings: UserSettings,
    /// The user's configuration directory ...
    config: UserConfig,
    /// ... and when its files were last changed, as the engine read them.
    times: Vec<Option<SystemTime>>,
}

impl Voice {
    /// The engine for a token: the token's language and voice (a token
    /// without one has the default voice; `voice.default` of the user's
    /// settings is the command-line program's alone since 2026-12-01), the
    /// bundled dictionaries from the install directory and the user's
    /// settings and dictionaries on top.
    fn new(token: &ISpObjectToken) -> Option<Self> {
        let mut config = UserConfig::new();
        // The files' times come before the reading: what the user saves
        // after them makes the voice outdated, and it reads again. Taken
        // afterwards, as until 2026-12-24 (I-112), they counted a save that
        // ended in between as read. A missing settings.json is made first,
        // or its own making would do the same.
        if !config.exists(UserConfig::SETTINGS) {
            config.save_settings();
        }
        let times = config.modified_times();
        // False when there is no settings.json and none could be written:
        // the defaults then, and the user's dictionaries all the same
        // (until 2026-12-15 the voice spoke without them, I-69)
        config.load_settings();
        let settings = config.settings.clone();

        // SAFETY: a plain call on a valid interface.
        let voice_id = string_value(unsafe { token.GetStringValue(w!("VoiceId")) });
        let voice = tokens::voice_of(voice_id.as_deref());

        let install_dir = module_path()?.parent()?.to_owned();
        let mut engine = Engine::new();
        engine.set_language(Some(token_language(token)));
        engine.set_voice(voice.id, &install_dir.join("voices")).ok()?;

        // internal.json, spelling.json, emoji.json and the files of single
        // languages next to them (an installation of an earlier version has
        // dictionary.json for internal.json)
        engine.load_bundled_dictionaries(&install_dir.join("dictionaries"));
        // The settings with their pauses, and the user's dictionaries, as
        // every platform applies them
        engine.apply_user_config(&config);
        Some(Self { engine, settings, config, times })
    }

    /// Whether the user changed the settings or a dictionary since the
    /// engine read them.
    fn outdated(&self) -> bool {
        self.config.modified_times() != self.times
    }

    /// The voice's rate and volume for this call.
    fn base(site: &ISpTTSEngineSite) -> Base {
        // SAFETY: plain calls on a valid interface.
        unsafe { Base { rate: site.GetRate().unwrap_or(0), volume: site.GetVolume().ok() } }
    }

    /// The rate, pitch and volume of a run. The user's rate and pitch are
    /// the voice's normal and SAPI's are relative to it, so they multiply;
    /// the XML's rate adds to the voice's, its volume is a share of the
    /// voice's; the force switches mean "ignore SAPI".
    fn apply_prosody(&mut self, base: Base, prosody: Prosody) {
        let settings = &self.settings;
        let (mut speed, mut user_pitch, mut volume) = (settings.speed, settings.user_pitch, settings.volume);
        let rate = base.rate.saturating_add(prosody.rate).clamp(-10, 10);
        if !settings.force_speed && rate != 0 {
            speed *= 2f32.powf(rate as f32 / 10.0).clamp(0.5, 2.0);
        }
        if !settings.force_volume {
            let voice = base.volume.map_or(1.0, |volume| (f32::from(volume) / 100.0).clamp(0.0, 1.0));
            // Exactly the voice's volume without a <volume> tag
            volume = voice * (prosody.volume as f32 / 100.0);
        }
        if !settings.force_pitch {
            user_pitch *= 2f32.powf(prosody.pitch as f32 / 24.0).clamp(0.5, 2.0);
        }
        self.engine.update_params(|params| {
            params.speed = speed;
            params.user_pitch = user_pitch;
            params.volume = volume;
        });
    }

    /// Speaks the runs to the site, each clause as soon as it is rendered,
    /// so the first sound of a long text does not wait for the rest, and
    /// stops when SAPI asks (`SPVES_ABORT`): the synthesis under way is cut
    /// short, where it used to finish the whole text before `Speak` returned
    /// and the next utterance could start. Each text run gets its own rate,
    /// volume and pitch before it is synthesized. A bookmark is reported with
    /// the number of bytes written before it. An error when none of the runs
    /// could be spoken, or when the site refused the audio.
    fn speak(&mut self, runs: &[Run], site: &ISpTTSEngineSite) -> Result<()> {
        let base = Self::base(site);
        // The prosody the engine has now, once a run has set it
        let mut applied = None;
        // The voice tags of a text hold in the texts after it
        let mut continues = false;
        let spelling_pause = self.engine.params().pause_settings.spelling_pause_ms;
        let text_runs = runs.iter().filter(|run| matches!(run, Run::Text { .. })).count();
        let (mut succeeded, mut failed) = (false, false);
        // True while the audio so far ends in a pause (or there is none yet).
        let mut separated = true;
        let mut previous_spelled = false;
        // Why the site took no more audio, when it refused some.
        let mut refused = None;
        // The bytes of audio the site has taken.
        let written = Cell::new(0u64);
        let mut write = |samples: &[i16]| {
            for chunk in samples.chunks(CHUNK_SAMPLES) {
                if should_stop(site) {
                    return ControlFlow::Break(());
                }
                // SAFETY: the pointer and the byte count describe `chunk`.
                if let Err(error) = unsafe { site.Write(chunk.as_ptr().cast(), size_of_val(chunk) as u32) } {
                    refused = Some(error);
                    return ControlFlow::Break(());
                }
                written.set(written.get() + size_of_val(chunk) as u64);
            }
            ControlFlow::Continue(())
        };
        for run in runs {
            if should_stop(site) {
                break;
            }
            let (parts, spell) = match run {
                Run::Silence(ms) => {
                    // The user's pause between words is not added to it
                    self.engine.note_host_pause(None);
                    if write_silence(*ms, &mut write).is_break() {
                        break;
                    }
                    separated = true;
                    continue;
                }
                Run::Bookmark(mark) => {
                    bookmark_reached(site, mark, written.get());
                    continue;
                }
                Run::Text { parts, spell, prosody } => {
                    if applied != Some(*prosody) {
                        self.apply_prosody(base, *prosody);
                        applied = Some(*prosody);
                    }
                    (parts, *spell)
                }
            };
            // Many SAPI5 applications spell by sending single characters as
            // ordinary text, so an utterance that is one character is
            // spelled too.
            let spell =
                spell || (text_runs == 1 && parts.iter().map(|(text, _)| text.chars().count()).sum::<usize>() == 1);
            // Spelled characters are kept apart by the spelling pause; so is
            // the spoken text next to them. The pause goes out with the
            // run's first sound: a run that cannot be spoken gets none.
            let mut pause_owed = !separated && spell != previous_spelled;
            let mut speak = |audio: &[i16]| {
                if std::mem::take(&mut pause_owed) {
                    write(&silence(spelling_pause).collect::<Vec<_>>())?;
                }
                write(audio)
            };
            let spoken = if spell {
                let text: String = parts.iter().map(|(text, _)| text.as_str()).collect();
                self.engine.synthesize_spelled(&text, true).map(|(audio, _)| speak(&audio).is_break())
            } else {
                let pieces =
                    parts.iter().map(|(text, style)| Piece::Text { text: text.clone(), style: *style }).collect();
                let continues = std::mem::replace(&mut continues, true);
                self.engine.synthesize_pieces_streaming(pieces, continues, 0, &mut speak).map(|()| false)
            };
            match spoken {
                // SAPI asked to stop, or the site refused the audio.
                Ok(true) | Err(Error::Cancelled) => break,
                Ok(false) => succeeded = true,
                // One run that cannot be spoken must not silence the others.
                Err(_) => {
                    failed = true;
                    continue;
                }
            }
            // The engine ends every spelled run with the spelling pause.
            separated = spell;
            previous_spelled = spell;
        }
        match refused {
            Some(error) => Err(error),
            None if succeeded || !failed => Ok(()),
            None => Err(E_FAIL.into()),
        }
    }
}

#[implement(ISpTTSEngine, ISpObjectWithToken)]
#[derive(Default)]
struct Driver {
    token: Mutex<Option<ISpObjectToken>>,
    voice: Mutex<Option<Voice>>,
}

impl Driver {
    fn token(&self) -> Option<ISpObjectToken> {
        self.token.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl ISpObjectWithToken_Impl for Driver_Impl {
    fn SetObjectToken(&self, token: Ref<ISpObjectToken>) -> Result<()> {
        caught(|| {
            let token = token.ok().map_err(|_| E_INVALIDARG)?.clone();
            let voice = Voice::new(&token).ok_or(E_FAIL)?;
            *self.token.lock().unwrap_or_else(PoisonError::into_inner) = Some(token);
            *self.voice.lock().unwrap_or_else(PoisonError::into_inner) = Some(voice);
            Ok(())
        })
    }

    fn GetObjectToken(&self) -> Result<ISpObjectToken> {
        self.token().ok_or(E_FAIL.into())
    }
}

impl ISpTTSEngine_Impl for Driver_Impl {
    fn Speak(
        &self,
        _flags: u32,
        _format_id: *const GUID,
        _format: *const WAVEFORMATEX,
        fragments: *const SPVTEXTFRAG,
        site: Ref<ISpTTSEngineSite>,
    ) -> Result<()> {
        caught(|| {
            let mut voice = self.voice.lock().unwrap_or_else(PoisonError::into_inner);
            // A changed settings.json or user dictionary: the engine is made
            // again; the old one stays when that fails.
            if let Some(current) = voice.as_ref()
                && current.outdated()
                && let Some(reloaded) = self.token().and_then(|token| Voice::new(&token))
            {
                *voice = Some(reloaded);
            }
            let voice = voice.as_mut().ok_or(E_FAIL)?;
            let site = site.ok().map_err(|_| E_INVALIDARG)?;
            if fragments.is_null() {
                return Err(E_INVALIDARG.into());
            }

            // SAFETY: SAPI hands a valid fragment list.
            let runs = unsafe { runs_of(fragments) };
            voice.speak(&runs, site)
        })
    }

    fn GetOutputFormat(
        &self,
        _target_id: *const GUID,
        _target: *const WAVEFORMATEX,
        format_id: *mut GUID,
        format: *mut *mut WAVEFORMATEX,
    ) -> Result<()> {
        if format_id.is_null() || format.is_null() {
            return Err(E_POINTER.into());
        }
        let block_align = 2;
        let description = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * u32::from(block_align),
            nBlockAlign: block_align,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        // SAFETY: the out pointers were checked, and the allocation has the
        // size of what is written into it; the caller frees it.
        unsafe {
            let allocated = CoTaskMemAlloc(size_of::<WAVEFORMATEX>()).cast::<WAVEFORMATEX>();
            if allocated.is_null() {
                return Err(windows::Win32::Foundation::E_OUTOFMEMORY.into());
            }
            allocated.write_unaligned(description);
            format_id.write(SPDFID_WAVE_FORMAT_EX);
            format.write(allocated);
        }
        Ok(())
    }
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<IUnknown>, iid: *const GUID, object: *mut *mut c_void) -> Result<()> {
        if object.is_null() || iid.is_null() {
            return Err(E_POINTER.into());
        }
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let driver: IUnknown = Driver::default().into();
        // SAFETY: the out pointers were checked.
        unsafe { driver.query(iid, object).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

/// Runs a method of a COM interface that reaches the engine (loading a voice,
/// speaking); a panic is `E_FAIL`, never an unwind into the host. A panic
/// cannot unwind out of the `extern "system"` functions COM calls: the
/// process would abort, and with it NVDA or Narrator (2026-12-02, I-14: the
/// library's own entry points had this guard, the voice's methods did not).
fn caught<T>(method: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(method)).unwrap_or_else(|_| Err(E_FAIL.into()))
}

/// Runs an entry point of the library; a panic is a failure, never an unwind
/// into the host.
fn guarded(entry: impl FnOnce() -> HRESULT) -> HRESULT {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(entry)).unwrap_or(E_FAIL)
}

/// # Safety
/// COM calls this with valid pointers; null ones are refused.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    class_id: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    guarded(|| {
        if class_id.is_null() || iid.is_null() || object.is_null() {
            return E_POINTER;
        }
        // SAFETY: the pointers were checked; COM passes valid ones.
        unsafe {
            if *class_id != CLSID_LAPRDUS {
                return CLASS_E_CLASSNOTAVAILABLE;
            }
            let factory: IClassFactory = Factory.into();
            factory.query(iid, object)
        }
    })
}

/// The library stays loaded while its process lives: engines are cheap to
/// keep and a screen reader asks for them again at once.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

/// Registers the COM class and the voice tokens (`tokens.rs`), in the
/// registry view of this library's architecture; tokens of the class that
/// are not among this version's are removed.
#[unsafe(no_mangle)]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    guarded(|| {
        let register = || -> Result<()> {
            let module = module_path().ok_or(E_FAIL)?;
            let classes = windows_registry::CLASSES_ROOT;
            let class = classes.create(CLSID_KEY)?;
            class.set_string("", "LaprdusTTS")?;
            let server = class.create("InprocServer32")?;
            server.set_string("", module.to_string_lossy())?;
            server.set_string("ThreadingModel", "Both")?;
            class.create("ProgID")?.set_string("", PROG_ID)?;
            class.create("Version")?.set_string("", "1.0")?;
            let prog_id = classes.create(PROG_ID)?;
            prog_id.set_string("", "LaprdusTTS Engine")?;
            let clsid = &CLSID_KEY["CLSID\\".len()..];
            prog_id.create("CLSID")?.set_string("", clsid)?;
            tokens::register(&windows_registry::LOCAL_MACHINE.create(tokens::TOKENS_KEY)?, clsid)
        };
        register().map_or_else(|error| error.code(), |()| S_OK)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    guarded(|| {
        // Keys that are not there are as good as removed.
        if let Ok(tokens_key) = windows_registry::LOCAL_MACHINE.open(tokens::TOKENS_KEY) {
            let _ = tokens::remove(&tokens_key, &CLSID_KEY["CLSID\\".len()..], |_| false);
        }
        let _ = windows_registry::CLASSES_ROOT.remove_tree(CLSID_KEY);
        let _ = windows_registry::CLASSES_ROOT.remove_tree(PROG_ID);
        S_OK
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn DllInstall(install: BOOL, _command_line: PCWSTR) -> HRESULT {
    if !install.as_bool() {
        return DllUnregisterServer();
    }
    let result = DllRegisterServer();
    if result.is_err() {
        let _ = DllUnregisterServer();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_silence_is_written_piece_by_piece_until_the_host_stops_it() {
        for (ms, samples) in [(0, 0), (1, 22), (500, 11_025), (200_000, 4_410_000)] {
            let mut written = 0;
            let done = write_silence(ms, |piece| {
                assert!(!piece.is_empty() && piece.len() <= CHUNK_SAMPLES && piece.iter().all(|&sample| sample == 0));
                written += piece.len();
                ControlFlow::Continue(())
            });
            assert!(done.is_continue() && written == samples, "{ms} ms: {written}");
        }
        // Seven weeks of it, and the host stops at the third piece
        let mut pieces = 0;
        let done = write_silence(u32::MAX, |_| {
            pieces += 1;
            if pieces == 3 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        });
        assert!(done.is_break() && pieces == 3);
    }
}

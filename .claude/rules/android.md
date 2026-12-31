---
paths:
  - "src/platform/android/**"
---
# Android

Moved from `CLAUDE.md` on 2026-11-23, unchanged. Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

## The app and the TTS service

- **Android: the app and the TTS service have separate native engines** in one process: `LaprdusTTS.service` and `LaprdusTTS.app` (Hilt provides the latter). The JNI library (`src/platform/android/native/src/lib.rs`) keeps one engine per handle (`nativeCreate` returns it: a number that names an engine in a table, never a pointer) and every native call takes that handle; there is no global engine. The service follows the app through saved state only: a newly saved default voice is loaded at once, and the user dictionaries switch or any dictionary write (`DictionaryRepository.changes`) reloads the dictionaries (`LaprdusTTS.reloadDictionaries()`: bundled, then the user's from `userDictionaryDir`). The engine reads them itself, every kind and language (since 2026-12-01): `nativeLoadBundledDictionaries(handle, assets)` reads the assets `dictionaries/<name>` the engine may ask for (`internal.json`, `internal_sl.json`, `spelling.json`, `emoji_sl.json`, ...; before taking the engine's lock) into `Engine::load_bundled_dictionaries_with()`, `nativeLoadUserDictionaries(handle, dir)` calls `Engine::load_user_dictionaries_from()` and returns the accent lexicon's report (logged), `nativeClearUserDictionaries(handle)` when the switch is off. Nothing in Kotlin parses a dictionary for the engine any more (`UserDictionaries.kt` and the per-entry adders are gone; `DictionaryJson` serves the editor only). Sequences such as "set the request's rate and pitch, then synthesize" and voice loads run inside `LaprdusTTS.exclusive { }`. **The engines outlive the service and the screens** (I-23, 2026-12-16): each keeps what it last read its dictionaries from (`DictionarySource`: the count of `changes`, `userDictionaryDir`, `userDictionariesEnabled`), and `reloadDictionariesIfStale()` reads them again when any differs. The service calls it in `ensureConfiguredVoiceLoaded()` (a service started again finds its engine's voice loaded) and on every count of `changes`, the first included; never `drop(1)` that flow, or an entry written while the service was stopped is not heard until the next write.

## Android

The Gradle project is `src/platform/android/` (it was `android/` at the root before the migration to Rust).

### Build Architecture

The Android app uses:
- **Hilt** for dependency injection
- **Jetpack Compose** for UI
- **cargo-ndk** for the native library: `liblaprdus.so` is the JNI crate `src/platform/android/native` (`laprdus-android`), which links the engine
- **Shared voice data** from `data/voices/`

### Building Android

```bash
# Once: the Rust targets and cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-ndk

# Simply run Gradle - it generates the voice data and builds the native library itself
cd src/platform/android
./gradlew assembleDebug
```

**What Gradle does by itself** (`app/build.gradle.kts`):
1. `generateVoiceData` runs `cargo xtask data` (voice data in `data/voices/`, dictionaries in `data/dictionary/`); its input is every `data/<language>/` folder (all of `data/` but those two), so a language folder may come or go (`data/sr` went with Vlado on 2026-12-01)
2. `buildNativeLibrary` runs `cargo ndk` for `arm64-v8a`, `armeabi-v7a`, `x86_64` and `x86` (`--platform 24`, `build --release -p laprdus-android`) into `app/build/rustJniLibs`. It first asks rustup whether the four Rust targets are installed and fails with the `rustup target add` command for the missing ones (without rustup the check is skipped); a missing target otherwise shows only as rustc's "can't find crate for `std`" in the middle of the cargo output, under a Gradle error that names nothing but cargo's exit code. The library is built optimized for debug builds of the app too: an unoptimized synthesizer is too slow for a screen reader, and Rust keeps its bounds checks in release builds
3. `copyVoiceData` and `copyDictionaries` copy voice data and dictionaries to the APK assets; they are `Sync` tasks, not `Copy` (2026-12-01), so a file no longer staged (Vlado.bin, a language's file from a build of another branch) leaves the assets too

**Manual steps** (to see where a failing build stops):
```bash
# 1. Voice data and dictionaries (from project root)
cargo xtask data

# 2. The native library for one ABI (from project root; ANDROID_NDK_HOME must name the NDK)
cargo ndk -t arm64-v8a --platform 24 build --release -p laprdus-android

# 3. Then build Android app (from src/platform/android/)
cd src/platform/android
./gradlew assembleDebug
```

### Voice Data Pipeline

```
data/hr/Josip/*.wav  ─────▶ cargo xtask data (the engine's pack())
                              │
                              ▼
                        data/voices/Josip.bin
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
    Android app          NVDA addon           SAPI5 installer
  (assets from           (copied by           (copied by
   data/voices/)          SCons)               InnoSetup)
```

### Toolchain, target and Play requirements (build 35, November 2026)

AGP 9.5.1 (built-in Kotlin; there is no `kotlin-android` plugin), Gradle 9.9.0, Kotlin 2.4.21, KSP 2.3.13, Compose BOM 2026.09.00 (ui 1.12.1, material3 1.4.0), NDK r30 (30.0.16248370), which cargo-ndk uses as the linker and sysroot of the four Android Rust targets (the native library is the Rust crate `src/platform/android/native`; the NDK compiles no source of ours any more), Java/Kotlin target 17, `compileSdk` and `targetSdk` 37 (Android 17). Icons are Material Symbols vector drawables in `res/drawable/ic_*.xml` (`material-icons-extended` is unmaintained and gone); `hiltViewModel()` comes from `hilt-lifecycle-viewmodel-compose`, and `navigation-compose` is a dependency of its own. The androidTest classpath pins `espresso-core` 3.7.0 and `runner` 1.7.0, which nothing calls directly: without them Compose's test rules bring Espresso 3.5, which calls `InputManager.getInstance()`, gone in Android 17 (every Compose test fails there). The accessibility checks bring Guava, so `listenablefuture` is excluded from the androidTest configurations, and `fragment` 1.9.1 / `concurrent-futures` 1.3.0 are pinned in the app (Hilt and profileinstaller brought old ones). Robolectric 4.17 runs the unit tests on SDK 37 with `--add-exports=java.base/jdk.internal.access=ALL-UNNAMED` (set in `app/build.gradle.kts`). `gradle.properties` keeps no AGP 9 opt-out; R8 runs in strict full mode.

- **16 KB pages** (Google Play blocks updates without them from 1 February 2027): the Rust library is linked with `-Wl,-z,max-page-size=16384` on every ABI (`.cargo/config.toml`, `[target.'cfg(target_os = "android")']`), together with `-Wl,-z,now` and `-Wl,-z,relro` (symbols bound at load, read-only relocations). How to check: `zipalign -c -P 16 -v 4 <apk>`, `llvm-readelf -lW liblaprdus.so` (LOAD 0x4000 on all four ABIs), and the instrumented tests on an API 37 16 KB emulator (`system-images;android-37.0;google_apis_playstore_ps16k;x86_64`, AVD `Laprdus_API37_16KB`); these checks were recorded for the C++ library of build 35 and are to be repeated on the Rust one.
- **Memory safety:** the engine is safe Rust (`unsafe` is forbidden in it; the JNI crate has it only for its exported names), bounds checks stay on in release builds, and the JNI library catches a panic and returns the call's failure value, so a fault does not take the screen reader's voice down. Cargo builds the library with `--release` for debug builds of the app too: an unoptimized synthesizer is too slow for a screen reader. Play has no MTE or hardening requirement. Release bundles carry native symbol tables (`ndk.debugSymbolLevel = "SYMBOL_TABLE"`) for Play's crash and ANR reports.
- **Memory and DEX (Play's core vitals from February 2027):** the release-like build uses about 69 MB PSS with Settings open and TalkBack speaking (the debug build 127 MB), DEX 2.6 MB (the 25 % shrinking rule applies above 10 MB). No wake locks.
- **Android 17 background audio:** the engine process plays `speak()` audio itself. On Android 17 with target 37, TalkBack's speech and a background app's speech through Laprdus play (`dumpsys audio`: the AudioTrack is `started`, `mutedState:none`; no `AudioHardening` entry): a client's binding keeps the process at bound-foreground-service state. `BackgroundSpeechTest` in `baselineprofile/` speaks from another process.
- **Baseline profile:** module `src/platform/android/baselineprofile` (`BaselineProfileGenerator`, `SettingsBenchmark`, `BackgroundSpeechTest`); the profile is checked in under `app/src/main/generated/baselineProfiles/` (`mergeIntoMain`). Do not regenerate it with Gradle on the S22 (Gradle's connected tasks uninstall the app): install `app-nonMinifiedRelease.apk` and `baselineprofile-nonMinifiedRelease.apk` with `adb install -r` and run `am instrument -w -e class com.hrvojekatic.laprdus.baselineprofile.BaselineProfileGenerator -e targetAppId com.hrvojekatic.laprdus com.hrvojekatic.laprdus.baselineprofile/androidx.test.runner.AndroidJUnitRunner`, then pull `/sdcard/Android/media/com.hrvojekatic.laprdus.baselineprofile/BaselineProfileGenerator_generate-startup-prof.txt` into both `baseline-prof.txt` and `startup-prof.txt`. Settings scroll on the S22, benchmarkRelease: frame CPU P50 3.0 ms, P99 13.8 ms with the profile (3.2 / 14.4 without).

### Settings screen and TalkBack

`ui/screens/SettingsScreen.kt` follows Android's settings guidelines: sections with `heading()` titles (Voice; Apps and screen readers, the four force switches; Reading; Reading pauses; Dictionaries; About) over groups of rounded rows (`ui/components/SettingsRows.kt`: `SettingsSection`, `SwitchRow`, `SliderRow`, `ClickableRow`, `ExpandRow`, `ChoiceDialog`), a plain `TopAppBar` (a collapsing one draws its title twice and moves while TalkBack speaks), a `Column` with `verticalScroll` (every node is in the accessibility tree), `widthIn(max = 840.dp)`. "More voice settings" (`ExpandRow`, `rememberSaveable`, collapsed on every visit) holds acceleration, inflection, volume boost (a `VoiceQualitySlider` since 2026-12-31, DataStore key `volume_boost_level`; the switch's key `volume_boost` is read while there is no level, on as 75), the four voice quality settings and, after brightness, bass, midrange and treble (2026-12-01, the midrange 2026-12-02: `VoiceQualitySlider`s with "Restore default", 0-100 in 5 % steps, 50 the sound exactly as it is, a shelf below 200 Hz, a peak at 1 kHz (500 Hz to 2 kHz) and a shelf above 4 kHz, each from -12 to +12 dB; DataStore keys `bass`, `mid` and `treble`, `TTSSettings.bass`/`mid`/`treble`, `LaprdusTTS.bass`/`mid`/`treble` through the JNI `nativeSetBass`/`nativeSetMid`/`nativeSetTreble` into `VoiceParams::bass`/`mid`/`treble`, set by `applySettings()` only when changed; "Niski tonovi", "Srednji tonovi", "Visoki tonovi" in hr and sr, "Nizki toni", "Srednji toni", "Visoki toni" in sl); **the pause between words** is the last slider of Reading pauses and **"Backquote voice tags"** a switch of Reading (2026-12-22; DataStore keys `word_pause`, 0, and `voice_tags`, off; SSML needs no setting, and the force switches keep it from changing what they force: `.claude/rules/markup.md`, "Tony niskie", "Tony średnie", "Tony wysokie" in pl); TalkBack says "collapsed"/"expanded" from its expand/collapse actions, so it has no state description of its own. The screen takes `SettingsActions` (implemented by `SettingsViewModel`); the view model updates the state first and saves through one ordered writer on IO that outlives it, and makes no engine calls of its own (the main screen's engine and the service follow the saved settings; `LaprdusTTS.applySettings()` sets only what changed, `distinctUntilChanged()` in both collectors). Sliders commit on `onValueChangeFinished` (TalkBack's `setProgress` calls it too) and move in steps (`ui/settings/SettingFormat.kt`: 5 % for every percentage, 50 ms for the pauses, 5 ms for a pause between words of up to 200 ms; one TalkBack swipe is one step); **"Restore default" is a button right after every slider** (the maintainer's request of 2026-12-02, I-16), a TalkBack stop of its own named for its setting (`restore_default_speed`, "Vrati zadanu brzinu": the same texts as Apple's), disabled while the slider is at its default; the label is on the `IconButton`'s own semantics, not its icon's, so the node TalkBack gets has no labelled child. It stays a custom action of the slider too ("Vrati zadano (50 %)"). From build 35 (2026-11-07) to 44 the button had cleared semantics and only the action reached TalkBack, which the maintainer took for the buttons being gone. **Every slider shows and says a percentage** (the maintainer's request of 2026-12-02, I-15; the pauses their milliseconds): the rate, the pitch and the acceleration are `ScaleSlider`s, a position of 0-100 % in 5 % steps, 50 % their normal 1.0 and 0 % and 100 % the ends of the voice's range (`SettingFormat.value()` / `position()`, the engine's `params::slider_value()` / `slider_position()` in Kotlin: change them together); the settings stay multipliers in DataStore, so a saved 1.5 shows as 65 %, and a rate of a formant voice moves x1.149 a step (0.05x before). The acceleration says its top rate after the percentage (`acceleration_value`: "50 % (do 350 riječi/min)"). `SettingFormat.multiplier()` and the "x" are gone. `format_percent` / `format_milliseconds` have the CLDR spacing ("50 %" hr and sl, "50%" en, sr and pl). **Voices by language (2026-12-01):** the voice dialog lists the voices of the language spoken (`followedLanguage ?: uiState.language`) under their names in it (`VoiceInfo.speaks()`, `nameIn()`, `names`, a `Map` the JNI `nativeGetVoiceInfo` passes to `VoiceInfo`'s constructor: "hr" to "Krešimir"); a saved voice that does not speak that language (Josip, a phone in Slovenian) shows as `voice_stood_in` ("Josip (in this language: Boštjan)") in the row and in the dialog, where it is listed too so that the choice shows (`VoiceInfo.listedIn()`, 2026-12-02); `SettingsViewModel.selectLanguage()` and switching "Force language" on change a voice that does not speak the language to Zvonko (`VoiceInfo.STAND_IN_ID`). The service lists 80 system voices (`VoiceName.all()`: no `josip-sl` or `josip-pl`; a saved `josip-sl` parses as `zvonko-sl`, a `josip-pl` of the first Polish test builds as `zvonko-pl`), `onGetDefaultVoiceNameFor` gives Zvonko where the configured voice does not speak the language, and the engine's stand-in speaks a request for such a language. Tests: `LaprdusTTSServiceTest` (80, names, parsing), the instrumented `LaprdusTTSEngineEndToEndTest`, `LaprdusTTSServiceInstrumentedTest` (`aVoiceSpeaksTheLanguagesItIsNamedIn`: Zvonko speaks Slovenian for Josip) and `SettingsScreenAccessibilityTest` (`voiceList_followsTheLanguageSpoken`).

What Samsung TalkBack 16 says (`TalkBackSpeechTest`): "Uključeno, Slova kao glasovi, Pri slovkanju i tipkanju, Prekidač, Dodirnite dvaput da biste prebacili"; "50 %, Brzina govora, Klizač, Prelazak prstom prema gore ili dolje za prilagodbu" ("1,0x" until 2026-12-02; the test checks that every slider's value is a percentage, a pause's in ms, and never a multiplier); "Glas, Zvonko, Dodirnite dvaput…"; "sažeto, Više postavki glasa, Ubrzanje, Intonacija, …". The state first is TalkBack's own element description order (a TalkBack setting); title and summary follow in the order shown. Two Compose 1.12 traps: a merging node with semantics children gets its `contentDescription` moved to a fake child node, which TalkBack does not read on a SeekBar, and `Modifier.background(color, shape)` is a semantics node (a `Shape` property), so the stock M3 slider thumb made every slider "1,0x, Klizač" (then a multiplier) without its name: `SliderThumb` draws the thumb instead, and `everySlider_reachesTalkBackWithItsName` checks the platform `AccessibilityNodeInfo` of every slider. Texts of a row are merged children, never cleared and replaced by a content description.

**Letters as sounds is not shown in Polish** (2026-12-02, `.claude/rules/spelling.md`): the ViewModel asks the engine once (`LaprdusTTS.languageSpellsBySound`, JNI `nativeLanguageSpellsBySound`) and keeps the languages spelled by names in `SettingsUiState.lettersByNameLanguages`; `ReadingSection` leaves the switch out while the language spoken (`followedLanguage ?: uiState.language`, as the voice section) is one of them. Tests: `SettingsScreenAccessibilityTest.spellingSwitch_*`, `PolishSpeechInstrumentedTest.polishLettersAreNamedWithLetterSoundsOn`.

**A switch row sets its own state description** (`state_on`, `state_off` in `SwitchRow`; 2026-12-31, I-349). TalkBack and SandFly see the state text Compose gives a `Role.Switch` and so wait at a toggle for `CONTENT_CHANGE_TYPE_STATE_DESCRIPTION`; since Compose 1.11 that event comes only when the `StateDescription` property itself changes, and otherwise `CONTENT_CHANGE_TYPE_CHECKED` alone, which neither of them speaks. A checkbox has no state text and is spoken at the tap. A new switch outside `SwitchRow` needs the same. `TalkBackSpeechTest` reads the texts of Samsung's TalkBack, which sends the parts of a row one by one, and of Google's TalkBack and SandFly, which send them in one text with commas.

TalkBack says a typed character as a single grapheme (the service spells it, `isSingleGrapheme()`), a capital letter and a deleted character as text ("veliko slovo N", "Tekst w je izbrisan"; Samsung's TalkBack also "Izbrisano: w", "Besedilo »w« je izbrisano"): the engine recognizes those two messages itself and spells their character (`.claude/rules/spelling.md`), so nothing in Kotlin needs to know them. `SpeechRequestLog` shows exactly what TalkBack sent.

### Serbian in Latin script (2026-12-29, I-290)

The Serbian texts are in Latin script and stand in `res/values-sr`, which Android takes for Cyrillic and does not give to a phone set to Serbian (Latin). The build makes the folder `values-b+sr+Latn` from it (the task `SerbianLatinTexts` in `app/build.gradle.kts`, without the two names the nightly has of its own): **never add that folder by hand**, edit `values-sr`. Test: `InterfaceLanguageTest`.

### The dictionary editor (2026-12-29, I-293, I-294)

- The fields, the dictionary and the open entry outlive a turned phone and the end of the process (`rememberSaveable`, `SavedStateHandle` in `DictionaryViewModel`), and a screen takes taps only while it is the open one (`isOpen` in `DictionaryActivity`): a second tap on Save closed the list too.
- It lists what the engine reads: `DictionaryJson.entryKeys()` is a copy of `Kind::entry_keys()` in `src/common/dictionary/mod.rs`, as `DictionaryType.entryKeys` of the Apple app is; change the three together. The entries of a file that is not JSON come from the engine (`LaprdusTTS.dictionaryEntries()`). A file that cannot be read is never written.
- What is wrong with a field goes into `semantics { error(...) }`: TalkBack speaks no live region inside a text field.

### Dark mode (2026-12-23)

The screens are Compose's and follow the system by themselves (`ui/theme/Theme.kt`). The window behind them is the activity theme's, which is what shows before the first screen is drawn: `res/values/themes.xml` is the light one, `res/values-night/themes.xml` the dark one, and **a change to `Theme.Laprdus` goes into both**. Until 2026-12-23 there was only the light one, so opening the app in dark mode began with a nearly white window (about 20 recorded frames on an emulator, none now). There is no dark mode setting in the app. To look at it: `adb shell cmd uimode night yes`, then record a cold start with `screenrecord`.

### Android storage layout (Direct Boot)

`LaprdusTTSService` is `android:directBootAware="true"` so TalkBack can use Laprdus on the lock screen after a reboot, before the first unlock. Everything the service needs at that point lives in **device-protected (DE) storage** under `/data/user_de/0/<pkg>/files`:

- settings DataStore: `datastore/laprdus_settings.preferences_pb` (opened via `deviceProtectedDataStoreFile`, process singleton in `LaprdusStorage`)
- user dictionaries: `user.json`, `spelling.json`, `emoji.json` (written atomically via `AtomicFiles`), and the accent lexicon `accents.json` (edited as the fourth dictionary type, `DictionaryType.ACCENTS`); since 2026-12-01 also a file of each kind for each language, `user_sl.json`, `spelling_hr.json`, `emoji_sr.json`, `accents_bs.json` (`DictionaryType.fileName(language)`), whose entries the engine takes before those of the file for every language while that language is spoken

Voice data and bundled dictionaries load from APK assets, so synthesis itself never depends on storage.

**Dictionaries by language (2026-12-01).** The Dictionaries screen (`DictionaryListScreen`) has a Language selector under the type selector, built the same way (`DictionaryDropdown`: an `ExposedDropdownMenuBox` in a row with merged semantics, `Role.DropdownList`, the label as content description and the value as state description): All languages (the file for every language) and every language by name. `DictionaryViewModel.selectLanguage()` keeps the type, a new type keeps the language (`DictionaryUiState.selectedLanguage`); `DictionaryRepository.loadDictionary(type, language)` edits that one file (`getCurrentLanguage()`; an unknown language is a failure and leaves the file being edited as it was). In an accent file of one language the entry editor shows that language disabled (TalkBack says "disabled") and saves the entry with it: the engine refuses an entry of another language there. `LaprdusStorage.DICTIONARY_FILE_NAMES` stays the four files the CE-to-DE migrator moves: the language files came later. **An action on an entry is confirmed** (the maintainer's request of 2026-12-16): after an entry is added, saved, duplicated or deleted, the list screen shows a Material snackbar, "Entry added", "Entry saved", "Entry duplicated", "Entry deleted" (`dict_notice_*`, in every language of the app), which goes by itself; a snackbar and not a toast, as Android's guidelines ask for feedback inside the app, and it is a polite live region, so TalkBack says it without moving its focus. It waits until the list screen is resumed (the transition from the edit screen has ended) and a second more (`SETTLE_MS`): TalkBack moves its focus to the list when the edit screen closes, and before that wait it said only "Upozorenje", the snackbar's pane title, and never "Unos je dodan" or "Unos je spremljen" (S22, 2026-12-16; spoken 10 times out of 10 with it). `DictionaryViewModel` puts a `DictionaryNotice` (the `DictionaryAction` and an id of its own, so that two deletions are two messages) into `DictionaryUiState.notice` only when the repository's write succeeded (a failed one shows its error as before), and the screen calls `noticeShown(id)` when the message has gone; a newer notice replaces the message on screen. Opening an entry, or the screen of a new one, ends the notice (`setEditingEntry()`): the list screen leaves the composition then and cannot report its message shown, so the message would come again on the way back. The edit screen returns to the list after its actions, so their messages are shown there; the deletion keeps its confirmation dialog and gets no Undo. Tests: `DictionaryViewModelTest` (the notices), the instrumented `DictionaryListScreenTest`. Tests: `DictionaryRepositoryTest` (names, isolation, round trip), `DictionaryViewModelTest`, and the instrumented `LaprdusTTSEngineEndToEndTest.aSlovenianUserEntryAppliesInSlovenianOnly` (a `user_sl.json` entry applies in Slovenian and not in Croatian; it switches the user dictionaries on and puts back the file and the setting).

**Migration.** Builds 10 and earlier stored this data in credential-encrypted (CE) storage (`/data/user/0/<pkg>/files`), which is unreadable while locked. `SettingsMigrator` and `DictionaryMigrator` copy it once after unlock: DE values win, legacy values only fill missing keys, every step is crash-safe and idempotent (re-running after a crash converges), and the migrators are re-armed on `ACTION_USER_UNLOCKED`, on a rate-limited delayed retry, and on the next process start. Debug builds can force a crash at a named step by writing a `MigrationCrashPoint` name into `files/debug/crash_point` in the DE directory.

**Failure policy.** Storage problems (unreadable or corrupt DE/legacy files, failed copies) never crash: they are logged, defaults are used, a localized notice is shown in the Settings screen (settings) or the Dictionaries screen (dictionaries), and migration is retried later. Only "no voice loadable at all" (requested voice and the default-voice fallback, `zvonko`, both fail) throws `LaprdusEngineUnavailableException`, and only from the synthesis path, so `speak()` returns ERROR and TalkBack can switch engines. A DE crash marker bounds this to 3 throws per 10 minutes; after that the service reports `callback.error()` per utterance instead.

**Backup rules.** `backup_rules.xml` and `data_extraction_rules.xml` must stay empty: with no rules the framework backs up both CE and DE files, while adding any `<include>` flips the file to include-only and silently drops everything not listed.

## Android Device Testing

#### ADB Path (Developer Machine)

The Android SDK platform-tools are located at:
```
C:\Users\hrvoj\AppData\Local\Android\Sdk\platform-tools\adb.exe
```

On the macOS machine:
```
~/Library/Android/sdk/platform-tools/adb
```

#### Device Testing Commands

```bash
# Check for connected devices
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" devices

# Install debug APK on connected device
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" install -r "src/platform/android/app/build/outputs/apk/debug/app-debug.apk"

# Install release APK on connected device. Gradle leaves it unsigned (the project has no signing
# config for it) and adb refuses it so: sign it first, here with the debug key (apksigner is in the
# SDK's build-tools)
apksigner sign --ks ~/.android/debug.keystore --ks-pass pass:android --out app-release.apk \
  "src/platform/android/app/build/outputs/apk/release/app-release-unsigned.apk"
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" install -r app-release.apk

# Uninstall app from device
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" uninstall com.hrvojekatic.laprdus

# View device logs (filter by app)
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" logcat -s "Laprdus"
```

#### Complete Android Build and Test Workflow

```bash
# From project root directory

# 1. Build the debug APK
cd src/platform/android && export JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" && ./gradlew assembleDebug && cd ../../..

# 2. Install on connected device
"/c/Users/hrvoj/AppData/Local/Android/Sdk/platform-tools/adb.exe" install -r "src/platform/android/app/build/outputs/apk/debug/app-debug.apk"
```

#### The JNI contract (2026-12-02)

The JVM unit tests never load `liblaprdus.so`, so a native call that does not match the Kotlin side shows only on a device, and there as an `Error` (`NoSuchMethodError`) that nothing catches. On 2026-12-01 `VoiceInfo` got a ninth constructor parameter (`names`) that `nativeGetVoiceInfo` did not pass: the app and the speech service crashed at every start, also for TalkBack on the lock screen (I-10). Since then:

- `JniContractTest` (a unit test, so CI runs it) reads `native/src/lib.rs` and checks that the constructor `nativeGetVoiceInfo` calls (`VOICE_INFO_CONSTRUCTOR`, parsed as a JNI descriptor) exists on `VoiceInfo`, that the sink method the streaming synthesis calls (`onAudio([B)Z`) exists on `LaprdusTTS.AudioSink`, and that every `external fun` of `LaprdusTTS` has its exported function and every export its `external fun`. A new constructor parameter, a renamed native method or a changed signature fails it.
- No JNI call leaves a Java exception pending: a failed call is logged with its stack and cleared (`or_failure()` in `lib.rs`), and the native method returns its failure value (null, false, -1). The one exception left pending on purpose is the one the `AudioSink` throws, which is the service's own.
- **A round that touches Android is not done until the instrumented tests have run on the phone** (`am instrument`, below), not only compiled: the crash of I-10 would have shown in the first of them. On 2026-12-02 their first run on the S22 also found two tests the round of 2026-12-01 had left behind: `aSlovenianUserEntryAppliesInSlovenianOnly` did not switch "Force language" off (the phone has it on), and `everySlider_reachesTalkBackWithItsName` still counted 13 sliders without bass and treble.

#### Android Test Commands

Run from `src/platform/android/` with `JAVA_HOME` set (Windows: `/c/Program Files/Android/Android Studio/jbr`, macOS: `/Applications/Android Studio.app/Contents/jbr/Contents/Home`):

```bash
cd src/platform/android
./gradlew testDebugUnitTest lintDebug          # JVM unit tests, lint
./gradlew assembleDebug assembleDebugAndroidTest
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb install -r -t app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
adb shell am instrument -w com.hrvojekatic.laprdus.test/androidx.test.runner.AndroidJUnitRunner
```

Notes:
- On the S22 do not use `connectedDebugAndroidTest`: Gradle's connected tasks uninstall the app afterwards, which loses the phone's settings and TalkBack's engine. Install with `adb install -r` and run `am instrument` (add `-s <serial>` with the emulator connected). The device must be unlocked for the UI tests ("No compose hierarchies found" when it is locked).
- `am instrument` kills the app process, and TalkBack often does not reconnect to its engine: afterwards run `adb shell "settings put secure tts_default_synth com.google.android.tts; sleep 2; settings put secure tts_default_synth com.hrvojekatic.laprdus"`. Anything using UiAutomator without `FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES` (the baseline profile generator, the macrobenchmarks) leaves `enabled_accessibility_services` empty, which switches TalkBack off: restore it with `settings put secure enabled_accessibility_services com.samsung.android.accessibility.talkback/com.samsung.android.marvin.talkback.TalkBackService` and `settings put secure accessibility_enabled 1`.
- The first `testDebugUnitTest` run downloads Robolectric's android-all SDK 37 jar into `~/.m2`; the Robolectric tests pin `@Config(sdk = [37])`.
- `SettingsScreenAccessibilityTest` checks the Compose semantics locale-independently (strings from the resources), each slider's platform `AccessibilityNodeInfo` (16 sliders), the rate as a percentage (1.5x on a formant voice is "65 %", range 0-100 in 19 steps, "Restore default (50 %)", `SetProgress(50)` sets 1.0) and the acceleration's percentage with its top rate, the restore button after every slider (`everySlider_isFollowedByItsRestoreButton`, its platform node `everyRestoreButton_reachesTalkBackWithItsName`, enabled away from the default, disabled at it), one stop per setting and one per restore button (28 collapsed, 47 expanded; 21 and 31 before the restore buttons were stops, 2026-12-02), and runs the Accessibility Test Framework (`enableAccessibilityChecks()`, API 34+).
- `ui/TalkBackSpeechTest` (with `TalkBackWalker`) runs only where TalkBack is on and Laprdus is its engine: it focuses every node with `UiAutomation` (`FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES`) and records what TalkBack sends to the service (`service/SpeechRequestLog.kt`, debug builds only; also logcat tag `LaprdusSpeech` while `files/debug/log_speech` exists in device-protected storage). `everySettingIsSpokenInFull` asserts the title before the summary, the name and value of every slider, its restore button as the next stop, and the focus-to-audio latency; `recordSettingsTranscript` writes the transcript to logcat (tag `TalkBackWalker`). Injected `input swipe` gestures are not TalkBack gestures. Settings, November 2026, debug build: 28 stops (43 before), focus to first audio median 198 ms.

#### Testing Checklist for Android

- [ ] Device connected and recognized by `adb devices`
- [ ] APK installs successfully
- [ ] App launches without crashes
- [ ] TTS engine appears in Android TTS settings
- [ ] Voice synthesis works correctly
- [ ] Settings screen is accessible with TalkBack
- [ ] All controls (sliders, switches, dropdowns) work with TalkBack
- [ ] Direct Boot: with a PIN set, reboot and do NOT unlock; TalkBack must speak through Laprdus on the lock screen with the saved voice/speed; `logcat -s LaprdusTTSService` shows `userUnlocked=false`; after unlock the receiver fires and dictionaries reload
- [ ] Migration: install the previous build, save settings and a dictionary entry, update, verify values survive (`SettingsMigrator`/`DictionaryMigrator` "Migrated" in logcat) and that a forced crash via `/data/user_de/0/com.hrvojekatic.laprdus/files/debug/crash_point` (debug builds) recovers on the next start

## The settings screen and its saves

`SettingsViewModel` shows a change at once and saves it in a queue. What the
storage holds is shown only when every queued save is done (`SettingsSaves.followSaved()`;
2026-12-25, I-134): until then the first of two quick steps of a slider came back
from the storage while the second was still being saved, and the slider jumped
back. A save that failed therefore shows the stored value again, with the error.
The queue is `SettingsSaves`, apart from the ViewModel, which no JVM test can make
(`LaprdusTTS` loads the native library). Test: `SettingsSavesTest`.

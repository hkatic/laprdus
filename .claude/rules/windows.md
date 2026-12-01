---
paths:
  - "src/platform/windows/**"
  - "installers/windows/**"
  - "tests/windows/**"
  - "tests/nvda/**"
  - "scripts/build-all.cmd"
---
# Windows: legacy build, installer, Configurator languages, NVDA add-on

Moved from `CLAUDE.md` on 2026-11-23, unchanged. Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

#### Windows 7 SP1, 8 and 8.1 (the legacy build)

Rust's Windows targets need Windows 10 since Rust 1.78, and some users are on older systems. The Windows programs are therefore built a second time, from the same crates, for Windows 7 SP1, 8 and 8.1 (`src/platform/windows/legacy/README.md` has the whole story):

```bash
rustup toolchain install nightly-2026-10-30 --component rust-src   # once; the name is in src/platform/windows/legacy/toolchain.txt
cargo xtask windows-legacy
python tests/windows/test_legacy_imports.py
```

Output: `dist/windows-legacy-x64/` (`laprd64.dll`, `laprdus.exe`, `laprdgui.exe`) and `dist/windows-legacy-x86/` (`laprd32.dll` and the same two programs).

- **Targets** `x86_64-win7-windows-msvc` and `i686-win7-windows-msvc` (tier 3: no standard library is shipped, so it is built from its sources with `-Zbuild-std` by the nightly `toolchain.txt` names, run through rustup; `LAPRDUS_LEGACY_TOOLCHAIN` overrides it). The workspace keeps the stable compiler: there is no `rust-toolchain.toml`, and nothing but this step uses the nightly.
- **Flags** (`LEGACY_RUSTFLAGS` in `tools/xtask/src/main.rs`): the C runtime linked statically (`+crt-static`; those systems do not come with it) and `combase.dll` delay-loaded (`/DELAYLOAD:combase.dll`, `delayimp.lib`). The `windows` crate takes `CoTaskMemAlloc`, `CoTaskMemFree` and `CoCreateFreeThreadedMarshaler` from `combase.dll`, which Windows 7 does not have; the crate `laprdus-win7` (`src/platform/windows/legacy/compat`) defines the delay-load helper's hook `__pfnDliNotifyHook2`, which answers the request for `combase.dll` with `ole32.dll`, where all three have always been.
- **The code is the same in both builds.** The SAPI5 driver and the Configurator link `laprdus-win7` under `cfg(target_vendor = "win7")` (one `use laprdus_win7 as _;` each) and differ in nothing else; do not add Windows-version branches to them. The ordinary build does not contain the crate, and its import table is what it was.
- **Who gets which build:** the installer carries both and installs by the Windows version (`IsLegacyWindows` in its `[Code]`: major version below 10), under the same file names; `MinVersion=6.1sp1`. The NVDA add-on carries the 32-bit legacy driver and Configurator as `laprd32_legacy.dll` and `laprdgui32_legacy.exe` and loads them in a 32-bit NVDA on Windows below 10 (`_is_legacy_windows()` in `_laprdus.py`, the same check in the global plugin); there is no 64-bit NVDA for those systems. A legacy program also runs on Windows 10 and 11.
- **NVDA on old Windows:** NVDA 2023.3.4 is the last for Windows 7 SP1 and 8 (Python 3.7, 32-bit), NVDA 2025.3.3 the last for Windows 8.1 and for 32 bits (Python 3.11), NVDA 2026.1 and later are 64-bit on Windows 10 and later (Python 3.13). The add-on's files must therefore stay Python 3.7 (`python tests/nvda/test_python37.py`); its manifest (`minimumNVDAVersion` 2019.3) admits all of them. NVDA before 2024.2 has no `speech.extensions.filter_speechSequence` and NVDA before 2024.4 ignores the manifest's `symbolDictionaries` section, so on Windows 7 and 8 the global plugin puts its speech filter in front of NVDA's `processText()` and loads the Slovenian symbol dictionary into NVDA's own symbol data itself (since 2026-11-24, a tester's report from Windows 7: dates in Croatian, not in Slovenian; `.claude/rules/numbers-dates.md`, "NVDA before 2024.2 and 2024.4").
- **Checked without a Windows 7 machine:** `tests/windows/test_legacy_imports.py` reads the import tables of the six staged files (nothing from a DLL Windows 7 lacks; `combase.dll` only delay-loaded, and only for functions of Windows 7's `ole32.dll`) and calls the driver's hook. The other Windows tests take a legacy file as an argument (`python tests/windows/test_sapi5_driver.py dist/windows-legacy-x64/laprd64.dll`), and the legacy driver gives the same audio as the ordinary one.
- **Not verified (November 2026):** nothing has been run on Windows 7, 8 or 8.1 themselves: installing, SAPI5 hosts, NVDA 2023.3.4 and 2025.3.3, the Configurator, the CLI's playback (`cpal` 0.16). The targets are tier 3, so a newer nightly may break the build: change `toolchain.txt` only to a nightly that builds, and rerun the tests.

#### SAPI5 Installer (InnoSetup)

```bash
# First the voice data and both architectures of the Windows programs
cargo xtask data
cargo xtask windows
cargo xtask windows-legacy   # the same for Windows 7 SP1, 8 and 8.1 (dist/windows-legacy-*)

# The NVDA add-on, which the installer carries
(cd src/platform/windows/nvda && scons)

# Then build installer
iscc installers/windows/laprdus_sapi5.iss
```

Output: `installers/windows/Output/Laprdus_SAPI5_Setup_2.1.0.exe`

The installer is in English, Croatian, Bosnian, Serbian, Slovenian and Polish (Slovenian and Polish: Inno Setup's own `Languages\Slovenian.isl` and `Languages\Polish.isl`, with the Laprdus messages as `slovenian.*` and `polish.*` in the script's `[CustomMessages]`; the others carry theirs in `Croatian.isl` / `Bosnian.isl` / `Serbian.isl`; `Bosnian.isl`, 0x141A, bs-Latn-BA, was made from `Croatian.isl`, and the two are changed together). A new message goes into all six; `python tests/windows/test_installer_languages.py` checks that every language has every Laprdus message and every message the script uses, and that our `.isl` files have the standard messages of the installed Inno Setup. Setup shows no language dialog (`ShowLanguageDialog=no`): it takes the display language of Windows, with an exact match on `LanguageID`, then the first entry of the same primary language (hr, sr and bs share 0x1A, so `Serbian.isl` has 0x241A, sr-Latn-RS, and Serbian and Bosnian in Cyrillic get Croatian), then the first entry, English; `/LANG=croatian` and the like force one. The installer carries both builds of the programs, `dist/windows-x64|x86` for Windows 10 and later and `dist/windows-legacy-x64|x86` for Windows 7 SP1, 8 and 8.1, and installs the one for the Windows it runs on (`Check: IsModernWindows` / `IsLegacyWindows`, `MinVersion=6.1sp1`; an installer made by Inno Setup 6.3 or later runs on Windows 7 SP1 and later), so build both before it. The installer carries the NVDA add-on (`src/platform/windows/nvda/laprdus-<version>.nvda-addon`, so build the add-on before the installer; it is installed into the install directory): where NVDA is installed (the `.nvda-addon` file type is registered), the last page has a checkbox, on by default, "Install the Laprdus add-on for NVDA" (`[Run]`, `postinstall shellexec runasoriginaluser skipifsilent`), which opens the add-on with NVDA, and NVDA asks whether to install it, as when the file is opened by hand. The add-on can still be installed on its own. The bundled dictionaries are installed as a set (since 2026-12-01): `[InstallDelete]` removes every `{app}\dictionaries\*.json` and `[Files]` installs every staged `data\dictionary\*.json`, those for every language and those of single languages (`emoji_sl.json`, `emoji_pl.json`), so the pronunciation dictionary is `internal.json` there (it was installed as `dictionary.json`, which the engine reads only when `internal.json` is missing) and a language's file that is no longer staged goes.

#### Laprdus Configurator languages

`laprdgui.exe` has string tables in English, Croatian, Serbian (Latin, ekavian), Slovenian and Polish (since 2026-12-01, a first translation for the Polish tester) in `laprdus_config.rc`; the dialog templates are language-neutral and all their text is set from the tables at run time. `select()` (`src/platform/windows/configurator/src/ui_language.rs`) picks the table from Windows's display language (`GetUserDefaultUILanguage()`) or from `--language=<tag>`, which the NVDA add-on passes with NVDA's language, and sets it with `SetThreadUILanguage()`, which works without that language pack installed. Bosnian reads Croatian; any other language reads English. There must be no `LANG_NEUTRAL` string table: the loader prefers it over the thread's language (with one, the configurator was Croatian under an English Windows). The Test button speaks through Zvonko's SAPI5 token of that language (Croatian under English, Janusz under Polish; `test_token()`, by the token's `VoiceId` and `Language`), with `IDS_TEST_TEXT` in the language it speaks. **There is no voice choice** since 2026-12-01: SAPI5 programs choose the voice by token, so the Voice combo box and its strings went (`IDC_VOICE_NOTE`, `IDS_VOICE_NOTE`, says so at the top of the voice group), the rate and pitch sliders have the formant voices' range 0.25x-4.0x (the engine narrows it for the recorded voices), and `voice.default` of `settings.json`, which the command-line program still reads, is kept as it is. The decimal separator and the percent format come from the tables too (`1,5x`, `50 %` in hr and sl, `50%` in sr and pl; CLDR). The "Voice quality..." dialog has six sliders since 2026-12-01: head size, breathiness, roughness, brightness, then Bass and Treble ("B&ass:" / "&Treble:", "&Bas:" / "&Visoki tonovi:" in hr and sr, "&Nizki toni:" / "&Visoki toni:" in sl, "Tony &niskie:" / "Tony &wysokie:" in pl; `speech.bass`, `speech.treble`), and "Restore defaults" puts all six back to 50; they apply to SAPI5 (NVDA has its own). **The dictionary editor's Language combo** (2026-12-01, `IDC_DICT_LANG_COMBO`, label `IDS_DICT_LANG_LABEL` 1272, "Lan&guage:" / "&Jezik:" / "&Język:"; 1271 is `IDS_ACCENT_LANG_PL`) sits beside the type: "All languages" and the engine's languages (`IDS_ACCENT_LANG_*`, Polish too), so the editor opens `user.json` or `user_sl.json`, `accents.json` or `accents_hr.json` and so on (`src/platform/windows/configurator/src/dictionary.rs`, `dictionary_dialog.rs`); a change of language saves first, as a change of type does, and in an accent file of one language the entry dialog shows that language, cannot change it and saves the entry with it. Tests: `python tests/windows/test_configurator_language.py` (runs the real dialogs on a desktop of their own, checks the tables, access keys and text fit) and the unit tests of `ui_language.rs` (`cargo test -p laprdus-configurator`: display language and tag to table).

#### NVDA Addon

**CRITICAL BUILD RULES - FOLLOW EXACTLY:**

1. **ALWAYS use SCons to build the NVDA addon:**
   ```bash
   cd src/platform/windows/nvda
   scons
   ```

2. **NEVER do any of the following:**
   - NEVER manually create the .nvda-addon file using Python's zipfile or any archive tool
   - NEVER manually edit `addon/manifest.ini` - it is AUTO-GENERATED by SCons from `buildVars.py`
   - NEVER manually edit `addon/locale/*/manifest.ini` - these are AUTO-GENERATED
   - NEVER manually edit `addon/doc/en/readme.html` - it is AUTO-GENERATED from `readme.md`

3. **To modify addon metadata** (name, version, description, etc.):
   - Edit `src/platform/windows/nvda/buildVars.py` - this is the ONLY place to change addon info
   - SCons reads buildVars.py and generates manifest.ini automatically

4. **To modify addon documentation**:
   - The manual exists in five languages, and SCons converts each to HTML automatically: `src/platform/windows/nvda/addon/doc/hr/readme.md` (Croatian, the source), `src/platform/windows/nvda/readme.md` (English, the base language, copied to `addon/doc/en/` by the build), `src/platform/windows/nvda/addon/doc/sr/readme.md`, `src/platform/windows/nvda/addon/doc/sl/readme.md` and `src/platform/windows/nvda/addon/doc/pl/readme.md` (Polish, since 2026-12-01). NVDA opens the one of its language, else English. Change them together, then run `python tests/nvda/test_manuals.py`
   - It is rendered by Python-Markdown with the extensions in `buildVars.markdownExtensions` (tables, fenced code, heading anchors that keep diacritics), not GitHub's renderer: nested list items take 4 spaces, a list or table needs a blank line before it, and a code block inside a list is indented, not fenced

5. **To add/modify translations**:
   - Edit `.po` files in `src/platform/windows/nvda/addon/locale/*/LC_MESSAGES/`
   - SCons compiles .po to .mo files automatically

Output: `src/platform/windows/nvda/laprdus-*.nvda-addon`

**Automatic Resource Handling**: The NVDA addon SCons build automatically:
- Copies DLLs from `dist/windows-x64/` and `dist/windows-x86/` (staged by `cargo xtask windows`)
- Copies GUI executables (`laprdgui.exe` as `laprdgui64.exe` and `laprdgui32.exe`) for the Laprdus Configurator
- Copies the 32-bit driver and Configurator for Windows 7 SP1, 8 and 8.1 from `dist/windows-legacy-x86/` (staged by `cargo xtask windows-legacy`) as `laprd32_legacy.dll` and `laprdgui32_legacy.exe`
- Copies voice data from `data/voices/` to `addon/synthDrivers/laprdus/voices/`
- Copies dictionaries from `data/dictionary/` to `addon/synthDrivers/laprdus/dictionaries/`: `internal.json`, `spelling.json` and `emoji.json` (required) and every staged dictionary of a single language (`*_*.json`, today `emoji_sl.json`)
- Deletes from those two folders, before packing, every file it no longer carries (since 2026-12-01: the `Vlado.bin` of an earlier build, a dictionary staged on another branch), because the packer zips whatever is under `addon/`
- **Every one of these inputs is required** (since 2026-11-23): each is a source of the add-on's target, so a missing `dist/` or `data/` file fails `scons` ("Source ... not found, needed by target ...", after a hint naming the step that makes it) instead of packing an older copy left in the add-on's folder, as it did until then (the packer zips whatever is under `addon/`). `scons pot` and `scons -c` need none of them. `scons legacy=no` builds an add-on without the build for Windows 7 SP1, 8 and 8.1 and deletes stale legacy copies before packing; CI and both `build-all` scripts build the legacy programs first, so they use the default.

**The global plugin's speech filter**: `globalPlugins/laprdus/__init__.py` registers `_speechFilter.filter_sequence()` with `speech.extensions.filter_speechSequence` (NVDA 2024.2+; in NVDA 2019.3 to 2024.1 `_speechFilter.ProcessTextHook` puts the same rules in front of the `processText()` of NVDA's speech module), which runs before NVDA's symbol processing whenever Laprdus speaks: through the add-on's driver or through NVDA's SAPI5 driver (`sapi5`, `sapi5_32`) with a Laprdus voice. It keeps the dates and the periods between digits that NVDA's Slovenian table would drop (`.claude/rules/numbers-dates.md`, "A date in every written form"). It was the synth driver's until 2026-11-23, so the SAPI5 voices under NVDA did not have it (a tester's report: dates in Croatian, not in Slovenian). Test without NVDA or a build: `python tests/nvda/test_global_plugin.py`. The add-on's mandatory Slovenian symbol dictionary (`locale/sl/symbols-laprdus.dic`) corrects NVDA's Slovenian table for every synthesizer: « and » at the level "most", `-` and `—` preserved as in the hr, sr, bs and en tables. NVDA 2024.4 and later load it from the manifest; before that the global plugin loads it into NVDA's data (`_symbols.SymbolDictionaryHook`).

**NVDA Menu Integration**: The addon includes a globalPlugin that adds a "Laprdus" submenu to NVDA's Tools menu with:
- "Laprdus Configurator..." - Opens the configuration GUI (launches the correct 32/64-bit exe)
- "Laprdus on the Web" - Opens the Laprdus website

**Complete Build Command** (recommended):
```bash
# Build everything needed for NVDA addon
./scripts/build-all.sh nvda
# Or on Windows CMD:
scripts\build-all.cmd nvda
```

**Manual Build** (if master script unavailable):
```bash
# 1. Build voice data and stage the dictionaries first
cargo xtask data

# 2. Build both SAPI5 DLLs, the CLI and the config GUI for both architectures (dist/windows-x64, dist/windows-x86)
cargo xtask windows
cargo xtask windows-legacy   # the same for Windows 7 SP1, 8 and 8.1 (dist/windows-legacy-*)

# 3. Build NVDA addon (automatically copies DLLs, GUI executables, voice data, and dictionaries)
cd src/platform/windows/nvda && scons
```

**Localization**: The addon is in English (its base language), Croatian (hr), Serbian (sr, Latin, ekavian), Slovenian (sl) and Polish (pl), by NVDA's language through `addonHandler.initTranslation()`. The manifest's description and changelog are translated only while the msgids match `buildVars.py` to the letter: change them together. Translation files are in:
- `src/platform/windows/nvda/addon/locale/hr/LC_MESSAGES/nvda.po`
- `src/platform/windows/nvda/addon/locale/sr/LC_MESSAGES/nvda.po`
- `src/platform/windows/nvda/addon/locale/sl/LC_MESSAGES/nvda.po`
- `src/platform/windows/nvda/addon/locale/pl/LC_MESSAGES/nvda.po`

The SCons build automatically compiles .po files to .mo files using either `msgfmt` (if available) or Python's `polib` library as a fallback. Install polib with: `pip install polib`

## Testing

### SAPI5 Voices

After installing SAPI5, test with PowerShell:
```powershell
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$synth.SelectVoice("Laprdus Zvonko - Croatian")   # or "Laprdus Krešimir - Croatian", "Laprdus Boštjan - Slovenian" ...
$synth.GetInstalledVoices() | % { $_.VoiceInfo.Name }   # the 64 Laprdus voices
$synth.Speak("Dobar dan!")
```

SAPI5 registers one voice token for every voice in every language it speaks (the maintainer's request of 2026-12-01; four language tokens "Laprdus Croatian" ... from October to then, and "Laprdus Polish" in the first Polish test builds, one per voice before that): "Laprdus <name> - <language>", "Laprdus Zvonko - Croatian", "Laprdus Krešimir - Croatian", "Laprdus Boštjan - Slovenian", "Laprdus Janusz - Polish", "Laprdus Dalmacija Klapa - Slovenian", "Laprdus Đedo - Serbian"; 17 in Croatian, Serbian and Bosnian, 13 in Slovenian and in Polish, 77. **The drivers write them**: `DllRegisterServer` (`src/platform/windows/sapi5/src/tokens.rs`, from `voice::VOICES`, `Voice::name_in()`, gender and age, so a new voice, name or language needs no installer change) in the registry view of its own architecture, after removing every other token of the class; `DllUnregisterServer` removes them; the installer registers `laprd32.dll` (`regserver 32bit`) and `laprd64.dll` (`regserver 64bit`), removes every token of the class at `ssInstall` before that, and moves a Windows default voice (`HKCU\Software\Microsoft\Speech\Voices\DefaultTokenId`) that was a language token to Zvonko's token of the language. The key `Laprdus_<language number><rank>_<code>_<id>` (`Laprdus_100_hr_zvonko`, `Laprdus_106_hr_stojan`, `Laprdus_204_sr_djedo`, `Laprdus_400_sl_zvonko`, `Laprdus_500_pl_zvonko`) is ASCII and stable, the rank the voice's index in the registry plus one, the default voice ranked 0 and marked `VendorPreferred`; hosts save it (NVDA's sapi5 driver, Windows' default voice), so do not change the scheme. The ranks of the voices after Josip moved up by one on 2026-12-01, when Vlado (index 1) was removed, before any release had them (`Laprdus_107_hr_stojan` became `Laprdus_106_hr_stojan`). Each token: `VoiceId`, `Language` (the short code), `Attributes` `Name`, `Language` (LCID in hex), `Gender`, `Age`, `Vendor` = Laprdus. The token chooses the voice and the language (`Voice::new()`: `VoiceId`, else Zvonko; `settings.json`'s `voice.default` is the CLI's alone). SAPI switches tokens by itself on a `<lang langid>` tag (NVDA's automatic language switching writes one): with one token per language the Slovenian token with `<lang langid="41a">` spoke the Croatian token's samples (checked 2026-11-23); which of 13-17 tokens it picks now is to be checked by hand (`TODO.md`). Where SAPI keeps the voice for a language it does not speak, Zvonko speaks for it (the engine's stand-in). There is no language key in `settings.json`. Tests: the unit tests of `tokens.rs` (`cargo test --release -p laprdus-sapi5`: the table and a registration round trip under HKCU) and the voice token cases of `tests/windows/test_sapi5_driver.py`.

**The driver's setup is every platform's** (since 2026-11-23): `Voice::new()` in `src/platform/windows/sapi5/src/lib.rs` loads the bundled dictionaries of `{app}\dictionaries` with `Engine::load_bundled_dictionaries()` (`internal.json`, or the `dictionary.json` of an installation of an earlier version, `spelling.json`, `emoji.json`, each with its `_<code>` siblings such as `emoji_sl.json`) and then calls `Engine::apply_user_config()`, the function `laprdus_load_user_config()` and Speech Dispatcher use: every setting of `settings.json` with the sentence, comma and newline pauses (the driver applied it with `set_params()` alone, which leaves the clause pauses alone, so the Configurator's pause settings were ignored by SAPI5 from the C++ version on) and the user's dictionaries of every kind and language, which come before the bundled ones ("Dictionary Updates" in `CLAUDE.md`). A change to `settings.json` or to any user dictionary of any language, or one that appears or goes (`UserConfig::files()`, `modified_times()`: a `Vec` over `settings.json` and the 20 dictionary names `user.json`, `user_hr.json` ... `accents_sl.json`), makes the engine again at the next `Speak`; until 2026-11-23 it was `settings.json` alone, until 2026-12-01 the five files for every language. **Prosody per fragment** (SAPI SDK, `SPVSTATE`): a text run ends where a fragment's `RateAdj`, `Volume` or `PitchAdj.MiddleAdj` changes (a fragment of blanks never ends one), and each run gets speed = setting × 2^(clamp(`GetRate()` + `RateAdj`, -10, 10)/10), volume = `GetVolume()`/100 × `Volume`/100, user pitch = setting × 2^(`MiddleAdj`/24), each ignored under its force switch; the driver used to take the first fragment's pitch for the whole call (a leading bookmark's, when NVDA wrote one before its first `<pitch>`) and ignored the XML's rate and volume, so NVDA's capital pitch change raised a whole spelled word or nothing. With one prosody throughout, the audio is sample for sample what it was (`python tests/windows/test_sapi5_driver.py --hashes <old dll>` and `--hashes <new dll>` print the same).

### NVDA Addon

1. Install the `.nvda-addon` file
2. Restart NVDA
3. Select "Laprdus" in NVDA's synthesizer settings; the Language setting, which comes before the Voice setting, chooses hr, sr, bs, sl or pl, and the Voice list holds the voices of that language under their names in it (17 in hr, sr, bs, 13 in sl and in pl; default Zvonko, Boštjan in Slovenian, Janusz in Polish), renewed at once when the language changes

**The voice list follows the language (2026-12-01).** NVDA fills the voice settings panel's list once, when the panel opens (`_makeStringSettingControl` keeps the voices in `panel._voices` and the `wx.Choice` in `panel.voiceList`), renews it only for a change of voice, and the synth settings ring caches its values too (2019.3 and 2026 alike). So the driver's `_set_language` refreshes them itself: `wx.CallAfter(_refreshVoicePanels)` walks `wx.GetTopLevelWindows()` for a `gui.settingsDialogs.VoiceSettingsPanel` of this synth and replaces `_voices` and the choice's items together (the changer indexes `_voices` by the selection), and `globalVars.settingsRing.updateSupportedSettings()` renews the ring. A language the voice does not speak (Josip, Slovenian) switches the voice to Zvonko through `synthDriverHandler.changeVoice()` (the ring and NVDA's voice dictionary follow). `availableVoices` always holds the voice in use: NVDA's `loadVoiceDict` indexes it by that voice and the driver fails to load without it, and NVDA sets the voice before the language in `loadSettings`, so `_set_voice` takes any voice of the registry and the driver's `loadSettings` override puts a voice saved with a language it does not speak right afterwards (Zvonko, saved). The ring saves the language alone, so `_keepSavedVoiceValid` (deferred) saves the voice where the saved pair does not fit; a change in the open panel saves nothing until OK, and Cancel's `loadSettings` brings the old pair back. NVDA names a voice dictionary after the voice's name: Stojan's in Croatian is `laprdus-Krešimir.dic`. A saved `vlado` is Josip (`LEGACY_VOICE_IDS`; Vlado was removed on 2026-12-01), so `laprdus-Vlado.dic` is no longer used. `installTasks.py` moves NVDA's SAPI5 voice (`config.conf["speech"]["sapi5"]["voice"]`, a token path) off a language token of October-November 2026 to the same language's Zvonko when that token exists, and removes the settings of driver builds before 1.0 (`sentencePause`, `commaPause`, `newlinePause`, `digitByDigit`, `inflectionEnabled`: never use these ids again) from every profile. NVDA keeps a synthesizer's settings in `config.conf["speech"][<driver>]` (there is no `speechSynths` section: the tasks looked for one until 2026-12-01, I-9, and did nothing), and its sections cannot delete a key, so the tasks delete from the profiles' own ConfigObj sections (`_profiles()`: the base configuration, then `listProfiles()` with `_getProfile()`, private but the same from 2019.3 to 2026) and mark the named ones for saving; every task is guarded, and nothing reaches the disk until NVDA saves its configuration. A saved old voice id is left to the driver, which maps it at load. Test: `python tests/nvda/test_install_tasks.py`, against `tests/nvda/nvda_config.py`, a model of NVDA's `ConfigManager` and `AggregatedSection`. The voice list's tests: the voice cases of `tests/nvda/test_driver.py` (stubs of `changeVoice`, `loadSettings`, NVDA's auto-properties, the ring, `wx.CallAfter`, the panel in `nvda_stubs.py`).

**NVDA's own settings (2026-12-01).** `_createCustomSettings()` in `addon/synthDrivers/laprdus/__init__.py` puts after NVDA's Volume: the checkbox "Volume boost" (`volumeBoost`), the four voice quality sliders (`headSize`, `breathiness`, `roughness`, `brightness`), "Bass" and "Treble" (`bass`, `treble`), all of them in the synth settings ring too, then, not in the ring, "Spell letters by their sounds" (`letterSounds`, on by default), "Speak numbers digit by digit" (`numbersAsDigits`), "Pause after a sentence (ms)", "Pause after a comma (ms)", "Pause at a new line (ms)" (`pauseAfterSentence`, `pauseAfterComma`, `pauseAtNewline`: 0-2000 ms in steps of 10, default 100) and "Spelling speed" (`spellingSpeed`, 0-100, default 50); `_applyReading()` hands the reading settings to the engine. The maintainer's decision: these are NVDA's settings, saved by NVDA per profile in `config.conf["speech"]["laprdus"]`. Each setting of `_SETTINGS_FROM_FILE` (the volume boost and the reading settings, which the driver read from `settings.json` until then) is taken from the file **once**, the first time NVDA has no saved value of it (`_seedSettingsOnce()`, called from the driver's `initSettings()` and `loadSettings()`; `isSet()` of NVDA's section ignores defaults), and written into NVDA's section; the ids taken are listed under the key `takenFromSettingsFile` of that section (not a setting: NVDA keeps a key it does not know), so a value equal to NVDA's default, which NVDA does not save, is not taken again, and NVDA's reset to factory defaults forgets the list, so the file's values are taken again. After that the Configurator's values of these apply to SAPI5 only, as its voice quality, bass, treble and inflection settings do (those were never read from the file under NVDA). The driver no longer reads `speech.volume_boost`, `numbers.mode`, `pauses.sentence`, `pauses.comma`, `pauses.newline`, `spelling.speed` and `spelling.mode` (`_loadSharedSettings()` reads them only in an NVDA without `autoSettingsUtils`, which no supported NVDA is); it still reads `force.*`, `speech.speed`, `speech.pitch`, `speech.volume`, `speech.emoji`, `pauses.spelling` and `dictionaries.user_enabled`. Every step of the seeding is guarded: nothing in it may stop the driver from loading. English access keys: "B&ass", "Spell letters b&y their sounds", "Spea&k numbers digit by digit", "Pause a&fter a sentence (ms)", "Pause at a ne&w line (ms)"; Volume boost, Treble, Pause after a comma and Spelling speed have none (only a, f, j, k, q, w, y and z are free in NVDA's voice settings); the hr, sr and sl labels are in the add-on's `.po` files, with access keys NVDA's translated voice panel leaves free. Never reuse the ids `sentencePause`, `commaPause`, `newlinePause`, `digitByDigit`, `inflectionEnabled` (see `installTasks.py` above). Tests: `test_settings_from_the_file_are_taken_once` of `tests/nvda/test_driver.py`, against `tests/nvda/nvda_config.py` (the stubs emulate `initSettings` and `saveSettings`), `test_spelling_mode`, `test_volume_boost`, `test_voice_quality`.

**The dictionaries under NVDA (2026-12-01).** The driver loads the bundled dictionaries of the add-on's `dictionaries` folder with `laprdus_load_bundled_dictionaries()` (`load_bundled_dictionaries()` of `_laprdus.py`: `internal.json`, `spelling.json`, `emoji.json` and the files of single languages next to them) and the user's with `laprdus_load_user_dictionaries()` (NULL: `%APPDATA%\Laprdus`; every kind and language, the accent lexicon too), or `laprdus_clear_user_dictionaries()` when `dictionaries.user_enabled` is off. The user's come before the bundled ones; the driver used to append `user.json` to the bundled entries, so a user's entry for a bundled word never applied. `_checkConfigChanged()`, which the speech thread calls before each synthesis, compares the times of every JSON file of `%APPDATA%\Laprdus` by name (`_configFileTimes()`), so a language's dictionary that changes, appears or goes is read before the next utterance (the bundled dictionaries, `settings.json` and the user's are reloaded); the times are recorded even when nothing is reloaded. Test: `test_user_dictionaries_by_language` of `tests/nvda/test_driver.py`.

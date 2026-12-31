---
paths:
  - "src/platform/linux/linda/**"
  - "tests/linda/**"
---
# Linda: the add-on for the screen reader Linda

Linda (github.com/getlinda/linda) is a fork of NVDA for Linux. Since 2026-12-28 Laprdus has an add-on of its own for it, asked for by the maintainer: a native library, no Windows program. The maintainer's checkout is `~/git/linda`; Linda is distributed through Nix.

Decided by the maintainer:
- It has what NVDA's **speech settings** have, and nothing else: no Laprdus menu, no Configurator. A graphical configurator for Linux is for later.
- What works in Linda too is taken from the NVDA add-on.

**The maintainer uses Linda as the screen reader of the same computer.** Never start, stop, signal or replace a running Linda, never run `linda` in the session, never write to `~/.config/linda`. Tests run in a sandbox (`tests/linda/test_in_linda.py`). The one exception (the maintainer, 2026-12-28): after finished work `scripts/linux-test-build.sh --install` puts the tested package into `~/.config/linda/addons/laprdus`; the maintainer restarts Linda. The whole procedure, with the test file for the ear, is "Testing on the Linux machine" in `AGENTS.md`.

## Files

| Path | What |
|------|------|
| `src/platform/linux/linda/addon/synthDrivers/laprdus/__init__.py` | The driver, `SynthDriver`, name `laprdus` |
| `.../laprdus/_laprdus.py` | The C API through `ctypes` (`liblaprdus.so` beside it) |
| `.../laprdus/_speechHooks.py` | The rules for the text before Linda's symbols; on only while Laprdus is the synthesizer |
| `src/platform/linux/linda/manifest.ini.in`, `addon/locale/<code>/manifest.ini` | The manifest and its translations (hr, sr, sl, pl) |
| `src/platform/linux/linda/build.py` | Packs the add-on; `cargo xtask linda` calls it |
| `tests/linda/` | The tests |

**One source for what both add-ons have.** `build.py` takes these from the NVDA add-on when it packs, and they are not copied into the folder: `globalPlugins/laprdus/_dates.py`, `_english.py`, `_signs.py`, `_speechFilter.py`, `_voiceTags.py`, `_wordSplits.py`, the translations (`nvda.po`), the Slovenian symbol dictionary and the user guide. So these modules must work in Linda too: no Windows import at their top. A new shared module goes into `SHARED_MODULES` of `build.py`; `tests/linda/test_addon.py` fails while a module the driver imports is missing.

**A new voice setting goes into both drivers**, with the same id, label, range, default and place in the list; `test_same_as_nvda.py` fails while they differ.

## Building

```bash
cargo xtask linda        # dist/linda-<arch>/linda-laprdus-<version>-<arch>.nvda-addon
```

Linux only. It needs `msgfmt` (gettext) and Python with `markdown` (`pip install markdown`; `PYTHON` names another Python than `python3`). The rules "SCons only" and "never zipfile" in `CLAUDE.md` are for the NVDA add-on for Windows: this one is written by `build.py`.

- The manifest needs `platforms = linux`; without it Linda takes an add-on for a Windows one.
- The file's name begins with `linda-` on purpose: the nightly scripts take every `laprdus-*.nvda-addon` for the Windows add-on.
- The library needs a glibc as new as the one it was built with. Linda runs on the glibc of its own Nix packages, not on the distribution's.

## How the driver differs from NVDA's

- **A pause at the start of an item is fed as `player.feed(None, size)`.** Linda, as NVDA, takes the silence out of the start of what is fed after `idle()` or `stop()` (`speech.trimLeadingSilence`), and zero bytes are silence to it. `feed(None, size)` is kept whole.
- **The text is rewritten in front of `characterProcessing.processSpeechSymbols()`** (`_speechFilter.ProcessTextHook`), behind the user's speech dictionaries, as in NVDA since 2026-12-29 (I-283); only the soft hyphens go before them, in front of `speech.speech.processText()`. Nothing is done in `filter_speechSequence`: what goes through that filter is also what Linda copies as the last spoken text and shows in braille and in the speech viewer, where an address had U+2024 for its periods.
- A stop is checked after every `feed()` too, and a stale item stops the player again, so nothing is heard after a cancel (NVDA's driver does the same since 2026-12-29, I-286).
- `terminate()` calls the base class last, and takes the hooks out first.
- `~/.config/Laprdus/settings.json` is only read: emoji, the spelling pause, the switches that force the rate, pitch and volume, and whether the user's dictionaries are used. Nothing is taken over from it once, as NVDA's driver does from the Configurator.
- The user's dictionaries and `settings.json` are looked at before every text and read again when one has changed: by time, inode and size, since every file Nix puts there has the time of 1970.
- `initSettings()` closes the driver when Linda refuses a saved value. Linda forgets a driver that fails there without a `terminate()`, and the speech thread would keep it alive to save defaults over the user's settings.
- `loadSettings()` renews the settings ring, whose list of voices is that of the language before when a configuration profile changes the language alone.
- The languages, the voices' names and what a tag means are asked of the engine (`_laprdus.languages()`, `language()`), so a new language needs no change here. English without a region is the English of the Language setting, else that of the system's region (`LC_ALL`, `LC_MESSAGES`, `LANG`, as in the CLI and Speech Dispatcher; NVDA's driver takes the regional format of Windows).
- "Spell letters by their sounds" is hidden in Polish, Spanish and English, as in NVDA (`_get_supportedSettings`; saved and loaded all the same). Never read `supportedSettings` from the class: use `_allSettings`.
- The volume boost was a switch, `volumeBoost`, until 2026-12-31 and is the slider `volumeBoostLevel` since (I-350): `_convertVolumeBoost()`, called first in `initSettings()`, turns it in every profile into 75 (on) or 50 (off). Linda refuses a saved `True` for a number and takes another synthesizer, so the old id is never used again. `test_in_linda.py` starts the real Linda with the old switch saved.
- Left out: old voice ids, old NVDA versions, the debug log (it held spoken text in the shared `/tmp`); messages go to Linda's log.

## Tests

```bash
python3 tests/linda/test_addon.py         # the package against the sources, the manifest, the translations, the declarations against the C header
python3 tests/linda/test_driver.py        # the driver with stand-ins for Linda's modules and the real library
python3 tests/linda/test_same_as_nvda.py  # the NVDA driver beside this one: settings, audio, pauses, indexes
python3 tests/linda/test_in_linda.py      # Linda itself in a sandbox: speech, the settings dialog, the installed Linda
```

All need the package (`cargo xtask linda`) first, and test what is in it; `test_addon.py` fails when it is older than the sources. That one also needs `markdown` and `configobj` (`pip install markdown configobj`). The first three run on GitHub ("Cargo tests", Linux). The last is run by hand: it needs a checkout of Linda, an installed Linda of the same version, `bwrap` and `mutter`. It has no access to the session: no sound, no keyboard, no settings, no network.

**An update can need two restarts** (a fault of Linda's, seen on 2026-12-28 in `source/addonHandler/__init__.py`): it goes through the add-on folder in the order of `os.listdir()`, and where `laprdus.pendingInstall` comes before `laprdus` the new version cannot take the old one's place in that start. The next start puts it right. The guide says so.

**Installing without Linda** (`scripts/linux-test-build.sh`; `tests/linda/test_linux_test_build.py` runs it in a sandbox): Linda takes any folder of `addons` that has a manifest, so the script unpacks the package elsewhere, loads its library once, and lets the folders change places. There is no `pendingInstall`, so one restart is enough. A running Linda keeps the library it has loaded: the file is moved, never written over, which would crash it. The script refuses while Linda has an installation or a removal of Laprdus waiting for its own restart. The version before is in `~/.local/state/laprdus-test/previous`, not in `addons`, where Linda would load it. To remove it all: the add-on in Linda's add-on store, and `~/.local/libexec/speech-dispatcher-modules/sd_laprdus`, `~/.local/share/laprdus` and `~/.local/state/laprdus-test`.

`python3 tests/linda/test_in_linda.py --listen FILE` speaks the pairs of lines of a test file for the ear through Linda, with the punctuation off, and compares them: by their samples, else by their sounds without accents and pauses (*Tom V. je*, *Tom ve je*).

**The sliders of Linda's settings go the other way than NVDA's**: the up arrow, Page Up and Home lower the value, the down arrow, Page Down and End raise it, with every synthesizer (the maintainer with eSpeak too; pressed in the sandbox, 2026-12-28). It is Linda's own fault, not the driver's; the right arrow raises the value and the left one lowers it, as they should. A test file says "right" and "left".

Linda says of itself that it will never officially support synthesizers of others (its `readme.md`), so faults of the add-on are ours to find.

---
paths:
  - "src/platform/linux/**"
  - "installers/linux/**"
  - "tests/linux/**"
---
# Linux

Moved from `CLAUDE.md` on 2026-11-23, unchanged. Claude Code loads this file when Claude reads a file matching the paths above; `CLAUDE.md` lists every topic file.

## Linux

### Overview

LaprdusTTS supports Linux through:
- **Speech Dispatcher module** (`sd_laprdus`) - Enables integration with Orca screen reader and other SSIP clients
- **Command-line interface** (`laprdus`) - Direct TTS synthesis from terminal

**Where the module finds its voices**: in `share/laprdus` of the installation it belongs to, the nearest folder above the program that has one with `Josip.bin`, else in `/usr/share/laprdus`, else in `/usr/local/share/laprdus` (`data_directory()` in `src/platform/linux/speechd/src/main.rs`; since 2026-12-28, until then only the last two). So it can be installed without a password: Speech Dispatcher also looks for modules in `~/.local/libexec/speech-dispatcher-modules`, and the voices are then in `~/.local/share/laprdus`. `scripts/linux-test-build.sh` installs it there on the maintainer's computer ("Testing on the Linux machine" in `AGENTS.md`).

### Building for Linux

```bash
# Voice data, CLI, Speech Dispatcher module and the C API library
cargo xtask build

# Build only the CLI
cargo build --release -p laprdus-cli

# Build only the Speech Dispatcher module
cargo build --release -p laprdus-speechd
```

Output: `target/release/laprdus`, `target/release/sd_laprdus`, `target/release/liblaprdus_capi.so` (installed as `liblaprdus.so.2.1.0` with the links `liblaprdus.so.2` and `liblaprdus.so`).

### Linux Dependencies

| Package | Purpose |
|---------|---------|
| Rust 1.85+ (`cargo`, `rustc`) | The engine and every program |
| `pkg-config`, `libasound2-dev` | ALSA audio output of the CLI (through the `rodio` crate; PulseAudio and PipeWire serve ALSA) |

The Speech Dispatcher module is a Rust program that speaks the module protocol over its standard input and output; it needs neither `libspeechd-dev` nor GLib to build.

Install on Debian/Ubuntu:
```bash
sudo apt install pkg-config libasound2-dev
```

Install on Fedora/RHEL:
```bash
sudo dnf install pkgconf-pkg-config alsa-lib-devel
```

### Speech Dispatcher Integration

**Automatic Configuration**: When installing LaprdusTTS via packages (deb, rpm, PKGBUILD) or the tarball's `install.sh`, Speech Dispatcher is configured automatically. No manual configuration is needed.

The installation:
1. Installs the module binary to `/usr/lib/speech-dispatcher-modules/sd_laprdus`
2. Installs the config to `/etc/speech-dispatcher/modules/laprdus.conf`
3. Adds `AddModule "laprdus"` to `/etc/speech-dispatcher/speechd.conf` only where that file has such lines for other modules; elsewhere Speech Dispatcher finds the module by itself, and one line would hide all the others
4. Sets LaprdusTTS as the default for Croatian (hr), Serbian (sr), Bosnian (bs) and Slovenian (sl)

The module lists every voice for each language it speaks, under its name in that language (since 2026-12-01: `200-Krešimir\thr-HR\tstojan`, 89 lines with Spanish and English; Josip, Detence, Baba and Đedo are not listed for sl-SI and pl-PL, and es-419 and an English list Zvonko, Stojan and Mirsad alone, in English as Michael, John and Chris), the default voice first, because Orca takes the first one of a language where the user has chosen none (I-312); English without a region is resolved by `Language::resolve()` with the region of `LC_ALL`, `LC_MESSAGES` or `LANG`; `SET SYNTHESIS_VOICE` finds a voice by any of its names; `SET LANGUAGE` calls `Engine::set_language()` and keeps the voice, and Zvonko speaks for a recorded voice in Slovenian; `MALE1` is Zvonko for every language (MALE2 Josip, MALE3 Đedo, FEMALE1 and FEMALE2 Baba, CHILD_MALE Detence).

**What an answer means to the server (2026-12-29).** A `303` to a `SET` block makes Speech Dispatcher drop the message that follows, and every later one with the same settings: so a voice the module does not have keeps the one in use and the block is taken (I-265). `703 STOP` is a stop by the user, at which Orca's Say All ends: a message without a sound is `701 BEGIN` and `702 END` (I-266). Standard error is the server's log, on a disk that can be full: write to it with `write_log()`, never with `eprintln!`, which panics there (I-311). `KEY` (`control_x`): the name as text, a single sign at its end spelled (`key_name()`, I-313). `cap_let_recogn` and index marks (700) are not done.

**The same rules as the other platforms (2026-11-23).** The module loads the bundled dictionaries of its data directory with `Engine::load_bundled_dictionaries()` (its `load_bundled_dictionaries()`: `internal.json`, `spelling.json` and `emoji.json`, each with the files of single languages next to it, `emoji_sl.json` , `emoji_pl.json` and `emoji_es.json` today and whatever `internal_<code>.json` or `spelling_<code>.json` a later build stages; until 2026-11-23 the module had no emoji names at all) and then the user's configuration as `Engine::load_user_config()` applies it (`Module::start_engine()`), which is `Engine::apply_user_config()` of SAPI5 and the C API: the pauses of `settings.json` too (it applied the file with `set_params()` alone, which leaves the clause pauses alone) and the user's dictionaries of every kind and language in `~/.config/Laprdus` (`user.json`, `user_sl.json` ...), which since 2026-12-01 come before the bundled ones, so a user's entry wins over a bundled one for the same text (a `user.json` used to replace `internal.json`, a user `emoji.json` the bundled emoji names; "Dictionary Updates" in `CLAUDE.md`). Since 2026-12-15 a `settings.json` that is there is never written by a reading (I-68: one that cannot be read gives the defaults and keeps its content), and where there is none and none can be written `Engine::load_user_config()` still applies the defaults and the user's dictionaries (I-69). `cargo xtask install` installs every staged JSON of `data/dictionary/` next to the voice data, so the packages carry the files of single languages too. Speech Dispatcher wraps a text message in `<speak>` and writes its `<`, `>`, `&` as `&lt;`, `&gt;`, `&amp;` (`insert_index_marks()` in its `src/server/index_marking.c`; its own `module_strip_ssml()` reads those and `&quot;`, `&apos;`): `message_text()` gives a text message to the engine as SSML (`Markup::Ssml`, since 2026-12-22; until then it stripped the tags), so a client's own markup is followed and the five named and the numeric references are read (`decode_entities()`, one pass, `&amp;lt;` stays `&lt;`), while a character or a key comes as it is (a typed `<` was stripped to nothing) and a spelled message has its tags taken out. The voice tags and the pause between words come from `settings.json` (`speech.voice_tags`, `pauses.words`; `.claude/rules/markup.md`). Apple's `SSMLParser.decodeEntities` reads them the same way. Tests: `cargo test --release -p laprdus-speechd` (`a_text_message_is_read_without_its_markup_and_with_its_entities`, `the_bundled_emoji_names_are_loaded_slovenian_and_polish_too`, which needs `data/dictionary` from `cargo xtask data`).

**What the server does to a text before the module gets it (2026-12-30, I-257, I-259, I-275).** Speech Dispatcher 0.12 normalizes it (NFKC: *1½* is *11⁄2*, *m²* *m2*, *CO₂* *CO2*) and, at the punctuation mode "none", makes a blank of *=, +, \*, @* and of the fraction's bar: *1½ šalice* arrives as *11 2 šalice*, and at "some" as *11 podijeljeno sa 2 šalice* (its `symbols.dic` of the language; in Bosnian the bar stays). Assume nothing about it: ask the server itself with a module that writes down what it gets. The fraction is put together by the module, only before a measure (`fractions()`), or by the engine where the bar is left (`join_fractions()`), the equals sign of a subtraction that comes out right by the module (`equals_signs()`); a sum or an address leaves nothing to go by. `spd-say -m some` keeps the signs: use it to see what the engine does with them.

**A panic of the engine costs its message, not the module (2026-12-23, I-96).** Everything that uses the engine runs through `Module::guarded()`: a message the engine panics at is answered with `703 STOP`, as a stopped one, after the lines that came meanwhile were looked at as after any message; a setting it panics at with `303`. Until then the module caught none, as the C API, the Android library and the SAPI5 driver do, and a panic ended its process in the middle of the message. **The engine is made anew after a caught panic** (`restart_engine()`: `start_engine()` with the voice and the language the server asked for last, `Module::voice` and `language`, then the server's rate, pitch, volume and pitch range): when this was written the engine put the user's voice, language and settings back only when a text with markup ended, so one that panicked in the middle stayed in the language and at the rate of that text. Since 2026-12-24 (I-99) the engine puts them back after a panic too (`Engine::guarded()`, `.claude/rules/streaming.md`), for the hosts that keep it; the module goes on making a new one, which holds nothing of the fault whatever it was. A new engine has a stop request of its own, so the thread that reads the server's lines holds a `Stop`, which follows the engine in use; **a new way of making the module's engine goes through `start_engine()`**, or the engine after a panic is another than the one the module started with. The panic's message is on standard error, which Speech Dispatcher keeps in its log of the module. A panic at the start is `399 ERR CANT INIT MODULE`; one in `restart_engine()` itself ends the process. Tests: `a_panic_of_the_engine_costs_the_message_it_came_in` and `a_setting_the_engine_panics_at_is_refused_and_the_rest_are_taken`, which run the module's command loop with a channel in the server's place and a buffer for its output (`Served`; `Module::out`, and `config_dir` for a settings folder that is not the user's), and provoke the panic with a voice loader that panics, so they need no known fault of the engine. `start_engine()` also reads the English the user chose (`Module::english`, `voice.english`), so the module has it with an engine made anew: `the_users_english_outlives_a_panic`.

After installation, restart Speech Dispatcher:
```bash
systemctl --user restart speech-dispatcher
```

Test with spd-say:
```bash
spd-say -o laprdus "Dobar dan!"
spd-say -o laprdus -l hr "Hrvatski tekst"
spd-say -o laprdus -l sr "Srpski tekst"
spd-say -o laprdus -l sr -y "Milorad" "Milorad je Zvonko na srpskom"
spd-say -o laprdus -l hr -y "Krešimir" "Krešimir je Stojan na hrvatskom"
spd-say -o laprdus -l bs -y "Josip" "Josip govori bosanski"
```

**Manual Configuration** (only if automatic configuration fails):
```
# Add to /etc/speech-dispatcher/speechd.conf:
AddModule "laprdus" "sd_laprdus" "laprdus.conf"
DefaultModule laprdus  # Optional: set as default
```

### Linux Package Locations

| Component | System Path |
|-----------|-------------|
| Library | `/usr/lib/liblaprdus.so` (Arch), `/usr/lib/<multiarch>/` (Debian, Ubuntu), `/usr/lib64/` (Fedora) |
| CLI | `/usr/bin/laprdus` |
| Voice data | `/usr/share/laprdus/` |
| Speech Dispatcher module | where the distribution's Speech Dispatcher loads its modules: `/usr/lib/speech-dispatcher-modules/sd_laprdus` (Debian, Ubuntu, amd64 and arm64 alike), `/usr/lib64/speech-dispatcher-modules/` (Fedora), `/usr/lib/speech-dispatcher/speech-dispatcher-modules/` (Arch, built with `--libexecdir=/usr/lib/speech-dispatcher/`; the PKGBUILD passes `--moduledir`). Speech Dispatcher (`src/server/speechd.c` upstream) scans three folders: the user's (`~/.local/libexec/speech-dispatcher-modules`), its `MODULEBINDIR` (`${libexecdir}/speech-dispatcher-modules`, where its own modules are) and, for compatibility, `OLDMODULEBINDIR` (`${libdir}/speech-dispatcher-modules`). Until 2026-11-23 the Arch package put the module in the last (`/usr/lib/speech-dispatcher-modules`), where it was found too; it now goes next to Arch's own modules |
| Module config | `/etc/speech-dispatcher/modules/laprdus.conf` |

### Linux Installation

#### From packages

```bash
# Debian/Ubuntu
sudo apt install ./laprdus_2.1.0-1_amd64.deb   # one package (apt, unlike dpkg -i, also installs speech-dispatcher): CLI, library, Speech Dispatcher module, voice data, dictionaries

# Fedora/RHEL
sudo dnf install ./laprdus-2.1.0-1.fc*.x86_64.rpm  # one package as well

# Arch Linux
makepkg -si  # From PKGBUILD directory
```

#### From tarball

```bash
tar xf laprdus-2.1.0-linux-x86_64.tar.xz
cd laprdus-2.1.0-linux-x86_64
sudo ./install.sh            # or: sudo ./install.sh /opt/laprdus; without root: ./install.sh ~/.local
```

`install.sh` replaces a file and never writes into it, since the module runs while a screen reader speaks (*Text file busy*, I-297). Under another prefix than `/usr` and `/usr/local` the module is put beside its voices, which it looks for above its own folder, and Speech Dispatcher's folder gets a link. Without root there is no module. `tests/linux/test_install_scripts.sh` tries it and the packages' scripts with the block in `speechd.conf` in a folder of its own: the block is written in seven places (deb twice, rpm twice, Arch, the tarball, `installers/linux/scripts/speechd-configure.sh`), so change them together.

#### From source

```bash
cargo xtask build
sudo cargo xtask install --prefix /usr
```

`cargo xtask install` copies the files (default prefix `/usr/local`; `--destdir` stages for a package). Adding the module to `speechd.conf` and restarting Speech Dispatcher is done by the packages' and the tarball's own scripts, not by this step: see "Manual Configuration" above.

## Linux tests and packages

#### Testing Checklist for Linux

- [ ] `cargo xtask build` builds the C API library (`liblaprdus_capi.so`), the CLI (`laprdus`) and the Speech Dispatcher module (`sd_laprdus`) without errors
- [ ] `cargo test --release --workspace` passes
- [ ] CLI `-h` displays help correctly
- [ ] CLI `-l` lists all 17 voices with their native language and their names in the languages they speak
- [ ] CLI synthesizes audio to WAV file correctly
- [ ] All voices synthesize correctly (josip, detence, baba, djedo, zvonko, stojan, mirsad, the singing presets), and `-L hr|sr|bs|sl|pl|es|en-US|en-GB|en-AU` switches the language of any of them among the languages it speaks (`-v josip -L sl` is refused)
- [ ] Formant voice tests pass (`cargo test --release --test formant`)
- [ ] Recorded voice tests pass (`cargo test --release --test recorded`, needs `data/voices` or `LAPRDUS_DATA`)

#### Packages built and tested in containers (2026-11-23)

The maintainer does not always have the four distributions at hand, so the packages are built and tested in Docker containers, on the developer's machine and in GitHub Actions alike:

```bash
scripts/linux-packages.sh                      # all four formats, this machine's architecture
scripts/linux-packages.sh deb rpm              # some of them
scripts/linux-packages.sh --arch x86_64 arch   # the other architecture (on Apple silicon emulated: slow)
scripts/linux-packages.sh --no-test tarball    # build only
scripts/linux-packages.sh --test-only --image debian:13 deb   # test what is built, on one system
```

Needs only Docker (or Podman, `DOCKER=podman`) and Git; on the Mac OrbStack, Docker Desktop or colima. `scripts/build-all.sh linux-packages [options]` runs the same.

- `installers/linux/ci/source.sh` packs the working tree as Git sees it (uncommitted changes and new files included; the real index is not touched) into `dist/linux-packages/laprdus-<version>.tar.xz`, the tarball the spec's `Source0` and the PKGBUILD take, after checking that `Cargo.toml`, the head of `debian/changelog`, the spec's `Version` and the PKGBUILD's `pkgver` agree (and, with `LAPRDUS_RELEASE_TAG`, the tag). With `LAPRDUS_NIGHTLY=YYYYMMDD` (the nightly builds, `.claude/rules/nightly.md`), the tarball's copies of the three get a release below the version's own: deb `2.1.0-0~nightlyYYYYMMDD`, rpm `0.nightlyYYYYMMDD`, Arch `pkgrel=0.YYYYMMDD`. `build.sh` checks with the distribution's own comparison that a package other than `<version>-1` sorts below it.
- `installers/linux/ci/build.sh <format> <tarball>` builds in one container from that tarball (never in the checkout), into `dist/linux-packages/<arch>/`. `linux-packages.sh` hands it the name `source.sh` printed: until 2026-12-24 (I-101) it took the first `laprdus-*.tar.xz` of the folder, so where one of an earlier version lay, the old version was packed again and passed its tests.
- `installers/linux/ci/test.sh <format>` installs the package in a fresh container with the distribution's own package manager (so the dependencies must resolve, `speech-dispatcher` included; the tarball with its `install.sh` and the default prefix `/usr/local`), runs `tests/linux/test_package_install.sh` with `LAPRDUS_TEST_STRICT=1` (a skip is a failure) and `tests/linux/test_install_scripts.sh`, removes the package and checks nothing is left (the CLI, the library in the linker's cache, the module, the block in `speechd.conf`).

| Format | Built in | Tested on |
|--------|----------|-----------|
| deb | `ubuntu:22.04`, Rust from rustup (Debian 12's rustc is 1.63) | Debian 12, 13; Ubuntu 22.04, 24.04, 26.04 |
| rpm | `fedora:44`, Fedora's Rust | Fedora 44, 45 |
| arch | `archlinux:latest`, Arch's Rust, makepkg as a user | Arch Linux |
| tarball | `ubuntu:22.04`, Rust from rustup | Debian 12, Fedora 45, Arch Linux |

One package per format serves every system of its row: the programs are Rust and link only glibc, libgcc and ALSA, so they are built on the oldest C library of the row (glibc 2.35 of Ubuntu 22.04). The lists are in `build_image()` and `test_images()` of `scripts/linux-packages.sh`, the only place: bump Fedora there when a release comes (`fedora:latest` was 45 in November 2026). x86_64 and aarch64 both, except Arch: there is no official arm64 `archlinux` image, so the PKGBUILD's `aarch64` is untested.

The package test checks the Speech Dispatcher module three ways: it lies in the folder where Speech Dispatcher's own modules are; it answers the module protocol (`INIT`, `SPEAK`, the text, `.`, then `QUIT` after `702 END`, since a `QUIT` stops the speech) with `705 AUDIO` blocks, which needs neither a server nor a sound card; and a Speech Dispatcher started by `spd-say` lists it (`spd-say -O`) and its voices (`spd-say -o laprdus -L`). Until 2026-11-23 the script ended after its first result (`((PASSED++))` under `set -e`), looked for the library only in `<prefix>/lib` and the module only in `/usr/lib/speech-dispatcher-modules`, and listed voices where it meant modules.

**GitHub Actions** (`.github/workflows/linux-packages.yml`): one job per format and architecture (x86_64 on `ubuntu-24.04`, aarch64 on `ubuntu-24.04-arm`; free for the public repository), each running `scripts/linux-packages.sh --arch <arch> <format>`; the packages are kept as artifacts for 14 days. It runs on a push to `dev` or `beta` that touches the engine, the C API, the CLI, the Linux programs, the data, the packaging or the build configuration, by hand (Actions > Linux packages > Run workflow, or `gh workflow run linux-packages.yml --ref dev`), and on a tag `v*`: then, when every job has passed, a **draft** release gets every package, the source tarball and `SHA256SUMS-linux` (added to the release if the tag has one already); the maintainer writes the notes and publishes it. A tag with a hyphen (`v2.1.0-rc1`) makes a pre-release.

#### Linux Package Testing (if building packages)

The packages build with Cargo (`cargo xtask build`, then `cargo xtask install --destdir ...`); the exact steps are in `.claude/skills/build-deb`, `build-rpm`, `build-arch` and `build-tarball`.

```bash
# Debian package (the debian directory is linked to the project root for the build)
ln -sfn installers/linux/deb/debian debian && dpkg-buildpackage -us -uc -b -rfakeroot -d; rm -f debian

# Arch package (the PKGBUILD takes laprdus-2.1.0.tar.xz next to it)
installers/linux/ci/source.sh installers/linux/arch && cd installers/linux/arch && makepkg -sf

# Tarball: dist/linux-<arch>/laprdus-<version>-linux-<arch>.tar.xz
cargo xtask dist

# An installed package or tarball
tests/linux/test_package_install.sh /usr
```

#### Building RPM Package (Fedora)

Natively, the RPM build requires running on a Fedora system (native or WSL); `scripts/linux-packages.sh rpm` builds and tests it in containers on any machine with Docker.

**1. Install build dependencies:**
```bash
sudo dnf install -y rpm-build rpmdevtools cargo rust gcc pkgconf-pkg-config alsa-lib-devel
```

The engine needs Rust 1.85 or newer. Cargo downloads the crates of `Cargo.lock` during the build, so the build needs network access.

**2. Set up rpmbuild tree:**
```bash
rpmdev-setuptree
```

**3. Create source tarball and build:**
```bash
# From project root (xz: the spec's Source0 is .tar.xz)
installers/linux/ci/source.sh ~/rpmbuild/SOURCES

# Copy spec and build (--nodeps when Rust comes from rustup, not dnf)
cp installers/linux/rpm/laprdus.spec ~/rpmbuild/SPECS/
rpmbuild -ba ~/rpmbuild/SPECS/laprdus.spec
```

The spec builds with `cargo xtask build` and installs with `cargo xtask install --destdir %{buildroot} ...`.

**4. Output files:**
```
~/rpmbuild/RPMS/x86_64/laprdus-2.1.0-1.fc*.x86_64.rpm      # Main package (CLI, library, Speech Dispatcher module, voice data, dictionaries)
~/rpmbuild/RPMS/x86_64/laprdus-devel-2.1.0-1.fc*.x86_64.rpm # Dev headers
~/rpmbuild/SRPMS/laprdus-2.1.0-1.fc*.src.rpm               # Source RPM
```

**5. Copy to project directory:**
```bash
cp ~/rpmbuild/RPMS/x86_64/laprdus*.rpm ~/rpmbuild/SRPMS/laprdus*.rpm \
    installers/linux/rpm/
```

**6. Install and test:**
```bash
sudo rpm -ivh ~/rpmbuild/RPMS/x86_64/laprdus-2.1.0-1.fc*.x86_64.rpm

# Test
laprdus -l              # List voices
laprdus "Dobar dan"     # Speak text
laprdus -o test.wav "Test"  # Save to file
spd-say -o laprdus "Zdravo" # Via Speech Dispatcher
```

**Note:** The Speech Dispatcher module is part of the main RPM (`%{_libdir}/speech-dispatcher-modules/sd_laprdus`): it is a Rust program that needs no Speech Dispatcher headers to build. The library has the soname `liblaprdus.so.2`.

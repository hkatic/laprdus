//! `cargo xtask <step>`: the build steps Cargo does not do by itself.
//!
//! `data` turns the per-language sources in `data/<language>/` into the
//! files every platform ships:
//!
//! - `data/voices/<Voice>.bin`, one packed file per folder of recordings
//!   (`data/hr/Josip/*.wav` becomes `Josip.bin`);
//! - `data/dictionary/`: `internal.json` (the pronunciation dictionary),
//!   `spelling.json` and `emoji.json` of Croatian, the base language whose
//!   dictionaries are those for every language, and the dictionaries of
//!   each other language that has its own (`data/<code>/dictionary.json`,
//!   `spelling.json`, `emoji.json`) as `internal_<code>.json`,
//!   `spelling_<code>.json` and `emoji_<code>.json`, which the engine uses
//!   while that language is spoken (`Engine::load_bundled_dictionaries()`).
//!
//! Both folders are build products and are not checked in. Whatever else
//! is in them (the `Vlado.bin` of a build before 2026-12-01, the dictionary
//! of a language staged on another branch) is removed, because the
//! installer, the NVDA add-on, the Android app and `install` ship every file
//! there.
//!
//! `windows` builds the Windows programs for x64 and x86 and stages them
//! under the names the installer and the NVDA add-on take them by:
//! `dist/windows-x64/` with `laprd64.dll` (the SAPI5 driver, which also
//! exports the C API), `laprdus.exe` and `laprdgui.exe`, and
//! `dist/windows-x86/` with `laprd32.dll` and the same two programs.
//!
//! `windows-legacy` builds the same three for Windows 7 SP1, 8 and 8.1, which
//! the targets above no longer run on, into `dist/windows-legacy-x64/` and
//! `dist/windows-legacy-x86/` under the same names: see
//! `src/platform/windows/legacy/README.md`.
//!
//! `build`, `install` and `dist` (Linux and macOS) are described in
//! `install.rs`.

mod install;

use laprdus::concatenative::voice_data::pack;
use laprdus::dictionary::language_file;
use laprdus::language::Language;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

type Outcome = Result<(), Box<dyn Error>>;

/// The language whose dictionaries are the bundled ones.
const BASE: Language = Language::Croatian;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("tools/xtask is two levels down").to_owned()
}

fn has_recordings(folder: &Path) -> bool {
    fs::read_dir(folder).is_ok_and(|files| {
        files
            .flatten()
            .any(|file| file.path().extension().is_some_and(|extension| extension.eq_ignore_ascii_case("wav")))
    })
}

/// The voice files are packed without a key: the programs open the file of a
/// voice without one (`Engine::set_voice()`), so a file packed with a key
/// was a voice none of them could load.
fn data() -> Outcome {
    let data = root().join("data");
    let (voices, dictionaries) = (data.join("voices"), data.join("dictionary"));
    fs::create_dir_all(&voices)?;
    fs::create_dir_all(&dictionaries)?;
    let mut written = std::collections::HashSet::new();
    for language in Language::DICTIONARIES {
        let source = data.join(language.dictionary_code());
        let Ok(entries) = fs::read_dir(&source) else { continue };
        let mut folders: Vec<_> =
            entries.flatten().map(|entry| entry.path()).filter(|path| has_recordings(path)).collect();
        folders.sort();
        for folder in folders {
            let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let (file, missing) = pack(&folder, &[]);
            if !missing.is_empty() {
                return Err(
                    format!("{}: missing or unreadable recordings: {}", folder.display(), missing.join(", ")).into()
                );
            }
            fs::write(voices.join(format!("{name}.bin")), &file)?;
            written.insert(voices.join(format!("{name}.bin")));
            println!("data/voices/{name}.bin: {} bytes", file.len());
        }
        // The base language's are the dictionaries for every language; any
        // other language's are its own (internal_sl.json, emoji_sl.json)
        let own = (language != BASE).then_some(language);
        let copies = [
            ("dictionary.json", language_file("internal.json", own)),
            ("spelling.json", language_file("spelling.json", own)),
            ("emoji.json", language_file("emoji.json", own)),
        ];
        for (from, to) in &copies {
            let from = source.join(from);
            if from.is_file() {
                fs::copy(&from, dictionaries.join(to))?;
                written.insert(dictionaries.join(to));
                println!("data/dictionary/{to}");
            } else if language == BASE {
                return Err(format!("{} is missing", from.display()).into());
            }
        }
    }
    for (folder, extension) in [(&voices, "bin"), (&dictionaries, "json")] {
        for path in fs::read_dir(folder)?.flatten().map(|entry| entry.path()) {
            let stale = path.extension().is_some_and(|found| found.eq_ignore_ascii_case(extension));
            if stale && path.is_file() && !written.contains(&path) {
                fs::remove_file(&path)?;
                println!("{}: removed", path.strip_prefix(root()).unwrap_or(&path).display());
            }
        }
    }
    Ok(())
}

/// Packages built for Windows, with the file Cargo writes and its staged name
/// (`{bits}` is 64 or 32).
const WINDOWS: [(&str, &str, &str); 3] = [
    ("laprdus-sapi5", "laprdus_sapi5.dll", "laprd{bits}.dll"),
    ("laprdus-cli", "laprdus.exe", "laprdus.exe"),
    ("laprdus-configurator", "laprdgui.exe", "laprdgui.exe"),
];

fn windows() -> Outcome {
    let root = root();
    for (triple, folder, bits) in
        [("x86_64-pc-windows-msvc", "windows-x64", "64"), ("i686-pc-windows-msvc", "windows-x86", "32")]
    {
        let mut cargo = std::process::Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        cargo.current_dir(&root).args(["build", "--release", "--target", triple]);
        cargo.args(WINDOWS.iter().flat_map(|(package, ..)| ["-p", package]));
        if !cargo.status()?.success() {
            return Err(format!("the build for {triple} failed").into());
        }
        stage_windows(&root, triple, folder, bits)?;
    }
    Ok(())
}

/// Copies what Cargo built for `triple` into `dist/<folder>/` under the
/// staged names.
fn stage_windows(root: &Path, triple: &str, folder: &str, bits: &str) -> Outcome {
    let staged = root.join("dist").join(folder);
    fs::create_dir_all(&staged)?;
    for (_, built, name) in WINDOWS {
        let name = name.replace("{bits}", bits);
        fs::copy(root.join("target").join(triple).join("release").join(built), staged.join(&name))?;
        println!("dist/{folder}/{name}");
    }
    Ok(())
}

/// The folder of the build for Windows 7, 8 and 8.1.
const LEGACY: &str = "src/platform/windows/legacy";

/// The compiler flags of the build for Windows 7, 8 and 8.1: the C runtime
/// linked statically, since those systems do not come with it, and
/// `combase.dll`, which Windows 7 does not have, loaded at the first call
/// instead of by the loader (`laprdus-win7` answers that with `ole32.dll`).
/// A program that takes nothing from `combase.dll` gets a linker warning for
/// the option and is otherwise unchanged.
const LEGACY_RUSTFLAGS: &str =
    "-Ctarget-feature=+crt-static -Clink-arg=/DELAYLOAD:combase.dll -Clink-arg=delayimp.lib -Clink-arg=/IGNORE:4199";

/// The Windows programs for Windows 7 SP1, 8 and 8.1.
///
/// Rust's `*-pc-windows-msvc` targets need Windows 10; the `*-win7-windows-msvc`
/// targets do not, but Rust ships no standard library for them, so it is
/// built here from its sources (`-Zbuild-std`), which only a nightly compiler
/// does. The nightly is the one `toolchain.txt` names, run through rustup;
/// the rest of the workspace keeps the stable compiler.
fn windows_legacy() -> Outcome {
    let root = root();
    let pinned = fs::read_to_string(root.join(LEGACY).join("toolchain.txt"))?;
    let toolchain = env::var("LAPRDUS_LEGACY_TOOLCHAIN").unwrap_or(pinned);
    let toolchain = toolchain.trim();
    for (triple, folder, bits) in [
        ("x86_64-win7-windows-msvc", "windows-legacy-x64", "64"),
        ("i686-win7-windows-msvc", "windows-legacy-x86", "32"),
    ] {
        let mut cargo = std::process::Command::new("rustup");
        cargo.current_dir(&root).args(["run", toolchain, "cargo", "build", "--release", "-Zbuild-std"]);
        cargo.args(["--target", triple]);
        cargo.args(WINDOWS.iter().flat_map(|(package, ..)| ["-p", package]));
        // This program runs under the stable toolchain, whose Cargo set these
        // for its children; they would override the toolchain asked for.
        for variable in ["CARGO", "RUSTC", "RUSTDOC", "RUSTUP_TOOLCHAIN", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"] {
            cargo.env_remove(variable);
        }
        cargo.env("RUSTFLAGS", LEGACY_RUSTFLAGS);
        let status = cargo.status().map_err(|error| format!("rustup could not be run: {error}"))?;
        if !status.success() {
            return Err(format!(
                "the build for {triple} failed; it needs the toolchain {toolchain} with the standard library's                  sources: rustup toolchain install {toolchain} --component rust-src"
            )
            .into());
        }
        stage_windows(&root, triple, folder, bits)?;
    }
    Ok(())
}

const USAGE: &str = "usage: cargo xtask <step> [options]

  data      pack the recordings and stage the dictionaries (data/voices,
            data/dictionary)
  windows   build the SAPI5 driver, the CLI and the configurator for x64 and
            x86 into dist/windows-x64 and dist/windows-x86
  windows-legacy
            the same for Windows 7 SP1, 8 and 8.1, into dist/windows-legacy-x64
            and dist/windows-legacy-x86 (needs the nightly toolchain named in
            src/platform/windows/legacy/toolchain.txt, with rust-src)
  build     Linux, macOS: build what install copies (the CLI, the C API
            library, on Linux the Speech Dispatcher module; runs data first)
  install   Linux, macOS: build and install the CLI, the C API library and
            its header, the voice data and dictionaries, and on Linux the
            Speech Dispatcher module with its configuration (runs data first)
              --destdir DIR      staging root (a package's directory)
              --prefix DIR       default /usr/local
              --libdir DIR       the library's directory, default PREFIX/lib
              --moduledir DIR    Speech Dispatcher's modules, default
                                 PREFIX/lib/speech-dispatcher-modules
  dist      Linux, macOS: the release tarball with its install script, in
            dist/<os>-<arch>/
  build, install and dist also take
              --universal        macOS: Apple Silicon and Intel in one binary
              --codesign-identity ID
                                 macOS: sign the CLI and the library
                                 (or LAPRDUS_CODESIGN_IDENTITY; - is ad hoc)
              --locked, --offline, --frozen
                                 handed on to Cargo
";

/// The value after an option, when the option is there.
fn value<'a>(arguments: &'a [String], option: &str) -> Result<Option<&'a str>, Box<dyn Error>> {
    match arguments.iter().position(|argument| argument == option) {
        Some(at) => Ok(Some(arguments.get(at + 1).ok_or_else(|| format!("{option} needs a value"))?)),
        None => Ok(None),
    }
}

fn main() -> Outcome {
    let arguments: Vec<String> = env::args().skip(1).collect();
    // Until December 2026 `data` took a key for the voice files, from this
    // option or this variable. A build that still names one is told, and gets
    // voices that load.
    let keyed = arguments.iter().any(|argument| argument == "--key")
        || env::var_os("LAPRDUS_PHONEME_KEY").is_some_and(|key| !key.is_empty());
    if keyed {
        eprintln!(
            "warning: --key and LAPRDUS_PHONEME_KEY are no longer used: the voice files are packed without a key, \
             since no program could load a voice packed with one"
        );
    }
    let folder = |option| value(&arguments, option).map(|folder| folder.map(PathBuf::from));
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    let options = || -> Result<install::Options, Box<dyn Error>> {
        Ok(install::Options {
            destdir: folder("--destdir")?,
            prefix: folder("--prefix")?,
            libdir: folder("--libdir")?,
            moduledir: folder("--moduledir")?,
            universal: has("--universal"),
            identity: match value(&arguments, "--codesign-identity")? {
                Some(identity) => Some(identity.to_owned()),
                None => env::var("LAPRDUS_CODESIGN_IDENTITY").ok().filter(|identity| !identity.is_empty()),
            },
            cargo_flags: ["--locked", "--offline", "--frozen"]
                .into_iter()
                .filter(|flag| has(flag))
                .map(String::from)
                .collect(),
        })
    };
    match arguments.first().map(String::as_str) {
        Some("data" | "voice-data") => data(),
        Some("windows") => windows(),
        Some("windows-legacy") => windows_legacy(),
        Some("build") => {
            let options = options()?;
            data()?;
            install::build_only(&root(), &options)
        }
        Some("install") => {
            let options = options()?;
            data()?;
            install::install(&root(), &options)
        }
        Some("dist") => {
            let options = options()?;
            data()?;
            install::dist(&root(), &options)
        }
        _ => {
            eprint!("{USAGE}");
            std::process::exit(2);
        }
    }
}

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
//! `build`, `install` and `dist` (Linux and macOS) and `linda` (Linux) are
//! described in `install.rs`.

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

/// The folder Cargo builds into: `target/` of the repository, unless
/// `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR` or `build.target-dir` of a
/// configuration file names another. Cargo is asked, which alone knows all of
/// them. Until 2026-12-23 the steps that copy what Cargo built looked in
/// `target/` whatever those said (`windows`, `windows-legacy`), or knew of
/// `CARGO_TARGET_DIR` alone (`install`, `dist`): the programs of an earlier
/// build that were still there were staged without a word.
fn target_dir(root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let output = std::process::Command::new(&cargo)
        .current_dir(root)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|error| format!("{cargo} could not be started: {error}"))?;
    if !output.status.success() {
        return Err(format!("cargo metadata failed ({})", output.status).into());
    }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    match metadata["target_directory"].as_str() {
        Some(folder) => Ok(PathBuf::from(folder)),
        None => Err("cargo metadata names no target directory".into()),
    }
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

/// Cargo's command for the Windows programs of `triple`, with the flags the
/// command line has for Cargo (`--locked`, `--offline`, `--frozen`). Until
/// 2026-12-23 `windows` and `windows-legacy` took those and dropped them: the
/// workflow's `cargo xtask windows --locked` built without `--locked`.
fn windows_build(root: &Path, triple: &str, cargo_flags: &[String]) -> std::process::Command {
    let mut cargo = std::process::Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.current_dir(root).args(["build", "--release"]).args(cargo_flags).args(["--target", triple]);
    cargo.args(WINDOWS.iter().flat_map(|(package, ..)| ["-p", package]));
    cargo
}

fn windows(cargo_flags: &[String]) -> Outcome {
    let root = root();
    let target = target_dir(&root)?;
    for (triple, folder, bits) in
        [("x86_64-pc-windows-msvc", "windows-x64", "64"), ("i686-pc-windows-msvc", "windows-x86", "32")]
    {
        if !windows_build(&root, triple, cargo_flags).status()?.success() {
            return Err(format!("the build for {triple} failed").into());
        }
        stage_windows(&root, &target, triple, folder, bits)?;
    }
    Ok(())
}

/// Copies what Cargo built for `triple`, in its folder `target`, into
/// `dist/<folder>/` under the staged names.
fn stage_windows(root: &Path, target: &Path, triple: &str, folder: &str, bits: &str) -> Outcome {
    let staged = root.join("dist").join(folder);
    fs::create_dir_all(&staged)?;
    for (_, built, name) in WINDOWS {
        let name = name.replace("{bits}", bits);
        let built = target.join(triple).join("release").join(built);
        fs::copy(&built, staged.join(&name)).map_err(|error| format!("{}: {error}", built.display()))?;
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

/// The pinned nightly's Cargo command for the programs of `triple`, with the
/// flags the command line has for Cargo.
fn legacy_build(root: &Path, toolchain: &str, triple: &str, cargo_flags: &[String]) -> std::process::Command {
    let mut cargo = std::process::Command::new("rustup");
    cargo.current_dir(root).args(["run", toolchain, "cargo", "build", "--release", "-Zbuild-std"]);
    cargo.args(cargo_flags).args(["--target", triple]);
    cargo.args(WINDOWS.iter().flat_map(|(package, ..)| ["-p", package]));
    // This program runs under the stable toolchain, whose Cargo set these
    // for its children; they would override the toolchain asked for.
    for variable in ["CARGO", "RUSTC", "RUSTDOC", "RUSTUP_TOOLCHAIN", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"] {
        cargo.env_remove(variable);
    }
    cargo.env("RUSTFLAGS", LEGACY_RUSTFLAGS);
    cargo
}

/// The Windows programs for Windows 7 SP1, 8 and 8.1.
///
/// Rust's `*-pc-windows-msvc` targets need Windows 10; the `*-win7-windows-msvc`
/// targets do not, but Rust ships no standard library for them, so it is
/// built here from its sources (`-Zbuild-std`), which only a nightly compiler
/// does. The nightly is the one `toolchain.txt` names, run through rustup;
/// the rest of the workspace keeps the stable compiler.
fn windows_legacy(cargo_flags: &[String]) -> Outcome {
    let root = root();
    let target = target_dir(&root)?;
    let pinned = fs::read_to_string(root.join(LEGACY).join("toolchain.txt"))?;
    let toolchain = env::var("LAPRDUS_LEGACY_TOOLCHAIN").unwrap_or(pinned);
    let toolchain = toolchain.trim();
    for (triple, folder, bits) in [
        ("x86_64-win7-windows-msvc", "windows-legacy-x64", "64"),
        ("i686-win7-windows-msvc", "windows-legacy-x86", "32"),
    ] {
        let mut cargo = legacy_build(&root, toolchain, triple, cargo_flags);
        let status = cargo.status().map_err(|error| format!("rustup could not be run: {error}"))?;
        if !status.success() {
            return Err(format!(
                "the build for {triple} failed; it needs the toolchain {toolchain} with the standard library's                  sources: rustup toolchain install {toolchain} --component rust-src"
            )
            .into());
        }
        stage_windows(&root, &target, triple, folder, bits)?;
    }
    Ok(())
}

const USAGE: &str = "usage: cargo xtask <step> [options]

An option's value follows it or an equals sign: --prefix /usr, --prefix=/usr.
A step refuses what is not an option of its own.

  data      pack the recordings and stage the dictionaries (data/voices,
            data/dictionary)
  windows   build the SAPI5 driver, the CLI and the configurator for x64 and
            x86 into dist/windows-x64 and dist/windows-x86
  windows-legacy
            the same for Windows 7 SP1, 8 and 8.1, into dist/windows-legacy-x64
            and dist/windows-legacy-x86 (needs the nightly toolchain named in
            src/platform/windows/legacy/toolchain.txt, with rust-src)
  windows and windows-legacy also take
              --locked, --offline, --frozen
                                 handed on to Cargo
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
  linda     Linux: the add-on for the screen reader Linda, in
            dist/linda-<arch>/ (runs data first; needs msgfmt, and a Python
            with Python-Markdown: python3, or the one the variable PYTHON
            names)
              --locked, --offline, --frozen
                                 handed on to Cargo
";

/// The flags a step hands on to Cargo.
const CARGO_FLAGS: &[&str] = &["--locked", "--offline", "--frozen"];
/// The flags of `build`, `install` and `dist`.
const BUILD_FLAGS: &[&str] = &["--universal", "--locked", "--offline", "--frozen"];

/// The options of a step: those followed by a value, and those that are
/// flags. `None` for what is no step. `--key` is where the data is packed: it
/// is no longer used, and a build that still names it is told so.
fn options_of(step: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match step {
        "data" | "voice-data" => (&["--key"], &[]),
        "windows" | "windows-legacy" | "linda" => (&[], CARGO_FLAGS),
        "build" | "dist" => (&["--codesign-identity", "--key"], BUILD_FLAGS),
        "install" => {
            (&["--destdir", "--prefix", "--libdir", "--moduledir", "--codesign-identity", "--key"], BUILD_FLAGS)
        }
        _ => return None,
    })
}

/// What the command line gives a step.
#[derive(Debug, Default, PartialEq)]
struct Given {
    values: Vec<(&'static str, String)>,
    flags: Vec<&'static str>,
}

impl Given {
    fn value(&self, option: &str) -> Option<&str> {
        self.values.iter().find(|(name, _)| *name == option).map(|(_, value)| value.as_str())
    }

    fn folder(&self, option: &str) -> Option<PathBuf> {
        self.value(option).map(PathBuf::from)
    }

    fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

/// The arguments after the step, as its options: `--prefix /usr` and
/// `--prefix=/usr` are the same. Anything that is not an option of the step
/// is an error, and so is an option without a value or given twice: until
/// 2026-12-23 all of that was passed over without a word, so `install
/// --destdir=pkg --prefix=/usr` installed into `/usr/local` of the machine
/// it ran on and left the package's folder empty.
fn given(step: &str, arguments: &[String]) -> Result<Given, String> {
    let (values, flags) = options_of(step).ok_or_else(|| format!("{step} is no step"))?;
    let mut given = Given::default();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let (name, glued) = match argument.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (argument.as_str(), None),
        };
        if let Some(&option) = values.iter().find(|option| **option == name) {
            // Not the next option in place of a value that was forgotten,
            // nor the nothing of a shell variable that is not set
            let value = match glued {
                Some(value) => Some(value),
                None => rest.next().map(String::as_str).filter(|value| !value.starts_with("--")),
            };
            let value = value.filter(|value| !value.is_empty()).ok_or_else(|| format!("{option} needs a value"))?;
            if given.value(option).is_some() {
                return Err(format!("{option} is given twice"));
            }
            given.values.push((option, value.to_owned()));
        } else if let Some(&flag) = flags.iter().find(|flag| **flag == name) {
            if glued.is_some() {
                return Err(format!("{flag} takes no value"));
            }
            if !given.has(flag) {
                given.flags.push(flag);
            }
        } else {
            return Err(format!("{step} does not take {argument}; cargo xtask lists every step's options"));
        }
    }
    Ok(given)
}

fn main() -> Outcome {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let step = match arguments.first() {
        Some(step) if options_of(step).is_some() => step.as_str(),
        _ => {
            eprint!("{USAGE}");
            std::process::exit(2);
        }
    };
    let given = given(step, &arguments[1..])?;
    // Until December 2026 `data` took a key for the voice files, from this
    // option or this variable. A build that still names one is told, and gets
    // voices that load.
    let keyed = given.value("--key").is_some() || env::var_os("LAPRDUS_PHONEME_KEY").is_some_and(|key| !key.is_empty());
    if keyed {
        eprintln!(
            "warning: --key and LAPRDUS_PHONEME_KEY are no longer used: the voice files are packed without a key, \
             since no program could load a voice packed with one"
        );
    }
    let cargo_flags: Vec<String> =
        CARGO_FLAGS.iter().filter(|flag| given.has(flag)).map(|flag| (*flag).to_owned()).collect();
    let options = install::Options {
        destdir: given.folder("--destdir"),
        prefix: given.folder("--prefix"),
        libdir: given.folder("--libdir"),
        moduledir: given.folder("--moduledir"),
        universal: given.has("--universal"),
        identity: match given.value("--codesign-identity") {
            Some(identity) => Some(identity.to_owned()),
            None => env::var("LAPRDUS_CODESIGN_IDENTITY").ok().filter(|identity| !identity.is_empty()),
        },
        cargo_flags: cargo_flags.clone(),
    };
    match step {
        "windows" => windows(&cargo_flags),
        "windows-legacy" => windows_legacy(&cargo_flags),
        "build" => {
            data()?;
            install::build_only(&root(), &options)
        }
        "install" => {
            data()?;
            install::install(&root(), &options)
        }
        "dist" => {
            data()?;
            install::dist(&root(), &options)
        }
        "linda" => {
            data()?;
            install::linda(&root(), &options)
        }
        // data, voice-data
        _ => data(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(arguments: &[&str]) -> Vec<String> {
        arguments.iter().map(|argument| (*argument).to_owned()).collect()
    }

    #[test]
    fn an_options_value_follows_it_or_an_equals_sign() {
        let spaced = given("install", &line(&["--destdir", "pkg", "--prefix", "/usr", "--locked"])).expect("spaced");
        let glued = given("install", &line(&["--destdir=pkg", "--prefix=/usr", "--locked"])).expect("glued");
        assert_eq!(spaced, glued);
        assert_eq!(spaced.folder("--destdir"), Some(PathBuf::from("pkg")));
        assert_eq!(spaced.folder("--prefix"), Some(PathBuf::from("/usr")));
        assert_eq!((spaced.folder("--libdir"), spaced.has("--locked"), spaced.has("--universal")), (None, true, false));
        // Only the first equals sign parts an option from its value
        let glued = given("install", &line(&["--prefix=/opt/a=b", "--codesign-identity", "-"])).expect("glued");
        assert_eq!((glued.value("--prefix"), glued.value("--codesign-identity")), (Some("/opt/a=b"), Some("-")));
        assert_eq!(given("data", &[]), Ok(Given::default()));
    }

    /// Each of these was passed over until 2026-12-23, and the step went on
    /// with its defaults: `install` into `/usr/local` of the machine.
    #[test]
    fn a_step_refuses_what_is_no_option_of_its() {
        for (step, arguments, named) in [
            ("install", &["--dest-dir", "pkg"][..], "--dest-dir"),
            ("install", &["--destdir", "pkg", "usr"], "usr"),
            ("install", &["-prefix", "/usr"], "-prefix"),
            ("install", &["--Prefix=/usr"], "--Prefix=/usr"),
            ("install", &["--universal=yes"], "--universal takes no value"),
            // A value that is not there, or is the next option, or is empty
            ("install", &["--destdir", "pkg", "--prefix"], "--prefix needs a value"),
            ("install", &["--prefix", "--destdir", "pkg"], "--prefix needs a value"),
            ("install", &["--destdir="], "--destdir needs a value"),
            ("install", &["--destdir", "", "--prefix", "/usr"], "--destdir needs a value"),
            ("install", &["--prefix", "/usr", "--prefix=/opt"], "--prefix is given twice"),
            // The options of another step
            ("build", &["--prefix", "/usr"], "--prefix"),
            ("dist", &["--destdir=pkg"], "--destdir=pkg"),
            ("data", &["--locked"], "--locked"),
            ("windows", &["--universal"], "--universal"),
            ("windows-legacy", &["--key", "00ff"], "--key"),
            ("linda", &["--prefix", "/usr"], "--prefix"),
        ] {
            let error = given(step, &line(arguments)).expect_err(&format!("{step} {arguments:?}"));
            assert!(error.contains(named), "{step} {arguments:?}: {error}");
        }
        assert!(given("instal", &[]).is_err());
    }

    /// What the package recipes, the workflows and the scripts of the
    /// repository run.
    #[test]
    fn the_repositorys_own_command_lines_are_taken() {
        let modules = "/usr/lib/speech-dispatcher/speech-dispatcher-modules";
        for (step, arguments) in [
            ("data", &[][..]),
            ("voice-data", &[]),
            ("data", &["--key", "00ff"]),
            ("windows", &[]),
            ("windows", &["--locked"]),
            ("windows-legacy", &["--locked"]),
            ("build", &[]),
            ("build", &["--frozen"]),
            ("build", &["--locked"]),
            ("install", &["--prefix", "/usr"]),
            ("install", &["--frozen", "--destdir", "pkg", "--prefix", "/usr", "--moduledir", modules]),
            ("install", &["--locked", "--destdir", "debian/laprdus", "--prefix", "/usr", "--libdir", "/usr/lib/x"]),
            ("dist", &["--locked"]),
            ("linda", &[]),
            ("linda", &["--locked"]),
            ("dist", &["--universal"]),
            ("dist", &["--universal", "--codesign-identity", "-"]),
            ("dist", &["--universal", "--codesign-identity", "Developer ID Application: Name (TEAMID)"]),
        ] {
            given(step, &line(arguments)).unwrap_or_else(|error| panic!("{step} {arguments:?}: {error}"));
        }
    }

    /// `windows --locked` is Cargo's `--locked`, for both builds; without a
    /// flag Cargo is run as it was.
    #[test]
    fn the_windows_steps_hand_cargos_flags_on() {
        let arguments = |command: &std::process::Command| -> Vec<String> {
            command.get_args().map(|argument| argument.to_string_lossy().into_owned()).collect()
        };
        let packages = ["-p", "laprdus-sapi5", "-p", "laprdus-cli", "-p", "laprdus-configurator"];
        let (root, flags) = (root(), line(&["--locked", "--offline"]));
        assert_eq!(
            arguments(&windows_build(&root, "some-triple", &flags)),
            [&["build", "--release", "--locked", "--offline", "--target", "some-triple"][..], &packages].concat()
        );
        assert_eq!(
            arguments(&windows_build(&root, "some-triple", &[])),
            [&["build", "--release", "--target", "some-triple"][..], &packages].concat()
        );
        let nightly = ["run", "some-nightly", "cargo", "build", "--release", "-Zbuild-std"];
        assert_eq!(
            arguments(&legacy_build(&root, "some-nightly", "some-triple", &flags)),
            [&nightly[..], &["--locked", "--offline", "--target", "some-triple"], &packages].concat()
        );
        assert_eq!(
            arguments(&legacy_build(&root, "some-nightly", "some-triple", &[])),
            [&nightly[..], &["--target", "some-triple"], &packages].concat()
        );
    }

    /// The folder Cargo names is the one this test was built into, however
    /// it was chosen (`CARGO_TARGET_DIR`, a configuration file).
    #[test]
    fn the_target_folder_is_the_one_cargo_builds_into() {
        let target = fs::canonicalize(target_dir(&root()).expect("the target folder")).expect("the target folder");
        let test = fs::canonicalize(env::current_exe().expect("this test")).expect("this test");
        assert!(test.starts_with(&target), "{} is not in {}", test.display(), target.display());
    }

    /// The Windows programs are staged from Cargo's folder, not from
    /// `target/` of the repository, where an earlier build may lie.
    #[test]
    fn windows_programs_are_staged_from_cargos_folder() {
        let scratch = env::temp_dir().join(format!("laprdus_xtask_stage_{}", std::process::id()));
        let (root, target) = (scratch.join("repository"), scratch.join("elsewhere"));
        let built = |folder: &Path| folder.join("some-triple").join("release");
        for (folder, contents) in [(root.join("target"), "old"), (target.clone(), "new")] {
            fs::create_dir_all(built(&folder)).expect("a folder");
            for (_, file, _) in WINDOWS {
                fs::write(built(&folder).join(file), contents).expect("a built file");
            }
        }
        stage_windows(&root, &target, "some-triple", "windows-x64", "64").expect("staging");
        let staged = root.join("dist").join("windows-x64");
        for name in ["laprd64.dll", "laprdus.exe", "laprdgui.exe"] {
            assert_eq!(fs::read_to_string(staged.join(name)).expect(name), "new", "{name}");
        }
        // A program that was not built is named, with the folder it was looked for in
        fs::remove_file(built(&target).join("laprdus.exe")).expect("removing a file");
        let error = stage_windows(&root, &target, "some-triple", "windows-x64", "64").expect_err("a missing program");
        assert!(error.to_string().contains(&built(&target).join("laprdus.exe").display().to_string()), "{error}");
        let _ = fs::remove_dir_all(&scratch);
    }
}

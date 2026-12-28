//! `build`, `install` and `dist`: what a Linux package, `make install` or a
//! release tarball would do, for Linux and macOS; and `linda`, the add-on for
//! the screen reader Linda, for Linux.
//!
//! `build` compiles what `install` copies, so a package can build as the
//! user and install into its staging directory without compiling again.
//!
//! The installed tree, under `--destdir` and `--prefix`:
//!
//! - `bin/laprdus`, the command-line program (the engine is linked into it);
//! - `lib/liblaprdus.so.<version>` with the links `liblaprdus.so.<major>`
//!   and `liblaprdus.so` (Linux) or `lib/liblaprdus.dylib` (macOS): the C
//!   API for programs written in other languages, Cargo's
//!   `liblaprdus_capi` under the name the library has always had;
//! - `include/laprdus/laprdus_api.h`;
//! - `share/laprdus/`: the packed voices and the dictionaries, side by side,
//!   which is where the programs look for them;
//! - Linux: `lib/speech-dispatcher-modules/sd_laprdus` and
//!   `/etc/speech-dispatcher/modules/laprdus.conf`.
//!
//! Adding the module to `speechd.conf` and restarting Speech Dispatcher is
//! left to the packages' and the tarball's own scripts.
//!
//! `linda` builds the C API library alone and hands it to
//! `src/platform/linux/linda/build.py`, which packs the add-on.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs};

type Outcome = Result<(), Box<dyn Error>>;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAJOR: &str = env!("CARGO_PKG_VERSION_MAJOR");

/// The oldest macOS the programs run on: the deployment target of the app.
const MACOS_DEPLOYMENT_TARGET: &str = "13.0";
const MACOS_TRIPLES: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
/// The name a program that links the library looks for it by on macOS:
/// relative to the program's run path, so the library can be put anywhere.
const MACOS_INSTALL_NAME: &str = "@rpath/liblaprdus.dylib";

/// What the command line asked for.
#[derive(Default)]
pub struct Options {
    /// A staging root the whole tree is put under (a package's `$pkgdir`).
    pub destdir: Option<PathBuf>,
    /// `/usr/local` unless given.
    pub prefix: Option<PathBuf>,
    /// The library's directory when it is not `<prefix>/lib` (Debian's
    /// multiarch directory, `lib64`).
    pub libdir: Option<PathBuf>,
    /// Speech Dispatcher's module directory when it is not
    /// `<prefix>/lib/speech-dispatcher-modules`.
    pub moduledir: Option<PathBuf>,
    /// macOS: both architectures in one binary.
    pub universal: bool,
    /// macOS: the identity `codesign` signs the program and the library with.
    pub identity: Option<String>,
    /// `--locked`, `--offline`, `--frozen`: handed on to Cargo.
    pub cargo_flags: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Os {
    Linux,
    MacOs,
}

fn host() -> Result<Os, Box<dyn Error>> {
    match env::consts::OS {
        "linux" => Ok(Os::Linux),
        "macos" => Ok(Os::MacOs),
        other => Err(format!("this step is for Linux and macOS, not {other}").into()),
    }
}

fn run(command: &mut Command) -> Outcome {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program} failed ({status})").into()),
        Err(error) => Err(format!("{program} could not be started: {error}").into()),
    }
}

/// Runs Cargo and returns every file it says it built or found up to date. Its
/// errors and warnings are shown as always.
fn cargo(
    root: &Path,
    options: &Options,
    triple: Option<&str>,
    arguments: &[&str],
) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut cargo = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.current_dir(root).arg(arguments[0]).arg("--release").args(&options.cargo_flags);
    cargo.arg("--message-format=json-render-diagnostics").stderr(Stdio::inherit());
    if let Some(triple) = triple {
        cargo.args(["--target", triple]);
    }
    if env::consts::OS == "macos" && env::var_os("MACOSX_DEPLOYMENT_TARGET").is_none() {
        cargo.env("MACOSX_DEPLOYMENT_TARGET", MACOS_DEPLOYMENT_TARGET);
    }
    let program = cargo.get_program().to_string_lossy().into_owned();
    let output =
        cargo.args(&arguments[1..]).output().map_err(|error| format!("{program} could not be started: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program} failed ({})", output.status).into());
    }
    Ok(files_built(&String::from_utf8_lossy(&output.stdout)))
}

/// The files that Cargo's messages, one JSON object a line, name as built.
fn files_built(messages: &str) -> Vec<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .flat_map(|message| message["filenames"].as_array().cloned().unwrap_or_default())
        .filter_map(|file| file.as_str().map(PathBuf::from))
        .collect()
}

/// The one of `files` named `name`. Where Cargo puts a program depends on more
/// than the target folder: `CARGO_BUILD_TARGET` and `build.target` of a
/// configuration file add the target's own. Until 2026-12-25 `install` and
/// `dist` looked in `release/` whatever those said, and took the program of an
/// earlier build that was still there (ISSUES.md I-168).
fn built_file(files: &[PathBuf], name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let file = files.iter().find(|file| file.file_name().is_some_and(|file| file == name));
    Ok(file.ok_or_else(|| format!("Cargo names no {name} among the files it built"))?.clone())
}

/// The built programs and the library, ready to be copied.
struct Built {
    cli: PathBuf,
    module: Option<PathBuf>,
    library: PathBuf,
}

/// Builds the C API library for one target and returns every file Cargo names.
fn build_library(root: &Path, os: Os, options: &Options, triple: Option<&str>) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    // The name the library is found by at run time is part of the file:
    // the soname of the versioned links on Linux, and on macOS an install
    // name relative to the run path of whatever links it. `cargo rustc`
    // gives the argument to the linker of this one library only.
    let name = match os {
        Os::Linux => format!("link-arg=-Wl,-soname,liblaprdus.so.{MAJOR}"),
        Os::MacOs => format!("link-arg=-Wl,-install_name,{MACOS_INSTALL_NAME}"),
    };
    cargo(root, options, triple, &["rustc", "-p", "laprdus-capi", "--lib", "--crate-type", "cdylib", "--", "-C", &name])
}

/// The file Cargo makes of the C API library.
fn library_file(os: Os) -> &'static str {
    match os {
        Os::Linux => "liblaprdus_capi.so",
        Os::MacOs => "liblaprdus_capi.dylib",
    }
}

/// Builds the programs and the C API library and returns where they are.
fn build(root: &Path, os: Os, options: &Options) -> Result<Built, Box<dyn Error>> {
    let triples: Vec<Option<&str>> =
        if options.universal { MACOS_TRIPLES.iter().copied().map(Some).collect() } else { vec![None] };
    let mut slices = Vec::new();
    for triple in triples {
        let mut programs = vec!["build", "-p", "laprdus-cli"];
        if os == Os::Linux {
            programs.extend(["-p", "laprdus-speechd"]);
        }
        let mut files = cargo(root, options, triple, &programs)?;
        files.extend(build_library(root, os, options, triple)?);
        let module = if os == Os::Linux { Some(built_file(&files, "sd_laprdus")?) } else { None };
        let library = built_file(&files, library_file(os))?;
        slices.push(Built { cli: built_file(&files, "laprdus")?, module, library });
    }
    if !options.universal {
        return slices.pop().ok_or_else(|| "nothing was built".into());
    }
    // One file with both architectures.
    let universal = crate::target_dir(root)?.join("universal").join("release");
    fs::create_dir_all(&universal)?;
    let join = |name: &str, of: fn(&Built) -> &PathBuf| -> Result<PathBuf, Box<dyn Error>> {
        let joined = universal.join(name);
        run(Command::new("lipo").arg("-create").args(slices.iter().map(of)).arg("-output").arg(&joined))?;
        Ok(joined)
    };
    let cli = join("laprdus", |slice| &slice.cli)?;
    Ok(Built { cli, module: None, library: join("liblaprdus.dylib", |slice| &slice.library)? })
}

/// `path` under the staging root: `/usr/bin` under `pkg` is `pkg/usr/bin`.
fn staged(destdir: Option<&Path>, path: &Path) -> PathBuf {
    match destdir {
        Some(destdir) => destdir.join(path.strip_prefix("/").unwrap_or(path)),
        None => path.to_owned(),
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Outcome {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::set_permissions(path, fs::Permissions::from_mode(mode))?)
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> Outcome {
    Ok(())
}

#[cfg(unix)]
fn link(target: &str, at: &Path) -> Outcome {
    if at.symlink_metadata().is_ok() {
        fs::remove_file(at)?;
    }
    Ok(std::os::unix::fs::symlink(target, at)?)
}

#[cfg(not(unix))]
fn link(_target: &str, _at: &Path) -> Outcome {
    Err("symbolic links are made on Linux and macOS only".into())
}

/// Copies one file with the mode an installed file has, whatever the mode
/// of the source (a checkout on a Windows drive has every file executable).
fn place(from: &Path, to: &Path, mode: u32) -> Outcome {
    let folder = to.parent().ok_or("a file has a folder")?;
    fs::create_dir_all(folder)?;
    // Not over the old file in place: a running program may have it mapped.
    if to.symlink_metadata().is_ok() {
        fs::remove_file(to)?;
    }
    fs::copy(from, to).map_err(|error| format!("{} -> {}: {error}", from.display(), to.display()))?;
    set_mode(to, mode)?;
    println!("{}", to.display());
    Ok(())
}

/// Signs a program or a library. The hardened runtime, which notarization
/// requires, is for programs only, and neither it nor the secure timestamp
/// can go with an ad hoc signature (`-`), which has no certificate.
fn sign(file: &Path, identity: &str, program: bool) -> Outcome {
    let mut codesign = Command::new("codesign");
    codesign.args(["--force", "--sign", identity]);
    if identity != "-" {
        codesign.arg("--timestamp");
        if program {
            codesign.args(["--options", "runtime"]);
        }
    }
    run(codesign.arg(file))
}

/// Fails when the library does not carry its install name: a program linked
/// against it would then look for Cargo's file name and not find it.
fn check_install_name(library: &Path) -> Outcome {
    let listed = Command::new("otool").arg("-D").arg(library).output()?;
    if String::from_utf8_lossy(&listed.stdout).lines().any(|line| line.trim() == MACOS_INSTALL_NAME) {
        Ok(())
    } else {
        Err(format!("{} does not have the install name {MACOS_INSTALL_NAME}", library.display()).into())
    }
}

fn install_as(root: &Path, os: Os, options: &Options) -> Outcome {
    let built = build(root, os, options)?;
    let destdir = options.destdir.as_deref();
    let prefix = options.prefix.clone().unwrap_or_else(|| "/usr/local".into());
    let lib = staged(destdir, &options.libdir.clone().unwrap_or_else(|| prefix.join("lib")));
    let prefix = staged(destdir, &prefix);

    let cli = prefix.join("bin/laprdus");
    place(&built.cli, &cli, 0o755)?;
    match os {
        Os::Linux => {
            let versioned = format!("liblaprdus.so.{VERSION}");
            let major = format!("liblaprdus.so.{MAJOR}");
            place(&built.library, &lib.join(&versioned), 0o755)?;
            link(&versioned, &lib.join(&major))?;
            link(&major, &lib.join("liblaprdus.so"))?;
        }
        Os::MacOs => {
            let library = lib.join("liblaprdus.dylib");
            place(&built.library, &library, 0o755)?;
            check_install_name(&library)?;
            if let Some(identity) = &options.identity {
                sign(&library, identity, false)?;
                sign(&cli, identity, true)?;
            }
        }
    }
    place(
        &root.join("src/platform/c_api/include/laprdus/laprdus_api.h"),
        &prefix.join("include/laprdus/laprdus_api.h"),
        0o644,
    )?;

    let share = prefix.join("share/laprdus");
    let mut voices: Vec<_> = fs::read_dir(root.join("data/voices"))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "bin"))
        .collect();
    voices.sort();
    for voice in voices {
        place(&voice, &share.join(voice.file_name().unwrap_or_default()), 0o644)?;
    }
    // Every staged dictionary: those for every language and those of single
    // languages (internal_sl.json, emoji_sl.json)
    let mut dictionaries: Vec<PathBuf> = fs::read_dir(root.join("data/dictionary"))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect();
    dictionaries.sort();
    for dictionary in dictionaries {
        place(&dictionary, &share.join(dictionary.file_name().unwrap_or_default()), 0o644)?;
    }

    if let Some(module) = &built.module {
        let modules = match &options.moduledir {
            Some(modules) => staged(destdir, modules),
            None => prefix.join("lib/speech-dispatcher-modules"),
        };
        place(module, &modules.join("sd_laprdus"), 0o755)?;
        place(
            &root.join("src/platform/linux/speechd/laprdus.conf"),
            &staged(destdir, Path::new("/etc/speech-dispatcher/modules/laprdus.conf")),
            0o644,
        )?;
    }
    Ok(())
}

/// Builds what `install` copies, and nothing more: a package's build step.
pub fn build_only(root: &Path, options: &Options) -> Outcome {
    let built = build(root, host()?, options)?;
    for file in [Some(built.cli), built.module, Some(built.library)].into_iter().flatten() {
        println!("{}", file.display());
    }
    Ok(())
}

/// Builds and installs. The voice data must have been packed (`data`).
pub fn install(root: &Path, options: &Options) -> Outcome {
    install_as(root, host()?, options)
}

/// Builds the add-on for the screen reader Linda:
/// `dist/linda-<arch>/linda-laprdus-<version>-<arch>.nvda-addon`. The voice data
/// must have been packed (`data`).
///
/// The name begins with `linda`: `laprdus-*.nvda-addon` is the add-on for NVDA,
/// which the nightly builds collect by that pattern.
pub fn linda(root: &Path, options: &Options) -> Outcome {
    if host()? != Os::Linux {
        return Err("the add-on for Linda is built on Linux".into());
    }
    let library = built_file(&build_library(root, Os::Linux, options, None)?, library_file(Os::Linux))?;
    let arch = env::consts::ARCH;
    let package =
        root.join("dist").join(format!("linda-{arch}")).join(format!("linda-laprdus-{VERSION}-{arch}.nvda-addon"));
    let python = env::var_os("PYTHON").filter(|python| !python.is_empty()).unwrap_or_else(|| "python3".into());
    run(Command::new(python).arg(root.join("src/platform/linux/linda/build.py")).args([
        library.as_os_str(),
        VERSION.as_ref(),
        package.as_os_str(),
    ]))?;
    println!("{}", package.display());
    Ok(())
}

/// The release tarball: `dist/<os>-<arch>/laprdus-<version>-<os>-<arch>.tar.xz`
/// with the installed tree at its top (`bin`, `lib`, `include`, `share`, on
/// Linux `etc`), the documents and the tarball's install and removal scripts.
pub fn dist(root: &Path, options: &Options) -> Outcome {
    let os = host()?;
    let (system, arch, scripts) = match os {
        Os::Linux => ("linux", env::consts::ARCH, "installers/linux/tarball"),
        Os::MacOs => {
            let arch = match env::consts::ARCH {
                _ if options.universal => "universal",
                "aarch64" => "arm64",
                _ => "x64",
            };
            ("macos", arch, "installers/macos/tarball")
        }
    };
    let name = format!("laprdus-{VERSION}-{system}-{arch}");
    let folder = root.join("dist").join(format!("{system}-{arch}"));
    let stage = folder.join(&name);
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let layout = Options {
        destdir: Some(stage.clone()),
        prefix: Some("/".into()),
        libdir: None,
        moduledir: None,
        universal: options.universal,
        identity: options.identity.clone(),
        cargo_flags: options.cargo_flags.clone(),
    };
    install_as(root, os, &layout)?;

    let documents: &[&str] = match os {
        Os::Linux => &["readme.md", "LICENSE"],
        Os::MacOs => &["readme.md", "LICENSE", "docs/changelog-en.md", "docs/changelog-hr.md"],
    };
    for document in documents {
        let from = root.join(document);
        place(&from, &stage.join("share/doc/laprdus").join(from.file_name().unwrap_or_default()), 0o644)?;
    }
    for (file, mode) in [("install.sh", 0o755), ("uninstall.sh", 0o755), ("README", 0o644)] {
        let from = root.join(scripts).join(file);
        if from.is_file() {
            place(&from, &stage.join(file), mode)?;
        }
    }

    let tarball = folder.join(format!("{name}.tar.xz"));
    let mut tar = Command::new("tar");
    // Without this the tar of macOS adds a `._` file for the extended
    // attributes of every file, junk on any other system.
    tar.env("COPYFILE_DISABLE", "1").arg("-C").arg(&folder);
    if os == Os::Linux {
        // The files belong to root where they are installed, not to
        // whoever built the tarball.
        tar.args(["--owner=0", "--group=0", "--numeric-owner"]);
    }
    run(tar.arg("-cJf").arg(&tarball).arg(&name))?;
    println!("{}", tarball.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The programs are taken from where Cargo says they are: with a target of
    /// its own (`CARGO_BUILD_TARGET`, `build.target`) that is not `release/` of
    /// the target folder.
    #[test]
    fn built_files_are_where_cargo_says() {
        let messages = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"laprdus","kind":["lib"]},"#,
            r#""filenames":["/t/some-triple/release/liblaprdus.rlib","/t/some-triple/release/deps/liblaprdus-1.rmeta"]}"#,
            "\nnot a message\n",
            r#"{"reason":"build-script-executed","filenames":["/t/release/laprdus"]}"#,
            "\n",
            r#"{"reason":"compiler-artifact","target":{"name":"laprdus","kind":["bin"]},"#,
            r#""filenames":["/t/some-triple/release/laprdus"],"executable":"/t/some-triple/release/laprdus"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
        );
        let files = files_built(messages);
        assert_eq!(files.len(), 3);
        assert_eq!(built_file(&files, "laprdus").expect("the program"), Path::new("/t/some-triple/release/laprdus"));
        let error = built_file(&files, "sd_laprdus").expect_err("a program that was not built");
        assert!(error.to_string().contains("sd_laprdus"), "{error}");
    }
}

#!/usr/bin/env python3
"""Packs the Laprdus add-on for Linda. `cargo xtask linda` runs it.

    python3 build.py LIBRARY VERSION PACKAGE

LIBRARY is the engine's C API library as Cargo built it, VERSION the version of
the package, PACKAGE the .nvda-addon file to write.

An add-on of Linda's is a ZIP file, laid out as NVDA's. What goes into it is
written here (addon/ and manifest.ini.in of this folder), staged by
`cargo xtask data` (data/voices, data/dictionary) or taken from the NVDA add-on,
so that the two have one source of it: the rules for a text before the screen
reader reads its symbols, the translations and the user guide.

Needs msgfmt (GNU gettext) and Python-Markdown (`pip install markdown`).
"""

import gettext
import html
import io
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
NVDA = ROOT / "src/platform/windows/nvda"
DRIVER = "synthDrivers/laprdus"

#: The NVDA add-on's modules that the driver uses: they import nothing of the
#: screen reader's, nor of Windows's
SHARED_MODULES = ("_dates", "_english", "_signs", "_speechFilter", "_voiceTags", "_wordSplits")

try:
    import markdown
    from markdown.extensions.toc import TocExtension, slugify_unicode
except ImportError:
    sys.exit(
        f"{sys.executable} has no markdown, which the user guide is made with: install it (pip install markdown), "
        "or name a Python that has it in the variable PYTHON"
    )


def files(folder: Path, pattern: str, step: str) -> list[Path]:
    found = sorted(folder.glob(pattern))
    if not found:
        sys.exit(f"There is no {folder.relative_to(ROOT)}/{pattern}: make it first with {step}")
    return found


def compiled(catalogue: Path) -> bytes:
    """A .po catalogue as the .mo file gettext reads."""
    if shutil.which("msgfmt") is None:
        sys.exit("msgfmt is missing, which the translations are compiled with: install GNU gettext")
    done = subprocess.run(["msgfmt", "-o", "-", str(catalogue)], stdout=subprocess.PIPE)
    if done.returncode != 0 or not done.stdout:
        sys.exit(f"{catalogue} could not be compiled")
    return done.stdout


def guide(source: Path, language: str, title: str) -> bytes:
    """The user guide as a page, with the extensions the NVDA add-on's build
    has (buildVars.markdownExtensions)."""
    body = markdown.markdown(
        source.read_text(encoding="utf-8"),
        extensions=["tables", "fenced_code", TocExtension(slugify=slugify_unicode)],
    )
    page = (
        f'<!DOCTYPE html>\n<html lang="{language}">\n<head>\n<meta charset="UTF-8">\n'
        '<meta name="viewport" content="width=device-width, initial-scale=1.0">\n'
        f"<title>{html.escape(title)}</title>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
    return page.encode()


def contents(library: Path, version: str) -> dict[str, bytes]:
    """Every file of the add-on, by its name in the package."""
    manifest = (HERE / "manifest.ini.in").read_text(encoding="utf-8").replace("@VERSION@", version)
    package = {"manifest.ini": manifest.encode()}

    for source in files(HERE / "addon", "**/*.*", "git checkout"):
        if source.is_file() and source.suffix != ".pyc":
            package[source.relative_to(HERE / "addon").as_posix()] = source.read_bytes()
    for name in SHARED_MODULES:
        package[f"{DRIVER}/{name}.py"] = (NVDA / "addon/globalPlugins/laprdus" / f"{name}.py").read_bytes()

    package[f"{DRIVER}/liblaprdus.so"] = library.read_bytes()
    for voice in files(ROOT / "data/voices", "*.bin", "cargo xtask data"):
        package[f"{DRIVER}/voices/{voice.name}"] = voice.read_bytes()
    for dictionary in files(ROOT / "data/dictionary", "*.json", "cargo xtask data"):
        package[f"{DRIVER}/dictionaries/{dictionary.name}"] = dictionary.read_bytes()

    package["doc/en/readme.html"] = guide(NVDA / "readme.md", "en", f"Laprdus TTS {version}")
    for catalogue in files(NVDA / "addon/locale", "*/LC_MESSAGES/nvda.po", "git checkout"):
        language = catalogue.parent.parent.name
        translations = compiled(catalogue)
        package[f"locale/{language}/LC_MESSAGES/nvda.mo"] = translations
        name = gettext.GNUTranslations(io.BytesIO(translations)).gettext("Laprdus TTS")
        manual = NVDA / "addon/doc" / language / "readme.md"
        package[f"doc/{language}/readme.html"] = guide(manual, language, f"{name} {version}")
    # The Slovenian table that puts right the quotation marks and dashes of the
    # screen reader's own; manifest.ini names it
    for symbols in files(NVDA / "addon/locale", "*/symbols-laprdus.dic", "git checkout"):
        package[f"locale/{symbols.parent.name}/{symbols.name}"] = symbols.read_bytes()

    package["LICENSE"] = (ROOT / "LICENSE").read_bytes()
    return package


def main() -> None:
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    library, version, target = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    package = contents(library, version)
    target.parent.mkdir(parents=True, exist_ok=True)
    # Under its name only when it is whole
    unfinished = target.with_name(target.name + ".tmp")
    with zipfile.ZipFile(unfinished, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in sorted(package):
            archive.writestr(name, package[name])
    unfinished.replace(target)


if __name__ == "__main__":
    main()

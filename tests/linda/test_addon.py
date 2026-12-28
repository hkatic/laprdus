#!/usr/bin/env python3
"""Tests of the Linda add-on's package.

    cargo xtask linda
    python3 tests/linda/test_addon.py [PACKAGE]

The manifest is what Linda asks for, the package is what the sources make now,
nothing of Windows is in it, the library needs only what Linda's own programs do,
and the labels are translated. Needs what the build needs (msgfmt, a Python with
markdown), readelf (binutils), and configobj, with which Linda reads a manifest:
pip install markdown configobj.
"""

import ast
import gettext
import io
import platform
import re
import subprocess
import sys
import zipfile

try:
    import configobj
except ImportError:
    sys.exit(f"{sys.executable} has no configobj, with which Linda reads a manifest: pip install markdown configobj")

import rig
from rig import ROOT, check

OURS = ROOT / "src/platform/linux/linda"
DRIVER = "synthDrivers/laprdus/"
LANGUAGES = ("hr", "sr", "sl", "pl")

sys.path.insert(0, str(OURS))
import build  # noqa: E402

archive = zipfile.ZipFile(rig.package())
names = set(archive.namelist())


def text(name: str) -> str:
    return archive.read(name).decode("utf-8")


def manifest(name: str) -> configobj.ConfigObj:
    """A manifest as Linda reads it (addonHandler.AddonManifest): a quote too few is
    an error, and a value with a comma outside quotes a list, which Linda refuses."""
    found = configobj.ConfigObj(io.BytesIO(archive.read(name)), encoding="utf-8", default_encoding="utf-8")
    lists = [key for key, value in found.items() if not isinstance(value, (str, dict))]
    check(f"{name}: every value is one text", not lists, lists)
    return found


def test_manifest():
    addon = manifest("manifest.ini")
    version = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
    check("the add-on is laprdus, as the driver", addon["name"] == "laprdus")
    check("it is for Linux: without this Linda takes it for a Windows add-on", addon["platforms"] == "linux")
    check("its version is the engine's", addon["version"] == version, addon["version"])
    api = [addon[key] for key in ("minimumNVDAVersion", "lastTestedNVDAVersion")]
    # addonAPIVersion.ADDON_API_VERSION_REGEX
    check("the versions of Linda are written as it reads them", all(re.fullmatch(r"(0|\d{4})\.\d(\.\d)?", v) for v in api), api)
    check("... and in order", "2026.1" <= api[0] <= api[1], api)
    check("its guide is there", addon["docFileName"] == "readme.html" and "doc/en/readme.html" in names)
    check("the symbol dictionary is one Linda must load", addon["symbolDictionaries"]["laprdus"]["mandatory"] == "true")
    check("the package is not named as NVDA's, which the nightly builds collect",
          not rig.package().name.startswith("laprdus-"), rig.package().name)
    for language in LANGUAGES:
        translated = manifest(f"locale/{language}/manifest.ini")
        keys = {"summary", "description", "changelog"}
        check(f"{language}: the manifest is translated", set(translated.scalars) == keys and all(
            translated[key] != addon[key] for key in keys - {"summary"}))
        check(f"{language}: so is the name of the symbol dictionary",
              translated["symbolDictionaries"]["laprdus"]["displayName"])
    texts = " ".join(text(name) for name in names if name.endswith("manifest.ini"))
    check("the manifests speak of Linda", texts.count("Lind") >= 8)


def test_files():
    """The package is what build.py makes of the sources as they are now: a test of an
    older one says nothing about them."""
    library = rig.unpacked() / DRIVER / "liblaprdus.so"
    now = build.contents(library, manifest("manifest.ini")["version"])
    check("the package has the files of the sources and no others", names == set(now), names ^ set(now))
    check("no file is there twice", len(archive.namelist()) == len(names))
    old = sorted(name for name in names & set(now) if archive.read(name) != now[name])
    check("every file is as the sources make it now (if not, cargo xtask linda)", not old, old)
    engine = [path for folder in ("src/common", "src/platform/c_api/src") for path in (ROOT / folder).rglob("*") if path.is_file()]
    newer = [str(path) for path in engine if path.stat().st_mtime > rig.package().stat().st_mtime]
    check("the engine was not changed since (if it was, cargo xtask linda)", not newer, newer[:3])

    wanted = {"manifest.ini", "LICENSE", "doc/en/readme.html", "locale/sl/symbols-laprdus.dic", DRIVER + "voices/Josip.bin"}
    wanted |= {DRIVER + f"dictionaries/{name}.json" for name in ("internal", "spelling", "emoji")}
    for language in LANGUAGES:
        wanted |= {f"doc/{language}/readme.html", f"locale/{language}/manifest.ini", f"locale/{language}/LC_MESSAGES/nvda.mo"}
    # What a module of the driver takes from beside it
    for name in names:
        if name.startswith(DRIVER) and name.endswith(".py"):
            for node in ast.walk(ast.parse(text(name))):
                if isinstance(node, ast.ImportFrom) and node.level == 1:
                    modules = [node.module] if node.module else [alias.name for alias in node.names]
                    wanted |= {f"{DRIVER}{module}.py" for module in modules}
    check("everything the driver opens is there", wanted <= names, wanted - names)


def test_nothing_of_windows():
    for name in sorted(names):
        if name.endswith((".dll", ".exe")):
            check(f"{name} is Windows's", False)
        if not name.endswith(".py"):
            continue
        used = set()
        for node in ast.walk(ast.parse(text(name))):
            used |= {node.id} if isinstance(node, ast.Name) else {node.attr} if isinstance(node, ast.Attribute) else set()
            if isinstance(node, (ast.Import, ast.ImportFrom)):
                used |= {alias.name for alias in node.names} | {getattr(node, "module", None)}
        windows = used & {"windll", "oledll", "WinDLL", "OleDLL", "WINFUNCTYPE", "winreg", "winUser", "winKernel", "comtypes"}
        check(f"{name} uses nothing of Windows", not windows, windows)
    # The rules of the text read this folder where there is one: for the SAPI5 voices
    ours = "".join(text(DRIVER + path.name) for path in (OURS / "addon" / DRIVER).glob("*.py"))
    check("the driver does not look for the Windows settings folder", "APPDATA" not in ours)


def test_library():
    library = rig.unpacked() / DRIVER / "liblaprdus.so"

    def readelf(*options):
        done = subprocess.run(["readelf", "-W", *options, str(library)], capture_output=True, text=True, env={"LC_ALL": "C"})
        return done.stdout

    machine = re.search(r"Machine:\s+(.+)", readelf("-h"))[1]
    check("the library is for this machine", {"x86_64": "X86-64", "aarch64": "AArch64"}[platform.machine()] in machine, machine)
    needed = set(re.findall(r"\(NEEDED\).*\[(.+)\]", readelf("-d")))
    allowed = {"libc.so.6", "libm.so.6", "libgcc_s.so.1", "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}
    check("it needs the C library alone", needed <= allowed, needed - allowed)
    versions = {tuple(map(int, v.split("."))) for v in re.findall(r"GLIBC_([\d.]+)", readelf("-V"))}
    print("     the newest glibc it asks for:", ".".join(map(str, max(versions))))
    symbols = set(re.findall(r"\blaprdus_\w+", readelf("--dyn-syms")))
    binding = rig.linda_driver()._laprdus
    wanted = {f"laprdus_{name}" for name in binding._FUNCTIONS} | {f"laprdus_set_{name}" for name in binding._SETTINGS}
    wanted |= {f"laprdus_get_{name}" for name in binding._READABLE}
    check("it has every function the driver declares", wanted <= symbols, wanted - symbols)
    test_declarations(binding, wanted)


def test_declarations(binding, wanted):
    """The binding declares each function as the C header does: a wrong type is
    a crash, or a rate that is read as nought."""
    import ctypes as c

    header = (ROOT / "src/platform/c_api/include/laprdus/laprdus_api.h").read_text(encoding="utf-8")
    header = re.sub(r"/\*.*?\*/|//[^\n]*", "", header, flags=re.S)
    types = {
        "LaprdusHandle": c.c_void_p, "void*": c.c_void_p, "const char*": c.c_char_p, "char*": c.c_char_p, "float": c.c_float,
        "int": c.c_int, "int32_t": c.c_int32, "uint32_t": c.c_uint32, "size_t": c.c_size_t, "void": None,
        "LaprdusError": c.c_int, "LaprdusSpellingMode": c.c_int, "LaprdusNumberMode": c.c_int,
        "int16_t*": c.POINTER(c.c_int16), "int16_t**": c.POINTER(c.POINTER(c.c_int16)), "uint32_t*": c.POINTER(c.c_uint32),
        "LaprdusAudioCallback": binding._AudioCallback, "LaprdusAudioFormat*": c.POINTER(binding._AudioFormat),
        "LaprdusVoiceInfo*": c.POINTER(binding._VoiceInfo), "LaprdusLanguageInfo*": c.POINTER(binding._LanguageInfo),
    }
    lib = binding._lib()
    for name in sorted(wanted):
        found = re.search(rf"LAPRDUS_API\s+([\w\s*]+?)\s*LAPRDUS_CALL\s+{name}\s*\(([^)]*)\)", header)
        if not found:
            check(f"{name} is in the header", False)
            continue
        arguments = [argument.strip() for argument in found[2].split(",") if argument.strip() not in ("", "void")]
        arguments = [re.sub(r"\s*(\*+)\s*", r"\1 ", argument).rsplit(None, 1)[0].strip() for argument in arguments]
        declared = [types.get(argument, argument) for argument in arguments]
        result = types.get(re.sub(r"\s*(\*+)\s*", r"\1", found[1]).strip(), found[1])
        function = getattr(lib, name)
        check(f"{name} is declared as in the header", (result, declared) == (function.restype, list(function.argtypes)),
              ((result, declared), (function.restype, function.argtypes)))
    structures = {
        "LaprdusVoiceInfo": binding._VoiceInfo, "LaprdusLanguageInfo": binding._LanguageInfo,
        "LaprdusAudioFormat": binding._AudioFormat,
    }
    for name, structure in structures.items():
        body = re.search(rf"typedef struct[^{{]*{{([^}}]*)}}\s*{name}\s*;", header)[1]
        check(f"{name} has the header's fields in their order",
              re.findall(r"(\w+)\s*;", body) == [entry[0] for entry in structure._fields_])


def test_translations():
    labels = set()
    for name in names:
        if name.endswith(".py"):
            for node in ast.walk(ast.parse(text(name))):
                if isinstance(node, ast.Call) and getattr(node.func, "id", None) == "_":
                    labels.add(ast.literal_eval(node.args[0]))
    check("the driver has labels", len(labels) >= 16, len(labels))
    for language in LANGUAGES:
        catalogue = gettext.GNUTranslations(io.BytesIO(archive.read(f"locale/{language}/LC_MESSAGES/nvda.mo")))
        missing = sorted(label for label in labels if catalogue.gettext(label) == label)
        check(f"{language}: every label is translated", not missing, missing)


def test_guides():
    for language in ("en", *LANGUAGES):
        page = text(f"doc/{language}/readme.html")
        check(f"{language}: the guide is a page in its language", f'<html lang="{language}">' in page and "</html>" in page)
        check(f"{language}: ... with its tables and links", "<table>" in page and 'href="#' in page)
        check(f"{language}: ... and a part about Linda", "Linda" in page or "Lind" in page)
        anchors = set(re.findall(r'id="([^"]+)"', page))
        broken = {link for link in re.findall(r'href="#([^"]+)"', page)} - anchors
        check(f"{language}: every link inside it leads somewhere", not broken, broken)


if __name__ == "__main__":
    test_manifest()
    test_files()
    test_nothing_of_windows()
    test_library()
    test_translations()
    test_guides()
    archive.close()
    rig.finish()

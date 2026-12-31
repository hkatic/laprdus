#!/usr/bin/env python3
"""Record, check or compare the golden audio of the engine through its C API.

    python tools/golden/golden.py record <library> <data dir> <dictionary dir>
    python tools/golden/golden.py check  <library> <data dir> <dictionary dir> [set ...]
    python tools/golden/golden.py render <library> <data dir> <dictionary dir> <out dir> [set ...]
    python tools/golden/golden.py diff   <dir a> <dir b>

`record` renders tests/golden/corpus.jsonl (frozen: the texts of the former C++ test programs) in the sets below
and writes tests/golden/<set>.tsv: voice, language, settings, mode, the text's
line in the corpus, the number of samples and a hash of them. `check` renders
again and reports every line that differs. The reference was recorded from the
C++ engine on Windows x64 before the port to Rust.

`render` and `diff` compare two builds with each other, where `check` compares
one build with the frozen reference: `render` writes the same lines for one
library into a folder of its own (never tests/golden), `diff` lists every line
two such folders differ in and exits 1 when there is one. It is how a change to
shared code is shown to leave Croatian, Serbian, Bosnian and Slovenian as they
were: render the build from before the change once, the new build after every
change, and diff. `render` also renders the set "hooks": the texts of
tests/golden/hooks.jsonl, which is not frozen and grows with every hook the
shared code gets (text of another language inside Croatian, lone letters,
capitals, user entries, telephone numbers, dates ...), in every one of the four
languages with a formant and a recorded voice. One library per process: two
versions of the library are not loaded together.
"""
import ctypes
import hashlib
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "tests/golden"
LANGUAGES = ["hr", "sr", "bs", "sl"]
# Vlado was removed on 2026-12-01, and Đedo, made of his recordings until
# then, is made of Josip's: the frozen hashes of both left the sets with them
VOICES = [("josip", "hr"), ("detence", "hr"), ("baba", "hr"),
          ("zvonko", "hr"), ("stojan", "sr"), ("mirsad", "bs"), ("orguljas", "hr"),
          ("dalmacija_klapa", "hr"), ("trubac", "sr"), ("harmonikas", "sr"), ("sevdalija", "bs"),
          ("sazlija", "bs"), ("lika_velebit", "hr"), ("solunac", "sr"), ("sarajevo_bembasa", "bs"),
          ("becarac", "hr")]
FORMANT_SETTINGS = ["speed=0.5", "speed=2", "speed=4", "user_pitch=0.5", "user_pitch=2",
                    "inflection_level=0", "inflection_level=1", "acceleration=3", "volume=0.5",
                    "volume_boost=1", "head_size=0", "head_size=100", "breathiness=0",
                    "breathiness=100", "roughness=0", "roughness=100", "brightness=0",
                    "brightness=100"]
RECORDED_SETTINGS = ["speed=0.5", "speed=2", "user_pitch=0.5", "user_pitch=2", "inflection_level=0",
                     "acceleration=3", "volume_boost=1", "head_size=0", "head_size=100",
                     "brightness=0", "brightness=100"]
INTEGER = {"volume_boost", "head_size", "breathiness", "roughness", "brightness", "bass", "mid", "treble",
           "spelling_mode", "spelling_speed", "number_mode", "emoji_enabled"}
HOOKS = GOLDEN / "hooks.jsonl"
HOOK_VOICES = ["zvonko", "josip"]


def sets(texts):
    """name -> list of (voice, language, settings, mode, text index)."""
    every = lambda n: range(0, len(texts), n)
    digits = [i for i, t in enumerate(texts) if any(c.isdigit() for c in t)]
    short = [i for i, t in enumerate(texts) if len(t) <= 40]
    return {
        "formant": [("zvonko", l, "", "text", i) for l in LANGUAGES for i in every(1)],
        # Josip in Croatian. Josip in Slovenian went with the decision of
        # 2026-12-01 (the recorded voices speak hr, sr and bs, Zvonko speaks sl
        # for them), Vlado in Serbian and Bosnian with Vlado
        "recorded": [("josip", "hr", "", "text", i) for i in every(1)],
        "voices": [(v, l, "", "text", i) for v, l in VOICES for i in every(25)],
        "digits": [("zvonko", l, "number_mode=1", "text", i) for l in LANGUAGES for i in digits],
        "spelled": [("zvonko", l, f"spelling_mode={m}", "spelled", i)
                    for l in LANGUAGES for m in (0, 1) for i in short[::10]]
                   + [("josip", "hr", f"spelling_mode={m}", "spelled", i) for m in (0, 1) for i in short[::40]]
                   + [("zvonko", l, "spelling_speed=0", "spelled", i) for l in LANGUAGES for i in short[::100]],
        "names": [("zvonko", l, "spelling_mode=0", "text", i) for l in LANGUAGES for i in every(10)],
        "settings": [("zvonko", "hr", s, "text", i) for s in FORMANT_SETTINGS for i in every(100)]
                    + [("josip", "hr", s, "text", i) for s in RECORDED_SETTINGS for i in every(100)],
    }


class Engine:
    def __init__(self, library, data_dir, dictionary_dir):
        self.lib = ctypes.WinDLL(library) if sys.platform == "win32" else ctypes.CDLL(library)
        self.data_dir, self.dictionary_dir = data_dir.encode(), pathlib.Path(dictionary_dir)
        lib, c = self.lib, ctypes
        lib.laprdus_create.restype = c.c_void_p
        lib.laprdus_destroy.argtypes = [c.c_void_p]
        for name in ("set_voice", "set_language", "load_dictionary", "load_spelling_dictionary",
                     "load_emoji_dictionary"):
            getattr(lib, "laprdus_" + name).argtypes = [c.c_void_p, c.c_char_p] + [c.c_char_p] * (name == "set_voice")
        for name in ("synthesize", "synthesize_spelled"):
            getattr(lib, "laprdus_" + name).argtypes = [
                c.c_void_p, c.c_char_p, c.POINTER(c.POINTER(c.c_int16)), c.c_void_p]
        lib.laprdus_free_buffer.argtypes = [c.POINTER(c.c_int16)]
        lib.laprdus_load_accent_lexicon_from_memory.argtypes = [c.c_void_p, c.c_char_p, c.c_size_t]
        lib.laprdus_add_spelling_entry.argtypes = [c.c_void_p, c.c_char_p, c.c_char_p]
        lib.laprdus_append_dictionary.argtypes = [c.c_void_p, c.c_char_p]
        self.handle, self.config = None, None

    def configure(self, voice, language, settings, setup=None, scratch=None):
        """`setup` is what a text of the hooks corpus asks for besides the
        settings: "accents" (the JSON of an accent lexicon), "spelling" (pairs
        of a character and its pronunciation), "dictionary" (the JSON of a
        user dictionary, appended from a file in `scratch`)."""
        key = (voice, language, settings, json.dumps(setup, sort_keys=True) if setup else None)
        if key == self.config:
            return
        self._configure(voice, language, settings)
        h, lib = self.handle, self.lib
        for name, value in (setup or {}).items():
            if name == "accents":
                data = value.encode("utf-8")
                # A lexicon whose entries are all refused is an error to the
                # library; the rendering shows what was taken either way
                lib.laprdus_load_accent_lexicon_from_memory(h, data, len(data))
            elif name == "spelling":
                for character, pronunciation in value:
                    assert lib.laprdus_add_spelling_entry(h, character.encode("utf-8"),
                                                          pronunciation.encode("utf-8")) == 0, character
            elif name == "dictionary":
                path = pathlib.Path(scratch) / "hooks-dictionary.json"
                path.write_text(value, encoding="utf-8", newline="\n")
                assert lib.laprdus_append_dictionary(h, str(path).encode()) == 0, value
            else:
                raise ValueError(f"unknown setup {name}")
        self.config = key

    def _configure(self, voice, language, settings):
        if (voice, language, settings, None) == self.config:
            return
        lib = self.lib
        if self.handle:
            lib.laprdus_destroy(self.handle)
        h = self.handle = lib.laprdus_create()
        assert lib.laprdus_set_voice(h, voice.encode(), self.data_dir) == 0, voice
        assert lib.laprdus_set_language(h, language.encode()) == 0, language
        lib.laprdus_load_dictionary(h, str(self.dictionary_dir / "internal.json").encode())
        lib.laprdus_load_spelling_dictionary(h, str(self.dictionary_dir / "spelling.json").encode())
        lib.laprdus_load_emoji_dictionary(h, str(self.dictionary_dir / "emoji.json").encode())
        for setting in filter(None, settings.split(",")):
            name, value = setting.split("=")
            setter = getattr(lib, "laprdus_set_" + name)
            integer = name in INTEGER
            if name == "volume_boost":
                # The rows are from when it was a switch; on is 75 since 2026-12-31
                value = "75" if value == "1" else "50"
            setter.argtypes = [ctypes.c_void_p, ctypes.c_int if integer else ctypes.c_float]
            assert setter(h, int(value) if integer else float(value)) == 0, setting
        self.config = (voice, language, settings, None)

    def render(self, mode, text):
        """(sample count or error code, hash of the samples)."""
        samples = ctypes.POINTER(ctypes.c_int16)()
        fmt = (ctypes.c_uint32 * 2)()
        call = self.lib.laprdus_synthesize_spelled if mode == "spelled" else self.lib.laprdus_synthesize
        n = call(self.handle, text.encode("utf-8"), ctypes.byref(samples), fmt)
        if n <= 0 or not samples:
            return n, "-"
        digest = hashlib.blake2b(ctypes.string_at(samples, n * 2), digest_size=8).hexdigest()
        self.lib.laprdus_free_buffer(samples)
        return n, digest


def hooks():
    """The texts of the hooks corpus: objects with "text" and optionally
    "mode" ("text" or "spelled"), "settings" and the setups of `configure`."""
    lines = HOOKS.read_text(encoding="utf-8").splitlines() if HOOKS.exists() else []
    return [json.loads(line) for line in lines if line.strip() and not line.startswith("#")]


def render(library, data_dir, dictionary_dir, out_dir, only):
    """Writes <out dir>/<set>.tsv for the frozen sets and for the hooks."""
    out = pathlib.Path(out_dir).resolve()
    if out == GOLDEN.resolve():
        sys.exit("render writes into a folder of its own: tests/golden holds the frozen reference")
    out.mkdir(parents=True, exist_ok=True)
    texts = [json.loads(line) for line in (GOLDEN / "corpus.jsonl").read_text(encoding="utf-8").splitlines()]
    engine = Engine(str(pathlib.Path(library).resolve()), data_dir, dictionary_dir)
    for name, cases in sets(texts).items():
        if only and name not in only:
            continue
        lines = []
        for voice, language, settings, mode, index in cases:
            engine.configure(voice, language, settings)
            n, digest = engine.render(mode, texts[index])
            lines.append(f"{voice}\t{language}\t{settings}\t{mode}\t{index + 1}\t{n}\t{digest}")
        (out / f"{name}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
        print(f"{name}: {len(lines)} renderings")
    if not only or "hooks" in only:
        lines = []
        for index, case in enumerate(hooks()):
            setup = {name: case[name] for name in ("accents", "spelling", "dictionary") if name in case}
            settings, mode = case.get("settings", ""), case.get("mode", "text")
            for voice in HOOK_VOICES:
                for language in LANGUAGES:
                    engine.configure(voice, language, settings, setup, out)
                    n, digest = engine.render(mode, case["text"])
                    lines.append(f"{voice}\t{language}\t{settings}\t{mode}\t{index + 1}\t{n}\t{digest}")
        (out / "hooks.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
        print(f"hooks: {len(lines)} renderings")


def diff(dir_a, dir_b):
    """Every line two rendered folders differ in; exits 1 when there is one."""
    a, b = pathlib.Path(dir_a), pathlib.Path(dir_b)
    texts = [json.loads(line) for line in (GOLDEN / "corpus.jsonl").read_text(encoding="utf-8").splitlines()]
    hook_texts = [case["text"] for case in hooks()]
    names = sorted({path.name for path in a.glob("*.tsv")} | {path.name for path in b.glob("*.tsv")})
    failed = 0
    for name in names:
        if not (a / name).exists() or not (b / name).exists():
            print(f"{name}: only in {a if (a / name).exists() else b}")
            failed += 1
            continue
        old = (a / name).read_text(encoding="utf-8").splitlines()
        new = (b / name).read_text(encoding="utf-8").splitlines()
        wrong = [(x, y) for x, y in zip(old, new) if x != y]
        failed += len(wrong) + abs(len(old) - len(new))
        print(f"{name}: {len(old) - len(wrong)} of {len(old)} the same"
              + (f", {len(new)} lines in the other" if len(old) != len(new) else ""))
        source = hook_texts if name == "hooks.tsv" else texts
        for x, y in wrong[:40]:
            index = int(x.split("\t")[4])
            text = source[index - 1] if index <= len(source) else "?"
            print(f"  {json.dumps(text, ensure_ascii=False)}\n    a {x}\n    b {y}")
    sys.exit(1 if failed else 0)


def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # the texts are printed; a console may be cp1252
    if sys.argv[1:2] == ["diff"]:
        return diff(*sys.argv[2:4])
    if sys.argv[1:2] == ["render"]:
        return render(*sys.argv[2:6], sys.argv[6:])
    command, library, data_dir, dictionary_dir, *only = sys.argv[1:]
    texts = [json.loads(line) for line in (GOLDEN / "corpus.jsonl").read_text(encoding="utf-8").splitlines()]
    engine = Engine(str(pathlib.Path(library).resolve()), data_dir, dictionary_dir)
    failed = 0
    for name, cases in sets(texts).items():
        if only and name not in only:
            continue
        lines = []
        for voice, language, settings, mode, index in cases:
            engine.configure(voice, language, settings)
            n, digest = engine.render(mode, texts[index])
            lines.append(f"{voice}\t{language}\t{settings}\t{mode}\t{index + 1}\t{n}\t{digest}")
        path = GOLDEN / f"{name}.tsv"
        if command == "record":
            path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
            print(f"{name}: {len(lines)} renderings recorded")
            continue
        wrong = [(old, new) for old, new in zip(path.read_text(encoding="utf-8").splitlines(), lines) if old != new]
        failed += len(wrong)
        print(f"{name}: {len(lines) - len(wrong)} of {len(lines)} match")
        for old, new in wrong[:20]:
            index = int(old.split("\t")[4])
            print(f"  {json.dumps(texts[index - 1], ensure_ascii=False)}\n    was {old}\n    is  {new}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()

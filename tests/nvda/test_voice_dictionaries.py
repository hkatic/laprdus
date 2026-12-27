"""The copy of NVDA voice dictionaries from the voices' old names to their
names now (_copy_old_voice_dictionaries of the NVDA driver), without NVDA and
without the driver's DLL (the driver's own use of it, at its start, is in
test_driver.py, which needs the DLL).

NVDA names a voice dictionary after the voice's name
(laprdus-<name>.dic). 1.0 named Josip "Laprdus Josip (Croatian)", the betas
until 2026-12-01 named Stojan "Stojan" in every language, and since then a
formant voice has a name in each language (Stojan is Krešimir in Croatian).
The entries a user wrote under an old name must follow the voice (I-13,
2026-12-02).

    python tests/nvda/test_voice_dictionaries.py
"""
import os
import shutil
import sys
import tempfile
import time

# The voices' names hold Đ and ć, which a console in cp1252, as on GitHub's
# Windows machines, cannot print
sys.stdout.reconfigure(encoding="utf-8")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import nvda_stubs  # noqa: E402,F401  (installs the stub modules)

sys.path.insert(0, os.path.join(ROOT, "src", "platform", "windows", "nvda", "addon", "synthDrivers"))
import laprdus as drv  # noqa: E402

failures = []

# The voices' names now (laprdus_get_voice_name in hr, sr, bs, sl, pl)
NAMES = {
    "josip": ["Josip"],
    "detence": ["Detence"],
    "baba": ["Baba"],
    "djedo": ["Đedo"],
    "zvonko": ["Boštjan", "Janusz", "Milorad", "Senad", "Zvonko"],
    "stojan": ["Enes", "Franciszek", "Krešimir", "Matjaž", "Stojan"],
    "mirsad": ["Aleksandar", "Ante", "Jernej", "Mirsad", "Piotr"],
    "dalmacija_klapa": ["Dalmacija Klapa"],
    "becarac": ["Bećarac"],
}
# Every voice of the registry (src/common/voice.rs)
VOICE_IDS = {
    "josip", "detence", "baba", "djedo", "zvonko", "stojan", "mirsad", "orguljas", "dalmacija_klapa",
    "trubac", "harmonikas", "sevdalija", "sazlija", "lika_velebit", "solunac", "sarajevo_bembasa", "becarac",
}


def check(name, ok, detail=None):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, "" if ok or detail is None else ": %r" % (detail,)))
    if not ok:
        failures.append(name)


def file_name(voice_name):
    return "laprdus-%s.dic" % voice_name


class Folder:
    """A voice dictionary folder of its own for each case."""

    def __enter__(self):
        self.path = tempfile.mkdtemp(prefix="laprdus-voicedicts-")
        self.age = time.time() - 1000
        return self

    def __exit__(self, *exc):
        shutil.rmtree(self.path)

    def write(self, voice_name, text):
        """An older file first, a newer one after it."""
        path = os.path.join(self.path, file_name(voice_name))
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        self.age += 10
        os.utime(path, (self.age, self.age))

    def read(self, voice_name):
        path = os.path.join(self.path, file_name(voice_name))
        if not os.path.exists(path):
            return None
        with open(path, encoding="utf-8") as f:
            return f.read()

    def copy(self):
        return drv._copy_old_voice_dictionaries(self.path, lambda voice: NAMES.get(voice, []), file_name)


def test_the_table():
    names = [name for name, _ in drv._OLD_VOICE_NAMES]
    check("every old name once", len(names) == len(set(names)))
    voices = set(drv._normalize_voice_id(voice) for _, voice in drv._OLD_VOICE_NAMES)
    check("every old name is a voice of the registry", voices <= VOICE_IDS, voices - VOICE_IDS)
    check("1.0's five voices are there", {
        "Laprdus Josip (Croatian)", "Laprdus Vlado (Serbian)", "Laprdus Detence (Croatian)",
        "Laprdus Baba (Croatian)", "Laprdus Djedo (Serbian)"} <= set(names))


def test_a_beta_name_goes_to_every_name_now():
    with Folder() as folder:
        folder.write("Stojan", "Stojan's entries")
        copied = folder.copy()
        check("Stojan's dictionary is Krešimir's, Enes's, Matjaž's and Franciszek's",
              [folder.read(name) for name in ("Krešimir", "Enes", "Matjaž", "Franciszek")] == ["Stojan's entries"] * 4)
        check("... and stays Stojan's", folder.read("Stojan") == "Stojan's entries")
        check("four copies", len(copied) == 4, copied)
        check("a second run copies nothing", folder.copy() == [])


def test_1_0_names():
    with Folder() as folder:
        folder.write("Laprdus Josip (Croatian)", "Josip of 1.0")
        folder.write("Laprdus Klapa Zvonko (Croatian)", "the klapa")
        folder.write("Laprdus Djedo (Serbian)", "Djedo of 1.0")
        folder.copy()
        check("1.0's Josip is Josip", folder.read("Josip") == "Josip of 1.0")
        check("the klapa of October is Dalmacija Klapa", folder.read("Dalmacija Klapa") == "the klapa")
        check("1.0's Djedo is Đedo", folder.read("Đedo") == "Djedo of 1.0")
        check("the old files stay", folder.read("Laprdus Josip (Croatian)") == "Josip of 1.0")


def test_josip_s_own_wins_over_vlado_s():
    with Folder() as folder:
        folder.write("Laprdus Josip (Croatian)", "Josip")
        folder.write("Vlado", "Vlado, newer")
        folder.copy()
        check("Josip's own dictionary wins over Vlado's newer one", folder.read("Josip") == "Josip")
    with Folder() as folder:
        folder.write("Laprdus Vlado (Serbian)", "Vlado")
        folder.copy()
        check("Vlado's dictionary is Josip's where he has none", folder.read("Josip") == "Vlado")


def test_the_newest_wins_and_nothing_is_overwritten():
    with Folder() as folder:
        folder.write("Laprdus Zvonko (Croatian)", "Zvonko of February")
        folder.write("Zvonko", "Zvonko of November")
        folder.write("Senad", "Senad's own")
        folder.copy()
        check("the newest of Zvonko's is Milorad's", folder.read("Milorad") == "Zvonko of November")
        check("Senad's own stays", folder.read("Senad") == "Senad's own")
        check("Zvonko's stays", folder.read("Zvonko") == "Zvonko of November")
    with Folder() as folder:
        folder.write("Đedo", "Đedo now")
        folder.write("Laprdus Đedo (Serbian)", "Đedo of the betas, newer")
        folder.copy()
        check("an existing dictionary is never overwritten", folder.read("Đedo") == "Đedo now")


def test_nothing_to_copy():
    with Folder() as folder:
        check("an empty folder: nothing", folder.copy() == [])
        folder.write("Dalmacija Klapa", "the klapa now")
        check("a name of now alone: nothing", folder.copy() == [])


if __name__ == "__main__":
    test_the_table()
    test_a_beta_name_goes_to_every_name_now()
    test_1_0_names()
    test_josip_s_own_wins_over_vlado_s()
    test_the_newest_wins_and_nothing_is_overwritten()
    test_nothing_to_copy()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

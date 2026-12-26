"""Text marked with a language, through SAPI itself (ISSUES.md I-132).

SAPI gives a stretch of text marked with a language to a voice whose token
names that language's identifier, and leaves it with the voice in use where no
token does: with 81A alone in the Serbian tokens, text marked sr-Latn-RS (241A)
was read by the Croatian voice in Croatian. The driver's own test does not see
that, since it calls the driver without SAPI.

The driver registers itself in a registry of this process alone: Windows lets
a process put a key of its own in the place of HKEY_LOCAL_MACHINE and
HKEY_CLASSES_ROOT (RegOverridePredefKey). So the test needs no administrator,
and neither the installed driver nor its voices are involved or changed. The
key is removed afterwards. Nothing is played: the audio goes to memory.

    cargo xtask windows
    python tests/windows/test_sapi5_language.py [path to the DLL]

Needs comtypes and a Python of the DLL's bitness, as test_sapi5_driver.py.
"""

import ctypes
import os
import sys
import winreg
from ctypes import POINTER, byref, c_void_p

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_sapi5_driver as driver  # noqa: E402  (its APPDATA is an empty folder)
import comtypes.client  # noqa: E402

KEY = "Software\\LaprdusLanguageTest%d" % os.getpid()
HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE = (ctypes.c_void_p(value - (1 << 32)) for value in (0x80000000, 0x80000002))
SPF_IS_XML, SPF_IS_NOT_XML = 8, 16
SAFT_22KHZ_16BIT_MONO = 22

advapi32 = ctypes.WinDLL("advapi32")
advapi32.RegOverridePredefKey.argtypes = [c_void_p, c_void_p]


def override(predefined, name=None):
    """Puts the test's own key in the place of a predefined one, or takes it back."""
    key = winreg.CreateKey(winreg.HKEY_CURRENT_USER, KEY + "\\" + name) if name else None
    error = advapi32.RegOverridePredefKey(predefined, c_void_p(int(key)) if key else None)
    if error:
        raise ctypes.WinError(error)


def copy_tree(source, target, without=()):
    """Copies a key's values and subkeys, but for the subkeys named in `without`."""
    subkeys, values, _ = winreg.QueryInfoKey(source)
    for index in range(values):
        name, data, kind = winreg.EnumValue(source, index)
        winreg.SetValueEx(target, name, 0, kind, data)
    for name in [winreg.EnumKey(source, index) for index in range(subkeys)]:
        if name not in without:
            with winreg.OpenKey(source, name) as subkey, winreg.CreateKey(target, name) as copy:
                copy_tree(subkey, copy)


def delete_tree(root, path):
    with winreg.OpenKey(root, path, 0, winreg.KEY_ALL_ACCESS) as key:
        while True:
            try:
                delete_tree(root, path + "\\" + winreg.EnumKey(key, 0))
            except OSError:
                break
    winreg.DeleteKey(root, path)


def main():
    comtypes.CoInitialize()
    voice = comtypes.client.CreateObject("SAPI.SpVoice")
    library = ctypes.WinDLL(str(driver.DLL))
    # The driver's class for this process, before any installed one
    library.DllGetClassObject.argtypes = [POINTER(driver.GUID), POINTER(driver.GUID), POINTER(c_void_p)]
    factory, cookie = c_void_p(), ctypes.c_ulong()
    library.DllGetClassObject(byref(driver.CLSID_LAPRDUS), byref(comtypes.IUnknown._iid_), byref(factory))
    ctypes.oledll.ole32.CoRegisterClassObject(byref(driver.CLSID_LAPRDUS), factory, 1, 1, byref(cookie))

    # SAPI's own settings, which it needs to speak, without the voices and
    # what lists voices of its own: the test is about this driver's alone
    speech = "SOFTWARE\\Microsoft\\Speech"
    with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, speech) as source, \
            winreg.CreateKey(winreg.HKEY_CURRENT_USER, f"{KEY}\\Machine\\{speech}") as target:
        copy_tree(source, target, without=("Voices",))
    override(HKEY_CLASSES_ROOT, "Classes")
    override(HKEY_LOCAL_MACHINE, "Machine")
    try:
        registered = library.DllRegisterServer()
        override(HKEY_CLASSES_ROOT)
        driver.check("the driver registers itself", registered == 0, hex(registered & 0xFFFFFFFF))
        voices = {token.GetDescription(): token for token in voice.GetVoices()}
        driver.check("SAPI has the voices of this driver alone",
                     len(voices) == 64 and all(name.startswith("Laprdus ") for name in voices), sorted(voices)[:5])

        def speak(name, text, flags=SPF_IS_XML):
            voice.Voice = voices[name]
            stream = comtypes.client.CreateObject("SAPI.SpMemoryStream")
            stream.Format.Type = SAFT_22KHZ_16BIT_MONO
            voice.AudioOutputStream = stream
            voice.Speak(text, flags)
            return bytes(bytearray(stream.GetData()))

        # What the formant voices of each language (the others need their
        # recordings) say of their own accord: tisuće, hiljade, dvije, dve
        text = "Imam 2000 dinara."
        spoken = {}
        for language, name, people in (("hr", "Croatian", ("Zvonko", "Krešimir", "Ante")),
                                       ("sr", "Serbian", ("Milorad", "Stojan", "Aleksandar")),
                                       ("bs", "Bosnian", ("Senad", "Enes", "Mirsad"))):
            for person in people:
                audio = speak(f"Laprdus {person} - {name}", text, SPF_IS_NOT_XML)
                spoken[audio] = (language, person)
        driver.check("every language is heard from the audio", len(spoken) == 9,
                     list(spoken.values()))

        for voice_name in ("Laprdus Zvonko - Croatian", "Laprdus Stojan - Serbian", "Laprdus Mirsad - Bosnian"):
            for language, identifiers in (("hr", ("41A", "101A")), ("sr", ("81A", "241A", "281A", "C1A", "181A")),
                                          ("bs", ("141A", "201A"))):
                for identifier in identifiers:
                    audio = speak(voice_name, f'<lang langid="{identifier}">{text}</lang>')
                    heard, person = spoken.get(audio, ("no language", "nobody"))
                    driver.check(f"{voice_name}: text marked {identifier} is read in {language}, by {person}",
                                 heard == language, f"{heard}, {len(audio)} bytes")
        del voices
    finally:
        override(HKEY_LOCAL_MACHINE)
        override(HKEY_CLASSES_ROOT)
        ctypes.oledll.ole32.CoRevokeClassObject(cookie)
        delete_tree(winreg.HKEY_CURRENT_USER, KEY)
    print("%d failed" % driver.failed)
    return 1 if driver.failed else 0


if __name__ == "__main__":
    sys.exit(main())

"""Tests of the NVDA add-on's install tasks (addon/installTasks.py), without
NVDA, against the model of NVDA's configuration in nvda_config.py.

    python tests/nvda/test_install_tasks.py

What is covered (I-9 of ISSUES.md: until 2026-12-01 the tasks looked for a
"speechSynths" section NVDA has never had, and NVDA's sections cannot delete
a key):
- the settings of builds before 1.0 go from the base configuration, from an
  active profile and from a profile that is not active; the named profiles
  are marked for saving and saved without them, the base configuration is
  saved anyway; a value read before is not answered from the cache after;
- every other setting stays, a saved old voice id too (the driver maps it);
- no Laprdus settings anywhere, a profile that cannot be loaded, a broken
  "speech" value, an NVDA without the private profile functions, an NVDA
  whose config module cannot be imported, tasks that raise: the
  installation goes on and onInstall() returns;
- NVDA's SAPI5 voice moves off a language token of October and November
  2026 only when the new token exists.
"""
import importlib.util
import os
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
ADDON = os.path.join(ROOT, "src", "platform", "windows", "nvda", "addon")

sys.path.insert(0, HERE)
import nvda_config as C  # noqa: E402

_spec = importlib.util.spec_from_file_location("installTasks", os.path.join(ADDON, "installTasks.py"))
tasks = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tasks)

failures = []

OLD = {"sentencePause": "300", "commaPause": "150", "newlinePause": "200", "digitByDigit": "True",
       "inflectionEnabled": "False"}
TOKENS = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech\\Voices\\Tokens\\"


def check(name, ok):
    print("%s %s" % ("ok  " if ok else "FAIL", name))
    if not ok:
        failures.append(name)


def use(conf):
    """Make `conf` NVDA's config.conf for the tasks."""
    module = types.ModuleType("config")
    module.conf = conf
    sys.modules["config"] = module
    return conf


def laprdus(**values):
    settings = {"voice": "zvonko", "rate": "50"}
    settings.update(values)
    return {"speech": {"laprdus": settings}}


def test_deprecated_settings_go_from_every_profile():
    base = laprdus(**OLD)
    work = laprdus(sentencePause="500", pitch="40")
    night = laprdus(commaPause="100", digitByDigit="False")
    conf = use(C.ConfigManager(base, {"work": work, "night": night, "empty": {}}, active=["work"]))
    section = conf["speech"]["laprdus"]
    check("the model: the old value is read through the active profile",
          section["sentencePause"] == "500")
    try:
        del section["commaPause"]
        deletable = True
    except (TypeError, AttributeError):  # the error depends on Python's version
        deletable = False
    check("the model: NVDA's sections cannot delete a key", not deletable)
    check("the model: the base configuration holds the old values", conf.profiles[0]["speech"]["laprdus"]
          ["commaPause"] == "150")

    tasks.onInstall()

    check("the base configuration has none of the old settings",
          not any(key in conf.profiles[0]["speech"]["laprdus"] for key in OLD))
    check("the active profile has none of them",
          not any(key in conf._profileCache["work"]["speech"]["laprdus"] for key in OLD))
    check("the profile that is not active has none of them",
          not any(key in conf._profileCache["night"]["speech"]["laprdus"] for key in OLD))
    check("the two named profiles with old settings are marked for saving, the empty one and the base are not",
          conf._dirtyProfiles == {"work", "night"})
    check("the value read before is not answered from the cache", "sentencePause" not in conf["speech"]["laprdus"])
    check("every other setting stays",
          conf.profiles[0]["speech"]["laprdus"] == {"voice": "zvonko", "rate": "50"}
          and conf._profileCache["work"]["speech"]["laprdus"] == {"voice": "zvonko", "rate": "50", "pitch": "40"}
          and conf._profileCache["night"]["speech"]["laprdus"] == {"voice": "zvonko", "rate": "50"})
    conf.save()
    check("NVDA saves the base configuration and both profiles without them",
          set(conf.saved) == {None, "work", "night"}
          and not any(key in conf.disk[name]["speech"]["laprdus"] for name in ("work", "night") for key in OLD)
          and conf.disk["empty"] == {})

    tasks.onInstall()
    check("a second installation finds nothing to do", not conf._dirtyProfiles)


def test_an_old_voice_id_is_left_to_the_driver():
    conf = use(C.ConfigManager(laprdus(voice="djed")))
    tasks.onInstall()
    check("a saved old voice id stays for the driver to map", conf["speech"]["laprdus"]["voice"] == "djed")


def test_nothing_to_do_and_odd_configurations():
    conf = use(C.ConfigManager({"speech": {"espeak": {"rate": "40"}}}, {"work": {"speech": {"oneCore": {}}}}))
    tasks.onInstall()
    check("no Laprdus settings anywhere: nothing changes",
          conf.profiles[0] == {"speech": {"espeak": {"rate": "40"}}} and not conf._dirtyProfiles
          and conf._profileCache["work"] == {"speech": {"oneCore": {}}})

    conf = use(C.ConfigManager(laprdus(**OLD), {"broken": laprdus(**OLD), "work": laprdus(**OLD)}))
    real = conf._getProfile

    def load(name, load=True):
        if name == "broken":
            raise IOError("a profile that cannot be read")
        return real(name, load)

    conf._getProfile = load
    tasks.onInstall()
    check("a profile that cannot be loaded is skipped, the others are cleaned",
          not any(key in conf.profiles[0]["speech"]["laprdus"] for key in OLD)
          and not any(key in conf._profileCache["work"]["speech"]["laprdus"] for key in OLD)
          and conf._dirtyProfiles == {"work"})

    conf = use(C.ConfigManager({"speech": "broken"}, {"work": laprdus(**OLD)}))
    tasks.onInstall()
    check("a broken speech value is skipped, the other profiles are cleaned",
          conf.profiles[0] == {"speech": "broken"} and conf._dirtyProfiles == {"work"})

    conf = use(C.ConfigManager(laprdus(**OLD), {"work": laprdus(**OLD)}))
    del C.ConfigManager.listProfiles
    try:
        tasks.onInstall()
    finally:
        C.ConfigManager.listProfiles = _listProfiles
    check("an NVDA without the private profile functions: the base configuration is cleaned",
          not any(key in conf.profiles[0]["speech"]["laprdus"] for key in OLD) and not conf._dirtyProfiles)


_listProfiles = C.ConfigManager.listProfiles


def test_the_installation_goes_on():
    sys.modules["config"] = None  # import config raises ImportError
    try:
        check("an NVDA whose config module cannot be imported: onInstall returns", tasks.onInstall() is None)
    finally:
        del sys.modules["config"]

    saved = tasks._removeDeprecatedConfigValues, tasks._migrateSapi5Voice

    def fail():
        raise RuntimeError("a task that fails")

    tasks._removeDeprecatedConfigValues = tasks._migrateSapi5Voice = fail
    try:
        check("tasks that raise: onInstall returns", tasks.onInstall() is None)
    finally:
        tasks._removeDeprecatedConfigValues, tasks._migrateSapi5Voice = saved

    conf = use(C.ConfigManager(laprdus(**OLD)))
    conf._dirtyProfiles = None  # anything NVDA might have instead
    check("a manager whose private parts differ: onInstall returns", tasks.onInstall() is None)


def test_sapi5_voice():
    existing = {"Laprdus_100_hr_zvonko"}
    saved = tasks._sapi5TokenExists
    tasks._sapi5TokenExists = lambda key: key in existing
    try:
        conf = use(C.ConfigManager({"speech": {
            "sapi5": {"voice": TOKENS + "LaprdusCroatian"},
            "sapi5_32": {"voice": TOKENS + "LaprdusSlovenian"},
        }}, {"work": {"speech": {"sapi5": {"voice": TOKENS + "OtherVendorVoice"}}}}))
        tasks.onInstall()
        check("NVDA's SAPI5 voice moves to the language's Zvonko when the token exists",
              conf["speech"]["sapi5"]["voice"] == TOKENS + "Laprdus_100_hr_zvonko")
        check("it stays where the new token is missing",
              conf["speech"]["sapi5_32"]["voice"] == TOKENS + "LaprdusSlovenian")
        conf.activate("work")
        tasks.onInstall()
        check("another vendor's voice stays", conf["speech"]["sapi5"]["voice"] == TOKENS + "OtherVendorVoice")
    finally:
        tasks._sapi5TokenExists = saved


def test_sapi5_voice_of_1_0():
    """A voice chosen in 1.0 (one token per voice) moves to the same voice in
    the language it spoke: Josip in Croatian, Vlado's voice (Josip) in
    Serbian; Đedo's key of 2026 is his too (I-12)."""
    existing = {"Laprdus_101_hr_josip", "Laprdus_201_sr_josip", "Laprdus_204_sr_djedo"}
    saved = tasks._sapi5TokenExists
    tasks._sapi5TokenExists = lambda key: key in existing
    try:
        for old, new in (("LaprdusJosip", "Laprdus_101_hr_josip"), ("LaprdusVlado", "Laprdus_201_sr_josip"),
                         ("LaprdusDjedo", "Laprdus_204_sr_djedo"), ("LaprdusDjed", "Laprdus_204_sr_djedo")):
            conf = use(C.ConfigManager({"speech": {"sapi5": {"voice": TOKENS + old}}}))
            tasks.onInstall()
            check("%s moves to %s" % (old, new), conf["speech"]["sapi5"]["voice"] == TOKENS + new)
        conf = use(C.ConfigManager({"speech": {"sapi5_32": {"voice": TOKENS + "LaprdusBaba"}}}))
        tasks.onInstall()
        check("1.0's Baba stays where her new token is missing",
              conf["speech"]["sapi5_32"]["voice"] == TOKENS + "LaprdusBaba")
    finally:
        tasks._sapi5TokenExists = saved


if __name__ == "__main__":
    test_deprecated_settings_go_from_every_profile()
    test_an_old_voice_id_is_left_to_the_driver()
    test_nothing_to_do_and_odd_configurations()
    test_the_installation_goes_on()
    test_sapi5_voice()
    test_sapi5_voice_of_1_0()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

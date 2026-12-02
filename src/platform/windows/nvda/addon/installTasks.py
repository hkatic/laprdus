# -*- coding: utf-8 -*-
"""Installation tasks of the Laprdus add-on.

NVDA runs onInstall() in its own process, with the user's live configuration,
from the folder the new add-on has just been unpacked into (the files of the
version being replaced are not in it, so there is nothing of theirs to clean
up here). Nothing here may stop an installation: every task is guarded.

NVDA keeps a synthesizer's settings in config.conf["speech"][<driver name>]
(SynthDriver._configSection is "speech" from NVDA 2019.3 to 2026; there has
never been a "speechSynths" section, which these tasks looked for until
2026-12-01, so they never did anything). A change made here reaches the disk
only when NVDA saves its configuration (on exit, with "save configuration on
exit", or when the user saves it). The add-on's files must stay Python 3.7
(tests/nvda/test_python37.py); tests/nvda/test_install_tasks.py runs these
tasks against a model of NVDA's configuration.
"""

_SYNTH = "laprdus"

# Settings of the driver's builds before 1.0, which kept these values in NVDA;
# since then settings.json (the Laprdus Configurator) and NVDA's own voice
# settings hold them. Never use these ids for a setting again: a value may
# still sit in someone's nvda.ini or in a profile.
_DEPRECATED_KEYS = (
    "sentencePause",
    "commaPause",
    "newlinePause",
    "digitByDigit",
    "inflectionEnabled",
)


def onInstall():
    """Handle the add-on's installation or upgrade.

    - Removes the settings of builds before 1.0 from every NVDA profile.
    - Moves NVDA's SAPI5 voice off a Laprdus token of an earlier version (1.0's
      "LaprdusJosip", the language tokens of October and November 2026) to
      this version's token for the same voice and language.

    A voice id of an earlier version saved in NVDA (djed, klapa, vlado ...) is
    left to the driver, which maps it onto the current voice when it loads.
    """
    for task in (_removeDeprecatedConfigValues, _migrateSapi5Voice):
        try:
            task()
        except Exception:
            # Never fail an installation over the configuration
            pass


def _profiles(conf):
    """Every profile of NVDA's configuration as (name, ConfigObj): the base
    configuration (name None), then every named profile, active or not.

    conf.profiles holds only the active profiles, the base configuration
    first. ConfigManager._getProfile(name) returns an active profile's object
    and loads any other into NVDA's own cache, the objects NVDA saves; it and
    listProfiles() are the same from NVDA 2019.3 to 2026 (_getProfile is
    private). Without them only the base configuration is seen."""
    try:
        base = conf.profiles[0]
    except Exception:
        return []
    found = [(None, base)]
    try:
        names = list(conf.listProfiles())
        load = conf._getProfile
    except Exception:
        return found
    for name in names:
        try:
            profile = load(name)
        except Exception:
            continue
        if profile is not None and profile is not base:
            found.append((name, profile))
    return found


def _removeKeys(conf, synth, keys):
    """Remove `keys` from the settings of the synthesizer `synth` in every
    profile; returns how many were removed.

    NVDA's configuration sections (AggregatedSection) cannot delete a key (no
    __delitem__ in any version), so the keys are deleted from the profiles'
    own ConfigObj sections. A named profile is marked for saving (the base
    configuration is always saved), and the value the aggregated section may
    have cached is dropped."""
    removed = 0
    for name, profile in _profiles(conf):
        try:
            section = profile["speech"][synth]
        except Exception:
            continue
        if not isinstance(section, dict):
            continue
        here = 0
        for key in keys:
            try:
                if key in section:
                    del section[key]
                    here += 1
            except Exception:
                pass
        if here and name is not None:
            try:
                conf._dirtyProfiles.add(name)
            except Exception:
                pass
        removed += here
    if removed:
        try:
            cache = conf["speech"][synth]._cache
            for key in keys:
                cache.pop(key, None)
        except Exception:
            pass
    return removed


def _removeDeprecatedConfigValues():
    """Remove the Laprdus settings of builds before 1.0 from NVDA.

    The driver of such a build, while it is still NVDA's synthesizer, may save
    its own settings again when NVDA saves its configuration; they are
    removed at the next installation, and the current driver ignores them.
    """
    import config

    _removeKeys(config.conf, _SYNTH, _DEPRECATED_KEYS)


# The SAPI5 voice tokens of earlier versions (key in lowercase) and the token
# of this version (one per voice and language since 2026-12-01) for the same
# voice in the language it spoke: 1.0's one token per voice ("LaprdusJosip",
# kept until 2026-10-16), and the one token per language of October and
# November 2026 ("LaprdusCroatian"; Polish in the first Polish test builds),
# now the language's Zvonko. The pairs are OLD_TOKENS of
# src/platform/windows/sapi5/src/tokens.rs, whose test checks that this table
# is the same; until 2026-12-02 only the language tokens were here.
_OLD_SAPI5_TOKENS = {
    "laprdusjosip": "Laprdus_101_hr_josip",
    "laprdusvlado": "Laprdus_201_sr_josip",
    "laprdusdetence": "Laprdus_102_hr_detence",
    "laprdusbaba": "Laprdus_103_hr_baba",
    "laprdusdjedo": "Laprdus_204_sr_djedo",
    "laprdusdjed": "Laprdus_204_sr_djedo",
    "laprduszvonko": "Laprdus_100_hr_zvonko",
    "laprdusstojan": "Laprdus_206_sr_stojan",
    "laprdusmirsad": "Laprdus_307_bs_mirsad",
    "laprdusorguljas": "Laprdus_108_hr_orguljas",
    "laprdusklapa": "Laprdus_109_hr_dalmacija_klapa",
    "laprdustrubac": "Laprdus_210_sr_trubac",
    "laprdusharmonikas": "Laprdus_211_sr_harmonikas",
    "laprdussevdalija": "Laprdus_312_bs_sevdalija",
    "laprdussazlija": "Laprdus_313_bs_sazlija",
    "laprduspjevac": "Laprdus_114_hr_lika_velebit",
    "laprduspevac": "Laprdus_215_sr_solunac",
    "laprdussolist": "Laprdus_316_bs_sarajevo_bembasa",
    "laprdusbecarac": "Laprdus_117_hr_becarac",
    "laprduscroatian": "Laprdus_100_hr_zvonko",
    "laprdusserbian": "Laprdus_200_sr_zvonko",
    "laprdusbosnian": "Laprdus_300_bs_zvonko",
    "laprdusslovenian": "Laprdus_400_sl_zvonko",
    "laprduspolish": "Laprdus_500_pl_zvonko",
}


def _sapi5TokenExists(key):
    """Whether the SAPI5 installer registered a token (in the registry view of
    NVDA's own architecture, which its SAPI5 synthesizer reads)."""
    try:
        import winreg

        winreg.CloseKey(
            winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Speech\\Voices\\Tokens\\" + key)
        )
        return True
    except OSError:
        return False


def _migrateSapi5Voice():
    """Move NVDA's SAPI5 voice off a Laprdus token of an earlier version
    ("...\\Tokens\\LaprdusJosip", "...\\Tokens\\LaprdusCroatian") to this
    version's token for the same voice and language (_OLD_SAPI5_TOKENS).

    NVDA's SAPI5 synthesizers (sapi5, and sapi5_32 in a 64-bit NVDA) save the
    voice as its token's registry path, in config.conf["speech"][driver]. The
    old token is gone once the SAPI5 installer of this version has run; the
    voice moves only when the new token is there, so a SAPI5 installation of
    an earlier version keeps working. Writing the value is allowed (unlike
    deleting a key): it goes to the profile active now.
    """
    try:
        import config

        speech = config.conf["speech"]
    except Exception:
        return
    for driver in ("sapi5", "sapi5_32"):
        try:
            section = speech[driver]
            voice = section["voice"]
        except Exception:
            continue
        if not voice:
            continue
        head, _, key = str(voice).rpartition("\\")
        new = _OLD_SAPI5_TOKENS.get(key.lower())
        if new and head and _sapi5TokenExists(new):
            try:
                section["voice"] = head + "\\" + new
            except Exception:
                pass

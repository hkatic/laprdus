# -*- coding: utf-8 -*-
"""Installation tasks for LaprdusTTS NVDA addon.

Handles cleanup of deprecated files and config values during addon upgrade.
"""

import os


def onInstall():
    """Handle addon installation/upgrade.

    Called after NVDA extracts the addon to the addons directory.
    - Removes deprecated files from pre-1.0.0 folder structure
    - Removes deprecated config values from NVDA config
    - Renames a saved voice id of an earlier version to its 2.0 id
    """
    # Get the path to the synthDrivers/laprdus directory
    # This file is in addon/, so we go to addon/synthDrivers/laprdus/
    addon_dir = os.path.dirname(os.path.abspath(__file__))
    synth_dir = os.path.join(addon_dir, "synthDrivers", "laprdus")

    # Old files to remove (were at root level, now in subdirectories)
    deprecated_files = [
        # Old voice data files (now in voices/)
        "Josip.bin",
        "Vlado.bin",
        # Old dictionary files (now in dictionaries/)
        "internal.json",
        "spelling.json",
        "emoji.json",
    ]

    for filename in deprecated_files:
        old_path = os.path.join(synth_dir, filename)
        if os.path.exists(old_path):
            try:
                os.remove(old_path)
            except Exception:
                # Don't fail installation if cleanup fails
                pass

    # Remove deprecated config values
    _removeDeprecatedConfigValues()

    # Map a saved voice id of an earlier version onto the current one
    _migrateVoiceId()

    # A Laprdus SAPI5 voice of an earlier version chosen in NVDA's SAPI5
    # synthesizer: the same language's Zvonko
    _migrateSapi5Voice()


# Voice ids of earlier versions and the ids that replaced them in 2.0
# (the same table as LEGACY_VOICE_IDS in the synth driver)
_LEGACY_VOICE_IDS = {
    "djed": "djedo",
    "dijete": "detence",
    "baka": "baba",
    "klapa": "dalmacija_klapa",
    "pjevac": "lika_velebit",
    "pevac": "solunac",
    "solist": "sarajevo_bembasa",
}


def _migrateVoiceId():
    """Rename the saved Laprdus voice in NVDA's config to its 2.0 id.

    Version 2.0 renamed some voices (djed -> djedo, klapa -> dalmacija_klapa,
    pjevac -> lika_velebit, pevac -> solunac, solist -> sarajevo_bembasa;
    dijete and baka were earlier names of detence and baba). The DLL still
    accepts the old ids, but NVDA's voice combo compares the saved id with
    the driver's voice list, so the saved value is renamed here. Nothing
    else changes: a voice chosen under version 1.0 stays the voice (the
    language is a separate setting now).
    """
    try:
        import config

        if "speechSynths" not in config.conf:
            return

        if "laprdus" not in config.conf["speechSynths"]:
            return

        laprdus_conf = config.conf["speechSynths"]["laprdus"]
        voice = laprdus_conf.get("voice")
        if voice in _LEGACY_VOICE_IDS:
            laprdus_conf["voice"] = _LEGACY_VOICE_IDS[voice]

    except Exception:
        # Don't fail installation if config migration fails
        pass


# The SAPI5 voices of October and November 2026, one per language (Polish
# in the first Polish test builds), and the token of the same language's
# Zvonko that replaced them on 2026-12-01 (one token per voice and language;
# the keys of src/platform/windows/sapi5/src/tokens.rs)
_OLD_SAPI5_TOKENS = {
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
    """Move NVDA's SAPI5 voice off a Laprdus language token of an earlier
    version ("...\\Tokens\\LaprdusCroatian") to the same language's Zvonko.

    NVDA's SAPI5 synthesizers (sapi5, and sapi5_32 in a 64-bit NVDA) save the
    voice as its token's registry path, in config.conf["speech"][driver]. The
    old token is gone once the SAPI5 installer of this version has run; the
    voice moves only when the new token is there, so a SAPI5 installation of
    an earlier version keeps working.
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


def _removeDeprecatedConfigValues():
    """Remove deprecated Laprdus synth driver config values.

    These settings are now managed via the shared settings.json file
    (edited by laprdgui.exe) and are no longer controlled via NVDA
    synth driver settings:
    - sentencePause
    - commaPause
    - newlinePause
    - digitByDigit
    - inflectionEnabled
    """
    try:
        import config

        # Check if speechSynths section exists
        if "speechSynths" not in config.conf:
            return

        if "laprdus" not in config.conf["speechSynths"]:
            return

        laprdus_conf = config.conf["speechSynths"]["laprdus"]

        # List of deprecated keys to remove
        deprecated_keys = [
            "sentencePause",
            "commaPause",
            "newlinePause",
            "digitByDigit",
            "inflectionEnabled",
        ]

        for key in deprecated_keys:
            if key in laprdus_conf:
                del laprdus_conf[key]

    except Exception:
        # Don't fail installation if config cleanup fails
        pass

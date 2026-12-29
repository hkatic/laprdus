# -*- coding: utf-8 -*-
# Build customizations for LaprdusTTS NVDA Add-on
# Change this file instead of sconstruct or manifest files, whenever possible.

from markdown.extensions.toc import TocExtension, slugify_unicode

from site_scons.site_tools.NVDATool.typings import AddonInfo, BrailleTables, SymbolDictionaries

# Since some strings in `addon_info` are translatable,
# we need to include them in the .po files.
# Gettext recognizes only strings given as parameters to the `_` function.
# To avoid initializing translations in this module we simply import a "fake" `_` function
# which returns whatever is given to it as an argument.
from site_scons.site_tools.NVDATool.utils import _


# Add-on information variables
addon_info = AddonInfo(
    # add-on Name/identifier, internal for NVDA
    addon_name="laprdus",
    # Add-on summary/title, usually the user visible name of the add-on
    # Translators: Summary/title for this add-on
    addon_summary=_("Laprdus TTS"),
    # Add-on description
    # Translators: Long description to be shown for this add-on
    addon_description=_("""Text-to-speech synthesizer for NVDA.
Laprdus speaks Croatian, Serbian, Bosnian, Slovenian, Polish, Latin American Spanish and English (American, British and Australian): the rule-based voices Zvonko (the default), Stojan and Mirsad, named in each language, speak them all,
the recorded voice Josip and the presets Detence, Baba and Đedo Croatian, Serbian and Bosnian, and the ten singing voices Orguljaš, Dalmacija Klapa,
Trubač, Harmonikaš, Sevdalija, Sazlija, Lika Velebit, Solunac, Sarajevo Bembaša and Bećarac all but Spanish and English.
The language is a separate setting, with word stress and natural sentence melody in every voice."""),
    # version
    addon_version="2.1.0",
    # Brief changelog for this version
    # Translators: what's new content for the add-on version
    addon_changelog=_("""Laprdus 2.0 for NVDA.
- Croatian, Serbian, Bosnian and Slovenian are a separate Language setting before the voice (NVDA's automatic language switching switches among them), and the voice list shows the voices of that language under their names in it: Zvonko, Stojan and Mirsad speak every language (in Slovenian as Boštjan, Matjaž and Jernej), Josip and the voices derived from him Croatian, Serbian and Bosnian; Zvonko is the default voice
- Three new voices synthesized by rule, clear at any rate: Zvonko, Stojan and Mirsad; Bosnian and Slovenian are now supported
- Word stress and natural sentence melody for every voice; Josip and the voices derived from him have a new engine without clicks, with a natural tempo and rate and pitch that no longer affect each other
- Vlado is removed (his recordings were of poor quality): a saved Vlado is now Josip, and Đedo is now made of Josip's recordings
- Ten singing voices: Orguljaš, Dalmacija Klapa, Trubač, Harmonikaš, Sevdalija, Sazlija, Lika Velebit, Solunac, Sarajevo Bembaša and Bećarac
- NVDA's Inflection slider controls the sentence melody of every voice, and an accent dictionary (accents.json) to correct the stress of a word
- Voice quality: head size, breathiness, roughness and brightness (0-100, 50 = the voice as it is), after the voice-parameter model of a classic formant synthesizer, as sliders in NVDA's voice settings and the synth settings ring, with Bass, Midrange, Treble and a Volume boost check box
- The reading settings are NVDA's own voice settings, taken once from the Laprdus Configurator: letters spelled by their sounds (b, c, d; on by default), numbers digit by digit, the pauses after a sentence, after a comma and at a new line, and the spelling speed; capital letters are spelled at NVDA's capital pitch change, as with NVDA's other synthesizers
- Your pronunciation, spelling, emoji and accent dictionaries can have a file for one language (user_sl.json, accents_hr.json), and your entries come before the bundled ones
- The add-on, its user guide and the Laprdus Configurator are available in English, Croatian, Serbian and Slovenian: all follow NVDA's language
- Pause between words: a silence of up to 2 seconds between the words, for slow and clear reading (0 until you set it)
- Backquote voice tags: a backquote and a short code in the text change the rate, pitch or voice, or add a pause (off until you turn them on; the user guide lists them)
- Fixed: user spelling and emoji dictionary entries had no effect
"""),
    # Author(s)
    addon_author="Hrvoje Katić <hrvojekatic@gmail.com>",
    # URL for the add-on documentation support
    addon_url="https://hrvojekatic.com/laprdus",
    # URL for the add-on repository where the source code can be found
    addon_sourceURL="https://github.com/hkatic/laprdus",
    # Documentation file name
    addon_docFileName="readme.html",
    # Minimum NVDA version supported (e.g. "2019.3.0", minor version is optional)
    addon_minimumNVDAVersion="2019.3",
    # Last NVDA version supported/tested (e.g. "2024.4.0", ideally more recent than minimum version)
    addon_lastTestedNVDAVersion="2026.1",
    # Add-on update channel (default is None, denoting stable releases,
    # and for development releases, use "dev".)
    addon_updateChannel=None,
    # Add-on license: the GPL version 3, as LICENSE (the template had "GPL 2")
    addon_license="GPL v3",
    # URL for the license document the ad-on is licensed under
    addon_licenseURL="https://www.gnu.org/licenses/gpl-3.0.html",
)

# Define the python files that are the sources of your add-on.
# You can either list every file (using ""/") as a path separator,
# or use glob expressions.
# Every one of them: the packer zips whatever is under addon/, but a file that is
# not here is not looked at, and a change of it alone packed nothing (ISSUES.md I-288)
pythonSources: list[str] = [
    "addon/*.py",
    "addon/synthDrivers/*.py",
    "addon/synthDrivers/laprdus/*.py",
    "addon/globalPlugins/laprdus/*.py",
]

# Files that contain strings for translation. Usually your python sources
i18nSources: list[str] = pythonSources + ["buildVars.py"]

# Files that will be ignored when building the nvda-addon file
# Paths are relative to the addon directory, not to the root directory of your addon sources.
excludedFiles: list[str] = [
    "*.pyc",
    "*.pyo",
    "__pycache__/*",
    "*.exp",
    "*.lib",
    "*.pdb",
]

# Base language for the NVDA add-on
baseLanguage: str = "en"

# Markdown extensions for add-on documentation: the manuals have tables and code
# blocks, and links to their headings (slugs that keep the diacritics, as on GitHub)
markdownExtensions: list = ["tables", "fenced_code", TocExtension(slugify=slugify_unicode)]

# Custom braille translation tables
brailleTables: BrailleTables = {}

# Custom speech symbol dictionaries: addon/locale/<lang>/symbols-<name>.dic.
# The Slovenian one gives the quotation marks » and « the punctuation level
# of every other quotation mark, "most"; NVDA's own Slovenian table has
# them at "none", spoken at every level, even with punctuation off
symbolDictionaries: SymbolDictionaries = {
    "laprdus": {
        # Translators: the name of the add-on's speech symbol dictionary in NVDA's punctuation settings
        "displayName": _("Laprdus symbols"),
        "mandatory": True,
    },
}

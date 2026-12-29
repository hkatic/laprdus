# -*- coding: utf-8 -*-
# LaprdusTTS Global Plugin
# Adds the Laprdus menu to NVDA's main menu (not in NVDA's secure mode),
# hands Laprdus the text as written whichever NVDA driver it speaks through
# (_speechFilter.py, _wordSplits.py), gives an NVDA before 2024.4 the add-on's
# symbol dictionaries (_symbols.py), and has the pauses in NVDA's voice settings
# read in milliseconds (_pauseSliders.py)

from __future__ import unicode_literals

import os
import sys
import subprocess
import globalPluginHandler
import gui
import languageHandler
import wx
import addonHandler
from logHandler import log

from . import _speechFilter, _symbols, _voiceTags, _wordSplits

# It stands on NVDA's own classes: without it the pauses are read as NVDA
# reads any slider, and all the rest works
try:
    from . import _pauseSliders
except Exception:
    _pauseSliders = None
    log.debugWarning("Laprdus: the pauses will not be read in milliseconds", exc_info=True)

addonHandler.initTranslation()

# NVDA 2024.2 and later; an older NVDA gets _speechFilter.ProcessTextHook
try:
    from speech.extensions import filter_speechSequence
except ImportError:
    filter_speechSequence = None
try:
    from speech.commands import LangChangeCommand
except ImportError:
    LangChangeCommand = None

# The add-on's folder: this file is in addon/globalPlugins/laprdus/
_ADDON_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def _secure_mode():
    """Whether NVDA runs in secure mode: on the sign-in screen and the other
    secure screens, where it runs under the system's own account, and where
    it was started with --secure. A program started from there runs under
    that account, for anyone at the keyboard, so NVDA leaves the items that
    start one out of its own menu (the `if not globalVars.appArgs.secure` of
    its gui module), and the Laprdus menu is not added."""
    try:
        import globalVars
        return bool(getattr(globalVars.appArgs, "secure", False))
    except Exception:
        return False


def _speakModule():
    """The module whose speak() hands each text to its processText(): in
    NVDA 2021.1 and later speech.speech, in 2019.3 to 2020.4 the speech
    package itself; None when this NVDA has no such pair."""
    try:
        from speech import speech as module
    except ImportError:
        import speech as module
    if callable(getattr(module, "speak", None)) and callable(getattr(module, "processText", None)):
        return module
    return None


def _speechContext(speaks, level=None, english=None, voiceTags=False):
    """NVDA's settings for _speechFilter.filter_text() and the rest of it,
    read for one sequence or text; `level` is the punctuation level NVDA
    processes the text at, when it is known (else the user's); `english`
    tells which text Laprdus speaks in English (laprdus_english()),
    `voiceTags` whether the user has the voice tags on."""
    import config
    import speech
    conf = config.conf["speech"]
    level = int(conf["symbolLevel"] if level is None else level)
    try:
        language = speech.getCurrentLanguage()
    except Exception:
        language = languageHandler.getLanguage()
    kept = {}

    def keeps(locale, sample):
        # Whether NVDA's table for the locale leaves the sign between two
        # digits alone at this level (a period and a comma are in hr, sr, bs
        # and en, not in sl); when NVDA cannot tell, the sign is carried,
        # which is harmless
        if (locale, sample) not in kept:
            try:
                import characterProcessing
                kept[locale, sample] = characterProcessing.processSpeechSymbols(locale, sample, level) == sample
            except Exception:
                kept[locale, sample] = False
        return kept[locale, sample]

    return _speechFilter.Context(
        level=level,
        language=language,
        auto_language=bool(conf["autoLanguageSwitching"]),
        auto_dialect=bool(conf["autoDialectSwitching"]),
        keeps_period=lambda locale: keeps(locale, "0.0"),
        keeps_comma=lambda locale: keeps(locale, "0,0"),
        speaks=speaks,
        lang_change=LangChangeCommand,
        english=english,
        voice_tags=voiceTags,
    )


class GlobalPlugin(globalPluginHandler.GlobalPlugin):
    """Global plugin to add Laprdus menu to NVDA main menu."""

    def __init__(self):
        super(GlobalPlugin, self).__init__()
        self._laprdusMenu = None
        self._laprdusMenuItem = None
        # The text NVDA hands Laprdus: behind the user's speech dictionaries,
        # before NVDA's symbol processing
        self._symbolsHook = None
        # The voice tags' switch of the SAPI5 voices
        self._settingsFile = _voiceTags.SettingsFile()
        try:
            import characterProcessing
            self._symbolsHook = _speechFilter.ProcessTextHook(
                characterProcessing, self._filterText, "processSpeechSymbols")
        except Exception:
            log.debugWarning("Laprdus: the speech filter could not be put before processSpeechSymbols", exc_info=True)
        # And before the dictionaries: the soft hyphens, or, in an NVDA that
        # reads its symbols otherwise, all of it
        self._speechFilterRegistered = False
        self._processTextHook = None
        if filter_speechSequence is not None:
            try:
                filter_speechSequence.register(self._filterSpeech)
                self._speechFilterRegistered = True
            except Exception:
                log.debugWarning("Laprdus: the speech filter could not be registered", exc_info=True)
        if not self._speechFilterRegistered:
            # NVDA before 2024.2 (Windows 7 and 8 have 2023.3.4 at most)
            try:
                module = _speakModule()
                if module is not None:
                    self._processTextHook = _speechFilter.ProcessTextHook(module, self._filterBeforeDictionaries)
            except Exception:
                log.debugWarning("Laprdus: the speech filter could not be put before processText", exc_info=True)
        # NVDA's built-in dictionary, which splits iPhone and MP3
        self._builtinDictionaryHook = None
        try:
            import speechDictHandler
            dictionary = _wordSplits.builtin_dictionary(speechDictHandler)
            if dictionary is not None:
                self._builtinDictionaryHook = _wordSplits.BuiltinDictionaryHook(dictionary, self._laprdusSpeaks)
        except Exception:
            log.debugWarning("Laprdus: NVDA's built-in dictionary could not be replaced", exc_info=True)
        # NVDA before 2024.4 ignores the manifest's symbol dictionaries
        self._symbolDictionaryHook = None
        try:
            import characterProcessing
            if not _symbols.reads_manifest_dictionaries(characterProcessing):
                dictionaries = _symbols.addon_dictionaries(_ADDON_DIR)
                if dictionaries:
                    self._symbolDictionaryHook = _symbols.SymbolDictionaryHook(characterProcessing, dictionaries, log)
        except Exception:
            log.debugWarning("Laprdus: the add-on's symbol dictionaries could not be loaded", exc_info=True)
        # Schedule menu creation on main thread. No menu in secure mode: its
        # items start the Configurator and a web browser. The add-on is
        # there when the user copied their NVDA settings to the secure
        # screens, and until 2026-12-16 its menu was too (I-75). The speech
        # filter and the symbols above are for those screens as well.
        if not _secure_mode():
            wx.CallAfter(self._createMenu)

    # NVDA looks for this name in the plugin's own class
    def chooseNVDAObjectOverlayClasses(self, obj, clsList):
        """The pauses of Laprdus in NVDA's voice settings, in milliseconds."""
        if _pauseSliders is not None:
            _pauseSliders.choose_overlay(obj, clsList)

    @staticmethod
    def _laprdusSpeaks():
        """Whether NVDA speaks through a Laprdus voice."""
        import synthDriverHandler
        return _speechFilter.laprdus_speaker(synthDriverHandler.getSynth()) is not None

    @property
    def _firstStep(self):
        """What is done to a text before the user's speech dictionaries."""
        return _speechFilter.filter_text if self._symbolsHook is None else _speechFilter.before_dictionaries

    def _filterSpeech(self, speechSequence):
        """speech.extensions.filter_speechSequence: while Laprdus speaks, its
        texts before the user's speech dictionaries (see _speechFilter.py); any
        other synthesizer's sequence is left as it is."""
        try:
            import synthDriverHandler
            synth = synthDriverHandler.getSynth()
            speaks = _speechFilter.laprdus_speaker(synth)
            if speaks is None:
                return speechSequence
            english = _speechFilter.laprdus_english(synth)
            voiceTags = _speechFilter.voice_tags_on(synth, self._settingsFile)
            context = _speechContext(speaks, english=english, voiceTags=voiceTags)
            return _speechFilter.filter_sequence(speechSequence, context, self._firstStep)
        except Exception:
            log.debugWarning("Laprdus: the speech filter failed", exc_info=True)
            return speechSequence

    def _filterBeforeDictionaries(self, locale, text, symbolLevel):
        """The same in NVDA before 2024.2, in front of processText()."""
        return self._filterText(locale, text, symbolLevel, self._firstStep)

    def _filterText(self, locale, text, symbolLevel, rewrite=_speechFilter.filter_text):
        """_speechFilter.ProcessTextHook: one text on its way to NVDA's symbol
        processing, in the language NVDA speaks it in, as written (see
        _speechFilter.py); any other synthesizer's text is left as it is."""
        # Most texts have nothing to rewrite
        if not isinstance(text, str) or not _speechFilter.may_rewrite(text):
            return text
        try:
            import synthDriverHandler
            synth = synthDriverHandler.getSynth()
            speaks = _speechFilter.laprdus_speaker(synth)
            if speaks is None:
                return text
            english = _speechFilter.laprdus_english(synth)
            voiceTags = _speechFilter.voice_tags_on(synth, self._settingsFile)
            context = _speechContext(speaks, symbolLevel, english=english, voiceTags=voiceTags)
            return rewrite(text, locale or "", context)
        except Exception:
            log.debugWarning("Laprdus: the speech filter failed", exc_info=True)
            return text

    def _createMenu(self):
        """Create the Laprdus submenu in NVDA main menu."""
        try:
            mainMenu = gui.mainFrame.sysTrayIcon.menu

            # Create Laprdus submenu
            self._laprdusMenu = wx.Menu()

            # Add "Laprdus Configurator" item
            # Translators: Menu item to open Laprdus configuration GUI
            configuratorItem = self._laprdusMenu.Append(
                wx.ID_ANY,
                # Translators: Menu item label for Laprdus Configurator
                _("Laprdus &Configurator..."),
                # Translators: Description for Laprdus Configurator menu item
                _("Open the Laprdus TTS configuration window")
            )
            gui.mainFrame.sysTrayIcon.Bind(
                wx.EVT_MENU,
                self._onConfigurator,
                configuratorItem
            )

            # Add separator
            self._laprdusMenu.AppendSeparator()

            # Add "Laprdus on the Web" item
            webItem = self._laprdusMenu.Append(
                wx.ID_ANY,
                # Translators: Menu item to open Laprdus website
                _("Laprdus on the &Web"),
                # Translators: Description for Laprdus on the Web menu item
                _("Open the Laprdus website in your browser")
            )
            gui.mainFrame.sysTrayIcon.Bind(
                wx.EVT_MENU,
                self._onWeb,
                webItem
            )

            # Find Help menu position and insert before it
            # This places Laprdus after Tools and before Help
            helpIndex = None
            for i in range(mainMenu.GetMenuItemCount()):
                item = mainMenu.FindItemByPosition(i)
                if item:
                    label = item.GetItemLabelText().replace('&', '').lower()
                    # English; Croatian and Serbian; Serbian in Cyrillic; Slovenian; Polish
                    if label in ('help', 'pomoć', 'помоћ', 'pomoč', 'pomoc'):
                        helpIndex = i
                        break

            # Translators: Name of the Laprdus submenu in NVDA main menu
            if helpIndex is not None:
                # Insert before Help menu
                self._laprdusMenuItem = mainMenu.Insert(
                    helpIndex,
                    wx.ID_ANY,
                    _("&Laprdus"),
                    self._laprdusMenu
                )
            else:
                # Fallback: append if Help not found
                self._laprdusMenuItem = mainMenu.AppendSubMenu(
                    self._laprdusMenu,
                    _("&Laprdus")
                )
        except Exception:
            # Don't fail if menu creation fails
            pass

    def _onConfigurator(self, evt):
        """Launch the Laprdus Configurator GUI."""
        if _secure_mode():
            return
        # Detect architecture
        is64bit = sys.maxsize > 2**32

        synth_path = os.path.join(_ADDON_DIR, "synthDrivers", "laprdus")

        # Select appropriate executable. On Windows 7, 8 and 8.1 (a 32-bit
        # NVDA there) it is the build made for those systems, when the
        # add-on carries it.
        if is64bit:
            exe_name = "laprdgui64.exe"
        else:
            exe_name = "laprdgui32.exe"
            try:
                version = sys.getwindowsversion()
                major = getattr(version, "platform_version", (version.major,))[0]
            except Exception:
                major = 10
            if major < 10 and os.path.exists(os.path.join(synth_path, "laprdgui32_legacy.exe")):
                exe_name = "laprdgui32_legacy.exe"

        exe_path = os.path.join(synth_path, exe_name)

        if os.path.exists(exe_path):
            try:
                # The Configurator opened from NVDA speaks NVDA's language
                subprocess.Popen([exe_path, "--language=" + languageHandler.getLanguage()], shell=False)
            except Exception as e:
                gui.messageBox(
                    # Translators: Error message when configurator fails to launch
                    _("Failed to launch Laprdus Configurator: {}").format(str(e)),
                    # Translators: Error dialog title
                    _("Error"),
                    wx.OK | wx.ICON_ERROR
                )
        else:
            gui.messageBox(
                # Translators: Error message when configurator executable not found
                _("Laprdus Configurator not found at: {}").format(exe_path),
                # Translators: Error dialog title
                _("Error"),
                wx.OK | wx.ICON_ERROR
            )

    def _onWeb(self, evt):
        """Open the Laprdus website."""
        if _secure_mode():
            return
        import webbrowser
        webbrowser.open("https://hrvojekatic.com/laprdus")

    def terminate(self):
        """Clean up when plugin is terminated."""
        if self._speechFilterRegistered:
            try:
                filter_speechSequence.unregister(self._filterSpeech)
            except Exception:
                pass
            self._speechFilterRegistered = False
        for name in ("_processTextHook", "_symbolsHook", "_builtinDictionaryHook", "_symbolDictionaryHook"):
            hook = getattr(self, name, None)
            if hook is not None:
                try:
                    hook.remove()
                except Exception:
                    log.debugWarning("Laprdus: %s could not be removed" % name, exc_info=True)
                setattr(self, name, None)
        try:
            if self._laprdusMenuItem:
                mainMenu = gui.mainFrame.sysTrayIcon.menu
                mainMenu.Remove(self._laprdusMenuItem)
        except Exception:
            pass
        super(GlobalPlugin, self).terminate()

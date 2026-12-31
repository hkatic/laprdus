"""Stand-ins for the NVDA modules the Laprdus add-on imports.

They let the driver in src/platform/windows/nvda/addon/synthDrivers/laprdus
and the global plugin in addon/globalPlugins/laprdus run under a plain
Python without NVDA: the speech commands follow NVDA's
source/speech/commands.py, the audio player records what the driver feeds
it, the notifications record their calls, speech.extensions keeps the
handlers registered with it, and characterProcessing does to a period
between digits what NVDA's tables do, and NVDAObjects.IAccessible reads a
slider as Windows gives it. Import this module before the add-on
(see test_driver.py and test_global_plugin.py).
"""
import builtins
import ctypes
import os
import sys
import types

builtins._ = lambda s: s

# --- addonHandler
addonHandler = types.ModuleType("addonHandler")
addonHandler.initTranslation = lambda: None
sys.modules["addonHandler"] = addonHandler


# --- logHandler
class _Log:
    def _p(self, lvl, msg, *a):
        print("[%s] %s" % (lvl, msg % a if a else msg))

    def debug(self, msg, *a):
        pass

    def info(self, msg, *a):
        self._p("INFO", msg, *a)

    def warning(self, msg, *a, **k):
        self._p("WARN", msg, *a)

    def error(self, msg, *a, **k):
        self._p("ERROR", msg, *a)

    def debugWarning(self, msg, *a, **k):
        # NVDA's log takes exc_info=True; the tests read the warnings back
        WARNINGS.append(msg % a if a else msg)
        self._p("DBGWARN", msg, *a)


# The debug warnings logged so far
WARNINGS = []


logHandler = types.ModuleType("logHandler")
logHandler.log = _Log()
sys.modules["logHandler"] = logHandler

# --- speech.commands (after NVDA's source/speech/commands.py)
commands = types.ModuleType("speech.commands")


class SpeechCommand:
    pass


class SynthCommand(SpeechCommand):
    pass


class SynthParamCommand(SynthCommand):
    isDefault = False


class IndexCommand(SynthCommand):
    def __init__(self, index):
        self.index = index


class CharacterModeCommand(SynthParamCommand):
    def __init__(self, state):
        self.state = state
        self.isDefault = not state


class LangChangeCommand(SynthParamCommand):
    def __init__(self, lang):
        self.lang = lang
        self.isDefault = not lang


class BreakCommand(SynthCommand):
    def __init__(self, time=0):
        self.time = time


class EndUtteranceCommand(SpeechCommand):
    pass


# NVDA resolves a prosody command's newValue against the saved setting
CONFIG = {"pitch": 50, "rate": 50, "volume": 100}


class BaseProsodyCommand(SynthParamCommand):
    settingName = None

    def __init__(self, offset=0, multiplier=1):
        if offset != 0 and multiplier != 1:
            raise ValueError("offset and multiplier both specified")
        self._offset = offset
        self._multiplier = multiplier
        self.isDefault = offset == 0 and multiplier == 1

    @property
    def defaultValue(self):
        return CONFIG[self.settingName]

    @property
    def multiplier(self):
        if self._multiplier != 1:
            return self._multiplier
        if self._offset == 0:
            return 1
        d = self.defaultValue
        return float(d + self._offset) / d

    @property
    def offset(self):
        if self._offset != 0:
            return self._offset
        if self._multiplier == 1:
            return 0
        d = self.defaultValue
        return int(d * self._multiplier - d)

    @property
    def newValue(self):
        if self._offset != 0:
            return self.defaultValue + self._offset
        if self._multiplier != 1:
            return int(self.defaultValue * self._multiplier)
        return self.defaultValue

    def __repr__(self):
        return "%s(offset=%d, multiplier=%g)" % (type(self).__name__, self._offset, self._multiplier)


class PitchCommand(BaseProsodyCommand):
    settingName = "pitch"


class VolumeCommand(BaseProsodyCommand):
    settingName = "volume"


class RateCommand(BaseProsodyCommand):
    settingName = "rate"


for _name, _cls in list(globals().items()):
    if isinstance(_cls, type) and issubclass(_cls, SpeechCommand):
        setattr(commands, _name, _cls)


# --- speech.extensions (after NVDA's extensionPoints.Filter)
class Filter:
    def __init__(self):
        self.handlers = []

    def register(self, handler):
        if handler not in self.handlers:
            self.handlers.append(handler)

    def unregister(self, handler):
        self.handlers = [h for h in self.handlers if h != handler]

    def apply(self, value):
        for handler in self.handlers:
            value = handler(value)
        return value


extensions = types.ModuleType("speech.extensions")
extensions.filter_speechSequence = Filter()

# The language speech.getCurrentLanguage() returns: the synthesizer's
CURRENT_LANGUAGE = ["hr"]

speech = types.ModuleType("speech")
speech.commands = commands
speech.extensions = extensions
speech.getCurrentLanguage = lambda: CURRENT_LANGUAGE[0]
sys.modules["speech"] = speech
sys.modules["speech.commands"] = commands
sys.modules["speech.extensions"] = extensions

# --- config: the speech settings the add-on reads
config = types.ModuleType("config")
config.conf = {"speech": {"symbolLevel": 0, "autoLanguageSwitching": True, "autoDialectSwitching": False}}
sys.modules["config"] = config


# Every text NVDA's tables were handed, the last one last
HANDED = []


# --- characterProcessing: what NVDA's tables do to a period between digits.
# The Slovenian one turns it into a space below the level "some" and into
# "pika" from there (its decimal point is the comma, which it names "celih" and
# keeps, at every level); the others keep both.
def processSpeechSymbols(locale, text, level):
    HANDED.append(text)
    if str(locale).split("_")[0] != "sl":
        return text
    import re
    text = re.sub(r"(?<=\d),(?=\d)", " celih,", text)
    return re.sub(r"(?<=\d)\.(?=\d)", " " if level < 100 else " pika ", text)


characterProcessing = types.ModuleType("characterProcessing")
characterProcessing.processSpeechSymbols = processSpeechSymbols
# NVDA 2024.4 and later read an add-on's symbol dictionaries themselves
characterProcessing.listAvailableSymbolDictionaryDefinitions = lambda: []
sys.modules["characterProcessing"] = characterProcessing


# --- synthDriverHandler
class _Action:
    def __init__(self, name):
        self.name = name
        self.calls = []

    def notify(self, **kw):
        self.calls.append(kw)


synthIndexReached = _Action("synthIndexReached")
synthDoneSpeaking = _Action("synthDoneSpeaking")


class VoiceInfo:
    def __init__(self, id, displayName, language=None):
        self.id, self.displayName, self.language = id, displayName, language


class SynthDriver:
    @classmethod
    def VoiceSetting(cls):
        return "voice"

    @classmethod
    def LanguageSetting(cls):
        return "language"

    @classmethod
    def RateSetting(cls, minStep=1):
        return "rate"

    @classmethod
    def RateBoostSetting(cls):
        return "rateBoost"

    @classmethod
    def PitchSetting(cls, minStep=1):
        return "pitch"

    @classmethod
    def InflectionSetting(cls, minStep=1):
        return "inflection"

    @classmethod
    def VolumeSetting(cls, minStep=1):
        return "volume"

    def __init__(self):
        pass

    # NVDA's AutoPropertyObject: synth.voice = x calls _set_voice(x), and
    # synth.voice calls _get_voice()
    def __getattr__(self, name):
        getter = None if name.startswith("_") else getattr(type(self), "_get_" + name, None)
        if getter is None:
            raise AttributeError(name)
        return getter(self)

    def __setattr__(self, name, value):
        setter = None if name.startswith("_") else getattr(type(self), "_set_" + name, None)
        if setter is None:
            object.__setattr__(self, name, value)
        else:
            setter(self, value)

    def isSupported(self, settingID):
        return any(getattr(setting, "id", setting) == settingID for setting in self.supportedSettings)

    def initSettings(self):
        """What NVDA's SynthDriver.initSettings does (2019.3 to 2026): with no
        saved settings of this synthesizer it creates its section, extends the
        configuration's spec with the settings' defaults and saves them (NVDA
        stores no value equal to its default), otherwise it loads them."""
        speech = config.conf["speech"]
        isSet = getattr(speech, "isSet", None)
        first = not (isSet(self.name) if isSet is not None else self.name in speech)
        if first:
            speech[self.name] = {}
        section = speech[self.name]
        spec = getattr(section, "spec", None)
        if spec is not None:
            spec.update(self.getConfigSpec())
        if first:
            changeVoice(self, self.voice)
            self.saveSettings()
        else:
            self.loadSettings()

    @classmethod
    def _getConfigSpecForSettings(cls, settings):
        """NVDA's AutoSettings._getConfigSpecForSettings: the spec of the
        settings given (here a Spec with the default, for nvda_config)."""
        import nvda_config
        spec = {}
        for setting in settings:
            default = getattr(setting, "defaultVal", None)
            if default is not None:
                spec[setting.id] = nvda_config.Spec(default)
        return spec

    def getConfigSpec(self):
        """NVDA's AutoSettings.getConfigSpec: the spec of the supported
        settings, which initSettings registers."""
        return self._getConfigSpecForSettings(self.supportedSettings)

    @classmethod
    def _saveSpecificSettings(cls, inst, settings):
        """NVDA's AutoSettings._saveSpecificSettings: the settings given into
        the section; a plain dict here keeps none equal to the setting's
        default, as NVDA's sections do."""
        section = config.conf["speech"][inst.name]
        for setting in settings:
            setting_id = getattr(setting, "id", setting)
            value = getattr(inst, setting_id)
            if hasattr(section, "isSet") or value != getattr(setting, "defaultVal", object()):
                section[setting_id] = value

    @classmethod
    def _loadSpecificSettings(cls, inst, settings, onlyChanged=False):
        """NVDA's AutoSettings._loadSpecificSettings: the settings given,
        where the configuration has a value."""
        section = config.conf["speech"][inst.name]
        for setting in settings:
            setting_id = getattr(setting, "id", setting)
            if section.get(setting_id) is None:
                continue
            value = section[setting_id]
            if onlyChanged and getattr(inst, setting_id) == value:
                continue
            setattr(inst, setting_id, value)

    def saveSettings(self):
        """What NVDA's saveSettings does: the supported settings."""
        self._saveSpecificSettings(self, self.supportedSettings)

    def loadSettings(self, onlyChanged=False):
        """What NVDA's SynthDriver.loadSettings does: the voice first, through
        changeVoice, then the other settings in their order."""
        c = config.conf["speech"][self.name]
        voice = c.get("voice")
        try:
            changeVoice(self, voice)
        except Exception:
            c["voice"] = self.voice
            changeVoice(self, self.voice)
        for setting in self.supportedSettings:
            setting_id = getattr(setting, "id", setting)
            if setting_id != "voice" and setting_id in c:
                setattr(self, setting_id, c[setting_id])


# The voices changeVoice switched to, and the names NVDA's voice dictionary
# took (speechDictHandler.loadVoiceDict names the file after the voice's
# name, indexing availableVoices by the voice in use)
CHANGED_VOICES = []


def changeVoice(synth, voice):
    """NVDA's synthDriverHandler.changeVoice."""
    if voice:
        synth.voice = voice
    if globalVars.settingsRing is not None:
        globalVars.settingsRing.updateSupportedSettings(synth)
    CHANGED_VOICES.append((synth.voice, synth.availableVoices[synth.voice].displayName))
    speechDictHandler.loadVoiceDict(synth)


# --- speechDictHandler: the voice dictionaries NVDA loaded, by the voice's
# name (NVDA names the file after it), and where it keeps them
LOADED_VOICE_DICTS = []

speechDictHandler = types.ModuleType("speechDictHandler")
speechDictHandler.loadVoiceDict = lambda synth: LOADED_VOICE_DICTS.append(
    synth.availableVoices[synth.voice].displayName)
dictFormatUpgrade = types.ModuleType("speechDictHandler.dictFormatUpgrade")
dictFormatUpgrade.voiceDictsPath = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "_appdata", "speechDicts", "voiceDicts.v1")
dictFormatUpgrade.createVoiceDictFileName = lambda synth, voice: "%s-%s.dic" % (synth, voice)
speechDictHandler.dictFormatUpgrade = dictFormatUpgrade


class SpeechDict(list):
    """NVDA's dictionary: a list of entries (pattern, replacement)."""

    def sub(self, text):
        import re
        for pattern, replacement in self:
            text = re.sub(pattern, replacement, text)
        return text


# NVDA's built-in dictionary (builtin.dic, the same from 2019.3 to 2026)
BUILTIN_DICTIONARY = SpeechDict([
    (r"([a-z])([A-Z])", r"\1 \2"), (r"([A-Z])([A-Z][a-z])", r"\1 \2"), (r"((?:(?=\D)\w)+)(\d+)", r"\1 \2")])
# Until 2025 NVDA kept its dictionaries here
speechDictHandler.dictionaries = {"builtin": BUILTIN_DICTIONARY}
sys.modules["speechDictHandler"] = speechDictHandler
sys.modules["speechDictHandler.dictFormatUpgrade"] = dictFormatUpgrade


# The synthesizer NVDA speaks with: set by a test
CURRENT_SYNTH = [None]

sdh = types.ModuleType("synthDriverHandler")
sdh.SynthDriver = SynthDriver
sdh.VoiceInfo = VoiceInfo
sdh.synthIndexReached = synthIndexReached
sdh.synthDoneSpeaking = synthDoneSpeaking
sdh.getSynth = lambda: CURRENT_SYNTH[0]
sdh.changeVoice = changeVoice
sys.modules["synthDriverHandler"] = sdh


# --- globalVars: the synth settings ring
class SettingsRing:
    """Records the voice names it is given (it caches them, as NVDA's does)."""

    def __init__(self):
        self.voices = []

    def updateSupportedSettings(self, synth):
        self.voices.append([voice.displayName for voice in synth.availableVoices.values()])


globalVars = types.ModuleType("globalVars")
globalVars.settingsRing = None
sys.modules["globalVars"] = globalVars

# --- globalPluginHandler, gui and wx: what the global plugin touches
gph = types.ModuleType("globalPluginHandler")


class GlobalPlugin:
    def __init__(self):
        pass

    def terminate(self):
        pass


gph.GlobalPlugin = GlobalPlugin
sys.modules["globalPluginHandler"] = gph

wx = types.ModuleType("wx")
# wx.CallAfter queues the call; run_gui() runs what is queued
GUI_CALLS = []
wx.CallAfter = lambda function, *a, **k: GUI_CALLS.append((function, a, k))


def run_gui():
    while GUI_CALLS:
        function, a, k = GUI_CALLS.pop(0)
        function(*a, **k)


# Top-level windows (wx.GetTopLevelWindows), each a Window with children
WINDOWS = []
wx.GetTopLevelWindows = lambda: list(WINDOWS)
wx.ID_ANY = -1
wx.EVT_MENU = object()
wx.OK = 4
wx.ICON_ERROR = 0x200
sys.modules["wx"] = wx
gui = types.ModuleType("gui")
gui.messageBox = lambda *a, **k: None
sys.modules["gui"] = gui


class Window:
    """A wx window: false once destroyed, with children."""

    def __init__(self, *children):
        self.children = list(children)
        self.destroyed = False

    def __bool__(self):
        return not self.destroyed

    def GetChildren(self):
        if self.destroyed:
            raise RuntimeError("wrapped C/C++ object has been deleted")
        return list(self.children)


class Choice:
    """A wx.Choice: items and a selection."""

    def __init__(self, items):
        self.items, self.selection = list(items), -1

    def Set(self, items):
        self.items = list(items)

    def SetSelection(self, index):
        self.selection = index

    def GetStringSelection(self):
        return self.items[self.selection] if 0 <= self.selection < len(self.items) else ""


class VoiceSettingsPanel(Window):
    """NVDA's voice settings panel as _makeStringSettingControl leaves it:
    the voices it listed (_voices) and their wx.Choice (voiceList); the
    controls it made for the synthesizer's settings (sizerDict, in their
    order) and those it hides."""

    def __init__(self, synth):
        Window.__init__(self)
        self.synth = synth
        self._voices = list(synth.availableVoices.values())
        self.voiceList = Choice([voice.displayName for voice in self._voices])
        ids = [voice.id for voice in self._voices]
        self.voiceList.SetSelection(ids.index(synth.voice) if synth.voice in ids else -1)
        self.controls = [getattr(setting, "id", setting) for setting in synth.supportedSettings]
        self.hidden = set()

    def getSettings(self):
        return self.synth

    def updateDriverSettings(self, changedSetting=None):
        """NVDA's AutoSettingsMixin.updateDriverSettings (the same in 2019.3
        and 2026): hides the control of a setting no longer supported, shows
        it again when it is, and makes a control, at the end, for a
        supported setting it has none of."""
        supported = [getattr(setting, "id", setting) for setting in self.synth.supportedSettings]
        for name in self.controls:
            if name != changedSetting and name not in supported:
                self.hidden.add(name)
        for name in supported:
            if name == changedSetting:
                continue
            if name in self.controls:
                self.hidden.discard(name)
            else:
                self.controls.append(name)

    def shownSettings(self):
        return [name for name in self.controls if name not in self.hidden]


settingsDialogs = types.ModuleType("gui.settingsDialogs")
settingsDialogs.VoiceSettingsPanel = VoiceSettingsPanel
gui.settingsDialogs = settingsDialogs
sys.modules["gui.settingsDialogs"] = settingsDialogs

# --- winUser and NVDAObjects: a control as NVDA meets it, read through MSAA
winUser = types.ModuleType("winUser")


def sendMessage(hwnd, message, wParam, lParam):
    return ctypes.windll.user32.SendMessageW(ctypes.c_void_p(hwnd), message, wParam, lParam)


winUser.sendMessage = sendMessage
sys.modules["winUser"] = winUser


class IAccessible:
    """NVDAObjects.IAccessible.IAccessible. The value of a slider is what
    Windows gives a screen reader: its position as a whole percentage of its
    range, rounded down."""

    def __init__(self, windowHandle, windowClassName="msctls_trackbar32", processID=None, role=51):
        self.windowHandle, self.windowClassName = windowHandle, windowClassName
        self.processID = os.getpid() if processID is None else processID
        self.IAccessibleRole = role

    @property
    def value(self):
        return self._get_value()

    def _get_value(self):
        position, low, high = (winUser.sendMessage(self.windowHandle, 0x0400 + n, 0, 0) for n in (0, 1, 2))
        return str((position - low) * 100 // (high - low))


NVDAObjects = types.ModuleType("NVDAObjects")
NVDAObjects.IAccessible = types.ModuleType("NVDAObjects.IAccessible")
NVDAObjects.IAccessible.IAccessible = IAccessible
sys.modules["NVDAObjects"] = NVDAObjects
sys.modules["NVDAObjects.IAccessible"] = NVDAObjects.IAccessible

# --- autoSettingsUtils
ds = types.ModuleType("autoSettingsUtils.driverSetting")


class DriverSetting:
    def __init__(self, *a, **k):
        self.id = a[0] if a else k.get("id")
        self.displayName = k.get("displayName")
        self.defaultVal = k.get("defaultVal")


class NumericDriverSetting(DriverSetting):
    """In NVDA the arrow keys move the settings dialog's slider by minStep and
    the Page keys by largeStep; the synth settings ring moves by normalStep."""
    def __init__(self, *args, minVal=0, maxVal=100, minStep=1, normalStep=5, largeStep=10, **kwargs):
        super().__init__(*args, **kwargs)
        self.minVal, self.maxVal = minVal, maxVal
        self.minStep = minStep
        self.normalStep = max(normalStep, minStep)
        self.largeStep = max(largeStep, self.normalStep)


class BooleanDriverSetting(DriverSetting):
    pass


ds.DriverSetting = DriverSetting
ds.NumericDriverSetting = NumericDriverSetting
ds.BooleanDriverSetting = BooleanDriverSetting
au = types.ModuleType("autoSettingsUtils.utils")


class StringParameterInfo:
    def __init__(self, id, displayName):
        self.id, self.displayName = id, displayName


au.StringParameterInfo = StringParameterInfo
asu = types.ModuleType("autoSettingsUtils")
asu.driverSetting = ds
asu.utils = au
sys.modules["autoSettingsUtils"] = asu
sys.modules["autoSettingsUtils.driverSetting"] = ds
sys.modules["autoSettingsUtils.utils"] = au

# --- languageHandler
lh = types.ModuleType("languageHandler")
lh.getLanguage = lambda: "hr"
lh.getLanguageDescription = lambda code: None
sys.modules["languageHandler"] = lh

# --- nvwave: records everything the driver feeds, in order
FED = []
# Hooks of a test: called with the data before it is recorded as fed, and
# when the driver stops the player
HOOKS = {"feed": None, "stop": None}
STOPS = []


class WavePlayer:
    def __init__(self, channels, samplesPerSec, bitsPerSample, **kw):
        self.rate = samplesPerSec
        self.arguments = kw

    def feed(self, data, *a, **k):
        FED.append(bytes(data))
        if HOOKS["feed"]:
            HOOKS["feed"](bytes(data))

    def idle(self):
        pass

    def sync(self):
        pass

    def stop(self):
        STOPS.append(len(FED))
        if HOOKS["stop"]:
            HOOKS["stop"]()

    def pause(self, switch):
        pass

    def close(self):
        pass


nvwave = types.ModuleType("nvwave")
nvwave.WavePlayer = WavePlayer
sys.modules["nvwave"] = nvwave

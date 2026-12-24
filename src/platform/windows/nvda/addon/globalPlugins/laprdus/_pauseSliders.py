# -*- coding: utf-8 -*-
# LaprdusTTS Global Plugin: the pause sliders of NVDA's voice settings
"""The value NVDA reads for the pauses of Laprdus in its voice settings.

The four pauses are sliders of 0 to 2000 ms (_createCustomSettings() in the
synth driver). Windows gives a slider's value to a screen reader as a whole
percentage of its range, and NVDA speaks a value only when its text has
changed: a step of 5 or 10 ms is half a percent or less, so most presses of
an arrow key said nothing, and what was said was not the milliseconds (500 ms
was "25"). NVDA's other sliders go from 0 to 100, where the percentage is the
value itself. The maintainer's report of 2026-12-24.

PauseSlider gives these four, and no other slider, the text the Laprdus
Configurator gives its own: "15 ms". Speech, the announcement on focus and
braille all read it from there.
"""

from __future__ import unicode_literals

import os

import winUser
from logHandler import log
from NVDAObjects.IAccessible import IAccessible

# The settings of the synth driver with a range other than 0 to 100
# (tests/nvda/test_driver.py checks that they are these)
SETTINGS = ("pauseAfterSentence", "pauseAfterComma", "pauseAtNewline", "pauseBetweenWords")

_TRACKBAR_CLASS = "msctls_trackbar32"
_ROLE_SYSTEM_SLIDER = 51
_TBM_GETPOS = 0x0400


class PauseSlider(IAccessible):
    """A slider whose value is its position, in milliseconds."""

    # Read anew every time: the value changes under the object with the focus
    _cache_value = False

    def _get_value(self):
        return "%d ms" % winUser.sendMessage(self.windowHandle, _TBM_GETPOS, 0, 0)


def _handles():
    """The window handles of the four sliders in every open voice settings
    panel of Laprdus. NVDA keeps a setting's slider in the panel under the
    setting's id and "Slider" (2019.3 to 2026)."""
    import wx
    from gui import settingsDialogs
    pending = list(wx.GetTopLevelWindows())
    while pending:
        window = pending.pop()
        if not window:
            # Destroyed
            continue
        pending.extend(window.GetChildren())
        if not isinstance(window, settingsDialogs.VoiceSettingsPanel):
            continue
        # The sliders of a synthesizer no longer in use stay in the panel, hidden
        if getattr(window.getSettings(), "name", None) != "laprdus":
            continue
        for setting in SETTINGS:
            slider = getattr(window, setting + "Slider", None)
            if slider:
                yield slider.GetHandle()


def choose_overlay(obj, clsList):
    """Make `obj` a PauseSlider if it is one of the four. NVDA asks this for
    every object it meets, so what is cheap to tell comes first."""
    if not isinstance(obj, IAccessible) or obj.windowClassName != _TRACKBAR_CLASS:
        return
    if obj.processID != os.getpid() or obj.IAccessibleRole != _ROLE_SYSTEM_SLIDER:
        return
    try:
        ours = obj.windowHandle in _handles()
    except Exception:
        log.debugWarning("Laprdus: the voice settings could not be searched for the pauses", exc_info=True)
        return
    if ours:
        clsList.insert(0, PauseSlider)

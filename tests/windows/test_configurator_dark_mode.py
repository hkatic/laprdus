"""Tests of the Laprdus Configurator's dark mode, against the built laprdgui.exe.

    python tests/windows/test_configurator_dark_mode.py [path to laprdgui.exe] [--screenshots DIR] [--high-contrast]

What is covered:
- while Windows's apps are set to dark, every dialog (main, voice quality,
  dictionaries, both entry dialogs) is dark, and every control in it is told
  from its background: a text, a row of the list too, by a contrast of at
  least 4.5 to 1 and a slider by 3 to 1 (WCAG AA), measured in a picture;
- a check box, which the program draws itself, shows when it is ticked, and
  its focus and access key when the keyboard is used;
- a dialog that is open follows Windows when it is switched between dark and
  light, and every control can still be read;
- --high-contrast: with a high contrast theme on, the dialogs leave the
  colours to it, whatever the apps are set to, also when it is switched on and
  off while the program is open. It switches the theme of the whole session
  for a moment, so it is an option.

The setting (AppsUseLightTheme of the user) is changed for the test and put
back at its end. The dialogs run on a desktop of their own, as in
test_configurator_language.py, whose helpers this uses.
"""
import collections
import ctypes
import ctypes.wintypes as w
import json
import os
import sys
import tempfile
import time
import winreg

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_configurator_language as gui  # noqa: E402
from test_configurator_language import check, user32  # noqa: E402

PERSONALIZE = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
IDC_VOICE_QUALITY_BUTTON, IDC_DICT_BUTTON, IDC_DICT_ADD, IDC_DICT_TYPE_COMBO = 1044, 1096, 2004, 2002
IDC_EMOJI_CHECK, IDC_DICT_LISTVIEW = 1081, 2003
WM_SETTINGCHANGE, WM_SYSCOLORCHANGE = 0x001A, 0x0015
AA = 4.5


class AppsTheme:
    """The user's "Choose your app mode", put back when the test is over."""

    def __enter__(self):
        self.key = winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, PERSONALIZE, 0, winreg.KEY_READ | winreg.KEY_SET_VALUE)
        try:
            self.before = winreg.QueryValueEx(self.key, "AppsUseLightTheme")[0]
        except FileNotFoundError:
            self.before = None
        return self

    def set(self, dark):
        winreg.SetValueEx(self.key, "AppsUseLightTheme", 0, winreg.REG_DWORD, 0 if dark else 1)

    def is_dark(self):
        return winreg.QueryValueEx(self.key, "AppsUseLightTheme")[0] == 0

    def __exit__(self, *_):
        if self.before is None:
            winreg.DeleteValue(self.key, "AppsUseLightTheme")
        else:
            winreg.SetValueEx(self.key, "AppsUseLightTheme", 0, winreg.REG_DWORD, self.before)
        self.key.Close()


class HIGHCONTRAST(ctypes.Structure):
    _fields_ = [("cbSize", w.UINT), ("dwFlags", w.DWORD), ("lpszDefaultScheme", w.LPWSTR)]


class HighContrast:
    """A high contrast theme for the session, off again at the end. Windows
    takes a while to switch. The program hears of it as from Windows: of the
    setting at once, when the colours are still the old ones, then of them."""

    def __init__(self, app):
        self.app = app

    def __enter__(self):
        self.colours = system_colours()
        self.before = HIGHCONTRAST(ctypes.sizeof(HIGHCONTRAST))
        user32.SystemParametersInfoW(0x0042, self.before.cbSize, ctypes.byref(self.before), 0)  # SPI_GETHIGHCONTRAST
        self.set(self.before.dwFlags | 1)  # HCF_HIGHCONTRASTON
        check("a high contrast theme comes on", wait(lambda: system_colours() != self.colours), self.colours)
        self.settle()
        return self

    def set(self, flags):
        wanted = HIGHCONTRAST(self.before.cbSize, flags, self.before.lpszDefaultScheme)
        user32.SystemParametersInfoW(0x0043, wanted.cbSize, ctypes.byref(wanted), 0)
        tell(self.app, WM_SETTINGCHANGE, "WindowsThemeElement")

    def settle(self):
        time.sleep(1)
        tell(self.app, WM_SYSCOLORCHANGE)

    def __exit__(self, *_):
        self.set(self.before.dwFlags)
        check("the high contrast theme goes off", wait(lambda: system_colours() == self.colours), system_colours())
        self.settle()


def system_colours():
    """The luminance of the background of a dialog (COLOR_3DFACE) and of a list
    (COLOR_WINDOW)."""
    return tuple(luminance(colour >> 16 & 0xFF, colour >> 8 & 0xFF, colour & 0xFF)
                 for colour in (user32.GetSysColor(15), user32.GetSysColor(5)))


def wait(done, seconds=10):
    end = time.monotonic() + seconds
    while not done():
        if time.monotonic() > end:
            return False
        time.sleep(0.05)
    return True


# --- contrast ----------------------------------------------------------------

def luminance(blue, green, red):
    """The relative luminance of WCAG 2."""
    def linear(value):
        value /= 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4
    return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)


def contrast(one, other):
    lighter, darker = max(one, other), min(one, other)
    return (lighter + 0.05) / (darker + 0.05)


def text_area(hwnd, dialog_rect, scale):
    """The part of a control its text is written in, in the picture's pixels."""
    rect = w.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    left, top = rect.left - dialog_rect.left, rect.top - dialog_rect.top
    right, bottom = rect.right - dialog_rect.left, rect.bottom - dialog_rect.top
    kind = gui.class_name(hwnd)
    style = user32.GetWindowLongW(hwnd, -16) & 0xF
    if kind == "Button" and style == 7:  # a group box: the caption in its frame
        left += int(10 * scale)
        width = gui.text_width(user32.GetParent(hwnd), gui.get_text(hwnd).replace("&", ""))
        return left, top, min(right, left + width - int(4 * scale)), top + int(13 * scale)
    if kind == "Button" and style in (2, 3):  # a check box: what follows the box
        return left + int(18 * scale), top, right, bottom
    if kind == "Button":
        inset = int(4 * scale)
        return left + inset, top + inset, right - inset, bottom - inset
    if kind == "ComboBox":  # without the arrow
        return left + int(4 * scale), top + int(4 * scale), right - int(20 * scale), bottom - int(4 * scale)
    return left, top, right, bottom


def colours(picture, area):
    """The luminance of the most frequent colour of an area, its background,
    and of the colour that differs from it the most, its text."""
    width, height, pixels = picture
    left, top, right, bottom = area
    counted = collections.Counter()
    for y in range(max(top, 0), min(bottom, height)):
        row = pixels[(y * width + max(left, 0)) * 4:(y * width + min(right, width)) * 4]
        counted.update(row[i:i + 3] for i in range(0, len(row), 4))
    if not counted:
        return 0.0, 0.0
    background = luminance(*counted.most_common(1)[0][0])
    text = max((luminance(*colour) for colour in counted), key=lambda value: contrast(value, background))
    return background, text


def row_area(hwnd, dialog_rect, number):
    """A row of a list, in its first column (the first row, 0, is selected)."""
    header = next(child for child in gui.children(hwnd) if gui.class_name(child) == "SysHeader32")
    rect = w.RECT()
    user32.GetWindowRect(header, ctypes.byref(rect))
    height = [user32.SendMessageW(hwnd, 0x1040, rows, -1) >> 16 & 0xFFFF for rows in (1, 2)]  # LVM_APPROXIMATEVIEWRECT
    row = height[1] - height[0]
    top, left = rect.bottom - dialog_rect.top, rect.left - dialog_rect.left
    return left + 4, top + number * row + 2, left + 4 * row, top + (number + 1) * row - 2


def settled(dialog):
    """A picture of a dialog once it stands still: Windows fades its buttons
    from one look into another."""
    picture = gui.capture(dialog)
    for _ in range(20):
        time.sleep(0.15)
        before, picture = picture, gui.capture(dialog)
        if picture == before:
            break
    return picture


# What is measured, and the contrast it needs: a text 4.5 (WCAG 1.4.3), a slider 3 (1.4.11)
KINDS = {"Static": AA, "Button": AA, "ComboBox": AA, "Edit": AA, "SysHeader32": AA, "SysListView32": AA,
         "msctls_trackbar32": 3.0}


def measured(dialog):
    """The controls: (what they are, background, contrast, contrast needed)."""
    for hwnd in gui.children(dialog):
        if gui.class_name(hwnd) == "Edit":
            user32.SendMessageW(hwnd, 0x000C, 0, ctypes.c_wchar_p("riječ"))  # WM_SETTEXT; the dialog is cancelled
    picture = settled(dialog)
    rect = w.RECT()
    user32.GetWindowRect(dialog, ctypes.byref(rect))
    scale = (user32.GetDpiForWindow(dialog) or 96) / 96
    found = []
    for hwnd in gui.children(dialog):
        kind = gui.class_name(hwnd)
        # A disabled control is dimmed on purpose
        if kind not in KINDS or not user32.IsWindowVisible(hwnd) or not user32.IsWindowEnabled(hwnd):
            continue
        text = gui.get_text(hwnd)
        if kind in ("Static", "Button") and not text:
            continue
        # The selected row has colours of its own, light in some themes. Windows
        # 10's are white on its blue, 4.49 to 1.
        if kind == "SysListView32":
            background, foreground = colours(picture, row_area(hwnd, rect, 0))
            found.append(("the selected row", None, contrast(background, foreground), 4.4))
        area = row_area(hwnd, rect, 1) if kind == "SysListView32" else text_area(hwnd, rect, scale)
        if kind == "Edit":  # without the frame
            area = area[0] + 4, area[1] + 4, area[2] - 4, area[3] - 4
        background, foreground = colours(picture, area)
        found.append(("%s %r" % (kind, text[:40]), background, contrast(background, foreground), KINDS[kind]))
    return found


def check_look(name, dialog, dark):
    """Every control dark, or light, or (None) as it likes, and to be seen."""
    if not dialog:
        check("%s opens" % name, False)
        return
    controls = measured(dialog)
    check("%s: has controls to look at" % name, bool(controls))
    if dark is not None:
        other = [what for what, background, _, _ in controls if background is not None and (background > 0.18) == dark]
        check("%s: every control is %s" % (name, "dark" if dark else "light"), not other, other)
    faint = ["%s %.1f" % (what, ratio) for what, _, ratio, needed in controls if ratio < needed]
    check("%s: every control is told from its background" % name, not faint, faint)


def background_of(dialog):
    """The luminance of a dialog's own background."""
    width, height, pixels = settled(dialog)
    counted = collections.Counter(pixels[i:i + 3] for i in range(0, len(pixels), 4))
    return luminance(*counted.most_common(1)[0][0])


def switch(theme, app, dark):
    """What the Settings of Windows do: the value, then the news of it."""
    theme.set(dark)
    tell(app, WM_SETTINGCHANGE, "ImmersiveColorSet")


def tell(app, message, setting=None):
    result = ctypes.c_size_t()
    for dialog in gui.dialogs_of(app.desktop, app.pid):
        user32.SendMessageTimeoutW(dialog, message, 0, ctypes.c_wchar_p(setting), 2, 3000, ctypes.byref(result))


# --- the tests -----------------------------------------------------------------

def every_dialog(app, look):
    """Opens the dialogs one after another and hands each to `look`."""
    look("main", app.main)
    quality = app.open(app.main, IDC_VOICE_QUALITY_BUTTON)
    look("voice quality", quality)
    app.close(quality)
    dictionaries = app.open(app.main, IDC_DICT_BUTTON)
    look("dictionaries", dictionaries)
    entry = app.open(dictionaries, IDC_DICT_ADD)
    look("entry", entry)
    app.close(entry)
    combo = user32.GetDlgItem(dictionaries, IDC_DICT_TYPE_COMBO)
    user32.SendMessageW(combo, 0x014E, 3, 0)  # CB_SETCURSEL: the accent dictionary
    user32.SendMessageW(dictionaries, gui.WM_COMMAND, IDC_DICT_TYPE_COMBO | (1 << 16), combo)  # CBN_SELCHANGE
    accent = app.open(dictionaries, IDC_DICT_ADD)
    look("accent entry", accent)
    app.close(accent)
    app.close(dictionaries)


def test_dark(theme, start, shots):
    theme.set(dark=True)
    app = start()

    def look(name, dialog):
        check_look("dark %s" % name, dialog, dark=True)
        if shots:
            gui.screenshot(dialog, os.path.join(shots, "dark_%s.png" % name.replace(" ", "_")))
        if name == "dictionaries":
            rows = user32.GetDlgItem(dialog, IDC_DICT_LISTVIEW)
            user32.SendMessageW(dialog, 0x0028, rows, 1)  # WM_NEXTDLGCTL
            look("dictionaries with the list focused", dialog)
    every_dialog(app, look)
    app.stop()


def test_check_box(theme, start, shots):
    theme.set(dark=True)
    app = start()
    box = user32.GetDlgItem(app.main, IDC_EMOJI_CHECK)
    dialog_rect, rect = w.RECT(), w.RECT()
    user32.GetWindowRect(app.main, ctypes.byref(dialog_rect))
    user32.GetWindowRect(box, ctypes.byref(rect))
    left, right = rect.left - dialog_rect.left, rect.right - dialog_rect.left

    def shown():
        width, _, pixels = settled(app.main)
        return [pixels[(y * width + left) * 4:(y * width + right) * 4]
                for y in range(rect.top - dialog_rect.top, rect.bottom - dialog_rect.top)]

    # Windows may open a dialog with the access keys and the focus shown
    user32.SendMessageW(app.main, 0x0127, 1 | 3 << 16, 0)  # WM_CHANGEUISTATE: UIS_SET, both cues
    plain = shown()
    user32.SendMessageW(box, 0x00F5, 0, 0)  # BM_CLICK
    ticked = shown()
    check("dark check box: ticked is seen", ticked != plain)
    user32.SendMessageW(box, 0x00F5, 0, 0)
    check("dark check box: unticked looks as before", wait(lambda: shown() == plain, 3))
    # The keyboard is used: Windows shows the access keys, then the focus moves
    user32.SendMessageW(app.main, 0x0127, 2 | 3 << 16, 0)  # WM_CHANGEUISTATE: UIS_CLEAR, both cues
    user32.SendMessageW(app.main, 0x0028, user32.GetDlgItem(app.main, 1), 1)  # WM_NEXTDLGCTL: OK
    keys = shown()
    check("dark check box: its access key is underlined", keys != plain)
    user32.SendMessageW(app.main, 0x0028, box, 1)
    check("dark check box: the focus is seen", shown() != keys)
    if shots:
        gui.screenshot(app.main, os.path.join(shots, "dark_focus.png"))
    app.stop()


def test_live_switch(theme, start):
    theme.set(dark=True)
    app = start()

    def follow(name, dialog):
        for dark in (False, True):
            switch(theme, app, dark)
            check_look("%s, open while Windows is switched to %s" % (name, "dark" if dark else "light"), dialog, dark)
    every_dialog(app, follow)
    app.stop()


def test_high_contrast(theme, start, shots, dark):
    """Switched on and off with the main and the dictionary window open."""
    theme.set(dark)
    mode = "dark" if dark else "light"
    app = start()
    dictionaries = app.open(app.main, IDC_DICT_BUTTON)

    def look(name, dialog):
        if shots:
            gui.screenshot(dialog, os.path.join(shots, "high_contrast_%s_%s.png" % (mode, name.replace(" ", "_"))))
        # Of the dialogs only this one is mostly a list, whose colour is another
        face, window = system_colours()
        wanted = window if name.startswith("dictionaries") else face
        shown = background_of(dialog)
        check("%s: the background of the high contrast theme" % name, abs(shown - wanted) < 0.005,
              "%.3f, not %.3f" % (shown, wanted))
        check_look("high contrast after %s, %s" % (mode, name), dialog, dark=None)

    with HighContrast(app):
        look("main open", app.main)
        look("dictionaries open", dictionaries)
        app.close(dictionaries)
        every_dialog(app, look)
        dictionaries = app.open(app.main, IDC_DICT_BUTTON)
    # Windows goes back to the theme it had, and with it may set the apps to light
    print("after high contrast Windows has the apps set to %s" % ("dark" if theme.is_dark() else "light"))
    check_look("main after high contrast", app.main, theme.is_dark())
    check_look("dictionaries after high contrast", dictionaries, theme.is_dark())
    switch(theme, app, dark)
    check_look("main, %s after high contrast" % mode, app.main, dark)
    check_look("dictionaries, %s after high contrast" % mode, dictionaries, dark)
    app.close(dictionaries)
    app.stop()


if __name__ == "__main__":
    args = sys.argv[1:]
    high_contrast = "--high-contrast" in args
    if high_contrast:
        args.remove("--high-contrast")
    pictures = None
    if "--screenshots" in args:
        i = args.index("--screenshots")
        pictures = args[i + 1]
        del args[i:i + 2]
        os.makedirs(pictures, exist_ok=True)
    exe = os.path.abspath(args[0] if args else os.path.join(gui.ROOT, "dist", "windows-x64", "laprdgui.exe"))
    user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    # A folder of its own for the program: nothing of the user's is opened, and
    # the dictionary has entries to show
    os.environ["APPDATA"] = tempfile.mkdtemp(prefix="laprdus-dark-")
    os.mkdir(os.path.join(os.environ["APPDATA"], "Laprdus"))
    with open(os.path.join(os.environ["APPDATA"], "Laprdus", "user.json"), "w", encoding="utf-8") as file:
        json.dump({"version": "1.0", "entries": [
            {"grapheme": word, "phoneme": word, "caseSensitive": False, "wholeWord": True}
            for word in ("Wikipedia", "Mastodon", "Facebook")]}, file)
    desktop_name = "laprdus_dark_%d" % os.getpid()
    desktop = user32.CreateDesktopW(desktop_name, None, None, 0, 0x10000000, None)  # GENERIC_ALL
    if not desktop or not user32.SetThreadDesktop(desktop):
        raise ctypes.WinError(ctypes.get_last_error())

    def start():
        return gui.Configurator(exe, desktop_name, desktop, "en")

    with AppsTheme() as apps_theme:
        test_dark(apps_theme, start, pictures)
        test_check_box(apps_theme, start, pictures)
        test_live_switch(apps_theme, start)
        if high_contrast:
            test_high_contrast(apps_theme, start, pictures, dark=True)
            test_high_contrast(apps_theme, start, pictures, dark=False)
    user32.CloseDesktop(desktop)
    print("%d failed" % len(gui.failures))
    sys.exit(1 if gui.failures else 0)

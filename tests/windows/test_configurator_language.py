"""Tests of the Laprdus Configurator's languages, against the built laprdgui.exe.

    python tests/windows/test_configurator_language.py [path to laprdgui.exe] [--screenshots DIR]

What is covered:
- the string tables (English, Croatian, Serbian, Slovenian, Polish) hold the same
  strings, with the same format specifiers, short enough for the 512-character
  buffer of LoadStringW;
- no two controls of a dialog share an access key in any language;
- --language=<tag> picks the table (NVDA's forms, BCP 47; Bosnian reads
  Croatian, a language without a table English) on a machine with or without
  that language installed;
- all the text of the main dialog, the voice quality dialog, the dictionary
  dialog and both entry dialogs comes from that table and fits its control.

The dialogs run on a desktop of their own, so no window appears on the user's
screen, takes the focus or gets announced by a screen reader. They are closed
with WM_CLOSE (Cancel), so nothing is saved.

Which language a Windows display language gets is tested by
test_ui_language.cpp.
"""
import ctypes
import ctypes.wintypes as w
import os
import re
import struct
import sys
import time
import zlib

# The checks name the texts they read ("50 % (do 350 riječi/min)"), which a
# console in cp1252, as on GitHub's Windows machines, cannot print
sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RESOURCE_H = os.path.join(ROOT, "src", "platform", "windows", "configurator", "resource.h")

LANGUAGES = {"en": 0x0409, "hr": 0x041A, "sr": 0x241A, "sl": 0x0424, "pl": 0x0415}

# (the dialog's strings that can hold an access key)
DIALOG_KEYS = {
    "main": ["SPEED_LABEL", "FORCE_SPEED", "ACCELERATION_LABEL", "PITCH_LABEL", "FORCE_PITCH",
             "INFLECTION_LABEL", "VOLUME_LABEL", "FORCE_VOLUME", "VOLUME_BOOST", "COMMA_LABEL", "SENTENCE_LABEL",
             "NEWLINE_LABEL", "WORD_LABEL", "SPELLING_SPEED_LABEL", "EMOJI", "DIGITS", "SPELLING_SOUNDS", "VOICE_TAGS",
             "USER_DICT_CHECK", "DICT_BUTTON", "VOICE_QUALITY_BUTTON", "TEST", "APPLY"],
    "voice_quality": ["HEAD_SIZE_LABEL", "BREATHINESS_LABEL", "ROUGHNESS_LABEL", "BRIGHTNESS_LABEL", "BASS_LABEL",
                      "MID_LABEL", "TREBLE_LABEL", "VOICE_QUALITY_RESTORE"],
    "dictionary": ["DICT_TYPE_LABEL", "DICT_LANG_LABEL", "DICT_ADD", "DICT_EDIT", "DICT_DUPLICATE", "DICT_DELETE",
                   "DICT_CLOSE"],
    "entry": ["ENTRY_ORIGINAL_LABEL", "ENTRY_REPLACEMENT_LABEL", "ENTRY_COMMENT_LABEL", "ENTRY_CASE_SENSITIVE",
              "ENTRY_WHOLE_WORD"],
    "accent": ["ACCENT_ENTRY_LABEL", "ACCENT_KIND_LABEL", "ACCENT_LANG_LABEL", "ENTRY_COMMENT_LABEL"],
}

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)

for dll, name, res, args in (
    (kernel32, "LoadLibraryExW", w.HMODULE, [w.LPCWSTR, w.HANDLE, w.DWORD]),
    (kernel32, "FindResourceExW", w.HRSRC, [w.HMODULE, w.LPCWSTR, w.LPCWSTR, w.WORD]),
    (kernel32, "LoadResource", w.HGLOBAL, [w.HMODULE, w.HRSRC]),
    (kernel32, "LockResource", ctypes.c_void_p, [w.HGLOBAL]),
    (kernel32, "SizeofResource", w.DWORD, [w.HMODULE, w.HRSRC]),
    (user32, "CreateDesktopW", w.HANDLE, [w.LPCWSTR, w.LPCWSTR, ctypes.c_void_p, w.DWORD, w.DWORD, ctypes.c_void_p]),
    (user32, "SendMessageTimeoutW", ctypes.c_ssize_t, [w.HWND, w.UINT, ctypes.c_size_t, ctypes.c_void_p, w.UINT, w.UINT, ctypes.c_void_p]),
    (user32, "PostMessageW", w.BOOL, [w.HWND, w.UINT, ctypes.c_size_t, ctypes.c_ssize_t]),
    (user32, "GetDC", w.HDC, [w.HWND]),
    (user32, "ReleaseDC", ctypes.c_int, [w.HWND, w.HDC]),
    (user32, "PrintWindow", w.BOOL, [w.HWND, w.HDC, w.UINT]),
    (user32, "GetDlgItem", w.HWND, [w.HWND, ctypes.c_int]),
    (gdi32, "CreateCompatibleDC", w.HDC, [w.HDC]),
    (gdi32, "CreateCompatibleBitmap", w.HBITMAP, [w.HDC, ctypes.c_int, ctypes.c_int]),
    (gdi32, "SelectObject", w.HGDIOBJ, [w.HDC, w.HGDIOBJ]),
    (gdi32, "DeleteObject", w.BOOL, [w.HGDIOBJ]),
    (gdi32, "DeleteDC", w.BOOL, [w.HDC]),
    (gdi32, "CreateFontW", w.HFONT, [ctypes.c_int] * 5 + [w.DWORD] * 8 + [w.LPCWSTR]),
    (gdi32, "GetTextExtentPoint32W", w.BOOL, [w.HDC, w.LPCWSTR, ctypes.c_int, ctypes.POINTER(w.SIZE)]),
    (gdi32, "GetDIBits", ctypes.c_int, [w.HDC, w.HBITMAP, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]),
):
    fn = getattr(dll, name)
    fn.restype = res
    fn.argtypes = args

WM_GETTEXT, WM_CLOSE, WM_COMMAND = 0x000D, 0x0010, 0x0111
EnumProc = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)

failures = []


def check(name, ok, detail=""):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, (": %s" % (detail,)) if detail and not ok else ""))
    if not ok:
        failures.append(name)


# --- string tables ---------------------------------------------------------

def string_ids():
    ids = {}
    with open(RESOURCE_H, encoding="utf-8") as f:
        for match in re.finditer(r"^#define\s+IDS_(\w+)\s+(\d+)", f.read(), re.M):
            ids[match.group(1)] = int(match.group(2))
    return ids


def read_table(module, lang, ids):
    """The strings of one language, read from the resources themselves, so a
    language missing from a table is not hidden by the loader's fallback."""
    bundles = {}
    table = {}
    for name, number in ids.items():
        block = (number >> 4) + 1
        if block not in bundles:
            res = kernel32.FindResourceExW(module, ctypes.cast(6, w.LPCWSTR), ctypes.cast(block, w.LPCWSTR), lang)
            if not res:
                bundles[block] = None
            else:
                ptr = kernel32.LockResource(kernel32.LoadResource(module, res))
                bundles[block] = ctypes.string_at(ptr, kernel32.SizeofResource(module, res))
        data = bundles[block]
        if data is None:
            continue
        pos = 0
        text = None
        for index in range(16):
            length = struct.unpack_from("<H", data, pos)[0]
            pos += 2
            if index == number & 15 and length:
                text = data[pos:pos + 2 * length].decode("utf-16-le")
            pos += 2 * length
        if text is not None:
            table[name] = text
    return table


def access_key(text):
    match = re.search(r"&(.)", text.replace("&&", ""))
    return match.group(1).lower() if match else None


def test_tables(exe):
    module = kernel32.LoadLibraryExW(exe, None, 0x2 | 0x20)  # data file, image resource
    if not module:
        raise OSError("cannot read %s" % exe)
    ids = string_ids()
    tables = {code: read_table(module, lang, ids) for code, lang in LANGUAGES.items()}
    for code, table in tables.items():
        missing = sorted(set(ids) - set(table))
        check("%s has every string" % code, not missing, missing)
        too_long = [n for n, t in table.items() if len(t) >= 512]
        check("%s fits LoadStringW's buffer" % code, not too_long, too_long)
        specifiers = [n for n, t in table.items()
                      if re.findall(r"%[.\d]*[a-z%]", t) != re.findall(r"%[.\d]*[a-z%]", tables["en"][n])]
        check("%s has the format specifiers of English" % code, not specifiers, specifiers)
        for dialog, keys in DIALOG_KEYS.items():
            letters = [access_key(table[k]) for k in keys if access_key(table[k])]
            repeated = sorted(set(k for k in letters if letters.count(k) > 1))
            check("%s %s dialog: access keys are unique" % (code, dialog), not repeated, repeated)
            ascii_only = [k for k in letters if ord(k) > 127]
            check("%s %s dialog: access keys are on every keyboard" % (code, dialog), not ascii_only, ascii_only)
    for code in ("hr", "sr", "sl", "pl"):
        same = [n for n, t in tables[code].items()
                if t == tables["en"][n] and n not in ("VALUE_MS", "VALUE_PERCENT", "TEST", "DICT_ADD",
                                                       "TEST_TEXT", "ACCENT_LANG_ALL", "OK")
                and not re.fullmatch(r"[\W\d%a-z]*", t)]
        check("%s is translated" % code, not same, same)
    return tables


# --- dialogs on a desktop of their own --------------------------------------

class STARTUPINFO(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("lpReserved", w.LPWSTR), ("lpDesktop", w.LPWSTR), ("lpTitle", w.LPWSTR),
                ("dwX", w.DWORD), ("dwY", w.DWORD), ("dwXSize", w.DWORD), ("dwYSize", w.DWORD),
                ("dwXCountChars", w.DWORD), ("dwYCountChars", w.DWORD), ("dwFillAttribute", w.DWORD),
                ("dwFlags", w.DWORD), ("wShowWindow", w.WORD), ("cbReserved2", w.WORD),
                ("lpReserved2", ctypes.c_void_p), ("hStdInput", w.HANDLE), ("hStdOutput", w.HANDLE),
                ("hStdError", w.HANDLE)]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [("hProcess", w.HANDLE), ("hThread", w.HANDLE), ("dwProcessId", w.DWORD), ("dwThreadId", w.DWORD)]


def get_text(hwnd):
    buffer = ctypes.create_unicode_buffer(2048)
    result = ctypes.c_size_t()
    user32.SendMessageTimeoutW(hwnd, WM_GETTEXT, 2048, buffer, 2, 3000, ctypes.byref(result))
    return buffer.value


def class_name(hwnd):
    buffer = ctypes.create_unicode_buffer(64)
    user32.GetClassNameW(hwnd, buffer, 64)
    return buffer.value


def accessible_value(hwnd):
    """The value a screen reader reads for a control through MSAA (NVDA, JAWS),
    or None where comtypes is missing."""
    try:
        import comtypes.client
    except ImportError:
        return None
    comtypes.client.GetModule("oleacc.dll")
    from comtypes.gen.Accessibility import IAccessible
    accessible = ctypes.POINTER(IAccessible)()
    ctypes.oledll.oleacc.AccessibleObjectFromWindow(w.HWND(hwnd), w.DWORD(0xFFFFFFFC),  # OBJID_CLIENT
                                                    ctypes.byref(IAccessible._iid_), ctypes.byref(accessible))
    return accessible.accValue(0)  # CHILDID_SELF


def check_accessible_value(name, dialog, slider, label):
    """A slider tells a screen reader the text written next to it (since
    2026-12-02), not its raw position."""
    value = accessible_value(user32.GetDlgItem(dialog, slider))
    if value is not None:
        text = get_text(user32.GetDlgItem(dialog, label))
        check("%s: a screen reader reads %r" % (name, text), value == text, value)


def children(dialog):
    found = []

    def collect(hwnd, _):
        found.append(hwnd)
        return True
    user32.EnumChildWindows(dialog, EnumProc(collect), 0)
    return found


def dialogs_of(desktop, pid):
    found = []

    def collect(hwnd, _):
        owner = w.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and class_name(hwnd) == "#32770" and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
        return True
    user32.EnumDesktopWindows(desktop, EnumProc(collect), 0)
    return found


def wait_for_new_dialog(desktop, pid, known):
    for _ in range(100):
        new = [d for d in dialogs_of(desktop, pid) if d not in known]
        if new:
            return new[0]
        time.sleep(0.05)
    return None


def measure_font(dpi):
    return gdi32.CreateFontW(-((8 * dpi + 36) // 72), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, "MS Shell Dlg 2")


def text_width(dialog, text):
    dpi = user32.GetDpiForWindow(dialog) or 96
    screen = user32.GetDC(None)
    dc = gdi32.CreateCompatibleDC(screen)
    font = measure_font(dpi)
    gdi32.SelectObject(dc, font)
    size = w.SIZE()
    gdi32.GetTextExtentPoint32W(dc, text, len(text), ctypes.byref(size))
    gdi32.DeleteObject(font)
    gdi32.DeleteDC(dc)
    user32.ReleaseDC(None, screen)
    return size.cx


def client_width(hwnd):
    rect = w.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    return rect.right


def overflowing(dialog):
    """The controls whose text does not fit them."""
    dpi = user32.GetDpiForWindow(dialog) or 96
    screen = user32.GetDC(None)
    dc = gdi32.CreateCompatibleDC(screen)
    font = measure_font(dpi)
    gdi32.SelectObject(dc, font)
    problems = []
    for hwnd in children(dialog):
        kind = class_name(hwnd)
        if kind not in ("Static", "Button"):
            continue
        text = get_text(hwnd).replace("&", "")
        if not text:
            continue
        rect = w.RECT()
        user32.GetClientRect(hwnd, ctypes.byref(rect))
        width, height = rect.right, rect.bottom
        style = user32.GetWindowLongW(hwnd, -16) & 0xF
        if kind == "Button" and style == 7:  # group box
            margin = 16 * dpi // 96
        elif kind == "Button" and style in (2, 3):  # check box
            margin = 18 * dpi // 96
        elif kind == "Button":
            margin = 8 * dpi // 96
        else:
            margin = 0
        size = w.SIZE()
        gdi32.GetTextExtentPoint32W(dc, text, len(text), ctypes.byref(size))
        lines = max(1, height // max(1, size.cy))
        # A wrapped text needs some slack: lines break between words
        if size.cx + margin > (width - margin) * lines * (0.9 if lines > 1 else 1.0) + margin:
            problems.append((text[:50], size.cx + margin, width))
    gdi32.DeleteObject(font)
    gdi32.DeleteDC(dc)
    user32.ReleaseDC(None, screen)
    return problems


def capture(dialog):
    """A picture of a dialog: its width, its height and its pixels, four
    bytes each (blue, green, red, unused), from the top row down."""
    rect = w.RECT()
    user32.GetWindowRect(dialog, ctypes.byref(rect))
    width, height = rect.right - rect.left, rect.bottom - rect.top
    screen = user32.GetDC(None)
    dc = gdi32.CreateCompatibleDC(screen)
    bitmap = gdi32.CreateCompatibleBitmap(screen, width, height)
    gdi32.SelectObject(dc, bitmap)
    # PW_RENDERFULLCONTENT: what the window shows. Without it Windows has the
    # dialog drawn anew, and Windows 11 build 26300 leaves the last control
    # out of many such pictures, of its own dialogs too (2026-12-24, I-117)
    user32.PrintWindow(dialog, dc, 2)
    header = struct.pack("<IiiHHIIiiII", 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = ctypes.create_string_buffer(width * height * 4)
    gdi32.GetDIBits(dc, bitmap, 0, height, pixels, header, 0)
    gdi32.DeleteObject(bitmap)
    gdi32.DeleteDC(dc)
    user32.ReleaseDC(None, screen)
    return width, height, pixels.raw


def write_png(path, width, height, pixels):
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        row = pixels[y * width * 4:(y + 1) * width * 4]
        rows += bytes(b for x in range(width) for b in (row[x * 4 + 2], row[x * 4 + 1], row[x * 4]))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(bytes(rows))) + chunk(b"IEND", b""))


def screenshot(dialog, path):
    write_png(path, *capture(dialog))


class Configurator:
    def __init__(self, exe, desktop_name, desktop, language):
        self.desktop = desktop
        startup = STARTUPINFO()
        startup.cb = ctypes.sizeof(STARTUPINFO)
        startup.lpDesktop = desktop_name
        info = PROCESS_INFORMATION()
        option = " --language=%s" % language if language else ""
        command = ctypes.create_unicode_buffer('"%s"%s' % (exe, option))
        if not kernel32.CreateProcessW(None, command, None, None, False, 0, None, None,
                                       ctypes.byref(startup), ctypes.byref(info)):
            raise ctypes.WinError(ctypes.get_last_error())
        self.info = info
        self.pid = info.dwProcessId
        self.main = wait_for_new_dialog(desktop, self.pid, [])

    def open(self, parent, command_id):
        """Presses a button of a dialog (without activating it) and returns the dialog it opens."""
        known = dialogs_of(self.desktop, self.pid)
        user32.PostMessageW(parent, WM_COMMAND, command_id, 0)
        return wait_for_new_dialog(self.desktop, self.pid, known)

    def close(self, dialog):
        user32.PostMessageW(dialog, WM_CLOSE, 0, 0)
        for _ in range(100):
            if dialog not in dialogs_of(self.desktop, self.pid):
                return
            time.sleep(0.05)

    def stop(self):
        self.close(self.main)
        if kernel32.WaitForSingleObject(self.info.hProcess, 5000) != 0:
            kernel32.TerminateProcess(self.info.hProcess, 1)
        kernel32.CloseHandle(self.info.hProcess)
        kernel32.CloseHandle(self.info.hThread)


def texts(dialog):
    return {user32.GetDlgCtrlID(h): get_text(h) for h in children(dialog)}


def check_dialog(name, dialog, table, expected, shots):
    if not dialog:
        check("%s opens" % name, False)
        return
    wanted = dict(expected)
    title = wanted.pop("TITLE", None)
    if title is not None:
        check("%s: title" % name, get_text(dialog) == table[title], get_text(dialog))
    shown = "\n".join(texts(dialog).values())
    missing = [k for k in wanted.values() if table[k] not in shown]
    check("%s: text of its language" % name, not missing, missing)
    problems = overflowing(dialog)
    check("%s: text fits" % name, not problems, problems)
    if shots:
        screenshot(dialog, os.path.join(shots, name.replace(" ", "_") + ".png"))


def test_dialogs(exe, tables, shots):
    IDC_DICT_BUTTON, IDC_DICT_ADD, IDC_DICT_TYPE_COMBO, IDC_DICT_LANG_COMBO = 1096, 2004, 2002, 2010
    IDC_ACCENT_LANG_COMBO = 2206
    IDC_VOICE_QUALITY_BUTTON, IDC_HEAD_SIZE_VALUE = 1044, 2304
    IDC_MID_SLIDER, IDC_MID_VALUE = 2322, 2323
    name = "laprdus_test_%d" % os.getpid()
    desktop = user32.CreateDesktopW(name, None, None, 0, 0x10000000, None)  # GENERIC_ALL
    if not desktop:
        raise ctypes.WinError(ctypes.get_last_error())
    if not user32.SetThreadDesktop(desktop):
        raise ctypes.WinError(ctypes.get_last_error())

    main_expected = {"TITLE": "APP_TITLE", "a": "GROUP_VOICE", "b": "VOICE_NOTE", "c": "SPEED_LABEL", "d": "FORCE_SPEED",
                     "e": "ACCELERATION_LABEL", "f": "PITCH_LABEL", "g": "INFLECTION_LABEL", "h": "VOLUME_LABEL",
                     "i": "VOLUME_BOOST", "j": "COMMA_LABEL", "k": "SENTENCE_LABEL", "l": "NEWLINE_LABEL",
                     "m": "SPELLING_SPEED_LABEL", "n": "GROUP_OPTIONS", "o": "EMOJI", "p": "DIGITS",
                     "q": "SPELLING_SOUNDS", "r": "GROUP_DICTIONARIES", "s": "USER_DICT_CHECK", "t": "DICT_BUTTON",
                     "u": "TEST", "v": "OK", "w": "CANCEL", "x": "APPLY", "y": "VOICE_QUALITY_BUTTON",
                     "z": "WORD_LABEL", "aa": "VOICE_TAGS"}
    # Without the option: Windows's display language (the machine's, so only the
    # ones with a table of their own can be told from here)
    display = {0x0409: "en", 0x041A: "hr", 0x241A: "sr", 0x0424: "sl", 0x0415: "pl"}.get(kernel32.GetUserDefaultUILanguage())
    if display:
        app = Configurator(exe, name, desktop, None)
        check("without --language it reads Windows's display language (%s)" % display,
              app.main and get_text(app.main) == tables[display]["APP_TITLE"], app.main and get_text(app.main))
        app.stop()

    for tag, table_code in (("en", "en"), ("hr", "hr"), ("sr", "sr"), ("sl", "sl"), ("pl", "pl"), ("hr_HR", "hr"),
                            ("sr_Latn", "sr"), ("sr-Cyrl-RS", "sr"), ("sl_SI", "sl"), ("pl_PL", "pl"), ("bs", "hr"),
                            ("de", "en"), ("pt_BR", "en")):
        table = tables[table_code]
        app = Configurator(exe, name, desktop, tag)
        if not app.main:
            check("--language=%s starts" % tag, False)
            continue
        check("--language=%s reads %s" % (tag, table_code), get_text(app.main) == table["APP_TITLE"], get_text(app.main))
        if tag == table_code:
            check_dialog("%s main" % tag, app.main, table, main_expected, shots)
            # No voice choice since 2026-12-01: SAPI5 programs choose the voice
            # by token. Every slider is a position of 0-100 % since 2026-12-02,
            # the rate and the pitch 50 % at 1.0x (and 0.25x to 4.0x, the
            # formant voices' range)
            check("%s has no voice combo box" % tag, not user32.GetDlgItem(app.main, 1011))
            percent = r"\d+" + (" " if tag in ("hr", "sl") else "") + "%"
            for slider, label, what in ((1021, 1022, "rate"), (1031, 1032, "pitch"), (1076, 1077, "inflection"),
                                        (1046, 1047, "volume boost")):
                top = user32.SendMessageW(user32.GetDlgItem(app.main, slider), 0x0402, 0, 0)  # TBM_GETRANGEMAX
                check("%s the %s slider ends at 100" % (tag, what), top == 100, top)
                value = get_text(user32.GetDlgItem(app.main, label))
                check("%s %s value is a percentage written the language's way" % (tag, what),
                      re.fullmatch(percent, value) is not None, value)
                check_accessible_value("%s %s" % (tag, what), app.main, slider, label)
            value = get_text(user32.GetDlgItem(app.main, 1084))
            check("%s acceleration value begins with a percentage" % tag, re.match(percent + " ", value), value)
            check_accessible_value("%s acceleration" % tag, app.main, 1079, 1084)
            check_accessible_value("%s comma pause" % tag, app.main, 1051, 1052)
            # Polish is spelled by the letter names whatever the switch says
            # (the maintainer's rule of 2026-12-02): the switch of letter
            # sounds is not shown under a Polish interface, whose Test button
            # speaks Polish
            sounds = user32.GetDlgItem(app.main, 1086)  # IDC_SPELLING_SOUNDS_CHECK
            check("%s %s the switch of letter sounds" % (tag, "hides" if tag == "pl" else "shows"),
                  sounds and bool(user32.IsWindowVisible(sounds)) == (tag != "pl"))
            check_accessible_value("%s pause between words" % tag, app.main, 1054, 1055)
            for slider, what, steps in ((1051, "comma pause", (10, 200)), (1054, "pause between words", (5, 50))):
                control = user32.GetDlgItem(app.main, slider)
                # TBM_GETLINESIZE, TBM_GETPAGESIZE: an arrow key, a Page key
                moves = (user32.SendMessageW(control, 0x0418, 0, 0), user32.SendMessageW(control, 0x0416, 0, 0))
                check("%s the %s moves by %d and %d ms" % ((tag, what) + steps), moves == steps, moves)
            check("%s pause between words is a number of milliseconds" % tag,
                  re.fullmatch(r"\d+ ms", get_text(user32.GetDlgItem(app.main, 1055))) is not None,
                  get_text(user32.GetDlgItem(app.main, 1055)))

            # The widest value the acceleration label can show: 100 %, the top rate capped at 8x
            widest = table["VALUE_WPM"].replace("%d", "100", 1).replace("%d", "1400").replace("%%", "%")
            value_label = user32.GetDlgItem(app.main, 1084)
            check("%s the widest acceleration value fits" % tag, text_width(app.main, widest) <= client_width(value_label),
                  (widest, text_width(app.main, widest), client_width(value_label)))

            # The voice quality dialog, opened by its button under the volume boost
            quality = app.open(app.main, IDC_VOICE_QUALITY_BUTTON)
            check_dialog("%s voice quality" % tag, quality, table,
                         {"TITLE": "VOICE_QUALITY_TITLE", "a": "VOICE_QUALITY_HELP", "b": "HEAD_SIZE_LABEL",
                          "c": "BREATHINESS_LABEL", "d": "ROUGHNESS_LABEL", "e": "BRIGHTNESS_LABEL",
                          "f": "VOICE_QUALITY_RESTORE", "g": "OK", "h": "CANCEL", "i": "BASS_LABEL",
                          "j": "TREBLE_LABEL", "k": "MID_LABEL"}, shots)
            if quality:
                value = get_text(user32.GetDlgItem(quality, IDC_HEAD_SIZE_VALUE))
                check("%s head size value is written the language's way" % tag,
                      re.fullmatch(r"\d+" + (" " if tag in ("hr", "sl") else "") + "%", value) is not None, value)
                check_accessible_value("%s midrange" % tag, quality, IDC_MID_SLIDER, IDC_MID_VALUE)
                app.close(quality)

            dictionaries = app.open(app.main, IDC_DICT_BUTTON)
            check_dialog("%s dictionaries" % tag, dictionaries, table,
                         {"TITLE": "DICT_DIALOG_TITLE", "a": "DICT_TYPE_LABEL", "b": "DICT_ADD", "c": "DICT_EDIT",
                          "d": "DICT_DUPLICATE", "e": "DICT_DELETE", "f": "DICT_CLOSE", "g": "DICT_LANG_LABEL"},
                         shots)
            if dictionaries:
                entry = app.open(dictionaries, IDC_DICT_ADD)
                check_dialog("%s entry" % tag, entry, table,
                             {"TITLE": "ENTRY_DIALOG_TITLE_ADD", "a": "ENTRY_ORIGINAL_LABEL", "b": "ENTRY_REPLACEMENT_LABEL",
                              "c": "ENTRY_COMMENT_LABEL", "d": "ENTRY_CASE_SENSITIVE", "e": "ENTRY_WHOLE_WORD",
                              "f": "OK", "g": "CANCEL"}, shots)
                if entry:
                    app.close(entry)
                # The accent dictionary is the fourth type of the combo
                combo = user32.GetDlgItem(dictionaries, IDC_DICT_TYPE_COMBO)
                user32.SendMessageW(combo, 0x014E, 3, 0)  # CB_SETCURSEL
                user32.PostMessageW(dictionaries, WM_COMMAND, IDC_DICT_TYPE_COMBO | (1 << 16), combo)  # CBN_SELCHANGE
                time.sleep(0.2)
                accent = app.open(dictionaries, IDC_DICT_ADD)
                check_dialog("%s accent entry" % tag, accent, table,
                             {"TITLE": "ACCENT_DIALOG_TITLE_ADD", "a": "ACCENT_ENTRY_LABEL", "b": "ACCENT_KIND_LABEL",
                              "c": "ACCENT_LANG_LABEL", "d": "ENTRY_COMMENT_LABEL", "e": "ACCENT_HELP",
                              "f": "OK", "g": "CANCEL"}, shots)
                if accent:
                    app.close(accent)
                # The accent file of one language (2026-12-01): its entries
                # are of that language, shown and fixed in the entry dialog
                languages = user32.GetDlgItem(dictionaries, IDC_DICT_LANG_COMBO)
                count = user32.SendMessageW(languages, 0x0146, 0, 0)  # CB_GETCOUNT
                check("%s dictionaries: every language and one for each" % tag, count == 8, count)
                user32.SendMessageW(languages, 0x014E, 4, 0)  # CB_SETCURSEL: Slovenian
                user32.PostMessageW(dictionaries, WM_COMMAND, IDC_DICT_LANG_COMBO | (1 << 16), languages)
                time.sleep(0.2)
                accent = app.open(dictionaries, IDC_DICT_ADD)
                if accent:
                    fixed = user32.GetDlgItem(accent, IDC_ACCENT_LANG_COMBO)
                    check("%s accent entry of the Slovenian file: Slovenian, fixed" % tag,
                          get_text(fixed) == table["ACCENT_LANG_SL"] and not user32.IsWindowEnabled(fixed),
                          get_text(fixed))
                    app.close(accent)
                else:
                    check("%s accent entry of the Slovenian file opens" % tag, False)
                app.close(dictionaries)
        app.stop()
    user32.CloseDesktop(desktop)


if __name__ == "__main__":
    args = sys.argv[1:]
    shots = None
    if "--screenshots" in args:
        i = args.index("--screenshots")
        shots = args[i + 1]
        del args[i:i + 2]
        os.makedirs(shots, exist_ok=True)
    exe = os.path.abspath(args[0] if args else os.path.join(ROOT, "dist", "windows-x64", "laprdgui.exe"))
    user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    test_dialogs(exe, test_tables(exe), shots)
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

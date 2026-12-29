//! Every Win32 and COM call of the program, behind safe functions.
//!
//! This is the only module with unsafe code. Windows and device contexts are
//! handed out as plain numbers ([`Window`], [`Dc`], [`Brush`]): Windows checks
//! a handle it is given, so a stale one makes a call fail, never misbehave.
//! Every pointer a call takes is made here, from a buffer that outlives the
//! call.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Globalization::{GetUserDefaultUILanguage, SetThreadUILanguage};
use windows::Win32::Graphics::Dwm::{DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    COLOR_WINDOW, COLOR_WINDOWTEXT, CreateSolidBrush, DT_CALCRECT, DT_HIDEPREFIX, DT_SINGLELINE, DT_VCENTER,
    DrawFocusRect, DrawTextW, FillRect, GetSysColor, HBRUSH, HDC, InvalidateRect, SetBkColor, SetTextColor,
};
use windows::Win32::Media::Speech::{
    ISpObjectToken, ISpObjectTokenCategory, ISpVoice, SPF_ASYNC, SpObjectTokenCategory, SpVoice,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Accessibility::{
    CAccPropServices, HCF_HIGHCONTRASTON, HIGHCONTRASTW, IAccPropServices, NotifyWinEvent, PROPID_ACC_VALUE,
};
use windows::Win32::UI::Controls::{
    BP_CHECKBOX, BST_CHECKED, BST_UNCHECKED, CBS_CHECKEDNORMAL, CBS_UNCHECKEDNORMAL, CDDS_ITEMPREPAINT, CDDS_PREPAINT,
    CDIS_DISABLED, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDRF_NEWFONT, CDRF_NOTIFYITEMDRAW, CDRF_SKIPDEFAULT,
    CheckDlgButton, CloseThemeData, DrawThemeBackground, GetThemePartSize, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES,
    INITCOMMONCONTROLSEX, InitCommonControlsEx, IsDlgButtonChecked, LIST_VIEW_ITEM_STATE_FLAGS, LVCF_SUBITEM,
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED, LVITEMW, LVM_DELETEALLITEMS,
    LVM_DELETECOLUMN, LVM_ENSUREVISIBLE, LVM_GETNEXTITEM, LVM_GETTEXTCOLOR, LVM_INSERTCOLUMNW, LVM_INSERTITEMW,
    LVM_SETBKCOLOR, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVM_SETITEMTEXTW, LVM_SETTEXTBKCOLOR,
    LVM_SETTEXTCOLOR, LVN_ITEMCHANGED, LVNI_SELECTED, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_EX_GRIDLINES,
    NM_CUSTOMDRAW, NM_DBLCLK, NMCUSTOMDRAW, NMHDR, NMLVCUSTOMDRAW, OpenThemeData, SetWindowTheme, TBM_SETLINESIZE,
    TBM_SETPAGESIZE, TBM_SETPOS, TBM_SETRANGE, TBM_SETTICFREQ, TS_DRAW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BS_AUTOCHECKBOX, BS_GROUPBOX, BS_TYPEMASK, CB_ADDSTRING, CB_GETCURSEL, CB_SETCURSEL, CHILDID_SELF,
    CallWindowProcW, DefWindowProcW, DialogBoxParamW, EVENT_OBJECT_VALUECHANGE, EndDialog, EnumChildWindows, GWL_STYLE,
    GWLP_USERDATA, GWLP_WNDPROC, GetClassNameW, GetDesktopWindow, GetDlgCtrlID, GetDlgItem, GetParent, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, IDNO, LoadStringW, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK,
    MB_YESNO, MessageBoxW, OBJID_CLIENT, SPI_GETHIGHCONTRAST, SW_HIDE, SW_SHOW, SWP_NOSIZE, SWP_NOZORDER, SendMessageW,
    SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW, UISF_HIDEACCEL, UISF_HIDEFOCUS,
    WINDOW_LONG_PTR_INDEX, WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLORDLG, WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_HSCROLL, WM_INITDIALOG, WM_NOTIFY, WM_QUERYUISTATE, WM_SETTINGCHANGE,
    WM_SYSCOLORCHANGE, WNDPROC,
};
#[cfg(target_pointer_width = "64")]
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW as get_window_long, SetWindowLongPtrW as set_window_long,
};
#[cfg(target_pointer_width = "32")]
use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongW as get_window_long, SetWindowLongW as set_window_long};
use windows::core::{BOOL, PCWSTR, PWSTR, w};

/// The buttons every dialog knows.
pub const IDOK: u16 = 1;
pub const IDCANCEL: u16 = 2;
/// Notification codes of `Event::Command`.
pub const BN_CLICKED: u16 = 0;
pub const CBN_SELCHANGE: u16 = 1;

/// The trackbar's WM_USER, which the bindings leave out.
const TBM_GETPOS: u32 = 0x0400;

/// A window: a dialog or one of its controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window(isize);

/// The device context of a `WM_CTLCOLOR*` message.
#[derive(Clone, Copy, Debug)]
pub struct Dc(isize);

/// A brush that lives as long as the program.
#[derive(Clone, Copy, Debug)]
pub struct Brush(isize);

/// What a dialog is told.
#[derive(Debug)]
pub enum Event {
    /// The dialog exists and is about to be shown.
    Init,
    /// A control's notification, or a command (`id` is then `IDOK`, `IDCANCEL` ...).
    Command { id: u16, code: u16 },
    /// A slider moved.
    Scroll { id: u16 },
    /// A control or the dialog is about to be painted.
    Color { of: ColorOf, dc: Dc },
    /// A setting of Windows changed: its theme, its colours, or any other.
    SettingChange,
    /// A list view's notification.
    List { id: u16, what: ListEvent },
    /// The close button of the title bar, Alt+F4.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorOf {
    Static,
    Button,
    Edit,
    ListBox,
    Dialog,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListEvent {
    ItemChanged,
    DoubleClick,
    /// The list is drawing itself; answer with `Reply::ListColors` to colour it.
    Draw,
}

/// What a dialog answers.
#[derive(Clone, Copy, Debug)]
pub enum Reply {
    Unhandled,
    Handled,
    /// The background of the control being painted.
    Brush(Brush),
    /// The colours of a list view's rows.
    ListColors {
        text: u32,
        back: u32,
    },
}

/// A dialog's behaviour. It is called again while one of its own calls is
/// still running (a control repaints, a nested dialog is open), hence `&self`.
pub trait Dialog {
    fn event(&self, dialog: Window, event: Event) -> Reply;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().take_while(|&unit| unit != 0).chain([0]).collect()
}

fn module() -> windows::Win32::Foundation::HINSTANCE {
    // SAFETY: no arguments; the handle of the running program is always there.
    unsafe { GetModuleHandleW(None) }.map(Into::into).unwrap_or_default()
}

/// Takes ownership of a string COM allocated.
///
/// SAFETY: `text` must be null or a NUL-terminated string from `CoTaskMemAlloc`
/// that nothing else frees.
unsafe fn take_string(text: PWSTR) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: the caller's contract.
    unsafe {
        let string = String::from_utf16_lossy(text.as_wide());
        CoTaskMemFree(Some(text.0 as *const c_void));
        string
    }
}

/// Shows a modal dialog of the resources and returns what it ended with.
pub fn run_dialog(template: u16, parent: Option<Window>, handler: &dyn Dialog) -> isize {
    let state: *const &dyn Dialog = &handler;
    // SAFETY: the template name is a resource id (MAKEINTRESOURCE). `state`
    // points at a local that outlives the call, and the dialog, the only
    // user of the pointer, is destroyed before the call returns.
    unsafe {
        DialogBoxParamW(
            Some(module()),
            PCWSTR(template as usize as *const u16),
            parent.map(Window::hwnd),
            Some(dialog_proc),
            LPARAM(state as isize),
        )
    }
}

/// SAFETY: called by Windows for a dialog made by `run_dialog`.
unsafe extern "system" fn dialog_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> isize {
    if message == WM_INITDIALOG {
        // SAFETY: a window handle Windows just passed in.
        unsafe { set_window_long(hwnd, GWLP_USERDATA, lparam.0 as _) };
    }
    // SAFETY: as above.
    let state = unsafe { get_window_long(hwnd, GWLP_USERDATA) } as *const &dyn Dialog;
    if state.is_null() {
        return 0; // the messages before WM_INITDIALOG
    }
    // SAFETY: `state` is the pointer `run_dialog` passed, alive until
    // `DialogBoxParamW` returns; the handler is only shared, never mutable.
    let handler: &dyn Dialog = unsafe { *state };
    if message == WM_DESTROY {
        Window(hwnd.0 as isize).clear_accessible_values();
        return 0;
    }

    let event = match message {
        WM_INITDIALOG => Event::Init,
        WM_COMMAND => Event::Command { id: wparam.0 as u16, code: (wparam.0 >> 16) as u16 },
        // SAFETY: the handle of the slider, or null, both fine for the call.
        WM_HSCROLL => Event::Scroll { id: unsafe { GetDlgCtrlID(HWND(lparam.0 as *mut c_void)) } as u16 },
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORDLG => Event::Color {
            of: match message {
                WM_CTLCOLORSTATIC => ColorOf::Static,
                WM_CTLCOLORBTN => ColorOf::Button,
                WM_CTLCOLOREDIT => ColorOf::Edit,
                WM_CTLCOLORLISTBOX => ColorOf::ListBox,
                _ => ColorOf::Dialog,
            },
            dc: Dc(wparam.0 as isize),
        },
        WM_SETTINGCHANGE => Event::SettingChange,
        WM_SYSCOLORCHANGE => {
            /// SAFETY: called by `EnumChildWindows` with a child window.
            unsafe extern "system" fn tell(child: HWND, _: LPARAM) -> BOOL {
                // SAFETY: a window handle Windows just passed in; the message has no parameters.
                unsafe { SendMessageW(child, WM_SYSCOLORCHANGE, None, None) };
                true.into()
            }
            // Windows tells only the window, which has to tell its common controls.
            // SAFETY: the dialog's own handle; the callback only uses its arguments.
            let _ = unsafe { EnumChildWindows(Some(hwnd), Some(tell), LPARAM(0)) };
            Event::SettingChange
        }
        WM_NOTIFY => {
            // SAFETY: the lParam of WM_NOTIFY points at an NMHDR.
            let header = unsafe { &*(lparam.0 as *const NMHDR) };
            let what = match header.code {
                LVN_ITEMCHANGED => ListEvent::ItemChanged,
                NM_DBLCLK => ListEvent::DoubleClick,
                NM_CUSTOMDRAW => ListEvent::Draw,
                _ => return 0,
            };
            let control = Window(header.hwndFrom.0 as isize);
            // Other controls send NM_CUSTOMDRAW too, with a smaller structure.
            if control.class_name() == "SysListView32" {
                Event::List { id: header.idFrom as u16, what }
            } else if what == ListEvent::Draw && control.button_type() == Some(BS_AUTOCHECKBOX) {
                // SAFETY: NM_CUSTOMDRAW of a button carries an NMCUSTOMDRAW.
                let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
                if draw.dwDrawStage != CDDS_PREPAINT || draw.uItemState.contains(CDIS_DISABLED) {
                    return 0;
                }
                // A check box is asked about as the text it is, and drawn
                // below when the dialog has colours for it.
                Event::Color { of: ColorOf::Static, dc: Dc(draw.hdc.0 as isize) }
            } else {
                return 0;
            }
        }
        WM_CLOSE => Event::Close,
        _ => return 0,
    };
    let is_draw = matches!(event, Event::List { what: ListEvent::Draw, .. });

    // A panic must not cross into Windows; the message then counts as not handled.
    let dialog = Window(hwnd.0 as isize);
    let reply = catch_unwind(AssertUnwindSafe(|| handler.event(dialog, event))).unwrap_or(Reply::Unhandled);
    let result = match reply {
        Reply::Unhandled => 0,
        Reply::Handled => 1,
        Reply::Brush(brush) if message == WM_NOTIFY => {
            // SAFETY: only NM_CUSTOMDRAW of a check box (above) asks for colours in a WM_NOTIFY.
            draw_check_box(unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) }, brush);
            // SAFETY: the dialog's own handle; DWLP_MSGRESULT (0) holds a notification's result.
            unsafe { set_window_long(hwnd, WINDOW_LONG_PTR_INDEX(0), CDRF_SKIPDEFAULT as _) };
            1
        }
        Reply::Brush(brush) => brush.0,
        Reply::ListColors { text, back } if is_draw => {
            // SAFETY: NM_CUSTOMDRAW of a list view (checked above) carries an NMLVCUSTOMDRAW.
            let draw = unsafe { &mut *(lparam.0 as *mut NMLVCUSTOMDRAW) };
            let answer = if draw.nmcd.dwDrawStage == CDDS_PREPAINT {
                CDRF_NOTIFYITEMDRAW
            } else if draw.nmcd.dwDrawStage == CDDS_ITEMPREPAINT {
                draw.clrText = COLORREF(text);
                draw.clrTextBk = COLORREF(back);
                CDRF_NEWFONT
            } else {
                return 0;
            };
            // SAFETY: the dialog's own handle; DWLP_MSGRESULT (0) holds a notification's result.
            unsafe { set_window_long(hwnd, WINDOW_LONG_PTR_INDEX(0), answer as _) };
            1
        }
        Reply::ListColors { .. } => 0,
    };
    // TRUE from WM_INITDIALOG lets Windows put the focus on the first control.
    if message == WM_INITDIALOG { 1 } else { result }
}

/// Draws a check box: Windows's own box, and the text in the colour the device
/// context has. Windows writes that text in the colour of its theme, which is
/// black in the dark theme of Windows 10 too.
fn draw_check_box(draw: &NMCUSTOMDRAW, background: Brush) {
    let button = Window(draw.hdr.hwndFrom.0 as isize);
    let state = if button.send(BM_GETCHECK, 0, 0) == 0 { CBS_UNCHECKEDNORMAL.0 } else { CBS_CHECKEDNORMAL.0 };
    let state = match draw.uItemState {
        item if item.contains(CDIS_SELECTED) => state + 2, // pressed
        item if item.contains(CDIS_HOT) => state + 1,
        _ => state,
    };
    let hidden = button.send(WM_QUERYUISTATE, 0, 0) as u32; // the cues of the keyboard
    let mut text: Vec<u16> = button.text().encode_utf16().collect();
    let mut format = DT_SINGLELINE | DT_VCENTER;
    if hidden & UISF_HIDEACCEL != 0 {
        format |= DT_HIDEPREFIX;
    }
    let (dc, area) = (draw.hdc, draw.rc);
    // SAFETY: the device context and the window are those of the notification,
    // the rectangles and the text are locals, and the theme is closed again.
    unsafe {
        FillRect(dc, &area, HBRUSH(background.0 as *mut c_void));
        let theme = OpenThemeData(Some(button.hwnd()), w!("Button"));
        let size = GetThemePartSize(theme, Some(dc), BP_CHECKBOX.0, state, None, TS_DRAW).unwrap_or_default();
        let top = area.top + (area.bottom - area.top - size.cy) / 2;
        let square = RECT { left: area.left, top, right: area.left + size.cx, bottom: top + size.cy };
        let _ = DrawThemeBackground(theme, dc, BP_CHECKBOX.0, state, &square, None);
        let _ = CloseThemeData(theme);

        let mut line = RECT { left: square.right + size.cx / 4, ..area };
        DrawTextW(dc, &mut text, &mut line, format);
        if draw.uItemState.contains(CDIS_FOCUS) && hidden & UISF_HIDEFOCUS == 0 {
            let mut words = line;
            DrawTextW(dc, &mut text, &mut words, format | DT_CALCRECT);
            let _ = DrawFocusRect(dc, &RECT { left: line.left - 1, right: words.right + 1, ..area });
        }
    }
}

/// The window procedure of a list view whose header has the colour of the
/// list's text. The header asks its parent, the list, how to draw itself, and
/// the list keeps that to itself.
///
/// SAFETY: called by Windows, with the arguments of a window procedure.
unsafe extern "system" fn list_with_header(list: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_NOTIFY {
        // SAFETY: the lParam of WM_NOTIFY points at an NMHDR.
        let header = unsafe { &*(lparam.0 as *const NMHDR) };
        if header.code == NM_CUSTOMDRAW && Window(header.hwndFrom.0 as isize).class_name() == "SysHeader32" {
            // SAFETY: NM_CUSTOMDRAW of a header carries an NMCUSTOMDRAW.
            let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
            let text = Window(list.0 as isize).send(LVM_GETTEXTCOLOR, 0, 0) as u32;
            // SAFETY: plain values; the device context is the notification's.
            let own_color = text != unsafe { GetSysColor(COLOR_WINDOWTEXT) };
            if own_color && draw.dwDrawStage == CDDS_PREPAINT {
                return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
            }
            if own_color && draw.dwDrawStage == CDDS_ITEMPREPAINT {
                // SAFETY: as above.
                unsafe { SetTextColor(draw.hdc, COLORREF(text)) };
                return LRESULT(CDRF_NEWFONT as isize);
            }
        }
    }
    // SAFETY: what is stored is the list's own window procedure, or 0, which is None.
    let own: WNDPROC = unsafe { std::mem::transmute(LIST_PROCEDURE.load(Ordering::Relaxed)) };
    // SAFETY: the message is handed on as it came.
    unsafe {
        match own {
            Some(_) => CallWindowProcW(own, list, message, wparam, lparam),
            None => DefWindowProcW(list, message, wparam, lparam),
        }
    }
}

/// The window procedure of the list views, the same for all of them.
static LIST_PROCEDURE: AtomicIsize = AtomicIsize::new(0);

impl Window {
    fn hwnd(self) -> HWND {
        HWND(self.0 as *mut c_void)
    }

    /// For the messages of this module: their parameters are numbers, or
    /// pointers to buffers and structures that outlive the call.
    fn send(self, message: u32, wparam: usize, lparam: isize) -> isize {
        // SAFETY: see above; a handle that is not a window makes the call return 0.
        unsafe { SendMessageW(self.hwnd(), message, Some(WPARAM(wparam)), Some(LPARAM(lparam))).0 }
    }

    /// The kind of button this is (`BS_*`), if it is one.
    fn button_type(self) -> Option<i32> {
        // SAFETY: plain values; a handle that is not a window makes the call return 0.
        let style = unsafe { get_window_long(self.hwnd(), GWL_STYLE) } as i32;
        (self.class_name() == "Button").then_some(style & BS_TYPEMASK)
    }

    fn class_name(self) -> String {
        let mut buffer = [0u16; 64];
        // SAFETY: the buffer is passed with its length.
        let length = unsafe { GetClassNameW(self.hwnd(), &mut buffer) };
        String::from_utf16_lossy(&buffer[..length.clamp(0, 64) as usize])
    }

    /// A control of a dialog; a window that does nothing when there is none.
    pub fn item(self, id: u16) -> Window {
        // SAFETY: plain values.
        Window(unsafe { GetDlgItem(Some(self.hwnd()), i32::from(id)) }.map_or(0, |control| control.0 as isize))
    }

    pub fn set_text(self, text: &str) {
        let text = wide(text);
        // SAFETY: `text` is NUL-terminated and outlives the call.
        let _ = unsafe { SetWindowTextW(self.hwnd(), PCWSTR(text.as_ptr())) };
    }

    pub fn text(self) -> String {
        // SAFETY: plain values.
        let length = unsafe { GetWindowTextLengthW(self.hwnd()) }.max(0) as usize;
        let mut buffer = vec![0u16; length + 1];
        // SAFETY: the buffer is passed with its length.
        let copied = unsafe { GetWindowTextW(self.hwnd(), &mut buffer) }.clamp(0, length as i32) as usize;
        String::from_utf16_lossy(&buffer[..copied])
    }

    /// Ends a modal dialog with a result.
    pub fn end(self, result: u16) {
        // SAFETY: plain values.
        let _ = unsafe { EndDialog(self.hwnd(), result as isize) };
    }

    pub fn set_checked(self, id: u16, checked: bool) {
        // SAFETY: plain values.
        let _ =
            unsafe { CheckDlgButton(self.hwnd(), i32::from(id), if checked { BST_CHECKED } else { BST_UNCHECKED }) };
    }

    pub fn checked(self, id: u16) -> bool {
        // SAFETY: plain values.
        unsafe { IsDlgButtonChecked(self.hwnd(), i32::from(id)) == BST_CHECKED.0 }
    }

    pub fn enable(self, enabled: bool) {
        // SAFETY: plain values.
        let _ = unsafe { EnableWindow(self.hwnd(), enabled) };
    }

    /// Shows or hides the window; a hidden control keeps its state.
    pub fn show(self, visible: bool) {
        // SAFETY: plain values.
        let _ = unsafe { ShowWindow(self.hwnd(), if visible { SW_SHOW } else { SW_HIDE }) };
    }

    pub fn focus(self) {
        // SAFETY: plain values.
        let _ = unsafe { SetFocus(Some(self.hwnd())) };
    }

    /// Asks for the whole window to be painted again.
    pub fn invalidate(self) {
        // SAFETY: no rectangle is passed.
        let _ = unsafe { InvalidateRect(Some(self.hwnd()), None, true) };
    }

    /// Centers a dialog on its parent, or on the desktop.
    pub fn center_on_parent(self) {
        let (mut own, mut outer) = (RECT::default(), RECT::default());
        // SAFETY: both rectangles are locals that outlive the calls.
        unsafe {
            let parent = GetParent(self.hwnd()).unwrap_or_else(|_| GetDesktopWindow());
            if GetWindowRect(self.hwnd(), &mut own).is_err() || GetWindowRect(parent, &mut outer).is_err() {
                return;
            }
            let x = outer.left + (outer.right - outer.left - (own.right - own.left)) / 2;
            let y = outer.top + (outer.bottom - outer.top - (own.bottom - own.top)) / 2;
            let _ = SetWindowPos(self.hwnd(), None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        }
    }

    // --- sliders ---

    pub fn set_slider_range(self, min: i32, max: i32) {
        self.send(TBM_SETRANGE, 1, ((max as u16 as isize) << 16) | min as u16 as isize);
    }

    pub fn set_slider_ticks(self, every: i32) {
        self.send(TBM_SETTICFREQ, every as usize, 0);
    }

    pub fn set_slider(self, position: i32) {
        self.send(TBM_SETPOS, 1, position as isize);
    }

    pub fn slider(self) -> i32 {
        self.send(TBM_GETPOS, 0, 0) as i32
    }

    /// What an arrow key (`line`) and a Page key (`page`) move the slider by.
    pub fn set_slider_steps(self, line: i32, page: i32) {
        self.send(TBM_SETLINESIZE, 0, line as isize);
        self.send(TBM_SETPAGESIZE, 0, page as isize);
    }

    /// Gives a screen reader `text` as the control's value, in place of the
    /// one the control reports itself: a slider's raw position (the
    /// maintainer's request of 2026-12-02: "50 %", never "100" for 1.0x).
    /// Dynamic Annotation of the MSAA value, which NVDA and JAWS read; the
    /// annotations of a dialog's controls are cleared when it is destroyed.
    pub fn set_accessible_value(self, text: &str) {
        let text = wide(text);
        // SAFETY: COM is initialized on this thread (`init_com`); the string
        // is NUL-terminated and outlives the call, which copies it.
        unsafe {
            let services: windows::core::Result<IAccPropServices> =
                CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER);
            let Ok(services) = services else { return };
            let annotated = services.SetHwndPropStr(
                self.hwnd(),
                OBJID_CLIENT.0 as u32,
                CHILDID_SELF,
                PROPID_ACC_VALUE,
                PCWSTR(text.as_ptr()),
            );
            // The slider told the screen reader its value changed before it
            // told the dialog, which only now has the new text
            if annotated.is_ok() {
                NotifyWinEvent(EVENT_OBJECT_VALUECHANGE, self.hwnd(), OBJID_CLIENT.0, CHILDID_SELF as i32);
            }
        }
    }

    /// Takes the values `set_accessible_value` gave away from a dialog's
    /// controls.
    fn clear_accessible_values(self) {
        /// SAFETY: called by `EnumChildWindows` with a child window, on the
        /// thread `init_com` initialized COM on.
        unsafe extern "system" fn clear(child: HWND, services: LPARAM) -> BOOL {
            // SAFETY: `services` is the reference passed below, alive for the
            // whole enumeration.
            let services = unsafe { &*(services.0 as *const IAccPropServices) };
            // SAFETY: a window handle and a slice of one GUID.
            let _ = unsafe { services.ClearHwndProps(child, OBJID_CLIENT.0 as u32, CHILDID_SELF, &[PROPID_ACC_VALUE]) };
            true.into()
        }
        // SAFETY: as in `set_accessible_value`; the reference outlives the
        // enumeration, which calls `clear` before it returns.
        unsafe {
            let services: windows::core::Result<IAccPropServices> =
                CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER);
            if let Ok(services) = services {
                let _ = EnumChildWindows(Some(self.hwnd()), Some(clear), LPARAM(&services as *const _ as isize));
            }
        }
    }

    // --- combo boxes ---

    pub fn add_choice(self, text: &str) {
        let text = wide(text);
        self.send(CB_ADDSTRING, 0, text.as_ptr() as isize);
    }

    pub fn choose(self, index: usize) {
        self.send(CB_SETCURSEL, index, 0);
    }

    pub fn choice(self) -> Option<usize> {
        usize::try_from(self.send(CB_GETCURSEL, 0, 0)).ok()
    }

    // --- list views (report mode) ---

    /// Whole-row selection, flicker-free drawing, and grid lines or none.
    pub fn set_list_style(self, grid: bool) {
        let style = LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | if grid { LVS_EX_GRIDLINES } else { 0 };
        self.send(LVM_SETEXTENDEDLISTVIEWSTYLE, 0, style as isize);
    }

    /// Replaces the columns: each a title and a width in pixels.
    pub fn set_list_columns(self, columns: &[(String, i32)]) {
        while self.send(LVM_DELETECOLUMN, 0, 0) != 0 {}
        for (index, (title, width)) in columns.iter().enumerate() {
            let mut title = wide(title);
            let column = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH | LVCF_SUBITEM,
                pszText: PWSTR(title.as_mut_ptr()),
                cx: *width,
                iSubItem: index as i32,
                ..Default::default()
            };
            self.send(LVM_INSERTCOLUMNW, index, &raw const column as isize);
        }
    }

    /// Replaces the rows: each the texts of its columns.
    pub fn set_list_rows(self, rows: &[Vec<String>]) {
        self.send(LVM_DELETEALLITEMS, 0, 0);
        for (row, cells) in rows.iter().enumerate() {
            for (column, cell) in cells.iter().enumerate() {
                let mut text = wide(cell);
                let item = LVITEMW {
                    mask: LVIF_TEXT,
                    iItem: row as i32,
                    iSubItem: column as i32,
                    pszText: PWSTR(text.as_mut_ptr()),
                    ..Default::default()
                };
                let message = if column == 0 { LVM_INSERTITEMW } else { LVM_SETITEMTEXTW };
                self.send(message, row, &raw const item as isize);
            }
        }
    }

    /// Selects a row, gives it the list's focus and scrolls it into view.
    pub fn select_list_row(self, row: usize) {
        let state = LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0);
        let item = LVITEMW { state, stateMask: state, ..Default::default() };
        self.send(LVM_SETITEMSTATE, row, &raw const item as isize);
        self.send(LVM_ENSUREVISIBLE, row, 0);
    }

    pub fn selected_list_row(self) -> Option<usize> {
        usize::try_from(self.send(LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize)).ok()
    }

    /// From now on the list's header writes in the colour of the list's text.
    pub fn color_header_as_list(self) {
        // SAFETY: a window procedure for a window of this thread, which lives as long as the program.
        let own = unsafe { set_window_long(self.hwnd(), GWLP_WNDPROC, list_with_header as *const () as _) };
        LIST_PROCEDURE.store(own as isize, Ordering::Relaxed);
    }

    /// The colours of the text and behind it, or without any the system's.
    pub fn set_list_colors(self, colors: Option<(u32, u32)>) {
        // SAFETY: plain values.
        let (text, back) =
            colors.unwrap_or_else(|| unsafe { (GetSysColor(COLOR_WINDOWTEXT), GetSysColor(COLOR_WINDOW)) });
        self.send(LVM_SETBKCOLOR, 0, back as isize);
        self.send(LVM_SETTEXTBKCOLOR, 0, back as isize);
        self.send(LVM_SETTEXTCOLOR, 0, text as isize);
        self.invalidate();
    }

    // --- dark mode ---

    /// A dark or light title bar.
    pub fn set_dark_title_bar(self, dark: bool) {
        let dark = BOOL::from(dark);
        // The attribute is 20 since Windows 10 2004 and was 19 before it.
        for attribute in [20, 19] {
            // SAFETY: the value is a local BOOL, passed with its size.
            let set = unsafe {
                DwmSetWindowAttribute(self.hwnd(), DWMWINDOWATTRIBUTE(attribute), (&raw const dark).cast(), 4)
            };
            if set.is_ok() {
                break;
            }
        }
    }

    /// The dark or the default theme for every control of a dialog. Windows
    /// has the dark looks of its controls under several names, and none for a
    /// group box, which is therefore drawn without a theme: its title then
    /// takes the colours the dialog gives it.
    pub fn set_dark_controls(self, dark: bool) {
        /// SAFETY: called by `EnumChildWindows` with a child window.
        unsafe extern "system" fn theme(child: HWND, dark: LPARAM) -> BOOL {
            let window = Window(child.0 as isize);
            let default = PCWSTR::null();
            let (name, classes) = match window.class_name().as_str() {
                _ if dark.0 == 0 => (default, default),
                "ComboBox" | "Edit" => (w!("DarkMode_CFD"), default),
                "SysHeader32" => (w!("DarkMode_ItemsView"), default),
                // Two empty names take the theme off
                "Button" if window.button_type() == Some(BS_GROUPBOX) => (w!(""), w!("")),
                _ => (w!("DarkMode_Explorer"), default),
            };
            // SAFETY: static strings or null.
            let _ = unsafe { SetWindowTheme(child, name, classes) };
            true.into()
        }
        // SAFETY: the callback only uses its arguments.
        let _ = unsafe { EnumChildWindows(Some(self.hwnd()), Some(theme), LPARAM(dark as isize)) };
    }
}

impl Dc {
    pub fn set_colors(self, text: u32, back: u32) {
        let dc = HDC(self.0 as *mut c_void);
        // SAFETY: plain values; a handle that is not a device context makes the calls fail.
        unsafe {
            SetTextColor(dc, COLORREF(text));
            SetBkColor(dc, COLORREF(back));
        }
    }
}

impl Brush {
    /// A brush of one colour. Never freed: make it once.
    pub fn solid(color: u32) -> Brush {
        // SAFETY: plain values.
        Brush(unsafe { CreateSolidBrush(COLORREF(color)) }.0 as isize)
    }
}

/// A string of the string table of the thread's UI language, or "" when it is missing.
pub fn string(id: u16) -> String {
    let mut buffer = [0u16; 512];
    // SAFETY: the buffer is passed with its length.
    let length = unsafe { LoadStringW(Some(module()), u32::from(id), PWSTR(buffer.as_mut_ptr()), 512) };
    String::from_utf16_lossy(&buffer[..length.clamp(0, 512) as usize])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Warning,
    Error,
}

/// A message box with an OK button.
pub fn message_box(owner: Window, text: &str, title: &str, icon: Icon) {
    let (text, title) = (wide(text), wide(title));
    let icon = if icon == Icon::Error { MB_ICONERROR } else { MB_ICONWARNING };
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe { MessageBoxW(Some(owner.hwnd()), PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), MB_OK | icon) };
}

/// A question with the buttons Yes and No, of which No is chosen at first; false for No.
pub fn ask(owner: Window, text: &str, title: &str) -> bool {
    let (text, title) = (wide(text), wide(title));
    let style = MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2;
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe { MessageBoxW(Some(owner.hwnd()), PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), style) != IDNO }
}

/// Initializes COM on the thread of the dialogs for as long as the program
/// runs: the sliders give their values to screen readers through it
/// ([`Window::set_accessible_value`]).
pub fn init_com() {
    // SAFETY: no arguments but the model; a failure leaves the sliders their
    // own values.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

/// Registers the control classes the dialogs use.
pub fn init_common_controls() {
    let classes = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_BAR_CLASSES | ICC_STANDARD_CLASSES,
    };
    // SAFETY: the structure is a local with its size set.
    let _ = unsafe { InitCommonControlsEx(&classes) };
}

/// Whether Windows's apps are set to the dark theme.
pub fn apps_use_dark_theme() -> bool {
    let (mut light, mut size) = (1u32, 4u32);
    // SAFETY: static strings; the value is a local DWORD passed with its size.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&raw mut size),
        )
    };
    status.is_ok() && light == 0
}

/// Whether a high contrast theme is on.
pub fn high_contrast() -> bool {
    let mut contrast = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    // SAFETY: the structure is a local with its size set, passed with it.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            Default::default(),
        )
    };
    read.is_ok() && contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
}

/// The language id of Windows's display language.
pub fn display_language() -> u16 {
    // SAFETY: no arguments.
    unsafe { GetUserDefaultUILanguage() }
}

/// Makes the resource loader of this thread read the string table of a
/// language, whether or not Windows has that language installed.
pub fn set_thread_language(id: u16) {
    // SAFETY: plain values.
    unsafe { SetThreadUILanguage(id) };
}

/// A SAPI5 voice token: its id (a registry path) and its `Language` value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceToken {
    pub id: String,
    pub language: Option<String>,
    /// The Laprdus voice of a Laprdus token.
    pub voice_id: Option<String>,
}

/// Speaks a text through SAPI5 and waits until it is spoken. `pick` chooses
/// the voice among the installed tokens; without a choice SAPI's default
/// voice speaks.
pub fn speak(text: &str, pick: &dyn Fn(&[VoiceToken]) -> Option<usize>) {
    let text = wide(text);
    // SAFETY: COM is initialized on this thread for as long as the objects
    // live: the closure drops them all before `CoUninitialize`. Every string
    // passed in is NUL-terminated and outlives its call; every string COM
    // returns is taken over by `take_string` exactly once.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let _ = (|| -> windows::core::Result<()> {
            let voice: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_ALL)?;
            let mut tokens: Vec<(VoiceToken, ISpObjectToken)> = Vec::new();
            let category: windows::core::Result<ISpObjectTokenCategory> =
                CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL);
            if let Ok(category) = category
                && category.SetId(w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech\\Voices"), false).is_ok()
                && let Ok(list) = category.EnumTokens(PCWSTR::null(), PCWSTR::null())
            {
                loop {
                    let mut token = None;
                    let _ = list.Next(1, &mut token, None);
                    let Some(token) = token else { break };
                    if let Ok(id) = token.GetId() {
                        let language = token.GetStringValue(w!("Language")).ok().map(|text| take_string(text));
                        let voice_id = token.GetStringValue(w!("VoiceId")).ok().map(|text| take_string(text));
                        tokens.push((VoiceToken { id: take_string(id), language, voice_id }, token));
                    }
                }
            }
            let described: Vec<VoiceToken> = tokens.iter().map(|(description, _)| description.clone()).collect();
            if let Some((_, token)) = pick(&described).and_then(|index| tokens.get(index)) {
                let _ = voice.SetVoice(token);
            }
            voice.Speak(PCWSTR(text.as_ptr()), SPF_ASYNC.0 as u32, None)?;
            voice.WaitUntilDone(u32::MAX)
        })();
        if initialized {
            CoUninitialize();
        }
    }
}

//! Dark mode of Windows 10 and 11: a dark title bar, the dark themes of the
//! common controls, and dark colours where a dialog paints for its controls.

use crate::win32::{self, Brush, ColorOf, Dc, Reply, Window};
use std::cell::Cell;
use std::sync::OnceLock;

// Colours as COLORREF (0x00BBGGRR); all three are greys.
pub const BACKGROUND: u32 = 0x0020_2020;
pub const CONTROL: u32 = 0x002D_2D2D;
pub const TEXT: u32 = 0x00FF_FFFF;

/// Whether a dialog is shown dark: the choice of Windows, and Windows's again
/// when it is switched while the dialog is open. A high contrast theme has
/// colours of its own, chosen by the user, which nothing may replace.
pub struct Theme(Cell<bool>);

impl Theme {
    pub fn of_windows() -> Theme {
        Theme(Cell::new(Self::wanted()))
    }

    fn wanted() -> bool {
        win32::apps_use_dark_theme() && !win32::high_contrast()
    }

    pub fn is_dark(&self) -> bool {
        self.0.get()
    }

    /// Dresses a dialog that is about to be shown.
    pub fn show(&self, dialog: Window) {
        if self.is_dark() {
            Self::apply(dialog, true);
        }
    }

    /// Dresses the dialog again if the setting that changed was the theme;
    /// true when it was.
    pub fn follow(&self, dialog: Window) -> bool {
        let dark = Self::wanted();
        let switched = self.0.replace(dark) != dark;
        if switched {
            Self::apply(dialog, dark);
        }
        switched
    }

    fn apply(dialog: Window, dark: bool) {
        dialog.set_dark_title_bar(dark);
        dialog.set_dark_controls(dark);
        dialog.invalidate();
    }

    /// The answer to a dialog's `Event::Color`: dark colours in dark mode, the
    /// system's otherwise.
    pub fn color(&self, of: ColorOf, dc: Dc) -> Reply {
        static BACKGROUND_BRUSH: OnceLock<Brush> = OnceLock::new();
        static CONTROL_BRUSH: OnceLock<Brush> = OnceLock::new();
        if !self.is_dark() {
            return Reply::Unhandled;
        }
        Reply::Brush(match of {
            ColorOf::Static | ColorOf::Button => {
                dc.set_colors(TEXT, BACKGROUND);
                *BACKGROUND_BRUSH.get_or_init(|| Brush::solid(BACKGROUND))
            }
            // The list of a combo box is a list box
            ColorOf::Edit | ColorOf::ListBox => {
                dc.set_colors(TEXT, CONTROL);
                *CONTROL_BRUSH.get_or_init(|| Brush::solid(CONTROL))
            }
            ColorOf::Dialog => *BACKGROUND_BRUSH.get_or_init(|| Brush::solid(BACKGROUND)),
        })
    }
}

//! The dictionary editor: a list of the entries of one of the four
//! dictionaries, for every language or for one (2026-12-01), with Add, Edit,
//! Duplicate and Delete, and the two dialogs that edit one entry (a
//! replacement, or an entry of the accent lexicon). Changes are saved when
//! the dictionary type or language changes and when the dialog closes; where
//! they cannot be, the user is asked whether to go on without them.

use crate::dark_mode::{self, Theme};
use crate::dictionary::{self, Entry, Kind, accent_languages};
use crate::ids::*;
use crate::text::{insert, set_texts};
use crate::win32::{self, CBN_SELCHANGE, Dialog, Event, IDCANCEL, IDOK, Icon, ListEvent, Reply, Window};
use laprdus::language::Language;
use std::cell::{Cell, RefCell};

const DIALOG_TEXTS: [(u16, u16); 7] = [
    (IDC_DICT_TYPE_LABEL, IDS_DICT_TYPE_LABEL),
    (IDC_DICT_LANG_LABEL, IDS_DICT_LANG_LABEL),
    (IDC_DICT_ADD, IDS_DICT_ADD),
    (IDC_DICT_EDIT, IDS_DICT_EDIT),
    (IDC_DICT_DUPLICATE, IDS_DICT_DUPLICATE),
    (IDC_DICT_DELETE, IDS_DICT_DELETE),
    (IDC_DICT_CLOSE, IDS_DICT_CLOSE),
];
const TYPE_NAMES: [u16; 4] = [IDS_DICT_TYPE_MAIN, IDS_DICT_TYPE_SPELLING, IDS_DICT_TYPE_EMOJI, IDS_DICT_TYPE_ACCENTS];

// The list's columns: title and width in pixels.
const REPLACEMENT_COLUMNS: [(u16, i32); 5] = [
    (IDS_DICT_COL_ORIGINAL, 120),
    (IDS_DICT_COL_REPLACEMENT, 120),
    (IDS_DICT_COL_CASE, 100),
    (IDS_DICT_COL_WHOLE_WORD, 80),
    (IDS_DICT_COL_COMMENT, 150),
];
const ACCENT_COLUMNS: [(u16, i32); 4] =
    [(IDS_DICT_COL_ENTRY, 160), (IDS_DICT_COL_KIND, 60), (IDS_DICT_COL_LANGUAGE, 80), (IDS_DICT_COL_COMMENT, 150)];

/// The name of a language in the interface's language.
fn language_name(language: Language) -> u16 {
    match language {
        Language::Croatian => IDS_ACCENT_LANG_HR,
        Language::Serbian => IDS_ACCENT_LANG_SR,
        Language::Bosnian => IDS_ACCENT_LANG_BS,
        Language::Slovenian => IDS_ACCENT_LANG_SL,
        Language::Polish => IDS_ACCENT_LANG_PL,
        Language::Spanish => IDS_ACCENT_LANG_ES,
        // One set of dictionary files for the three accents
        Language::EnglishUs | Language::EnglishGb | Language::EnglishAu => IDS_ACCENT_LANG_EN,
    }
}

/// The languages of the combo boxes: every language (`None`), then the
/// engine's, each with dictionary files of its own (English once: its three
/// accents share `user_en.json`, `accents_en.json`).
fn languages() -> impl Iterator<Item = Option<Language>> {
    std::iter::once(None).chain(Language::DICTIONARIES.map(Some))
}

/// The language code of an entry in the file of `language`: the entry's own
/// where it names a language of that file (an English entry for one accent,
/// "en_gb", in `accents_en.json`), else the file's.
fn code_in_file(language: Language, entry: &str) -> String {
    match Language::parse(entry) {
        Some(own) if !entry.is_empty() && own.dictionary_code() == language.dictionary_code() => entry.to_owned(),
        _ => language.dictionary_code().to_owned(),
    }
}

/// The name of a combo box's language: "All languages", "Croatian" ...
fn language_choice(language: Option<Language>) -> String {
    win32::string(language.map_or(IDS_ACCENT_LANG_ALL, language_name))
}

const REPLACEMENT_TEXTS: [(u16, u16); 7] = [
    (IDC_ENTRY_ORIGINAL_LABEL, IDS_ENTRY_ORIGINAL_LABEL),
    (IDC_ENTRY_REPLACEMENT_LABEL, IDS_ENTRY_REPLACEMENT_LABEL),
    (IDC_ENTRY_COMMENT_LABEL, IDS_ENTRY_COMMENT_LABEL),
    (IDC_ENTRY_CASE_SENSITIVE, IDS_ENTRY_CASE_SENSITIVE),
    (IDC_ENTRY_WHOLE_WORD, IDS_ENTRY_WHOLE_WORD),
    (IDOK, IDS_OK),
    (IDCANCEL, IDS_CANCEL),
];
const ACCENT_TEXTS: [(u16, u16); 7] = [
    (IDC_ACCENT_ENTRY_LABEL, IDS_ACCENT_ENTRY_LABEL),
    (IDC_ACCENT_KIND_LABEL, IDS_ACCENT_KIND_LABEL),
    (IDC_ACCENT_LANG_LABEL, IDS_ACCENT_LANG_LABEL),
    (IDC_ACCENT_COMMENT_LABEL, IDS_ENTRY_COMMENT_LABEL),
    (IDC_ACCENT_HELP, IDS_ACCENT_HELP),
    (IDOK, IDS_OK),
    (IDCANCEL, IDS_CANCEL),
];

/// The name of an accent entry's language; a code the engine does not know
/// (a hand-edited file) is shown as itself.
fn accent_language_name(code: &str) -> String {
    match languages().find(|language| language.map_or("", Language::dictionary_code) == code) {
        Some(language) => language_choice(language),
        None => code.to_owned(),
    }
}

fn warn(owner: Window, text: &str) {
    win32::message_box(owner, text, &win32::string(IDS_ERROR_TITLE), Icon::Warning);
}

/// Says that a dictionary's file cannot be read, and so not edited here.
fn warn_of_unreadable(owner: Window, kind: Kind, language: Option<Language>) {
    warn(owner, &insert(&win32::string(IDS_ERROR_FILE_READ), &kind.file_name(language)));
}

/// Opens the dictionary editor over the settings dialog.
pub fn run(parent: Window) {
    let entries = dictionary::load(Kind::Main, None);
    if entries.is_none() {
        warn_of_unreadable(parent, Kind::Main, None);
    }
    let dialog = Dictionaries {
        kind: Cell::new(Kind::Main),
        language: Cell::new(None),
        readable: Cell::new(entries.is_some()),
        entries: RefCell::new(entries.unwrap_or_default()),
        modified: Cell::new(false),
        theme: Theme::of_windows(),
    };
    win32::run_dialog(IDD_DICTIONARY_DIALOG, Some(parent), &dialog);
}

struct Dictionaries {
    kind: Cell<Kind>,
    /// The dictionary's language: `None` is the file for every language.
    language: Cell<Option<Language>>,
    entries: RefCell<Vec<Entry>>,
    /// Whether the dictionary's file could be read. One that could not is
    /// shown empty, and nothing can be added to it: saving would write over
    /// what the user has in it.
    readable: Cell<bool>,
    modified: Cell<bool>,
    theme: Theme,
}

impl Dictionaries {
    fn accents(&self) -> bool {
        self.kind.get() == Kind::Accents
    }

    /// The colours of the list, which has no message of its own to ask for
    /// them. Its grid lines are always light, so a dark list goes without.
    fn color_list(&self, dialog: Window) {
        let dark = self.theme.is_dark();
        let list = dialog.item(IDC_DICT_LISTVIEW);
        list.set_list_style(!dark);
        list.set_list_colors(dark.then_some((dark_mode::TEXT, dark_mode::CONTROL)));
    }

    /// The list's columns, which depend on the dictionary, its rows, the
    /// first row selected, and the buttons that need a selection.
    fn show_entries(&self, dialog: Window) {
        let list = dialog.item(IDC_DICT_LISTVIEW);
        let columns: &[(u16, i32)] = if self.accents() { &ACCENT_COLUMNS } else { &REPLACEMENT_COLUMNS };
        let columns: Vec<_> = columns.iter().map(|&(title, width)| (win32::string(title), width)).collect();
        list.set_list_columns(&columns);
        self.show_rows(dialog);
        if !self.entries.borrow().is_empty() {
            list.select_list_row(0);
        }
        self.update_buttons(dialog);
    }

    fn show_rows(&self, dialog: Window) {
        let (yes, no) = (win32::string(IDS_YES), win32::string(IDS_NO));
        let yes_no = |value: bool| if value { yes.clone() } else { no.clone() };
        let (word, verb) = (win32::string(IDS_ACCENT_KIND_WORD), win32::string(IDS_ACCENT_KIND_VERB));
        let accents = self.accents();
        let row = |entry: &Entry| {
            let (text, comment) = (entry.grapheme.clone(), entry.comment.clone());
            if accents {
                let kind = if entry.verb { verb.clone() } else { word.clone() };
                vec![text, kind, accent_language_name(&entry.language), comment]
            } else {
                vec![text, entry.phoneme.clone(), yes_no(entry.case_sensitive), yes_no(entry.whole_word), comment]
            }
        };
        // The list notifies the dialog while it is filled: the entries are
        // not borrowed then.
        let rows: Vec<Vec<String>> = self.entries.borrow().iter().map(row).collect();
        dialog.item(IDC_DICT_LISTVIEW).set_list_rows(&rows);
    }

    /// Edit, Duplicate and Delete need a selected entry, Add a file that can
    /// be written.
    fn update_buttons(&self, dialog: Window) {
        dialog.item(IDC_DICT_ADD).enable(self.readable.get());
        let selected = dialog.item(IDC_DICT_LISTVIEW).selected_list_row().is_some();
        for button in [IDC_DICT_EDIT, IDC_DICT_DUPLICATE, IDC_DICT_DELETE] {
            dialog.item(button).enable(selected);
        }
    }

    /// The selected entry's index.
    fn selected(&self, dialog: Window) -> Option<usize> {
        let index = dialog.item(IDC_DICT_LISTVIEW).selected_list_row()?;
        (index < self.entries.borrow().len()).then_some(index)
    }

    /// Shows the changed entries with one of them selected and focused.
    fn changed(&self, dialog: Window, select: Option<usize>) {
        self.modified.set(true);
        self.show_rows(dialog);
        self.select(dialog, select);
        self.update_buttons(dialog);
    }

    /// Puts the focus back on the list, on a row when there is one.
    fn select(&self, dialog: Window, row: Option<usize>) {
        let list = dialog.item(IDC_DICT_LISTVIEW);
        if let Some(row) = row {
            list.select_list_row(row);
        }
        list.focus();
    }

    /// Saves the changes; false when that failed and the user stays with them. Until
    /// 2026-12-29 they were gone after the error message (ISSUES.md I-289).
    fn save_if_modified(&self, dialog: Window) -> bool {
        if !self.modified.get() {
            return true;
        }
        let entries = self.entries.borrow().clone();
        if dictionary::save(self.kind.get(), self.language.get(), &entries) {
            self.modified.set(false);
            return true;
        }
        let question = win32::string(IDS_ERROR_FILE_WRITE) + " " + &win32::string(IDS_ERROR_NOT_SAVED);
        win32::ask(dialog, &question, &win32::string(IDS_ERROR_TITLE))
    }

    /// Reads the file of the chosen dictionary and language and shows it.
    fn show_dictionary(&self, dialog: Window) {
        let (kind, language) = (self.kind.get(), self.language.get());
        let entries = dictionary::load(kind, language);
        let readable = entries.is_some();
        self.readable.set(readable);
        self.entries.replace(entries.unwrap_or_default());
        self.modified.set(false);
        self.show_entries(dialog);
        if !readable {
            warn_of_unreadable(dialog, kind, language);
        }
    }

    fn type_changed(&self, dialog: Window) {
        if !self.save_if_modified(dialog) {
            // Back to the dictionary that is shown
            let shown = Kind::ALL.iter().position(|&kind| kind == self.kind.get());
            return dialog.item(IDC_DICT_TYPE_COMBO).choose(shown.unwrap_or_default());
        }
        let chosen = dialog.item(IDC_DICT_TYPE_COMBO).choice().and_then(|index| Kind::ALL.get(index).copied());
        let Some(kind) = chosen else { return };
        self.kind.set(kind);
        self.show_dictionary(dialog);
    }

    /// Another language's file of the same dictionary.
    fn language_changed(&self, dialog: Window) {
        if !self.save_if_modified(dialog) {
            let shown = languages().position(|language| language == self.language.get());
            return dialog.item(IDC_DICT_LANG_COMBO).choose(shown.unwrap_or_default());
        }
        let chosen = dialog.item(IDC_DICT_LANG_COMBO).choice().and_then(|index| languages().nth(index));
        let Some(language) = chosen else { return };
        self.language.set(language);
        self.show_dictionary(dialog);
    }

    fn add(&self, dialog: Window) {
        let before = self.selected(dialog);
        match edit_entry(dialog, self.accents(), None, self.language.get()) {
            Some(entry) => {
                self.entries.borrow_mut().push(entry);
                self.changed(dialog, Some(self.entries.borrow().len() - 1));
            }
            // Cancelled: back to the entry that was selected
            None => self.select(dialog, before),
        }
    }

    fn edit(&self, dialog: Window) {
        let Some(index) = self.selected(dialog) else { return };
        let current = self.entries.borrow()[index].clone();
        if let Some(entry) = edit_entry(dialog, self.accents(), Some(current), self.language.get()) {
            if let Some(slot) = self.entries.borrow_mut().get_mut(index) {
                *slot = entry;
            }
            self.modified.set(true);
            self.show_rows(dialog);
        }
        // The edited entry stays selected, whether OK or Cancel
        self.select(dialog, Some(index));
    }

    fn duplicate(&self, dialog: Window) {
        let Some(index) = self.selected(dialog) else { return };
        let mut copy = self.entries.borrow()[index].clone();
        // An accent entry is kept as it is: the suffix would make it a
        // different, unaccented word.
        if !self.accents() {
            copy.grapheme += &win32::string(IDS_DUPLICATE_SUFFIX);
        }
        self.entries.borrow_mut().push(copy);
        self.changed(dialog, Some(self.entries.borrow().len() - 1));
    }

    fn delete(&self, dialog: Window) {
        let Some(index) = self.selected(dialog) else { return };
        self.entries.borrow_mut().remove(index);
        // The next entry takes the selection, else the previous one
        let left = self.entries.borrow().len();
        self.changed(dialog, left.checked_sub(1).map(|last| index.min(last)));
    }
}

impl Dialog for Dictionaries {
    fn event(&self, dialog: Window, event: Event) -> Reply {
        match event {
            Event::Init => {
                dialog.set_text(&win32::string(IDS_DICT_DIALOG_TITLE));
                set_texts(dialog, &DIALOG_TEXTS);
                let types = dialog.item(IDC_DICT_TYPE_COMBO);
                for name in TYPE_NAMES {
                    types.add_choice(&win32::string(name));
                }
                types.choose(0);
                let chosen_languages = dialog.item(IDC_DICT_LANG_COMBO);
                for language in languages() {
                    chosen_languages.add_choice(&language_choice(language));
                }
                chosen_languages.choose(0);
                dialog.item(IDC_DICT_LISTVIEW).color_header_as_list();
                self.color_list(dialog);
                self.show_entries(dialog);
                self.theme.show(dialog);
                dialog.center_on_parent();
            }
            Event::Command { id: IDC_DICT_TYPE_COMBO, code } => {
                if code == CBN_SELCHANGE {
                    self.type_changed(dialog);
                }
            }
            Event::Command { id: IDC_DICT_LANG_COMBO, code } => {
                if code == CBN_SELCHANGE {
                    self.language_changed(dialog);
                }
            }
            Event::Command { id: IDC_DICT_ADD, .. } => self.add(dialog),
            Event::Command { id: IDC_DICT_EDIT, .. } => self.edit(dialog),
            Event::Command { id: IDC_DICT_DUPLICATE, .. } => self.duplicate(dialog),
            Event::Command { id: IDC_DICT_DELETE, .. } => self.delete(dialog),
            Event::Command { id: IDCANCEL | IDC_DICT_CLOSE, .. } | Event::Close => {
                if self.save_if_modified(dialog) {
                    dialog.end(IDOK);
                }
            }
            Event::List { id: IDC_DICT_LISTVIEW, what } => match what {
                ListEvent::ItemChanged => self.update_buttons(dialog),
                ListEvent::DoubleClick => self.edit(dialog),
                ListEvent::Draw if self.theme.is_dark() => {
                    return Reply::ListColors { text: dark_mode::TEXT, back: dark_mode::CONTROL };
                }
                ListEvent::Draw => return Reply::Unhandled,
            },
            Event::Color { of, dc } => return self.theme.color(of, dc),
            Event::SettingChange => {
                self.theme.follow(dialog);
                // Also when dark stays what it was: the system's own colours
                // are others with and without high contrast.
                self.color_list(dialog);
            }
            _ => return Reply::Unhandled,
        }
        Reply::Handled
    }
}

/// Opens the editor of one entry, of a replacement dictionary or of the
/// accent lexicon; the entry when the user pressed OK. In an accent file of
/// one language (`file_language`) the entry is of that language.
fn edit_entry(parent: Window, accent: bool, existing: Option<Entry>, file_language: Option<Language>) -> Option<Entry> {
    let editor = EntryEditor {
        accent,
        file_language,
        edit: existing.is_some(),
        entry: RefCell::new(existing.unwrap_or_default()),
        theme: Theme::of_windows(),
    };
    let template = if accent { IDD_ACCENT_ENTRY_DIALOG } else { IDD_DICT_ENTRY_DIALOG };
    (win32::run_dialog(template, Some(parent), &editor) == IDOK as isize).then(|| editor.entry.into_inner())
}

struct EntryEditor {
    accent: bool,
    /// The language of the accent file being edited, which its entries are
    /// of; `None` for the file for every language.
    file_language: Option<Language>,
    /// Editing an entry, not adding one: the title says which.
    edit: bool,
    entry: RefCell<Entry>,
    theme: Theme,
}

impl EntryEditor {
    fn init(&self, dialog: Window) {
        let entry = self.entry.borrow().clone();
        if !self.accent {
            let title = if self.edit { IDS_ENTRY_DIALOG_TITLE_EDIT } else { IDS_ENTRY_DIALOG_TITLE_ADD };
            dialog.set_text(&win32::string(title));
            set_texts(dialog, &REPLACEMENT_TEXTS);
            dialog.item(IDC_ENTRY_ORIGINAL_EDIT).set_text(&entry.grapheme);
            dialog.item(IDC_ENTRY_REPLACEMENT_EDIT).set_text(&entry.phoneme);
            dialog.item(IDC_ENTRY_COMMENT_EDIT).set_text(&entry.comment);
            dialog.set_checked(IDC_ENTRY_CASE_SENSITIVE, entry.case_sensitive);
            dialog.set_checked(IDC_ENTRY_WHOLE_WORD, entry.whole_word);
            return;
        }
        let title = if self.edit { IDS_ACCENT_DIALOG_TITLE_EDIT } else { IDS_ACCENT_DIALOG_TITLE_ADD };
        dialog.set_text(&win32::string(title));
        set_texts(dialog, &ACCENT_TEXTS);
        dialog.item(IDC_ACCENT_ENTRY_EDIT).set_text(&entry.grapheme);
        dialog.item(IDC_ACCENT_COMMENT_EDIT).set_text(&entry.comment);

        let kinds = dialog.item(IDC_ACCENT_KIND_COMBO);
        kinds.add_choice(&win32::string(IDS_ACCENT_KIND_WORD));
        kinds.add_choice(&win32::string(IDS_ACCENT_KIND_VERB));
        kinds.choose(usize::from(entry.verb));

        // All languages, then the engine's; a code the engine does not know
        // is one item more, shown as itself, so that OK keeps it and the
        // engine's check names it instead of the dialog silently saving "all
        // languages". In a file of one language the entry is of that
        // language: it is shown and cannot be changed.
        let combo = dialog.item(IDC_ACCENT_LANG_COMBO);
        for language in languages() {
            combo.add_choice(&language_choice(language));
        }
        let codes = accent_languages();
        let code =
            self.file_language.map_or(entry.language.clone(), |language| code_in_file(language, &entry.language));
        let known = codes.iter().position(|&known| known == code);
        if known.is_none() {
            combo.add_choice(&entry.language);
        }
        combo.choose(known.unwrap_or(codes.len()));
        combo.enable(self.file_language.is_none());
    }

    /// The entry of the controls, or None after telling the user what is
    /// wrong with it.
    fn collect(&self, dialog: Window) -> Option<Entry> {
        let mut entry = self.entry.borrow().clone(); // an unknown language code stays
        if !self.accent {
            entry.grapheme = dialog.item(IDC_ENTRY_ORIGINAL_EDIT).text();
            entry.phoneme = dialog.item(IDC_ENTRY_REPLACEMENT_EDIT).text();
            if entry.grapheme.is_empty() || entry.phoneme.is_empty() {
                warn(dialog, &win32::string(IDS_ERROR_INVALID_ENTRY));
                return None;
            }
            entry.comment = dialog.item(IDC_ENTRY_COMMENT_EDIT).text();
            entry.case_sensitive = dialog.checked(IDC_ENTRY_CASE_SENSITIVE);
            entry.whole_word = dialog.checked(IDC_ENTRY_WHOLE_WORD);
            return Some(entry);
        }
        let text = dialog.item(IDC_ACCENT_ENTRY_EDIT);
        entry.grapheme = text.text().trim_matches([' ', '\t', '\r', '\n']).to_owned();
        entry.verb = dialog.item(IDC_ACCENT_KIND_COMBO).choice() == Some(1);
        if let Some(language) = self.file_language {
            entry.language = code_in_file(language, &entry.language);
        } else if let Some(code) =
            dialog.item(IDC_ACCENT_LANG_COMBO).choice().and_then(|index| accent_languages().get(index).copied())
        {
            entry.language = code.to_owned();
        }
        entry.comment = dialog.item(IDC_ACCENT_COMMENT_EDIT).text();
        // The engine's reason quotes the whole entry
        let problem = if entry.grapheme.is_empty() {
            Some(win32::string(IDS_ERROR_ACCENT_EMPTY))
        } else {
            dictionary::accent_error(&entry).map(|reason| insert(&win32::string(IDS_ERROR_ACCENT_INVALID), &reason))
        };
        if let Some(problem) = problem {
            warn(dialog, &problem);
            text.focus();
            return None;
        }
        Some(entry)
    }
}

impl Dialog for EntryEditor {
    fn event(&self, dialog: Window, event: Event) -> Reply {
        match event {
            Event::Init => {
                self.init(dialog);
                self.theme.show(dialog);
                dialog.center_on_parent();
            }
            Event::Command { id: IDOK, .. } => {
                if let Some(entry) = self.collect(dialog) {
                    self.entry.replace(entry);
                    dialog.end(IDOK);
                }
            }
            Event::Command { id: IDCANCEL, .. } | Event::Close => dialog.end(IDCANCEL),
            Event::Color { of, dc } => return self.theme.color(of, dc),
            Event::SettingChange => {
                self.theme.follow(dialog);
            }
            _ => return Reply::Unhandled,
        }
        Reply::Handled
    }
}

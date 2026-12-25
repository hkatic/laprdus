//! What SAPI asks for: its list of fragments as stretches to speak.
//!
//! sapi.dll reads SSML and its own XML and gives the engine plain text in
//! fragments, each with what the markup around it asks for (`SPVSTATE`).

use laprdus::language::Language;
use laprdus::markup::{self, Emphasis, Style};
use windows::Win32::Media::Speech::{SPVA_Bookmark, SPVA_ParseUnknownTag, SPVA_Silence, SPVA_SpellOut, SPVTEXTFRAG};

/// The prosody of a fragment, as SAPI's XML set it (SAPI SDK, `SPVSTATE`):
/// `<rate>` adds `rate` (-10 to 10) to the voice's rate, `<volume>` is
/// `volume` per cent (0-100, 100 without a tag) of the voice's volume, and
/// `<pitch>` moves the pitch by `pitch` (-10 to 10 nominally; NVDA writes up
/// to 25), a semitone per two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prosody {
    pub rate: i32,
    pub volume: u32,
    pub pitch: i32,
}

impl Prosody {
    fn of(fragment: &SPVTEXTFRAG) -> Self {
        let state = &fragment.State;
        Self { rate: state.RateAdj, volume: state.Volume.min(100), pitch: state.PitchAdj.MiddleAdj }
    }
}

/// One stretch of what SAPI asked for.
#[derive(Debug, PartialEq)]
pub enum Run {
    Text {
        /// The text, cut where the emphasis, the language or the way its
        /// numbers are read changes: one sentence all the same.
        parts: Vec<(String, Style)>,
        spell: bool,
        prosody: Prosody,
    },
    Silence(u32),
    /// A bookmark's text, NUL-terminated.
    Bookmark(Vec<u16>),
}

const BLANKS: [char; 4] = [' ', '\t', '\r', '\n'];

fn is_blank(text: &str) -> bool {
    text.trim_matches(BLANKS).is_empty()
}

/// The fragment's text.
///
/// # Safety
/// `pTextStart` must be null or point to `ulTextLen` UTF-16 units.
unsafe fn text_of(fragment: &SPVTEXTFRAG) -> &[u16] {
    if fragment.pTextStart.is_null() {
        return &[];
    }
    // SAFETY: the caller's.
    unsafe { std::slice::from_raw_parts(fragment.pTextStart.0, fragment.ulTextLen as usize) }
}

/// The style and the text of a fragment, for what its state asks of the
/// words: `<emph>`, another language, and what `<context>` or `<say-as>` says
/// the text is. `document` is the language SAPI names for the text around it.
///
/// # Safety
/// `Context.pCategory` must be null or a NUL-terminated string.
unsafe fn styled(fragment: &SPVTEXTFRAG, text: String, document: u16) -> (String, Style) {
    let state = &fragment.State;
    let mut style = Style::DEFAULT;
    style.emphasis = match state.EmphAdj {
        0 => Emphasis::Normal,
        ..0 => Emphasis::Reduced,
        _ => Emphasis::Moderate,
    };
    // .NET names the system's language for every text, whatever voice the
    // user chose: only a language other than the document's is asked for.
    let named = Language::from_lcid(state.LangID);
    if named != Language::from_lcid(document) {
        style.language = named;
    }
    let category = &state.Context.pCategory;
    // SAFETY: the caller's.
    let category = match category.is_null() {
        true => String::new(),
        false => unsafe { category.to_string() }.unwrap_or_default().to_ascii_lowercase(),
    };
    if category == "number_digit" {
        style.digits = true;
    } else if let Some(format) = category.strip_prefix("date").and_then(|rest| rest.strip_prefix(['_', ':'])) {
        let bare = text.trim_matches(BLANKS);
        if let Some(date) = markup::date_text(bare, format) {
            return (text.replacen(bare, &date, 1), style);
        }
    }
    (text, style)
}

/// The fragments as runs. Consecutive fragments of the same kind and
/// prosody stay one run, so a sentence that SAPI cut at a tag is still
/// synthesized as one sentence; a fragment of blanks alone joins the run
/// before it whatever its prosody, and never decides one. A change of
/// prosody (NVDA's raised pitch for a capital letter, a `<rate>` stretch)
/// begins a run of its own. Text is trimmed (SAPI often adds trailing spaces
/// and line breaks) and runs with nothing left are dropped. A bookmark is a
/// run of its own and ends the text before it, so that its event is sent
/// where it stands in the audio. The text of a tag SAPI does not know is the
/// tag itself, and is not spoken.
///
/// # Safety
/// `fragment` must be null or the head of a valid fragment list.
pub unsafe fn runs_of(mut fragment: *const SPVTEXTFRAG) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    // The language of the first text
    let mut document = None;
    // SAFETY: the caller's list is valid, and each text has the length given.
    while let Some(frag) = unsafe { fragment.as_ref() } {
        fragment = frag.pNext;
        let action = frag.State.eAction;
        let units = unsafe { text_of(frag) };
        if action == SPVA_Silence {
            if frag.State.SilenceMSecs > 0 {
                runs.push(Run::Silence(frag.State.SilenceMSecs));
            }
        } else if action == SPVA_Bookmark {
            runs.push(Run::Bookmark([units, &[0]].concat()));
        } else if !units.is_empty() && action.0 < SPVA_ParseUnknownTag.0 {
            // Only a spell-out fragment is spelled; a word with a
            // pronunciation is spoken as text.
            let spell = action == SPVA_SpellOut;
            let prosody = Prosody::of(frag);
            let text = String::from_utf16_lossy(units);
            let blank = is_blank(&text);
            let part = match blank || spell {
                true => (text, Style::DEFAULT),
                false => unsafe { styled(frag, text, *document.get_or_insert(frag.State.LangID)) },
            };
            match runs.last_mut() {
                Some(Run::Text { parts, spell: spelled, prosody: last })
                    if *spelled == spell
                        && (*last == prosody || blank || parts.iter().all(|(text, _)| is_blank(text))) =>
                {
                    if !blank {
                        // Blanks so far: the text decides the run's prosody
                        *last = prosody;
                    }
                    match parts.last_mut() {
                        Some((text, style)) if *style == part.1 || blank => text.push_str(&part.0),
                        _ => parts.push(part),
                    }
                }
                _ => runs.push(Run::Text { parts: vec![part], spell, prosody }),
            }
        }
    }
    runs.retain_mut(|run| match run {
        Run::Text { parts, .. } => {
            while parts.first().is_some_and(|(text, _)| is_blank(text)) {
                parts.remove(0);
            }
            while parts.last().is_some_and(|(text, _)| is_blank(text)) {
                parts.pop();
            }
            if let Some((text, _)) = parts.first_mut() {
                *text = text.trim_start_matches(BLANKS).to_owned();
            }
            if let Some((text, _)) = parts.last_mut() {
                text.truncate(text.trim_end_matches(BLANKS).len());
            }
            !parts.is_empty()
        }
        _ => true,
    });
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Media::Speech::{SPVA_Pronounce, SPVA_Speak, SPVACTIONS};
    use windows_core::{PCWSTR, w};

    /// A text and what is not usual about its fragment.
    type Fragment<'a> = (&'a str, Box<dyn Fn(&mut SPVTEXTFRAG)>);

    fn plain(_: &mut SPVTEXTFRAG) {}

    fn action(action: SPVACTIONS) -> impl Fn(&mut SPVTEXTFRAG) {
        move |fragment| fragment.State.eAction = action
    }

    fn category(name: PCWSTR) -> impl Fn(&mut SPVTEXTFRAG) {
        move |fragment| fragment.State.Context.pCategory = name
    }

    fn language(id: u16) -> impl Fn(&mut SPVTEXTFRAG) {
        move |fragment| fragment.State.LangID = id
    }

    macro_rules! runs {
        ($(($text:expr, $change:expr)),* $(,)?) => {{
            let list: Vec<Fragment> = vec![$(($text, Box::new($change))),*];
            let texts: Vec<Vec<u16>> = list.iter().map(|(text, _)| text.encode_utf16().collect()).collect();
            let mut fragments: Vec<SPVTEXTFRAG> = Vec::new();
            for ((_, change), text) in list.iter().zip(&texts) {
                let mut fragment = SPVTEXTFRAG::default();
                fragment.State.eAction = SPVA_Speak;
                fragment.State.Volume = 100;
                fragment.pTextStart = PCWSTR(text.as_ptr());
                fragment.ulTextLen = text.len() as u32;
                change(&mut fragment);
                fragments.push(fragment);
            }
            for i in 1..fragments.len() {
                fragments[i - 1].pNext = &mut fragments[i];
            }
            // SAFETY: the list and its texts outlive the call.
            unsafe { runs_of(fragments.as_ptr()) }
        }};
    }

    /// The texts of the runs; the parts of one with `|` between.
    fn texts(runs: &[Run]) -> Vec<String> {
        runs.iter()
            .map(|run| match run {
                Run::Text { parts, .. } => parts.iter().map(|(text, _)| text.as_str()).collect::<Vec<_>>().join("|"),
                Run::Silence(ms) => format!("{ms} ms"),
                Run::Bookmark(mark) => format!("#{}", String::from_utf16_lossy(&mark[..mark.len() - 1])),
            })
            .collect()
    }

    fn styles(runs: &[Run]) -> Vec<Style> {
        match &runs[0] {
            Run::Text { parts, .. } => parts.iter().map(|(_, style)| *style).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn fragments_of_one_prosody_are_one_text() {
        let runs = runs![(" Dobar", plain), (" dan", plain), (", svima. \r\n", plain)];
        assert_eq!(texts(&runs), ["Dobar dan, svima."]);
        assert_eq!(styles(&runs), [Style::DEFAULT]);
        // A capital letter NVDA raises, and a bookmark
        let raised = |fragment: &mut SPVTEXTFRAG| fragment.State.PitchAdj.MiddleAdj = 15;
        let runs =
            runs![("  ", plain), ("A", raised), (" ", plain), ("b", plain), ("7", action(SPVA_Bookmark)), ("c", plain)];
        assert_eq!(texts(&runs), ["A", "b", "#7", "c"]);
        assert!(matches!(runs[0], Run::Text { prosody: Prosody { rate: 0, volume: 100, pitch: 15 }, .. }));
        assert!(runs![(" ", plain), ("\r\n", plain)].is_empty());
        // SAPI parsed what was markup: this is text
        assert_eq!(texts(&runs![("<speak>a</speak>", plain)]), ["<speak>a</speak>"]);
    }

    #[test]
    fn a_tag_sapi_does_not_know_is_not_spoken() {
        let runs = runs![
            ("Dobar ", plain),
            ("<vtml_pause time=\"5\"/>", action(SPVA_ParseUnknownTag)),
            ("<x>", action(SPVACTIONS(7))),
            ("dan", action(SPVA_Pronounce)),
        ];
        assert_eq!(texts(&runs), ["Dobar dan"]);
    }

    #[test]
    fn what_is_asked_of_words_leaves_their_sentence_whole() {
        let emphasized = |fragment: &mut SPVTEXTFRAG| fragment.State.EmphAdj = 1;
        let runs = runs![("Ovo je ", plain), ("jako", emphasized), (" ", plain), ("važno", emphasized), (".", plain)];
        assert_eq!(texts(&runs), ["Ovo je |jako važno|."]);
        assert_eq!(styles(&runs)[1], Style { emphasis: Emphasis::Moderate, ..Style::DEFAULT });

        let runs = runs![("Broj ", plain), ("125", category(w!("number_digit"))), (" od ", plain), ("12", plain)];
        assert_eq!(texts(&runs), ["Broj |125| od 12"]);
        assert_eq!(styles(&runs).iter().map(|style| style.digits).collect::<Vec<_>>(), [false, true, false]);

        for (text, format, wanted) in [
            (" 2026-12-21 ", w!("date_ymd"), "21.12.2026"),
            ("12/21/2026", w!("date:MDY"), "21.12.2026"),
            ("21.12.2026.", w!("date_dmy"), "21.12.2026."),
            ("21. prosinca", w!("date_dm"), "21. prosinca"),
            ("20261221", w!("date_ymy"), "20261221"),
            ("12:30", w!("time"), "12:30"),
            ("125", w!("Date"), "125"),
        ] {
            let runs = runs![(text, category(format))];
            assert_eq!((texts(&runs), styles(&runs)), (vec![wanted.to_owned()], vec![Style::DEFAULT]));
        }
    }

    #[test]
    fn only_a_change_of_language_is_one() {
        let sl = Style { language: Some(Language::Slovenian), ..Style::DEFAULT };
        // The system's language on every text says nothing about the voice
        assert_eq!(styles(&runs![("Dobar", language(0x41A)), (" dan", language(0x41A))]), [Style::DEFAULT]);
        assert_eq!(styles(&runs![("Dober dan", language(0x424))]), [Style::DEFAULT]);
        for own in [0, 0x407, 0x409, 0x41A] {
            let runs = runs![("Kaže ", language(own)), ("dober dan", language(0x424)), (" i ode.", language(own))];
            assert_eq!(styles(&runs), [Style::DEFAULT, sl, Style::DEFAULT]);
        }
        // Serbian by the ids Windows has for it today (ISSUES.md I-132), and
        // in either script the same language
        let sr = Style { language: Some(Language::Serbian), ..Style::DEFAULT };
        for id in [0x81A, 0x241A, 0x281A] {
            let runs = runs![("Kaže ", language(0x41A)), ("dobar dan", language(id))];
            assert_eq!(styles(&runs), [Style::DEFAULT, sr], "{id:#06X}");
        }
        assert_eq!(styles(&runs![("Каже ", language(0x281A)), ("dobar dan", language(0x241A))]), [Style::DEFAULT]);
        // A language Laprdus does not speak changes nothing
        assert_eq!(styles(&runs![("Kaže ", language(0x41A)), ("hallo", language(0x407))]), [Style::DEFAULT]);
    }
}

//! What the markup of a text is read as. How it sounds is tested in
//! `tests/markup.rs`.

use super::passage::{Step, steps, with_marks, without_marks};
use super::ssml::{self, Context};
use super::tags::{self, CARRIED_BACKQUOTE, TagState};
use super::*;
use crate::voice;

fn with(locks: HostLocks, keep_lines: bool, text: &str) -> Vec<Piece> {
    let mut context =
        Context { language: Language::Croatian, voice: voice::find("zvonko"), locks, keep_lines, tags: None };
    ssml::parse(text, &mut context)
}

fn parse(text: &str) -> Vec<Piece> {
    with(HostLocks::default(), true, text)
}

/// The text of the pieces, trimmed; `|` for a boundary, `<ms>` for a pause.
fn outline(pieces: &[Piece]) -> Vec<String> {
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text { text, .. } => text.trim().to_owned(),
            Piece::Pause(ms) => format!("<{ms}>"),
            Piece::Boundary => "|".to_owned(),
        })
        .filter(|text| !text.is_empty())
        .collect()
}

/// The style of the piece with a text.
#[track_caller]
fn style_of(pieces: &[Piece], wanted: &str) -> Style {
    let style = pieces.iter().find_map(|piece| match piece {
        Piece::Text { text, style } if text.trim() == wanted => Some(*style),
        _ => None,
    });
    style.unwrap_or_else(|| panic!("no {wanted:?} in {pieces:?}"))
}

/// The style of the only text of a document with one `<prosody>`.
#[track_caller]
fn prosody(attributes: &str) -> Style {
    style_of(&parse(&format!("<speak><prosody {attributes}>x</prosody></speak>")), "x")
}

#[track_caller]
fn near(value: f32, wanted: f32) {
    assert!((value - wanted).abs() < 1e-4, "{value} instead of {wanted}");
}

#[test]
fn only_a_whole_document_is_ssml() {
    for text in [
        "<speak>Dobar dan.</speak>",
        "  \n<speak version=\"1.0\">Dobar dan.</speak >\n",
        "\u{FEFF}<?xml version=\"1.0\"?><!-- a <speak> --><!DOCTYPE speak PUBLIC \"x\">\n<speak\nxml:lang='hr'>x</speak>",
        "<speak></speak>",
        "<speak>x</speak> <!-- a --> <!-- </speak> -->\n",
    ] {
        assert!(ssml::is_document(text), "{text}");
    }
    for text in [
        "",
        "Dobar dan.",
        "<speak>x</speak> <!-- a --> b",
        "<speak>x -->",
        "<speak>Dobar dan.",
        "Dobar dan.</speak>",
        "Napiši <speak>tekst</speak>",
        "<speak>tekst</speak> je dokument",
        "<speaker>tekst</speaker>",
        "<speakers>tekst</speak>",
        "<p>Dobar dan.</p>",
        "<html><speak>x</speak></html>",
        "<!-- <speak>x</speak>",
        "<?xml <speak>x</speak>",
    ] {
        assert!(!ssml::is_document(text), "{text}");
    }
}

/// NVDA's own example (`tests/unit/test_speechXml.py`).
#[test]
fn nvdas_example() {
    let pieces = parse(
        "<speak version=\"1.0\" xmlns=\"http://www.w3.org/2001/10/synthesis\" xml:lang=\"en-US\">t1\
         <prosody pitch=\"200%\" volume=\"200%\">t2</prosody><prosody volume=\"200%\"><voice xml:lang=\"de-DE\">\
         <mark name=\"1\"/><say-as interpret-as=\"characters\">c</say-as>\
         <phoneme alphabet=\"ipa\" ph=\"phIpa\">phText</phoneme></voice></prosody></speak>",
    );
    assert_eq!(outline(&pieces), ["t1", "t2", "|", "c", "phText"]);
    // (NVDA's language, which Laprdus speaks; not the German of the voice)
    let english = Style { language: Some(Language::EnglishUs), ..Style::DEFAULT };
    assert_eq!(style_of(&pieces, "t1"), english);
    near(style_of(&pieces, "t2").pitch, 2.0);
    near(style_of(&pieces, "t2").volume, 1.0); // the full level is the top
    assert_eq!(style_of(&pieces, "c").spelling, Spelling::Characters);
    assert_eq!(style_of(&pieces, "phText"), english);
}

/// The values of Apple's `SSMLParser.swift`.
#[test]
fn the_values_of_prosody() {
    for (rate, wanted) in [
        ("x-slow", 0.5),
        ("slow", 0.75),
        ("medium", 1.0),
        ("default", 1.0),
        (" Fast ", 1.5),
        ("x-fast", 2.0),
        ("50%", 0.5),
        ("130%", 1.3),
        ("+10%", 1.1),
        ("-25%", 0.75),
        ("1.5", 1.5),
        ("100", 4.0),
        ("0%", 0.25),
        ("quick", 1.0),
        ("nan", 1.0),
        ("inf%", 1.0),
        ("", 1.0),
    ] {
        near(prosody(&format!("rate=\"{rate}\"")).rate, wanted);
    }
    for (pitch, wanted) in [
        ("x-low", 0.5),
        ("low", 0.75),
        ("high", 1.5),
        ("x-high", 2.0),
        ("+50%", 1.5),
        ("150%", 1.5),
        ("+12st", 2.0),
        ("-12st", 0.5),
        ("+0st", 1.0),
        ("+11.2Hz", 1.1),
        ("-22.4hz", 0.8),
        ("168Hz", 1.5),
    ] {
        near(prosody(&format!("pitch='{pitch}'")).pitch, wanted);
    }
    for (volume, wanted) in [
        ("silent", 0.0),
        ("x-soft", 0.2),
        ("soft", 0.4),
        ("medium", 0.7),
        ("loud", 0.9),
        ("x-loud", 1.0),
        ("50%", 0.5),
        ("50", 0.5),
        ("0.5", 0.5),
        ("-50%", 0.5),
        ("-20", 0.8),
        ("+6dB", 1.0),
        ("-20dB", 0.1),
        ("loudest", 1.0),
    ] {
        near(prosody(&format!("volume=\"{volume}\"")).volume, wanted);
    }
    for (range, wanted) in [("x-low", 0.25), ("high", 1.5), ("+50%", 1.5), ("0%", 0.0), ("+20Hz", 1.0)] {
        near(prosody(&format!("range=\"{range}\"")).range, wanted);
    }
    // An attribute of another name is not taken for one of these
    near(prosody("x-rate=\"200%\" data-rate='3'").rate, 1.0);
}

#[test]
fn nested_prosody_is_relative() {
    let pieces = parse(
        "<speak><prosody rate=\"200%\" volume=\"50%\">a<prosody rate=\"150%\" volume=\"-50%\">b</prosody>c</prosody>d</speak>",
    );
    near(style_of(&pieces, "a").rate, 2.0);
    near(style_of(&pieces, "b").rate, 3.0);
    near(style_of(&pieces, "b").volume, 0.25);
    near(style_of(&pieces, "c").rate, 2.0);
    assert_eq!(style_of(&pieces, "d"), Style::DEFAULT);
}

#[test]
fn breaks_and_phrases() {
    for (attributes, ms) in [
        ("", 250),
        (" time=\"500ms\"", 500),
        (" time=\"1.5s\"", 1500),
        (" time=\"60s\"", LONGEST_PAUSE_MS),
        (" time=\"-1s\"", 0),
        (" time=\"soon\"", 250),
        (" strength=\"none\"", 0),
        (" strength=\"x-weak\"", 50),
        (" strength=\"weak\"", 100),
        (" strength=\"medium\"", 250),
        (" strength=\"strong\"", 500),
        (" strength=\"x-strong\"", 1000),
    ] {
        let pieces = parse(&format!("<speak>a<break{attributes}/>b</speak>"));
        assert_eq!(outline(&pieces), ["a", &format!("<{ms}>"), "b"], "{attributes}");
    }
    assert_eq!(outline(&parse("<speak><p>a</p><p>b</p></speak>")), ["a", "|", "b"]);
    assert_eq!(outline(&parse("<speak><s>a</s> <s>b</s></speak>")), ["a", "|", "b"]);
    assert_eq!(outline(&parse("<speak><voice>a</voice><break/><voice>b</voice></speak>")), ["a", "<250>", "b"]);
    assert_eq!(outline(&parse("<speak><p></p><p>a</p></speak>")), ["a"]);
}

#[test]
fn what_changes_nothing_leaves_a_sentence_whole() {
    // Orca marks every word
    let marked = "<speak><mark name=\"0:5\"/>Dobar <mark name=\"6:9\"/>dan, <mark name=\"11:15\"/>svima</speak>";
    assert_eq!(parse(marked), parse("<speak>Dobar dan, svima</speak>"));
    let text = "<speak>Ovo <w>je</w> <foo:bar x=\"1\">jedna</foo:bar> <!-- ne --><?pi x?>rečenica</speak>";
    assert_eq!(outline(&parse(text)), ["Ovo je jedna rečenica"]);
    assert_eq!(outline(&parse("<speak>a <audio src=\"x\"><desc>zvuk</desc>b</audio></speak>")), ["a b"]);
    assert_eq!(outline(&parse("<speak><metadata><x>ne</x></metadata>a</speak>")), ["a"]);
    assert_eq!(
        outline(&parse("<speak><sub alias=\"Hrvatska akademija\">HAZU</sub> je</speak>")),
        ["Hrvatska akademija je"]
    );
    assert_eq!(outline(&parse("<speak><sub>HAZU</sub> je</speak>")), ["HAZU je"]);
    assert_eq!(outline(&parse("<speak><![CDATA[a <b> &amp; c]]></speak>")), ["a <b> &amp; c"]);
}

#[test]
fn nothing_of_a_malformed_text_is_lost() {
    for (text, wanted) in [
        ("5 < 6 i 7 > 6", "5 < 6 i 7 > 6"),
        ("<speak>5 <6</speak>", "5 <6"),
        ("a <prosody rate=\"fast\" b", "a <prosody rate=\"fast\" b"),
        ("a <!-- b", "a <!-- b"),
        ("a <![CDATA[ b", "a <![CDATA[ b"),
        ("<desc>a", "a"),
        ("a &nbsp; &foo; & b &amp;lt; &#269; &#x161; &#0;", "a &nbsp; &foo; & b &lt; č š &#0;"),
        ("a</prosody></voice></speak> b", "a"),
        ("<voice name=\"x>a</voice>", "a"),
        ("</>a<>b", "</>a<>b"),
        ("<", "<"),
    ] {
        assert_eq!(outline(&parse(text))[0], wanted, "{text}");
    }
    // A closing tag of an element that is not open closes nothing
    let pieces = parse("<prosody rate=\"200%\">a</emphasis> b</prosody>");
    near(style_of(&pieces, "a b").rate, 2.0);
    // One that is, everything inside it
    let pieces = parse("<prosody rate=\"200%\"><emphasis>a</prosody> b");
    assert_eq!(style_of(&pieces, "b"), Style::DEFAULT);
}

/// The time grows with the length of a text, not faster, whatever is in it.
#[test]
fn a_text_made_to_be_slow_is_not() {
    let count = 200_000;
    let start = std::time::Instant::now();
    for part in [
        "<p>",
        "<prosody rate=\"1.0\">",
        "</p>",
        "<!--",
        "<![CDATA[",
        "<a \"",
        "<",
        "<desc>",
        "<sub alias=\"a\">",
        "&",
        "&#x",
        "<a b=",
        "<say-as interpret-as=\"date\">1",
    ] {
        parse(&part.repeat(count));
        ssml::is_document(&part.repeat(count));
    }
    for part in ["`", "`vs50", " `vs50", "`vs50x ", "`99999", " `2"] {
        let mut pieces = Vec::new();
        tags::expand(&part.repeat(count), &mut TagState::default(), &Style::DEFAULT, &mut pieces);
        steps(pieces);
    }
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    // The styles come back after any depth
    let deep = "<prosody rate=\"1.01\">".repeat(2000) + "a" + &"</prosody>".repeat(2000) + "b";
    assert_eq!(style_of(&parse(&deep), "b"), Style::DEFAULT);
}

#[test]
fn languages_and_voices() {
    let language = |text: &str| style_of(&parse(text), "x").language;
    assert_eq!(language("<speak xml:lang=\"de-DE\">x</speak>"), None);
    assert_eq!(language("<speak xml:lang=\"pl\">x</speak>"), Some(Language::Polish));
    assert_eq!(language("<speak xml:lang=\"es-MX\">x</speak>"), Some(Language::Spanish));
    // English without a region is General American, but where English is
    // spoken it is the accent there
    assert_eq!(language("<speak xml:lang=\"en\">x</speak>"), Some(Language::EnglishUs));
    assert_eq!(language("<speak xml:lang=\"en-GB\"><lang xml:lang=\"en\">x</lang></speak>"), Some(Language::EnglishGb));
    assert_eq!(language("<speak xml:lang=\"sr-RS\">x</speak>"), Some(Language::Serbian));
    assert_eq!(language("<speak><lang xml:lang=\"sl\">x</lang></speak>"), Some(Language::Slovenian));
    assert_eq!(language("<speak xml:lang=\"sl\"><lang xml:lang=\"de\">x</lang></speak>"), Some(Language::Slovenian));
    assert_eq!(language("<speak><voice xml:lang=\"bs-BA\">x</voice></speak>"), Some(Language::Bosnian));

    let spoken = |attributes: &str| {
        let style = style_of(&parse(&format!("<speak><voice {attributes}>x</voice></speak>")), "x");
        (style.voice.map(|voice| voice.id), style.language)
    };
    for (attributes, wanted) in [
        ("name=\"stojan\"", (Some("stojan"), None)),
        ("name=\"Krešimir\"", (Some("stojan"), None)),
        ("name=\"dedo\"", (None, None)),
        ("name=\"DJEDO\"", (Some("djedo"), None)),
        ("name=\"Laprdus Krešimir - Croatian\"", (Some("stojan"), Some(Language::Croatian))),
        ("name=\"stojan-sr\"", (Some("stojan"), Some(Language::Serbian))),
        ("name=\"com.hrvojekatic.laprdus.stojan.sl\"", (Some("stojan"), Some(Language::Slovenian))),
        ("name=\"Microsoft Matej, Mirsad\"", (Some("mirsad"), None)),
        ("name=\"Matej Josip\" xml:lang='sr'", (Some("josip"), Some(Language::Serbian))),
        ("name=\"Microsoft Matej\"", (None, None)),
        ("name=\"\"", (None, None)),
        ("gender=\"male\"", (None, None)),
        ("gender=\"female\"", (Some("baba"), None)),
        ("age=\"6\"", (Some("detence"), None)),
        ("gender=\"neutral\"", (None, None)),
        // No recorded voice speaks Slovenian
        ("gender=\"female\" xml:lang=\"sl\"", (None, Some(Language::Slovenian))),
    ] {
        assert_eq!(spoken(attributes), wanted, "{attributes}");
    }
}

#[test]
fn say_as() {
    let read = |attributes: &str, text: &str| {
        let pieces = parse(&format!("<speak>a <say-as {attributes}>{text}</say-as> b</speak>"));
        steps(pieces)
            .into_iter()
            .filter_map(|step| match step {
                Step::Passage(passage) => Some((passage.text.trim().to_owned(), passage.styles[0])),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let spelled = read("interpret-as=\"characters\"", "HR");
    assert_eq!(spelled.iter().map(|(text, _)| text.as_str()).collect::<Vec<_>>(), ["a", "HR", "b"]);
    assert_eq!(spelled[1].1.spelling, Spelling::Characters);
    assert_eq!(read("interpret-as=\"spell-out\"", "HR"), spelled);
    assert!(read("interpret-as=\"digits\"", "123")[1].1.digits);
    for (attributes, text, wanted) in [
        ("interpret-as=\"date\" format=\"mdy\"", "12/25/2026", "a 25.12.2026 b"),
        ("interpret-as=\"date\" format=\"ymd\"", "2026-12-25", "a 25.12.2026 b"),
        ("interpret-as=\"date\" format=\"yyyymmdd\"", "20261225", "a 25.12.2026 b"),
        // The period after the year is the text's own
        ("interpret-as=\"date\" format=\"mdy\"", "12.25.2026.", "a 25.12.2026. b"),
        ("interpret-as=\"date\" format=\"dm\"", "25/12", "a 25.12. b"),
        ("interpret-as=\"date\" format=\"my\"", "12-2026", "a 12/2026 b"),
        ("interpret-as=\"date:dmy\"", "5-1-2026", "a 5.1.2026 b"),
        ("interpret-as=\"date_ymd\"", "2026.1.5", "a 5.1.2026 b"),
        // Not a date in that order: as it is written
        ("interpret-as=\"date\" format=\"mdy\"", "25/12/2026", "a 25/12/2026 b"),
        ("interpret-as=\"date\"", "25/12/2026", "a 25/12/2026 b"),
        ("interpret-as=\"date\" format=\"dmy\"", "25. prosinca 2026.", "a 25. prosinca 2026. b"),
        // A format that names a part twice is none
        ("interpret-as=\"date\" format=\"ymy\"", "20261225", "a 20261225 b"),
        ("interpret-as=\"date\" format=\"dmd\"", "25.12.25", "a 25.12.25 b"),
        ("interpret-as=\"currency\"", "5 kn", "a 5 kn b"),
        ("", "x", "a x b"),
    ] {
        assert_eq!(read(attributes, text)[0].0, wanted, "{attributes} {text}");
    }
}

/// Whatever a document gives as the format of a date, the text is read: as
/// the date where the format is an order of day, month and year, as it is
/// written where it is not. `ymy` cut eight digits as ten, and the panic cost
/// the whole utterance.
#[test]
fn no_format_of_a_date_costs_the_text() {
    // Every format of up to six letters, and some with more than letters
    let mut formats = vec![String::new()];
    for from in 0..364 {
        let shorter = formats[from].clone();
        formats.extend("dmy".chars().map(|part| format!("{shorter}{part}")));
    }
    assert_eq!(formats.len(), 1 + 3 + 9 + 27 + 81 + 243 + 729);
    formats.extend(["YMY", "y-m-y", "yyyy mm yyyy", "dd.mm.yyyy dddd", "ymd hms", "čyšmžy"].map(String::from));
    let texts =
        ["20261225", "25122026", "99999999", "2026-12-25", "25.12.2026.", "12/2026", "25/12", "7", "", "2026122٥"];
    for format in &formats {
        let mut order: Vec<char> = format.to_lowercase().chars().filter(|part| "dmy".contains(*part)).collect();
        order.dedup();
        let twice = order.iter().enumerate().any(|(at, part)| order[..at].contains(part));
        for text in texts {
            let date = date_text(text, format);
            assert!(!twice || date.is_none(), "{format} {text}: {date:?}");
        }
    }
    // The orders themselves are what they were
    for (format, text, wanted) in [
        ("ymd", "20261225", "25.12.2026"),
        ("yyyymmdd", "20261225", "25.12.2026"),
        ("ddmmyyyy", "25122026", "25.12.2026"),
        ("mdy", "12252026", "25.12.2026"),
        ("dmy", "25.12.2026.", "25.12.2026."),
        ("my", "12-2026", "12/2026"),
        ("dm", "25/12", "25.12."),
    ] {
        assert_eq!(date_text(text, format).as_deref(), Some(wanted), "{format} {text}");
    }
}

#[test]
fn a_pitch_in_hertz_is_measured_against_the_voice_that_speaks() {
    let pitch = |document: &str| style_of(&parse(&format!("<speak>{document}</speak>")), "x").pitch;
    // Zvonko's own is 112 Hz, Baba's 1.2 times the recordings' 120
    near(pitch("<prosody pitch=\"168Hz\">x</prosody>"), 1.5);
    near(pitch("<voice name=\"Baba\"><prosody pitch=\"216Hz\">x</prosody></voice>"), 1.5);
    near(pitch("<voice name=\"Baba\"><prosody pitch=\"+72Hz\">x</prosody></voice>"), 1.5);
    // In Slovenian Zvonko speaks for her
    near(pitch("<voice name=\"Baba\" xml:lang=\"sl\"><prosody pitch=\"168Hz\">x</prosody></voice>"), 1.5);
    // The pitch itself replaces the one around it, a change is one of it
    near(pitch("<prosody pitch=\"200%\"><prosody pitch=\"168Hz\">x</prosody></prosody>"), 1.5);
    near(pitch("<prosody pitch=\"168Hz\"><prosody pitch=\"168Hz\">x</prosody></prosody>"), 1.5);
    near(pitch("<prosody pitch=\"200%\"><prosody pitch=\"+56Hz\">x</prosody></prosody>"), 2.5);
    near(pitch("<prosody pitch=\"200%\"><prosody pitch=\"xHz\">x</prosody></prosody>"), 2.0);
}

#[test]
fn a_bare_number_with_a_sign_is_a_percentage() {
    let style = |attribute: &str| style_of(&parse(&format!("<speak><prosody {attribute}>x</prosody></speak>")), "x");
    near(style("rate=\"+10\"").rate, 1.1);
    near(style("rate=\"-10\"").rate, 0.9);
    near(style("pitch=\"+20\"").pitch, 1.2);
    near(style("rate=\"1.5\"").rate, 1.5);
}

#[test]
fn a_voice_by_the_languages_it_speaks() {
    let language =
        |attributes: &str| style_of(&parse(&format!("<speak><voice {attributes}>x</voice></speak>")), "x").language;
    assert_eq!(language("languages=\"sr\""), Some(Language::Serbian));
    assert_eq!(language("languages=\"fr sl:hr bs\""), Some(Language::Slovenian));
    assert_eq!(language("languages=\"sr\" xml:lang=\"bs\""), Some(Language::Bosnian));
    assert_eq!(language("languages=\"fr\""), None);
}

#[test]
fn spelled_text_goes_on_in_another_style() {
    let steps =
        steps(parse("<speak>a <say-as interpret-as=\"characters\">b <emphasis>c</emphasis> d</say-as> e</speak>"));
    let passages: Vec<_> = steps
        .iter()
        .map(|step| match step {
            Step::Passage(passage) => (passage.text.as_str(), passage.continued, passage.unfinished),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        passages,
        [("a ", false, false), ("b ", false, true), ("c", true, true), (" d", true, false), (" e", false, false)]
    );
}

#[test]
fn what_makes_no_sound_begins_no_phrase() {
    let mut state = TagState::default();
    for text in
        ["\u{FEFF}<speak><p>a</p></speak>", "<speak>`vs75 <p>a</p></speak>", "<speak>`vs75 `p5 <p>a</p></speak>"]
    {
        let mut context = Context {
            language: Language::Croatian,
            voice: voice::find("zvonko"),
            locks: HostLocks::default(),
            keep_lines: false,
            tags: Some(&mut state),
        };
        assert!(!ssml::parse(text, &mut context).contains(&Piece::Boundary), "{text}");
    }
}

#[test]
fn emphasis() {
    let level = |attributes: &str| {
        style_of(&parse(&format!("<speak><emphasis{attributes}>x</emphasis></speak>")), "x").emphasis
    };
    assert_eq!(level(""), Emphasis::Moderate);
    assert_eq!(level(" level=\"strong\""), Emphasis::Strong);
    assert_eq!(level(" level=\"reduced\""), Emphasis::Reduced);
    assert_eq!(level(" level=\"none\""), Emphasis::Flat);
}

#[test]
fn the_users_own_values_overrule_the_hosts() {
    let locks = HostLocks { rate: true, pitch: true, volume: true, language: true };
    let text = "<speak xml:lang=\"sr\"><prosody rate=\"2\" pitch=\"2\" volume=\"0.2\">x</prosody></speak>";
    assert_eq!(style_of(&with(locks, true, text), "x"), Style::DEFAULT);
}

#[test]
fn line_breaks_are_layout_or_the_texts_own() {
    let text = "<speak>\n  Dobar\n  dan.\n</speak>";
    let of = |keep| match &with(HostLocks::default(), keep, text)[0] {
        Piece::Text { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(of(false), " Dobar dan. ");
    assert_eq!(of(true), "\n  Dobar\n  dan.\n");
}

// ---------------------------------------------------------------------------
// Voice tags
// ---------------------------------------------------------------------------

fn expand(text: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    tags::expand(text, &mut TagState::default(), &Style::DEFAULT, &mut pieces);
    pieces
}

#[test]
fn every_tag_sets_its_value() {
    let sliders = |tag: &str| style_of(&expand(&format!("`{tag} x")), "x").sliders;
    let set = Sliders::default();
    assert_eq!(sliders("vs75"), Sliders { rate: Some(75), ..set });
    assert_eq!(sliders("vb0"), Sliders { pitch: Some(0), ..set });
    assert_eq!(sliders("vf30"), Sliders { inflection: Some(30), ..set });
    assert_eq!(sliders("vv40"), Sliders { volume: Some(40), ..set });
    assert_eq!(sliders("vh60"), Sliders { head_size: Some(60), ..set });
    assert_eq!(sliders("vr80"), Sliders { roughness: Some(80), ..set });
    assert_eq!(sliders("vy100"), Sliders { breathiness: Some(100), ..set });
    // Over the top is the top
    assert_eq!(sliders("vs250"), Sliders { rate: Some(100), ..set });
    assert_eq!(sliders("vs99999999999999999999"), Sliders { rate: Some(100), ..set });
    // Of Eloquence, and nothing here
    for tag in ["vg0", "vg1", "ty0", "ty1", "da0", "pp1"] {
        assert_eq!(expand(&format!("`{tag} x")), [Piece::Text { text: " x".into(), style: Style::DEFAULT }], "{tag}");
    }
    for (tag, id) in [
        ("v0", None),
        ("v1", Some("zvonko")),
        ("v2", Some("stojan")),
        ("v3", Some("detence")),
        ("v4", Some("mirsad")),
        ("v5", Some("josip")),
        ("v6", None),
        ("v7", Some("baba")),
        ("v8", Some("djedo")),
    ] {
        assert_eq!(style_of(&expand(&format!("`{tag} x")), "x").voice.map(|voice| voice.id), id, "{tag}");
    }
    for (tag, language) in [
        ("lhr", Language::Croatian),
        ("lsr", Language::Serbian),
        ("lbs", Language::Bosnian),
        ("lsl", Language::Slovenian),
    ] {
        assert_eq!(style_of(&expand(&format!("`{tag} x")), "x").language, Some(language));
    }
    assert_eq!(outline(&expand("a `p500 b `p60000 c `p0 d")), ["a", "<500>", "b", "<10000>", "c", "<0>", "d"]);
    assert_eq!(style_of(&expand("`ts1 x"), "x").spelling, Spelling::LettersAndDigits);
    assert_eq!(style_of(&expand("`ts2 x"), "x").spelling, Spelling::Characters);
    assert_eq!(style_of(&expand("`ts2 y `ts0 x"), "x").spelling, Spelling::None);
}

#[test]
fn a_value_holds_until_it_is_changed_and_a_voice_resets_it() {
    let pieces = expand("a `vs70 b `vb30 c `v2 d");
    assert_eq!(style_of(&pieces, "a"), Style::DEFAULT);
    assert_eq!(style_of(&pieces, "b").sliders.rate, Some(70));
    assert_eq!((style_of(&pieces, "c").sliders.rate, style_of(&pieces, "c").sliders.pitch), (Some(70), Some(30)));
    assert_eq!(style_of(&pieces, "d").sliders, Sliders::default());
    // The state is carried to the rest of an utterance sent in parts
    let mut state = TagState::default();
    let mut pieces = Vec::new();
    tags::expand("a `vs70", &mut state, &Style::DEFAULT, &mut pieces);
    tags::expand("b", &mut state, &Style::DEFAULT, &mut pieces);
    assert_eq!(style_of(&pieces, "b").sliders.rate, Some(70));
}

#[test]
fn emphasis_is_for_the_next_word() {
    let pieces = expand("ovo je `3 vrlo, vrlo važno");
    assert_eq!(outline(&pieces), ["ovo je", "vrlo,", "vrlo važno"]);
    assert_eq!(style_of(&pieces, "vrlo,").emphasis, Emphasis::Strong);
    assert_eq!(style_of(&pieces, "vrlo važno"), Style::DEFAULT);
    for (tag, level) in [
        ("00", Emphasis::Reduced),
        ("0", Emphasis::Flat),
        ("1", Emphasis::Normal),
        ("2", Emphasis::Moderate),
        ("4", Emphasis::Strongest),
    ] {
        assert_eq!(style_of(&expand(&format!("`{tag} x y")), "x").emphasis, level);
    }
}

#[test]
fn what_is_no_tag_is_text() {
    for text in [
        "`",
        "``",
        "` vs50",
        "`vs",
        "`vsx",
        "`VS50",
        "`vs-5",
        "`vs+5",
        "`vs50a",
        "`vs50_a",
        "`vs50.5",
        "`v9",
        "`v12",
        "`5",
        "`ts7",
        "`vg2",
        "`lde",
        "`foo50",
        "a`vs50",
        "5`vs50",
        // Code between backquotes, as Markdown writes it
        "`p1`",
        "`v1` i `v2`",
        "Funkcija `ts2` vraća",
        "```\n`x`\n```",
    ] {
        assert!(!tags::has_tag(text), "{text}");
        assert_eq!(expand(text), [Piece::Text { text: text.into(), style: Style::DEFAULT }], "{text}");
    }
}

#[test]
fn where_a_tag_may_stand() {
    for (text, wanted) in [
        ("`vs50`vb60 a", "a"),
        ("`vs50`vb60`p10a", "`vb60`p10a"),
        ("(`vs50 a)", "( a)"),
        ("„`vs50 a“", "„ a“"),
        ("`vs50, a", ", a"),
        ("`vs50. A", ". A"),
        ("a\n`vs50\nb", "a\n\nb"),
    ] {
        let mut read = String::new();
        for piece in expand(text) {
            if let Piece::Text { text, .. } = piece {
                read += &text;
            }
        }
        assert_eq!(read.trim(), wanted, "{text}");
        assert!(tags::has_tag(text), "{text}");
        // The add-on for NVDA carries the backquote as another character
        let carried = text.replace('`', &CARRIED_BACKQUOTE.to_string());
        assert_eq!(outline(&expand(&carried)).len(), outline(&expand(text)).len(), "{text}");
        assert!(tags::has_tag(&carried), "{text}");
    }
}

#[test]
fn tags_work_inside_ssml() {
    let mut state = TagState::default();
    let mut context = Context {
        language: Language::Croatian,
        voice: None,
        locks: HostLocks { rate: true, ..HostLocks::default() },
        keep_lines: true,
        tags: Some(&mut state),
    };
    let pieces =
        ssml::parse("<speak>a <prosody rate=\"2\" pitch=\"2\">`vs70 b</prosody><p>`p300 c</p></speak>", &mut context);
    assert_eq!(outline(&pieces), ["a", "b", "<300>", "c"]);
    let style = style_of(&pieces, "b");
    // The user's lock keeps the host's rate out, not the user's own tag
    assert_eq!((style.rate, style.sliders.rate), (1.0, Some(70)));
    near(style.pitch, 2.0);
    assert_eq!(style_of(&pieces, "c").sliders.rate, Some(70));
}

// ---------------------------------------------------------------------------
// Passages, styles
// ---------------------------------------------------------------------------

#[test]
fn a_change_of_style_goes_to_the_edge_of_a_word() {
    let passage = |text: &str| match &steps(parse(text))[..] {
        [Step::Passage(passage)] => {
            assert_eq!(passage.styles.len() - 1, passage.text.matches('\u{FDD5}').count());
            passage.text.replace('\u{FDD5}', "#").split_whitespace().collect::<Vec<_>>().join(" ")
        }
        other => panic!("{other:?}"),
    };
    for (text, wanted) in [
        ("Ovo je <emphasis>vrlo</emphasis> važno.", "Ovo je # vrlo # važno."),
        ("Kaže <emphasis>da</emphasis>, a ne", "Kaže # da, # a ne"),
        ("Kaže <emphasis>da</emphasis>.", "Kaže # da. #"),
        ("(<emphasis>da</emphasis>) i", "# (da) # i"),
        ("<prosody pitch=\"+50%\">H</prosody>rvatska je", "# Hrvatska je"),
        ("Kraj.<emphasis>Novi</emphasis> dan", "Kraj. # Novi # dan"),
        ("Kraj:<emphasis>novi</emphasis> dan", "Kraj: # novi # dan"),
        // A mark inside what is one word with it
        ("U 12:<emphasis>30</emphasis> sati", "U # 12:30 # sati"),
        ("Broj 3,<emphasis>14</emphasis> je", "Broj # 3,14 # je"),
        ("Ima 1.<emphasis>500</emphasis> ljudi", "Ima # 1.500 # ljudi"),
        ("a datoteka.<emphasis>txt</emphasis>, b", "a # datoteka.txt, # b"),
        ("Na www.<emphasis>index</emphasis>.hr piše", "Na # www.index.hr # piše"),
        ("<emphasis>USB</emphasis>-ov kabel", "USB-ov # kabel"),
        ("a <emphasis> </emphasis>b", "a b"),
    ] {
        assert_eq!(passage(text), wanted, "{text}");
    }
}

#[test]
fn marks_come_back_to_their_words() {
    let read = |marked: &str, prepare: &dyn Fn(&str) -> String| {
        let marked = marked.replace('#', "\u{FDD5}");
        let (bare, places) = without_marks(&marked);
        let text = with_marks(&prepare(&bare), &bare, &places, prepare)?;
        assert_eq!(text.matches('\u{FDD5}').count(), marked.matches('\u{FDD5}').count());
        Some(text.replace('\u{FDD5}', "#").split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let numbers = |text: &str| {
        text.replace("25 kn", "dvadeset pet kuna")
            .replace("25,50 €", "dvadeset pet eura i pedeset centi")
            .replace("25 €", "dvadeset pet eura")
            .replace("€ 25,50", "dvadeset pet eura i pedeset centi")
            .replace("7. 10. 2026.", "sedmog desetog dvije tisuće dvadeset šeste.")
            .replace("+385 91 123", "plus tri osam pet devet jedan jedan dva tri")
            .replace("25,50", "dvadeset pet zarez pedeset")
            .replace("25", "dvadeset pet")
            .replace("30", "trideset")
            .replace("10.", "deset.")
            .replace("7.", "sedam.")
            .replace("2 knjige", "dvije knjige")
            .replace("Google Play", "Gugl Plej")
    };
    for (marked, wanted) in [
        ("Imam 2 # knjige # ovdje.", "Imam dvije # knjige # ovdje."),
        ("Imam # 2 # knjige.", "Imam # dvije # knjige."),
        // A number keeps its words, whatever is read otherwise beside it
        ("Cijena je 25 # kn danas", "Cijena je dvadeset pet # kuna danas"),
        ("Cijena je # 25 # € danas", "Cijena je # dvadeset pet # eura danas"),
        ("Ima 25 i # 30 # kuna", "Ima dvadeset pet i # trideset # kuna"),
        ("Ima # 25 # i 30 kuna", "Ima # dvadeset pet # i trideset kuna"),
        ("Dana 7. # 10. # 2026. ovdje", "Dana sedmog # desetog # dvije tisuće dvadeset šeste. ovdje"),
        // What stands in the middle of it is not taken out of it
        ("Za # 25,50 # € danas", "Za # dvadeset pet eura i pedeset centi # danas"),
        ("Za € # 25,50 # danas", "Za # dvadeset pet eura i pedeset centi # danas"),
        // One that is read otherwise as a whole: by its digits
        ("Zovi +385 # 91 # 123 odmah", "Zovi plus tri osam pet # devet jedan # jedan dva tri odmah"),
        ("# Google # Play je # tu", "# Gugl # Plej je # tu"),
        ("je # tu #", "je # tu #"),
        (" # # a", "# # a"),
        ("Novi # red", "Novi # red"),
    ] {
        assert_eq!(read(marked, &numbers).as_deref(), Some(wanted), "{marked}");
    }
    // The text without marks is the text there was
    for (marked, bare) in
        [("a  \u{FDD5} b", "a b"), ("da, \u{FDD5}  a", "da, a"), ("Kraj. \u{FDD5} Novi", "Kraj. Novi")]
    {
        assert_eq!(without_marks(marked).0, bare);
    }
    // Nothing in common
    let long = "a ".repeat(500) + "# b";
    assert_eq!(read(&long, &|_| "c ".repeat(500)), None);
    assert_eq!(read("a # b", &|_| String::new()).as_deref(), Some("#"));
}

#[test]
fn another_language_goes_on_with_the_phrase() {
    let steps = steps(parse("Kaže <lang xml:lang=\"sr\">добар дан</lang> i ode. <lang xml:lang=\"sr\">Да</lang>"));
    let flags: Vec<_> = steps
        .iter()
        .map(|step| match step {
            Step::Passage(passage) => (passage.continued, passage.unfinished),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(flags, [(false, true), (true, true), (true, false), (false, false)]);
}

#[test]
fn a_style_changes_the_settings_and_the_default_one_nothing() {
    let user = VoiceParams { speed: 1.5, user_pitch: 0.8, volume: 0.5, head_size: 60, ..VoiceParams::default() };
    assert_eq!(Style::DEFAULT.apply(&user), user);
    let style = Style { rate: 2.0, pitch: 1.5, volume: 0.5, range: 1.2, ..Style::DEFAULT };
    let params = style.apply(&user);
    near(params.speed, 3.0);
    near(params.user_pitch, 1.2);
    near(params.volume, 0.25);
    near(params.inflection_level, 0.6);
    let sliders = Sliders { rate: Some(50), volume: Some(50), head_size: Some(40), ..Sliders::default() };
    let params = Style { sliders, rate: 2.0, ..Style::DEFAULT }.apply(&user);
    // 50 is the normal rate, whatever the user's; the volume a share of theirs
    near(params.speed, 2.0);
    near(params.volume, 0.25);
    assert_eq!(params.head_size, 40);
    // No text is louder than the user's volume
    for emphasis in [Emphasis::Moderate, Emphasis::Strong, Emphasis::Strongest] {
        assert!(Style { emphasis, ..Style::DEFAULT }.apply(&user).volume <= user.volume);
    }
}

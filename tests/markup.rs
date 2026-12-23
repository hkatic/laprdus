//! SSML and voice tags as they sound: the same samples as the settings, voices
//! and languages they stand for, and the user's own again afterwards. What the
//! markup is read as is tested in `src/common/markup/tests.rs`.
//!
//! Josip needs his packed recordings, as in `tests/recorded.rs`.

#[macro_use]
mod support;

use laprdus::engine::{Engine, Error};
use laprdus::language::Language;
use laprdus::markup::{Emphasis, HostLocks, Markup, Piece, Style, TextOptions};
use laprdus::params::{FORMANT_SPEED_MAX, FORMANT_SPEED_MIN, NumberMode, VoiceParams, slider_value};
use laprdus::silence;
use std::ops::ControlFlow;
use support::data_dir;

const PLAIN: TextOptions = TextOptions { markup: Markup::Plain, continues: false };
const SSML: TextOptions = TextOptions { markup: Markup::Ssml, ..PLAIN };

fn engine(voice: &str) -> Engine {
    let mut engine = Engine::new();
    engine.set_voice(voice, &data_dir()).unwrap_or_else(|error| panic!("{voice}: {error} (cargo xtask data)"));
    engine
}

/// An engine that follows voice tags.
fn tagged(voice: &str) -> Engine {
    let mut engine = engine(voice);
    engine.update_params(|params| params.voice_tags = true);
    engine
}

/// The audio of a text with other settings, voice and language.
fn plain(engine: &mut Engine, text: &str) -> Vec<i16> {
    engine.synthesize_with(text, PLAIN).unwrap()
}

/// `assert_eq!` without printing the samples.
#[track_caller]
fn same(a: &[i16], b: &[i16], what: &str) {
    let first = a.iter().zip(b).position(|(a, b)| a != b);
    assert!(a == b, "{what}: {} and {} samples, first difference {first:?}", a.len(), b.len());
}

fn pause(ms: u32) -> Vec<i16> {
    silence(ms).collect()
}

#[test]
fn a_document_that_asks_for_nothing_is_its_text() {
    for voice in ["zvonko", "josip", "baba", "orguljas"] {
        let mut engine = engine(voice);
        let text = "Dobar dan, svima! Kako ste? U 12:30 imamo 25 kuna.";
        let wanted = plain(&mut engine, text);
        for document in [
            format!("<speak>{text}</speak>"),
            format!("<?xml version=\"1.0\"?>\n<speak version=\"1.1\" xml:lang=\"de-DE\">\n  {text}\n</speak>\n"),
            // What Orca sends through Speech Dispatcher
            "<speak><mark name=\"0:5\"/>Dobar <mark name=\"6:9\"/>dan, <mark name=\"11:16\"/>svima! Kako <mark \
             name=\"3\"/>ste? U 12:30 imamo 25 kuna.</speak>"
                .to_owned(),
            format!("<speak><prosody rate=\"100%\" pitch=\"+0.0%\" volume=\"+0dB\">{text}</prosody></speak>"),
        ] {
            same(&engine.synthesize(&document).unwrap(), &wanted, &format!("{voice}: {document}"));
        }
        same(&engine.synthesize_with(&format!("<speak>{text}</speak>"), SSML).unwrap(), &wanted, voice);
    }
}

#[test]
fn text_that_is_no_document_is_read_as_it_is_written() {
    let mut engine = engine("zvonko");
    for text in ["Oznaka <speak> otvara dokument.", "<p>Dobar dan.</p>", "5 < 6 & 7 > 6", "&lt;speak&gt;"] {
        let wanted = plain(&mut engine, text);
        same(&engine.synthesize(text).unwrap(), &wanted, text);
    }
    // A host that says its text is plain has the document read out
    let document = "<speak>Dobar dan.</speak>";
    assert!(plain(&mut engine, document).len() > 2 * engine.synthesize(document).unwrap().len());
}

#[test]
fn prosody_is_the_setting_it_stands_for() {
    for voice in ["zvonko", "josip"] {
        let mut user = engine(voice);
        user.update_params(|params| params.speed = 1.2);
        let document = "<speak><prosody rate=\"150%\" pitch=\"+20%\" volume=\"50%\">Dobar dan svima.</prosody></speak>";
        let spoken = user.synthesize(document).unwrap();
        let mut wanted = engine(voice);
        wanted.update_params(|params| {
            params.speed = 1.2 * 1.5;
            params.user_pitch = 1.2;
            params.volume = 0.5;
        });
        same(&spoken, &plain(&mut wanted, "Dobar dan svima."), voice);

        user.set_host_locks(HostLocks { rate: true, pitch: true, volume: true, language: false });
        let wanted = plain(&mut user, "Dobar dan svima.");
        same(&user.synthesize(document).unwrap(), &wanted, "locked");
    }
}

#[test]
fn a_break_is_silence_of_its_length() {
    let mut engine = engine("zvonko");
    let mut wanted = plain(&mut engine, "Dobar dan.");
    wanted.extend(pause(700));
    wanted.extend(plain(&mut engine, "Kako ste?"));
    let spoken = engine.synthesize("<speak>Dobar dan.<break time=\"700ms\"/>Kako ste?</speak>").unwrap();
    same(&spoken, &wanted, "break");

    engine.update_pauses(|pauses| pauses.comma_pause_ms = 300);
    let mut wanted = plain(&mut engine, "Naslov");
    wanted.extend(pause(300));
    wanted.extend(plain(&mut engine, "Tekst."));
    same(&engine.synthesize("<speak><p>Naslov</p><p>Tekst.</p></speak>").unwrap(), &wanted, "paragraphs");
}

#[test]
fn a_voice_speaks_as_itself_and_the_users_comes_back() {
    let line = "Dobar dan, kako ste?";
    for own in ["zvonko", "josip", "baba", "lika_velebit"] {
        let mut user = engine(own);
        user.set_language(Some(Language::Croatian));
        let before = plain(&mut user, line);
        for other in ["josip", "baba", "djedo", "stojan", "zvonko"] {
            let mut wanted = engine(other);
            wanted.set_language(Some(Language::Croatian));
            let wanted = plain(&mut wanted, line);
            // Twice: the second time with the synthesizer kept from the first
            for _ in 0..2 {
                let spoken =
                    user.synthesize(&format!("<speak><voice name=\"{other}\">{line}</voice></speak>")).unwrap();
                same(&spoken, &wanted, &format!("{own} to {other}"));
            }
            assert_eq!(user.voice().unwrap().id, own);
            same(&plain(&mut user, line), &before, &format!("{own} after {other}"));
        }
    }
}

#[test]
fn a_language_is_that_of_the_voices_settings() {
    let mut user = engine("josip");
    let before = *user.params();
    for (tag, language) in [("sr", Language::Serbian), ("sl-SI", Language::Slovenian)] {
        let mut wanted = engine("josip");
        wanted.set_language(Some(language));
        let wanted = plain(&mut wanted, "Imam 200 slika.");
        let document = format!("<speak><lang xml:lang=\"{tag}\">Imam 200 slika.</lang></speak>");
        // Zvonko speaks Slovenian for Josip, here as in the settings
        same(&user.synthesize(&document).unwrap(), &wanted, tag);
        assert_eq!((user.language(), *user.params()), (Language::Croatian, before));
    }
}

#[test]
fn say_as_spells_and_reads_digits() {
    let mut engine = engine("zvonko");
    let (spelled, owed) = engine.synthesize_spelled("HR", false).unwrap();
    let mut wanted = spelled;
    wanted.extend(pause(owed));
    let document = "<speak><say-as interpret-as=\"characters\">HR</say-as></speak>";
    same(&engine.synthesize(document).unwrap(), &wanted, "characters");

    engine.update_params(|params| params.number_mode = NumberMode::DigitByDigit);
    let wanted = plain(&mut engine, "Broj 125.");
    engine.update_params(|params| params.number_mode = NumberMode::WholeNumbers);
    let document = "<speak><say-as interpret-as=\"digits\">Broj 125.</say-as></speak>";
    same(&engine.synthesize(document).unwrap(), &wanted, "digits");
}

/// A document that uses everything, for what has to hold wherever it ends.
const EVERYTHING: &str = "<speak><prosody rate=\"150%\" pitch=\"+30%\">Prva rečenica.</prosody>\
     <voice name=\"josip\">Druga <emphasis level=\"strong\">vrlo</emphasis> duga rečenica, još traje.</voice>\
     <lang xml:lang=\"sl\">Tretji stavek.</lang><say-as interpret-as=\"characters\">abc</say-as>\
     <break time=\"300ms\"/><voice name=\"baba\" xml:lang=\"sr\">Četvrta rečenica.</voice></speak>";

#[test]
fn streamed_audio_is_the_same_and_a_stop_leaves_the_users_settings() {
    let mut user = engine("stojan");
    user.update_params(|params| params.speed = 1.3);
    let settings = |engine: &Engine| (engine.voice().unwrap().id, engine.language(), *engine.params());
    let own = settings(&user);
    let text = "Dobar dan.";
    let before = plain(&mut user, text);

    let whole = user.synthesize(EVERYTHING).unwrap();
    let mut pieces: Vec<Vec<i16>> = Vec::new();
    user.synthesize_streaming(EVERYTHING, 0, |audio| {
        pieces.push(audio.to_vec());
        ControlFlow::Continue(())
    })
    .unwrap();
    same(&pieces.concat(), &whole, "streamed");
    assert_eq!(settings(&user), own);
    assert!(pieces.len() > 6, "{} pieces", pieces.len());

    for stop in 0..pieces.len() {
        let mut taken = 0;
        let stopped = user.synthesize_streaming(EVERYTHING, 0, |_| {
            taken += 1;
            if taken > stop { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        });
        assert!(matches!(stopped, Err(Error::Cancelled)), "{stop}");
        assert_eq!(settings(&user), own, "stopped at {stop}");
        same(&plain(&mut user, text), &before, "after a stop");
    }
}

/// Recordings that cannot be read leave the text to the voice in use.
#[test]
fn a_voice_without_its_recordings_changes_nothing() {
    let mut user = Engine::new();
    user.set_voice("zvonko", std::path::Path::new("/nowhere")).unwrap();
    let wanted = plain(&mut user, "Dobar dan.");
    same(&user.synthesize("<speak><voice name=\"josip\">Dobar dan.</voice></speak>").unwrap(), &wanted, "no Josip");
    // A host's own way to them (the assets of the Android app)
    user.set_voice_loader(|name| std::fs::read(data_dir().join(name)).ok());
    let spoken = user.synthesize("<speak><voice name=\"josip\">Dobar dan.</voice></speak>").unwrap();
    same(&spoken, &plain(&mut engine("josip"), "Dobar dan."), "Josip through the loader");
}

/// A change in the middle of a sentence does not end it: no silence, and the
/// words around the change are the ones of the whole sentence.
#[test]
fn a_change_in_a_sentence_leaves_no_gap() {
    for voice in ["zvonko", "josip"] {
        let mut engine = engine(voice);
        let sentence = "Ovo je jako važna rečenica za sve nas.";
        let whole = plain(&mut engine, sentence);
        let marked = engine
            .synthesize("<speak>Ovo je jako <prosody pitch=\"+3%\">važna</prosody> rečenica za sve nas.</speak>")
            .unwrap();
        let (a, b) = (support::gaps(&whole), support::gaps(&marked));
        info!("{voice}: longest gap {} ms whole, {} ms with a change", a.longest_ms, b.longest_ms);
        assert!(b.longest_ms < a.longest_ms + 40.0, "{voice}");
        let longer = marked.len() as f64 / whole.len() as f64;
        assert!((0.95..1.15).contains(&longer), "{voice}: {longer}");
    }
}

#[test]
fn tags_are_read_out_until_they_are_switched_on() {
    let text = "Ovo je `vs75 brže.";
    let mut off = engine("zvonko");
    let wanted = plain(&mut off, text);
    same(&off.synthesize(text).unwrap(), &wanted, "off");
    let mut on = tagged("zvonko");
    assert!(on.synthesize(text).unwrap().len() < wanted.len());
    // On, a text without a tag is what it was
    for text in ["Dobar dan, svima!", "Naredba `ls` i `cd`.", "veliko N"] {
        same(&on.synthesize(text).unwrap(), &off.synthesize(text).unwrap(), text);
    }
}

#[test]
fn a_tag_is_the_setting_it_stands_for_until_the_utterance_ends() {
    for voice in ["zvonko", "josip"] {
        let mut user = tagged(voice);
        user.update_params(|params| params.speed = 1.5);
        let before = plain(&mut user, "Dobar dan svima.");
        let mut wanted = engine(voice);
        wanted.update_params(|params| {
            params.speed = slider_value(70.0, FORMANT_SPEED_MIN, FORMANT_SPEED_MAX);
            params.head_size = 80;
            params.volume = 0.6;
        });
        let wanted = plain(&mut wanted, "Dobar dan svima.");
        for markup in [Markup::Auto, Markup::Plain] {
            let options = TextOptions::new(markup);
            same(&user.synthesize_with("`vs70 `vh80`vv60 Dobar dan svima.", options).unwrap(), &wanted, voice);
        }
        // The rest of an utterance sent in parts has them, the next one not
        user.synthesize("`vs70 `vh80`vv60").unwrap();
        let rest = TextOptions { continues: true, ..PLAIN };
        same(&user.synthesize_with("Dobar dan svima.", rest).unwrap(), &wanted, "the rest");
        same(&plain(&mut user, "Dobar dan svima."), &before, "the next");
    }
    let mut user = tagged("zvonko");
    let spoken = user.synthesize("`v5 Dobar dan.").unwrap();
    same(&spoken, &plain(&mut engine("josip"), "Dobar dan."), "`v5");
    let mut wanted = plain(&mut user, "Dobar dan.");
    wanted.extend(pause(400));
    wanted.extend(plain(&mut user, "Kako ste?"));
    same(&user.synthesize("Dobar dan. `p400 Kako ste?").unwrap(), &wanted, "`p400");
    // The backquote as the add-on for NVDA carries it
    let carried = user.synthesize("Dobar dan. \u{2035}p400 Kako ste?").unwrap();
    same(&carried, &wanted, "carried");
}

/// The pieces of a host that has read the markup itself (SAPI) are the
/// document they were made of, and plain text where they ask for nothing.
#[test]
fn a_hosts_own_pieces_are_one_text() {
    let speak = |engine: &mut Engine, pieces: &[(&str, Style)], continues: bool| {
        let pieces = pieces.iter().map(|&(text, style)| Piece::Text { text: text.to_owned(), style }).collect();
        let mut audio = Vec::new();
        engine
            .synthesize_pieces_streaming(pieces, continues, 0, |samples| {
                audio.extend_from_slice(samples);
                ControlFlow::Continue(())
            })
            .unwrap();
        audio
    };
    let plain_style = Style::DEFAULT;
    let strong = Style { emphasis: Emphasis::Strong, ..plain_style };
    for voice in ["zvonko", "josip"] {
        let mut engine = tagged(voice);
        let wanted = plain(&mut engine, "Imam 2 <knjige> i s Petrom idem kući.");
        let pieces = [("Imam 2 ", plain_style), ("<knjige> i s", plain_style), (" Petrom idem kući.", plain_style)];
        same(&speak(&mut engine, &pieces, false), &wanted, "nothing asked for");

        let document = "<speak>Imam 2 <emphasis level=\"strong\">knjige</emphasis> ovdje.</speak>";
        let wanted = engine.synthesize(document).unwrap();
        let pieces = [("Imam 2 ", plain_style), ("knjige", strong), (" ovdje.", plain_style)];
        same(&speak(&mut engine, &pieces, false), &wanted, "emphasis");

        // A tag in one piece holds in the next, and in the call that goes on
        let wanted = engine.synthesize("`vs70 Dobar dan svima.").unwrap();
        same(&speak(&mut engine, &[("`vs70 Dobar", plain_style), (" dan svima.", plain_style)], false), &wanted, "tag");
        same(&speak(&mut engine, &[("Dobar dan svima.", plain_style)], true), &wanted, "goes on");
        assert!(speak(&mut engine, &[("Dobar dan svima.", plain_style)], false).len() > wanted.len());
    }
}

/// Text that a spelled character or a dictionary makes is never markup.
#[test]
fn a_spelled_backquote_is_a_character() {
    let mut on = tagged("zvonko");
    let mut off = engine("zvonko");
    for text in ["`", "`vs50", "<speak>a</speak>"] {
        let (a, b) = (on.synthesize_spelled(text, true).unwrap(), off.synthesize_spelled(text, true).unwrap());
        same(&a.0, &b.0, text);
    }
}

/// Whatever a text is made of, it is spoken without a panic and the settings
/// come back; none is louder than the user's volume by a tag.
#[test]
fn a_song_and_odd_texts_with_markup() {
    for voice in ["orguljas", "zvonko", "djedo"] {
        let mut user = tagged(voice);
        let own = *user.params();
        for text in [
            "<speak>Marjane, <emphasis>Marjane</emphasis> <prosody rate=\"fast\">što barjak</prosody> ne viješ</speak>",
            "<speak> <emphasis> </emphasis> </speak>",
            "<speak><emphasis>.</emphasis><emphasis>,</emphasis></speak>",
            "`v3 `vs100`vb100 a `4 b `00 c `ts1 d, e `ts0 f `lsl g `v6 h",
            "`v5 `lsl Dober dan. `lhr Dobar dan.",
            "<speak><say-as interpret-as=\"characters\"> </say-as></speak>",
        ] {
            user.synthesize(text).unwrap_or_else(|error| panic!("{voice}: {text}: {error}"));
            assert_eq!(*user.params(), own, "{voice}: {text}");
        }
    }
    let defaults = VoiceParams::default();
    assert!(!defaults.voice_tags);
}

#[test]
fn a_date_before_a_capital_letter_ends_no_sentence() {
    let mut engine = engine("zvonko");
    for language in [Language::Croatian, Language::Slovenian] {
        engine.set_language(Some(language));
        let wanted = plain(&mut engine, "Dana 25.12.2026 Ivan dolazi.");
        let date = "<say-as interpret-as=\"date\" format=\"mdy\">12/25/2026</say-as>";
        let document = format!("<speak>Dana {date} Ivan dolazi.</speak>");
        same(&engine.synthesize(&document).unwrap(), &wanted, language.code());
    }
}

#[test]
fn a_date_in_no_order_is_read_as_it_is_written() {
    let mut engine = engine("zvonko");
    for language in [Language::Croatian, Language::Slovenian] {
        engine.set_language(Some(language));
        // The year twice: until 2026-12-23 nothing was spoken, an error instead
        for (format, text) in [("ymy", "20261225"), ("ydy", "20261225"), ("yymy", "20261225"), ("dmd", "25.12.25")] {
            let wanted = plain(&mut engine, &format!("Dana {text} dolazi."));
            let date = format!("<say-as interpret-as=\"date\" format=\"{format}\">{text}</say-as>");
            let document = format!("<speak>Dana {date} dolazi.</speak>");
            let audio = engine.synthesize(&document).unwrap_or_else(|error| panic!("{format}: {error}"));
            same(&audio, &wanted, &format!("{} {format}", language.code()));
        }
    }
}

#[test]
fn a_song_goes_on_over_a_change_and_starts_over_with_the_next_text() {
    let mut engine = engine("orguljas");
    let alone = plain(&mut engine, "Kako ste danas?");
    for change in ["<break time=\"1ms\"/>", "<p/>", "<lang xml:lang=\"sr\"/>"] {
        let document = format!("<speak>Dobar dan svima. {change}Kako ste danas?</speak>");
        let audio = engine.synthesize(&document).unwrap();
        assert!(!audio.ends_with(&alone), "{change}");
        same(&engine.synthesize(&document).unwrap(), &audio, change);
    }
    // Another voice's song too, whose synthesizer is kept
    let document = "<speak>Dobar dan. <voice name=\"trubac\">Kako ste?</voice></speak>";
    let audio = engine.synthesize(document).unwrap();
    same(&engine.synthesize(document).unwrap(), &audio, "trubac");
    same(&plain(&mut engine, "Kako ste danas?"), &alone, "afterwards");
}

#[test]
fn a_tag_that_is_to_be_spelled_is_no_tag() {
    let document = "<speak><say-as interpret-as=\"characters\">`p300</say-as></speak>";
    let wanted = engine("zvonko").synthesize(document).unwrap();
    same(&tagged("zvonko").synthesize(document).unwrap(), &wanted, "spelled");
    // Those before it hold there too
    let both = |tag: &str| tagged("zvonko").synthesize(&document.replacen("<speak>", tag, 1)).unwrap();
    assert!(both("<speak>`vs25 ").len() > both("<speak>").len());
}

#[test]
fn an_emphasis_in_spelled_text_is_not_spelled() {
    let mut engine = engine("zvonko");
    let mut spell = |text: &str| {
        engine.synthesize(&format!("<speak><say-as interpret-as=\"characters\">{text}</say-as></speak>")).unwrap()
    };
    let (whole, parts) = (spell("abc"), spell("a<emphasis>b</emphasis>c"));
    // (the emphasized letter is a little longer)
    assert!((whole.len()..whole.len() + 1000).contains(&parts.len()), "{} and {}", whole.len(), parts.len());
    same(&spell("a<prosody pitch=\"+0%\">b</prosody>c"), &whole, "no change");
}

/// English has an accent of its own for the word a sentence is about, and an
/// emphasized word carries it: the audio is that of the engine's focus mark
/// before the word. The words after it are read as they are.
#[test]
fn an_emphasized_word_carries_the_main_accent_of_an_english_sentence() {
    let mut engine = tagged("zvonko");
    for language in [Language::EnglishUs, Language::EnglishGb, Language::EnglishAu] {
        engine.set_language(Some(language));
        let mut say = |text: &str| engine.synthesize(text).unwrap();
        let neutral = say("I asked for the red one.");
        let focused = say("I asked for the \u{FDD3}red one.");
        assert_ne!(focused, neutral, "{language:?}");
        for text in [
            "<speak>I asked for the <emphasis>red</emphasis> one.</speak>",
            "<speak>I asked for the <emphasis level=\"strong\">red</emphasis> one.</speak>",
            "I asked for the `3 red one.",
        ] {
            same(&say(text), &focused, &format!("{language:?}: {text}"));
        }
    }
}

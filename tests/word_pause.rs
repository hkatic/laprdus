//! The user's pause between words as it sounds. Where it stands is tested in
//! `src/common/languages/tests.rs`.
//!
//! Josip needs his packed recordings, as in `tests/recorded.rs`.

mod support;

use laprdus::engine::Engine;
use laprdus::language::Language;
use laprdus::markup::{Markup, TextOptions};
use laprdus::params::{PauseSettings, SpellingMode};
use support::{data_dir, peak, pitch_hz_in};

fn engine(voice: &str, word_pause_ms: u32) -> Engine {
    let mut engine = Engine::new();
    engine.set_voice(voice, &data_dir()).unwrap_or_else(|error| panic!("{voice}: {error} (cargo xtask data)"));
    engine.update_pauses(|pauses| pauses.word_pause_ms = word_pause_ms);
    engine
}

fn ms(samples: usize) -> f64 {
    samples as f64 / 22.05
}

/// The silences of 60 ms or more inside the audio (ms), in steps of 1 ms;
/// silent is under 0.5 % of the peak.
fn silences(audio: &[i16]) -> Vec<f64> {
    let floor = (peak(audio) / 200).max(1);
    let loud: Vec<bool> = audio.chunks_exact(22).map(|step| peak(step) > floor).collect();
    let first = loud.iter().position(|&loud| loud).unwrap_or(0);
    let last = loud.iter().rposition(|&loud| loud).unwrap_or(0);
    loud[first..=last].split(|&loud| loud).map(|run| ms(run.len() * 22)).filter(|&run| run >= 60.0).collect()
}

/// Every one of the silences is about as long as the pause: the sounds before
/// it die away in it, and a stop after it is closed in it.
#[track_caller]
fn about(silences: &[f64], wanted: &[f64], what: &str) {
    assert_eq!(silences.len(), wanted.len(), "{what}: {silences:?}, not {wanted:?}");
    for (silence, wanted) in silences.iter().zip(wanted) {
        assert!((wanted - 45.0..=wanted + 75.0).contains(silence), "{what}: {silences:?}, not {wanted:?}");
    }
}

#[test]
fn the_pause_between_words_is_heard_between_the_words() {
    let text = "Danas sam vidio more i jedan brod.";
    for voice in ["zvonko", "stojan", "josip", "baba"] {
        let plain = engine(voice, 0).synthesize(text).unwrap();
        assert!(
            plain == {
                let mut untouched = Engine::new();
                untouched.set_voice(voice, &data_dir()).unwrap();
                untouched.synthesize(text).unwrap()
            }
        );
        about(&silences(&plain), &[], voice);
        for pause in [150, 300, 1000] {
            // At every rate the same, as every pause the user sets
            for speed in [1.0, 2.0] {
                let mut engine = engine(voice, pause);
                engine.update_params(|params| params.speed = speed);
                let audio = engine.synthesize(text).unwrap();
                about(&silences(&audio), &[f64::from(pause); 6], &format!("{voice}, {pause} ms at {speed}x"));
            }
        }
        // A short one lengthens the speech by itself and by no more
        let short = engine(voice, 40).synthesize(text).unwrap();
        let added = ms(short.len()) - ms(plain.len());
        assert!((80.0..=400.0).contains(&added), "{voice}: {added:.0} ms added by six pauses of 40 ms");
    }
}

/// Written as one word, or a preposition that cannot be said alone: no pause
#[test]
fn what_is_one_word_stays_whole() {
    for voice in ["zvonko", "josip"] {
        let mut engine = engine(voice, 400);
        for (text, pauses) in
            [("Došla je s Petrom.", 2), ("Moj USB radi.", 2), ("Novi ElevenLabs.", 1), ("Nema.", 0), ("USB", 0)]
        {
            let audio = engine.synthesize(text).unwrap();
            about(&silences(&audio), &vec![400.0; pauses], &format!("{voice}: {text}"));
        }
    }
}

/// The clause stays one: its melody comes down over the pauses as it does
/// without them, and no word begins or ends like a sentence.
#[test]
fn the_melody_goes_on_over_the_pauses() {
    let mut without = engine("zvonko", 0);
    let mut with = engine("zvonko", 250);
    let text = "Danas sam vidio more i mali brod.";
    let (plain, paused) = (without.synthesize(text).unwrap(), with.synthesize(text).unwrap());
    for (from, to) in [(0.0, 0.25), (0.75, 1.0)] {
        let (a, b) = (pitch_hz_in(&plain, from, to), pitch_hz_in(&paused, from, to));
        assert!((a / b - 1.0).abs() < 0.08, "{from}-{to}: {a:.0} and {b:.0} Hz");
    }
    // Apart from them the words are as loud as they were
    assert!((f64::from(peak(&plain)) / f64::from(peak(&paused)) - 1.0).abs() < 0.12);
}

/// Two words never stand closer than the pause, whatever else is between them
#[test]
fn a_shorter_pause_between_two_words_is_as_long() {
    for voice in ["zvonko", "josip"] {
        let mut engine = engine(voice, 300);
        let mut heard = |text: &str, sentence: u32, comma: u32| {
            let words = engine.params().pause_settings.word_pause_ms;
            engine.set_pause_settings(&PauseSettings {
                sentence_pause_ms: sentence,
                comma_pause_ms: comma,
                word_pause_ms: words,
                ..PauseSettings::default()
            });
            silences(&engine.synthesize(text).unwrap())
        };
        about(&heard("Dolje, mali", 100, 100), &[300.0], voice);
        about(&heard("Dolje, mali", 100, 600), &[600.0], voice);
        about(&heard("Dolje. Mali", 0, 100), &[300.0], voice);
        // The short pause inside a clock time
        about(&heard("jedan 11:40", 100, 100), &[300.0; 2], voice);
    }
    // More than the 48 words of one breath
    let words = vec!["more"; 60].join(" ");
    about(&silences(&engine("zvonko", 200).synthesize(&words).unwrap()), &[200.0; 59], "breath groups");
}

/// A host that sends an utterance in parts (a screen reader with a bookmark
/// between the words) has the pause between the parts too
#[test]
fn the_pause_stands_between_the_parts_of_an_utterance() {
    let first = TextOptions { markup: Markup::Plain, continues: false };
    let next = TextOptions { continues: true, ..first };
    let mut engine = engine("zvonko", 300);
    let mali = engine.synthesize_with("mali", first).unwrap();
    engine.synthesize_with("Dolje", first).unwrap();
    let after = engine.synthesize_with("mali", next).unwrap();
    assert!(after[..6615].iter().all(|&sample| sample == 0) && after[6615..] == mali[..]);
    // The pause of the comma is a part of it
    engine.synthesize_with("Dolje,", first).unwrap();
    assert_eq!(engine.synthesize_with("mali", next).unwrap().len(), mali.len() + 4410);
    // A new utterance begins at once
    assert!(engine.synthesize_with("mali", first).unwrap() == mali);
    // A silence the host plays itself is the pause between the two, as a
    // <break> is; the text after that one has the user's again
    engine.synthesize_with("Dolje", first).unwrap();
    engine.note_host_pause(None);
    assert!(engine.synthesize_with("mali", next).unwrap() == mali);
    assert!(engine.synthesize_with("mali", next).unwrap() == after);
    // In markup: another voice in mid-sentence, and a pause of its own
    let voices = "<speak>Dolje <voice name=\"stojan\">mali</voice></speak>";
    about(&silences(&engine.synthesize(voices).unwrap()), &[300.0], "voices");
    let own = "<speak>Dolje <break time=\"100ms\"/> mali</speak>";
    about(&silences(&engine.synthesize(own).unwrap()), &[100.0], "a break");
}

/// Songs have the rests of the song, and the name of a spelled character is
/// one thing
#[test]
fn songs_and_spelled_characters_have_no_pause_between_words() {
    for voice in ["orguljas", "solunac"] {
        let text = "Vila Velebita, ti našeg roda diko.";
        assert!(engine(voice, 500).synthesize(text).unwrap() == engine(voice, 0).synthesize(text).unwrap(), "{voice}");
    }
    for language in Language::ALL {
        for voice in ["zvonko", "josip"] {
            let spell = |word_pause_ms| {
                let mut engine = engine(voice, word_pause_ms);
                engine.set_language(Some(language));
                engine.synthesize_spelled("Aw;(ć", true).unwrap()
            };
            assert!(spell(500) == spell(0), "{voice}, {language:?}");
        }
    }
}

#[test]
fn the_pause_is_what_a_shorter_one_lacks_and_not_added_to_a_longer_one() {
    let audio = |word: u32, sentence: u32, document: &str| {
        let mut engine = engine("zvonko", word);
        engine.update_pauses(|pauses| pauses.sentence_pause_ms = sentence);
        ms(engine.synthesize(document).unwrap().len())
    };
    // Two paragraphs are a sentence's pause and a comma's apart already
    let paragraphs = "<speak><p>Dobar.</p><p>Dan.</p></speak>";
    assert_eq!(audio(500, 500, paragraphs), audio(0, 500, paragraphs));
    let longer = audio(500, 100, paragraphs) - audio(0, 100, paragraphs);
    assert!((longer - 300.0).abs() < 1.0, "{longer}");
    // What is spelled is one of the words: 600 ms before it, and behind it
    // what its own pause of about 300 lacks; none between its characters
    let spelled = "<speak>Slovo <say-as interpret-as=\"characters\">ab</say-as> dobro</speak>";
    let own = {
        let mut engine = engine("zvonko", 0);
        f64::from(engine.synthesize_spelled("b", false).unwrap().1)
    };
    let longer = audio(600, 100, spelled) - audio(0, 100, spelled);
    assert!((longer - (600.0 + 600.0 - own)).abs() < 5.0, "{longer}, own {own}");
}

#[test]
fn a_spelled_character_leaves_the_text_after_it_alone() {
    let next = TextOptions { markup: Markup::Plain, continues: true };
    let mut engine = engine("zvonko", 600);
    let alone = engine.synthesize("dan").unwrap();
    for mode in [SpellingMode::LetterSounds, SpellingMode::LetterNames] {
        engine.update_params(|params| params.spelling_mode = mode);
        engine.synthesize("Dobar").unwrap();
        engine.synthesize_spelled("a", true).unwrap();
        assert!(engine.synthesize_with("dan", next).unwrap() == alone, "{mode:?}");
    }
}

/// Polish, Spanish and English have front ends and sounds of their own: the
/// pause is as long there, the melody goes on over it, and 0 is no pause.
#[test]
fn the_pause_in_polish_spanish_and_english() {
    for (language, text, pauses) in [
        (Language::Polish, "Widzę nowy dom i małe lasy.", 5),
        (Language::Spanish, "Vamos a la nueva montaña.", 4),
        (Language::EnglishUs, "We know all our new men.", 5),
        (Language::EnglishGb, "We know all our new men.", 5),
        (Language::EnglishAu, "We know all our new men.", 5),
    ] {
        for voice in ["zvonko", "stojan", "mirsad"] {
            let say = |word_pause_ms| {
                let mut engine = engine(voice, word_pause_ms);
                engine.set_language(Some(language));
                engine.synthesize(text).unwrap()
            };
            let (plain, paused) = (say(0), say(300));
            about(&silences(&plain), &[], &format!("{voice}, {language:?}"));
            about(&silences(&paused), &vec![300.0; pauses], &format!("{voice}, {language:?}"));
            let (a, b) = (pitch_hz_in(&plain, 0.0, 0.3), pitch_hz_in(&paused, 0.0, 0.3));
            assert!((a / b - 1.0).abs() < 0.12, "{voice}, {language:?}: {a:.0} and {b:.0} Hz");
        }
    }
}

//! Recorded (concatenative) voice tests: Josip and the voices derived from
//! him (Vlado, the second recorded voice, was removed on 2026-12-01; Đedo,
//! made of him until then, is made of Josip and speaks Serbian natively, so
//! he stands for "a recorded voice whose own language is Serbian").
//!
//! Every test needs the packed recordings: `cargo xtask data` writes
//! `data/voices/Josip.bin`, and `LAPRDUS_DATA` names another directory.
//! Without them the tests fail and say so.
//!
//! The tests render a lot of audio; run them optimized:
//!
//! ```text
//! cargo test --release --test recorded
//! ```
//!
//! `LAPRDUS_TEST_INFO=1` prints the measured values behind the thresholds.

#[macro_use]
mod support;

use laprdus::engine::Error;
use laprdus::params::{NumberMode, SpellingMode};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use support::*;

const RECORDED_VOICES: [&str; 4] = ["josip", "detence", "baba", "djedo"];

/// Pitch (Hz) of a 30 ms stretch starting at a sample, by normalised
/// autocorrelation; 0 if it is not periodic enough.
fn pitch_at(audio: &[i16], start: usize) -> f64 {
    const FS: usize = 22050;
    const WINDOW: usize = 661;
    const LAG_MIN: usize = FS / 400;
    const LAG_MAX: usize = FS / 60;
    if start + WINDOW + LAG_MAX > audio.len() {
        return 0.0;
    }
    let correlation = |lag: usize| {
        let (mut num, mut e1, mut e2) = (0.0, 0.0, 0.0);
        for i in 0..WINDOW {
            let a = f64::from(audio[start + i]);
            let b = f64::from(audio[start + i + lag]);
            num += a * b;
            e1 += a * a;
            e2 += b * b;
        }
        num / (e1 * e2 + 1e-9).sqrt()
    };
    let mut best = 0.0;
    let mut best_lag = 0;
    for lag in LAG_MIN..=LAG_MAX {
        let r = correlation(lag);
        if r > best {
            best = r;
            best_lag = lag;
        }
    }
    if best < 0.7 || best_lag == 0 {
        return 0.0;
    }
    // Take the shortest lag that correlates nearly as well (octave errors)
    for div in [3, 2] {
        let lag = best_lag / div;
        if lag < LAG_MIN {
            continue;
        }
        if correlation(lag) >= 0.9 * best {
            return FS as f64 / lag as f64;
        }
    }
    FS as f64 / best_lag as f64
}

/// Median pitch over the audio (frames every 10 ms that are periodic)
fn median_pitch(audio: &[i16]) -> f64 {
    let mut values: Vec<f64> = (0..)
        .map(|k| k * 220)
        .take_while(|start| start + 1200 < audio.len())
        .map(|start| pitch_at(audio, start))
        .filter(|&p| p > 0.0)
        .collect();
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// Median pitch of the last audible 120 ms
fn final_pitch(audio: &[i16]) -> f64 {
    let floor = (peak(audio) / 50).max(1);
    let mut end = audio.len();
    while end > 0 && i32::from(audio[end - 1]).abs() < floor {
        end -= 1;
    }
    if end < 3000 {
        return 0.0;
    }
    median_pitch(&audio[end - 2900..end])
}

/// The median level of the vowel frames (12 ms, within 30 dB of the loudest,
/// their band under 3 kHz ten times the band above it), in dB.
fn vowel_level_db(x: &[i16]) -> f64 {
    const N: usize = 265;
    let (h, l) = (butterworth_3k(x, true), butterworth_3k(x, false));
    let energy = |frame: &[i16]| frame.iter().map(|&v| f64::from(v) * f64::from(v)).sum::<f64>();
    let band = |frame: &[f64]| frame.iter().map(|v| v * v).sum::<f64>();
    let top = x.chunks_exact(N).map(energy).fold(0.0, f64::max);
    let mut levels = Vec::new();
    for (k, frame) in x.chunks_exact(N).enumerate() {
        let e = energy(frame);
        let eh = band(&h[k * N..(k + 1) * N]);
        let el = band(&l[k * N..(k + 1) * N]);
        if e > top * 1e-3 && el > 10.0 * eh {
            levels.push(10.0 * (e / N as f64 + 1e-9).log10());
        }
    }
    levels.sort_by(f64::total_cmp);
    if levels.is_empty() { -200.0 } else { levels[levels.len() / 2] }
}

fn ms(audio: &[i16]) -> f64 {
    audio.len() as f64 * 1000.0 / 22050.0
}

fn dbfs(level: f64) -> f64 {
    20.0 * (level / 32768.0).log10()
}

#[test]
fn recorded_slovenian_spelling_uses_slovenian_names() {
    // Spoken by Zvonko for Josip (the next test), and Josip's again in
    // Croatian.
    let mut josip = Speaker::new("josip");
    check_slovenian_spelling(&mut josip);
}

/// Polish y, ś, ź and dz have units of their own in the recorded voice
/// (made from the e, the friction of ć and đ, the closure of d and the
/// friction of z), and no longer sound as i, š, ž and c. Josip and the voices
/// made of him do not speak Polish (the maintainer's decision of 2026-12-01:
/// Zvonko, Janusz in Polish, speaks for them), so the units are heard from
/// Josip's recordings loaded without a voice id, which speak every language;
/// they stay in the code for the day the recorded voices speak Polish.
#[test]
fn recorded_voices_have_the_polish_sounds() {
    let mut speaker = Speaker::empty();
    speaker.load_recordings(&data_dir().join("Josip.bin"), &[]).unwrap_or_else(|error| panic!("Josip.bin: {error}"));
    assert!(speaker.set_language("pl"));
    assert!(speaker.is_initialized() && !speaker.is_formant() && speaker.speaking_voice().is_none());
    for (polish, other) in [("byt", "bit"), ("oś", "osz"), ("woź", "wóż"), ("dzwon", "cwon")] {
        let (own, stand_in) = (speaker.say(polish), speaker.say(other));
        assert!(own.len() > 22050 / 10, "{polish} is silent");
        assert!(own != stand_in, "{polish} sounds as {other}");
    }

    // Chosen by id, Josip is spoken by Zvonko in Polish, and comes back in
    // Croatian.
    let text = "Dzień dobry, która jest godzina?";
    let mut zvonko = Speaker::new("zvonko");
    assert!(zvonko.set_language("pl"));
    let expected = zvonko.say(text);
    let mut josip = Speaker::new("josip");
    assert!(josip.set_language("pl"));
    assert_eq!(josip.language_code(), "pl-PL");
    assert_eq!((josip.voice_id(), josip.speaking_voice().map(|voice| voice.id)), ("josip", Some("zvonko")));
    assert!(!expected.is_empty() && josip.say(text) == expected);
    assert!(josip.set_language("hr"));
    assert_eq!(josip.speaking_voice().map(|voice| voice.id), Some("josip"));
}

#[test]
fn a_language_a_recorded_voice_does_not_speak_is_spoken_by_zvonko() {
    // The maintainer's decision of 2026-12-01: Josip and the voices made of
    // him speak Croatian, Serbian and Bosnian. In Slovenian Zvonko
    // speaks for them, with the user's settings and the host's character
    // pitch but not a derived voice's own pitch, and the recorded voice comes
    // back, its recordings still loaded, with a language it speaks.
    let text = "Dober dan, kako ste? Ura je 8:30.";
    let spelled = "Abc 1";
    let mut zvonko = Speaker::new("zvonko");
    assert!(zvonko.set_language("sl"));
    let expected = zvonko.say(text);
    let expected_spelled = zvonko.spell(spelled);
    zvonko.set_head_size(80);
    zvonko.set_pitch(1.3);
    let expected_settings = zvonko.say(text);
    assert!(!expected.is_empty() && expected_settings != expected);

    for id in ["josip", "baba", "djedo"] {
        let mut speaker = Speaker::new(id);
        let croatian = speaker.say(text);
        let memory = speaker.memory_usage();
        assert!(speaker.set_language("sl"));
        assert_eq!(speaker.language_code(), "sl-SI");
        assert_eq!((speaker.voice_id(), speaker.speaking_voice().map(|voice| voice.id)), (id, Some("zvonko")));
        assert!(speaker.say(text) == expected, "{id}");
        assert!(speaker.spell(spelled) == expected_spelled, "{id}: spelled");
        let mut streamed = Vec::new();
        let result = speaker.synthesize_streaming(text, 0, |chunk| {
            streamed.extend_from_slice(chunk);
            ControlFlow::Continue(())
        });
        assert!(result.is_ok() && streamed == expected, "{id}: streamed");
        speaker.set_head_size(80);
        speaker.set_pitch(1.3);
        assert!(speaker.say(text) == expected_settings, "{id}: settings");
        speaker.set_head_size(50);
        speaker.set_pitch(1.0);

        // A stop reaches the stand-in
        let cancel = speaker.cancel_handle();
        let mut clauses = 0;
        let stopped = speaker.synthesize_streaming(text, 0, |_| {
            clauses += 1;
            cancel.cancel();
            ControlFlow::Continue(())
        });
        assert!(matches!(stopped, Err(Error::Cancelled)) && clauses == 1, "{id}: stopped");

        // The voice comes back, nothing loaded again
        assert_eq!(speaker.memory_usage(), memory, "{id}");
        assert!(speaker.set_language("hr"));
        assert_eq!(speaker.speaking_voice().map(|voice| voice.id), Some(id));
        assert!(speaker.say(text) == croatian, "{id}: Croatian again");
    }
}

#[test]
fn spanish_is_spoken_by_zvonko_for_the_recorded_voices_and_the_singing_presets() {
    // 2026-12-03: the Spanish phones are the formant voices' alone, so even
    // recordings loaded without a voice id, which speak every other language,
    // have Zvonko for it and come back afterwards.
    let text = "¿Cómo está Rafael? Son 21 libros.";
    let mut zvonko = Speaker::new("zvonko");
    assert!(zvonko.set_language("es-419"));
    let expected = zvonko.say(text);
    assert!(!expected.is_empty());
    for id in ["josip", "baba", "djedo", "orguljas", "becarac"] {
        let mut speaker = Speaker::new(id);
        assert!(speaker.set_language("es"));
        assert_eq!((speaker.voice_id(), speaker.speaking_voice().map(|voice| voice.id)), (id, Some("zvonko")));
        assert!(speaker.say(text) == expected, "{id}");
    }
    let mut engine = Speaker::empty();
    engine.load_recordings(&data_dir().join("Josip.bin"), &[]).expect("the recordings");
    let croatian = engine.say("Dobar dan");
    assert!(engine.set_language("es-419"));
    assert!(engine.say(text) == expected, "recordings without a voice id");
    assert!(engine.set_language("hr"));
    assert!(engine.say("Dobar dan") == croatian);
}

#[test]
fn recorded_voices_speak() {
    let mut engine = Speaker::empty();
    for voice in RECORDED_VOICES {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        let audio = engine.say("Dobar dan, kako ste?");
        assert!(audio.len() > 22050 / 2, "{voice}");
        assert!(rms(&audio) > 500.0, "{voice}");
        assert!(peak(&audio) <= 32767, "{voice}");
    }
}

#[test]
fn recorded_voice_synthesis_is_deterministic() {
    let mut josip = Speaker::new("josip");
    let a = josip.say("Ponovljena rečenica.");
    let b = josip.say("Ponovljena rečenica.");
    assert!(a == b);
}

#[test]
fn the_output_starts_and_ends_quietly() {
    let mut josip = Speaker::new("josip");
    let audio = josip.say("ao");
    assert!(audio.len() > 1000);
    let limit = peak(&audio) / 10;
    for i in 0..22 {
        assert!(i32::from(audio[i]).abs() < limit, "sample {i}");
        assert!(i32::from(audio[audio.len() - 1 - i]).abs() < limit, "sample {i} from the end");
    }
}

#[test]
fn rate_changes_the_duration_not_the_pitch() {
    let mut djedo = Speaker::new("djedo");
    let text = "Ovo je rečenica za mjerenje brzine govora.";
    djedo.set_speed(1.0);
    let normal = djedo.say(text);
    let f0_normal = median_pitch(&normal);
    djedo.set_speed(2.0);
    let fast = djedo.say(text);
    djedo.set_speed(0.5);
    let slow = djedo.say(text);

    // Pauses and the minimum durations of consonants do not scale fully
    let fast_ratio = fast.len() as f64 / normal.len() as f64;
    let slow_ratio = slow.len() as f64 / normal.len() as f64;
    info!("fast {fast_ratio:.3}, slow {slow_ratio:.3}, pitch {f0_normal:.1} Hz");
    assert!(fast_ratio > 0.45);
    assert!(fast_ratio < 0.70);
    assert!(slow_ratio > 1.6);
    assert!(slow_ratio < 2.2);

    assert!(f0_normal > 70.0);
    assert!(close_to(median_pitch(&fast), f0_normal, 0.12));
    assert!(close_to(median_pitch(&slow), f0_normal, 0.12));
}

#[test]
fn a_word_of_one_vowel_is_a_syllable_of_its_own() {
    // i, a, u, o keep a full short vowel and are set off from a vowel
    // next to them by the word gap ("ja i ona" was "jajona").
    let mut engine = Speaker::empty();
    for voice in ["josip", "djedo"] {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        assert!(ms(&engine.say("Ja i ona.")) - ms(&engine.say("Ja ona.")) >= 90.0, "{voice}");
        assert!(ms(&engine.say("Idemo u Vukovar.")) - ms(&engine.say("Idemo Vukovar.")) >= 85.0, "{voice}");
    }
}

#[test]
fn user_pitch_moves_the_pitch_and_keeps_the_duration() {
    let mut josip = Speaker::new("josip");
    josip.set_inflection_level(0.0);
    let text = "Mama ima lala.";
    let normal = josip.say(text);
    josip.set_user_pitch(1.5);
    let high = josip.say(text);
    josip.set_user_pitch(0.7);
    let low = josip.say(text);

    let f0 = median_pitch(&normal);
    info!("pitch {f0:.1} Hz, high {:.1}, low {:.1}", median_pitch(&high), median_pitch(&low));
    assert!(f0 > 100.0);
    assert!(f0 < 180.0);
    assert!(close_to(median_pitch(&high), f0 * 1.5, 0.10));
    assert!(close_to(median_pitch(&low), f0 * 0.7, 0.10));
    assert!(close_to(high.len() as f64, normal.len() as f64, 0.03));
    assert!(close_to(low.len() as f64, normal.len() as f64, 0.03));
}

#[test]
fn derived_voices_differ_from_their_base_voice_in_pitch() {
    let mut engine = Speaker::empty();
    engine.set_inflection_level(0.0);
    let text = "Mama ima lala.";
    let mut pitch_of = |voice: &str| {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        median_pitch(&engine.say(text))
    };
    let josip = pitch_of("josip");
    let detence = pitch_of("detence");
    let baba = pitch_of("baba");
    let djedo = pitch_of("djedo");
    info!("josip {josip:.1} Hz, detence {detence:.1}, baba {baba:.1}, djedo {djedo:.1}");
    assert!(josip > 0.0);
    assert!(close_to(detence, josip * 1.5, 0.12));
    assert!(close_to(baba, josip * 1.2, 0.12));
    assert!(close_to(djedo, josip * 0.75, 0.12));
}

#[test]
fn a_question_ends_higher_than_a_statement() {
    let mut josip = Speaker::new("josip");
    let statement = final_pitch(&josip.say("Ona ima novi auto."));
    let question = final_pitch(&josip.say("Ona ima novi auto?"));
    info!("statement {statement:.1} Hz, question {question:.1} Hz");
    assert!(statement > 0.0);
    assert!(question > statement * 1.15);

    // At inflection level 0 both end at the voice's own pitch
    josip.set_inflection_level(0.0);
    let flat_statement = final_pitch(&josip.say("Ona ima novi auto."));
    let flat_question = final_pitch(&josip.say("Ona ima novi auto?"));
    assert!(close_to(flat_statement, flat_question, 0.05));
}

/// A stop reaches a synthesis under way: by the callback of a streaming
/// synthesis, and by the engine's cancel handle from another thread, which is
/// how a screen reader's "stop speaking" arrives. The synthesis after it is
/// whole.
#[test]
fn a_synthesis_under_way_can_be_stopped_and_the_next_one_is_whole() {
    let mut speaker = Speaker::new("josip");
    let text = "Prva rečenica. Druga rečenica. Treća rečenica.";
    let whole = speaker.say(text);
    assert!(!whole.is_empty());

    // The callback stops it after the first clause
    let mut heard = Vec::new();
    let stopped = speaker.synthesize_streaming(text, 0, |chunk| {
        heard.extend_from_slice(chunk);
        ControlFlow::Break(())
    });
    assert!(matches!(stopped, Err(Error::Cancelled)));
    assert!(!heard.is_empty() && heard.len() < whole.len());
    assert!(whole.starts_with(&heard));

    // The handle stops it: nothing after the clause that was being handed over
    let cancel = speaker.cancel_handle();
    let mut clauses = 0;
    let stopped = speaker.synthesize_streaming(text, 0, |_| {
        clauses += 1;
        cancel.cancel();
        ControlFlow::Continue(())
    });
    assert!(matches!(stopped, Err(Error::Cancelled)));
    assert_eq!(clauses, 1);

    // A stop that came before a synthesis began stops nothing
    cancel.cancel();
    assert!(speaker.say(text) == whole);
    cancel.cancel();
    let spelled = speaker.synthesize_spelled("abc", true).expect("spelled audio").0;
    assert!(!spelled.is_empty());

    // From another thread, in the middle of a long text and of a spelled one
    let long = "Ovo je jedna duga rečenica bez kraja i konca koja se ponavlja ".repeat(300);
    for spell in [false, true] {
        let finished = Arc::new(AtomicBool::new(false));
        let stopper = {
            let (cancel, finished) = (cancel.clone(), finished.clone());
            std::thread::spawn(move || {
                while !finished.load(Ordering::Relaxed) {
                    cancel.cancel();
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            })
        };
        let stopped =
            if spell { speaker.synthesize_spelled(&long, true).map(drop) } else { speaker.synthesize(&long).map(drop) };
        finished.store(true, Ordering::Relaxed);
        stopper.join().expect("the stopping thread");
        assert!(matches!(stopped, Err(Error::Cancelled)), "spelled: {spell}");
    }
    assert!(speaker.say(text) == whole);
}

/// Streaming gives the same audio as one buffer. (The stream handles of the
/// C API are tested with the C API.)
#[test]
fn streaming_gives_the_same_audio_as_one_buffer() {
    let mut josip = Speaker::new("josip");
    let text = "Prva rečenica. Druga, s zarezom, rečenica!";
    let whole = josip.say(text);
    assert!(!whole.is_empty());

    // In chunks of about 1000 samples, and every clause whole
    for chunk_ms in [1000 * 1000 / 22050, 0] {
        let mut streamed = Vec::new();
        let mut chunks = 0;
        josip
            .synthesize_streaming(text, chunk_ms, |chunk| {
                assert!(!chunk.is_empty());
                streamed.extend_from_slice(chunk);
                chunks += 1;
                ControlFlow::Continue(())
            })
            .expect("streaming synthesis");
        assert!(chunks > 1, "chunks of {chunk_ms} ms");
        assert!(streamed == whole, "chunks of {chunk_ms} ms");
    }
}

#[test]
fn a_period_inside_a_word_or_a_number_is_read_by_name() {
    // The recorded voices share the front end, so "datoteka.txt" is spoken
    // as "datoteka točka txt" (tačka for Đedo, whose own language is
    // Serbian) and "3.14" as a decimal.
    let mut engine = Speaker::new("josip");
    assert!(engine.say("datoteka.txt") == engine.say("datoteka točka txt"));
    assert!(engine.say("3.14") == engine.say("tri točka četrnaest"));
    assert!(engine.say("Kraj. Novi") != engine.say("Kraj Novi"));

    engine.set_voice("djedo").expect("djedo");
    assert!(engine.say("datoteka.txt") == engine.say("datoteka tačka txt"));
    assert!(engine.say("3,14") == engine.say("tri zarez četrnaest"));
}

#[test]
fn number_words_follow_the_chosen_language_for_recorded_voices() {
    // Josip and Đedo speak Croatian, Serbian and Bosnian: the chosen
    // language picks the number words (tisuću / hiljadu), stays across voice
    // changes, and clearing it returns to the voice's own.
    let mut engine = Speaker::new("josip");
    assert_eq!(engine.language_code(), "hr-HR");
    let croatian = engine.say("1000");
    assert!(!croatian.is_empty());
    assert!(croatian == engine.say("tisuću"));

    assert!(engine.set_language("sr"));
    assert_eq!(engine.language_code(), "sr-RS");
    assert_eq!(engine.voice_id(), "josip");
    assert!(engine.say("1000") == engine.say("hiljadu"));
    assert!(engine.say("2000") == engine.say("dve hiljade"));
    assert!(engine.say("1000") != croatian);

    assert!(engine.set_language("bs"));
    assert_eq!(engine.language_code(), "bs-BA");
    assert!(engine.say("2000") == engine.say("dvije hiljade"));

    // The chosen language stays when the voice changes ...
    engine.set_voice("djedo").expect("djedo");
    assert_eq!(engine.language_code(), "bs-BA");
    // ... and Đedo speaking Croatian says tisuću
    assert!(engine.set_language("hr-HR"));
    assert_eq!(engine.language_code(), "hr-HR");
    let djedo_croatian = engine.say("1000");
    assert!(djedo_croatian == engine.say("tisuću"));
    assert!(djedo_croatian != engine.say("hiljadu"));

    // No language: back to Đedo's native Serbian, also after later voice changes
    engine.0.set_language(None);
    assert_eq!(engine.language_code(), "sr-RS");
    assert!(engine.say("1000") == engine.say("hiljadu"));
    engine.set_voice("detence").expect("detence");
    assert_eq!(engine.language_code(), "hr-HR");
    assert!(engine.say("1000") == engine.say("tisuću"));
}

#[test]
fn spelling_works_with_a_recorded_voice() {
    let mut djedo = Speaker::new("djedo");
    let audio = djedo.spell("ab");
    assert!(audio.len() > 2000);
    assert!(rms(&audio) > 300.0);
}

#[test]
fn spelling_speed_adds_silence_without_slowing_recorded_speech() {
    for voice in ["josip", "djedo"] {
        info!("{voice}");
        let mut engine = Speaker::new(voice);
        check_spelling_pauses(&mut engine);
    }
}

#[test]
fn letter_sounds_work_with_a_recorded_voice() {
    let mut engine = Speaker::new("josip");
    engine.set_spelling_pause(0);

    // Names at the speech rate are the names spoken (sounds are the default)
    engine.set_spelling_mode(SpellingMode::LetterNames);
    engine.set_spelling_speed(100);
    let name = engine.spell("b");
    assert!(name == engine.say("be"));
    assert!(engine.spell("j") == engine.say("je"));

    // Sounds: every letter gives audible sound, different from its name
    engine.set_spelling_mode(SpellingMode::LetterSounds);
    engine.set_spelling_speed(100);
    assert!(engine.spell("b") != name);
    for letter in [
        "a", "b", "c", "č", "ć", "d", "đ", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "r", "s", "š",
        "t", "u", "v", "z", "ž", "\u{01C9}", "џ",
    ] {
        let audio = engine.spell(letter);
        assert!(audio.len() > 22050 / 25, "{letter}");
        assert!(rms(&audio) > 150.0, "{letter}");
    }

    // The foreign letters keep their names (iks, ipsilon)
    assert!(engine.spell("x") == engine.say("iks"));
    assert!(engine.spell("Y") == engine.say("ipsilon"));

    // A screen reader's "veliko N" spells the letter by its sound too
    let mut capital = engine.say("veliko");
    capital.extend(engine.spell("N"));
    assert!(engine.say("veliko N") == capital);
    assert!(engine.say("veliko N") != engine.say("veliko en"));

    // A letter alone in running text ("Obrisano B") is its sound too, an
    // audible syllable; a preposition stays one
    let deleted = engine.say("Obrisano B");
    assert!(deleted != engine.say("Obrisano be"));
    assert!(deleted.len() > engine.say("Obrisano").len() + 22050 / 10);
    let with = engine.say("s njom");

    // In name mode it is the name
    engine.set_spelling_mode(SpellingMode::LetterNames);
    assert!(engine.say("Obrisano B") == engine.say("Obrisano be"));
    assert!(engine.say("s njom") == with);

    // Đedo, whose own language is Serbian, spells with Serbian names
    engine.set_voice("djedo").expect("djedo");
    assert!(engine.spell("š") == engine.say("ša"));
}

#[test]
fn head_size_and_brightness_shape_the_recorded_voices() {
    // Head size lengthens or shortens the vocal tract through the bank warp,
    // so the formants move and the pitch stays; brightness tilts the top
    // around 1.5 kHz. 50 is the recording as it is.
    const TEXT: &str = "Pozivam Marka na mobitel.";
    let mut josip = Speaker::new("josip");
    assert_eq!(josip.params().head_size, 50);
    assert_eq!(josip.params().brightness, 50);
    let plain = josip.say(TEXT);

    // The share of the energy above about 1.5 kHz (a one-pole high-pass).
    // The thresholds were set with this value of pi.
    #[allow(clippy::approx_constant)]
    let top_share = |audio: &[i16]| {
        let (mut low, mut top, mut total) = (0.0, 0.0, 0.0);
        let coef = (-2.0 * 3.14159265 * 1500.0 / 22050.0f64).exp();
        for &s in audio {
            let s = f64::from(s);
            low = coef * low + (1.0 - coef) * s;
            let hp = s - low;
            top += hp * hp;
            total += s * s;
        }
        if total > 0.0 { top / total } else { 0.0 }
    };

    josip.set_head_size(100);
    let big = josip.say(TEXT);
    // The bank is resampled, so the length moves by a few periods' worth;
    // the pitch does not (the formants do: see "Voice quality settings" in
    // docs/formant.md for the measured spectra).
    assert!((big.len() as f64 - plain.len() as f64).abs() < 0.02 * plain.len() as f64);
    assert!(big != plain);
    let plain_pitch = median_pitch(&plain);
    info!("pitch: plain {plain_pitch:.1} Hz, head size 100 {:.1} Hz", median_pitch(&big));
    assert!((median_pitch(&big) - plain_pitch).abs() < 0.03 * plain_pitch);

    josip.set_head_size(50);
    assert!(josip.say(TEXT) == plain);

    josip.set_brightness(0);
    let dull = josip.say(TEXT);
    assert_eq!(dull.len(), plain.len());
    info!("top share: plain {:.4}, brightness 0 {:.4}", top_share(&plain), top_share(&dull));
    assert!(top_share(&dull) < top_share(&plain) * 0.7);
    josip.set_brightness(100);
    assert!(top_share(&josip.say(TEXT)) > top_share(&plain));
    josip.set_brightness(50);
    assert!(josip.say(TEXT) == plain);
}

#[test]
fn volume_scales_the_output() {
    let mut josip = Speaker::new("josip");
    let loud = josip.say("Glasno i tiho.");
    josip.set_volume(0.25);
    let quiet = josip.say("Glasno i tiho.");
    assert_eq!(quiet.len(), loud.len());
    assert!(rms(&quiet) < rms(&loud) * 0.4);
}

#[test]
fn the_volume_boost_makes_the_recorded_voices_louder_without_clipping() {
    // The recordings already touch full scale and are compressed, so a
    // limiter that does not clip gains little here: the vowels +1.1 dB for
    // Josip (the boost of 2.0 gave +5 dB by rounding the peaks off, at 10 %
    // distortion). Since November 2026 the hiss limiter takes his s, as loud
    // as his vowels, 18 dB down, so the overall level is no measure of the
    // boost any more: the vowels still rise and nothing clips.
    const TEXT: &str = "Pozivam Marka na mobitel.";
    let mut engine = Speaker::empty();
    for voice in ["josip", "baba"] {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        engine.set_volume_boost(false);
        let plain = engine.say(TEXT);
        engine.set_volume_boost(true);
        let boosted = engine.say(TEXT);
        assert_eq!(boosted.len(), plain.len(), "{voice}");
        info!("{voice} vowels: plain {} dB, boosted {} dB", vowel_level_db(&plain), vowel_level_db(&boosted));
        assert!(vowel_level_db(&boosted) > vowel_level_db(&plain) + 0.5, "{voice}");
        assert!(peak(&boosted) <= 32000, "{voice}");
        assert!(engine.say(TEXT) == boosted, "{voice}");
        // Nothing over full scale between the samples (Josip's boosted speech
        // reached +1.4 dBFS there, November 2026), and the recorded s, whose
        // hiss band is as loud as the vowel in the recording, sits about 18 dB
        // under it (the plain output holds it about 8 dB under).
        info!("{voice} true peak {} dBFS", dbfs(true_peak(&boosted)));
        assert!(true_peak(&boosted) < 32768.0 * 10f64.powf(-0.2 / 20.0), "{voice}");
        engine.set_volume_boost(false);
        let s_plain = engine.say("asa");
        engine.set_volume_boost(true);
        let s_boosted = engine.say("asa");
        let hiss = hiss_pair_db(&s_plain, &s_boosted);
        info!("{voice} hiss of asa re the vowel: plain {} dB, boosted {} dB", hiss.0, hiss.1);
        assert!(hiss.1 < hiss.0 - 5.0, "{voice}"); // the plain s is held too, 10 dB higher
        // The volume scales the boosted output
        engine.set_volume(0.5);
        let half = engine.say(TEXT);
        assert!(rms(&half) < rms(&boosted) * 0.6, "{voice}");
        engine.set_volume(1.0);
    }
}

#[test]
fn the_hiss_of_the_recorded_voices_is_held_under_the_vowels() {
    // In the recordings s, c, č and ć stand level with the vowels (Josip's s
    // and ć -0.8 and -0.6 dB re the loudest frame; Vlado's š and č, until he
    // was removed on 2026-12-01, -4.8 and -2.3), and weighted by the ear's sensitivity above them, where the
    // softest of four commercial recorded Croatian voices has them 4-8 dB
    // under. The plain output holds the hiss RECORDED_HISS_DB under the
    // nearby vowel (November 2026; -10 dB at first, -4 since 2026-11-17, when
    // listeners found the voices hard to understand and a phoneme recognizer
    // heard the sibilants right more often the less they were held), and the
    // result is the same every time.
    let mut engine = Speaker::empty();
    for (voice, text) in
        [("josip", "asa"), ("josip", "aća"), ("josip", "aca"), ("baba", "asa"), ("djedo", "asa"), ("djedo", "aća")]
    {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        let audio = engine.say(text);
        let hiss = hiss_pair_db(&audio, &audio).0;
        info!("{voice} {text}: hiss re the loudest frame {hiss} dB");
        assert!(hiss < -2.0, "{voice} {text}: {hiss} dB"); // held: measured -2.8 to -5.5
        assert!(hiss > -8.0, "{voice} {text}: {hiss} dB"); // and heard
        assert!(engine.say(text) == audio, "{voice} {text}");
    }
}

#[test]
fn affricates_keep_their_friction_at_fast_rates() {
    // A listener's report of 2026-11-17: the recorded voices swallow their
    // letters. Josip's c, ć and đ swell out of their closure with no abrupt
    // rise, so the analysis took their first sample for the release, and a
    // slot shorter than the recording kept the quiet build-up and cut the
    // friction, which comes last: at twice the rate nothing of the friction
    // of c and đ was left. The release is now the strong part of the
    // recording, and an affricate short of time is played faster, not cut.
    // Measured at 2x, the time the sound above 2 kHz stands within 20 dB of
    // the vowel: c 60 -> 84 ms, đ 40 -> 80 ms, ć 60 -> 80 ms (with the milder
    // hiss hold of the same day).
    let mut engine = Speaker::empty();
    engine.set_voice("josip").expect("josip");
    for (text, at_least) in [("aca", 48.0), ("ađa", 32.0), ("aća", 40.0)] {
        engine.set_speed(2.0);
        let fast = hiss_ms(&engine.say(text));
        engine.set_speed(1.0);
        let normal = hiss_ms(&engine.say(text));
        info!("josip {text}: hiss {normal} ms at 1.0, {fast} ms at 2.0");
        assert!(fast >= at_least, "josip {text}: {fast} ms of hiss at 2.0");
        assert!(fast < normal, "josip {text}: {fast} ms at 2.0, {normal} ms at 1.0");
    }
}

#[test]
fn a_stop_that_begins_a_word_has_its_closure() {
    // The closure of a stop was written only after another sound, and the
    // word gap before a word-initial stop had reset that: "ona kuka" had the
    // 22 ms of the gap before its first k and 49 ms of closure before its
    // second. The gap is now a part of the closure and the rest follows it.
    let mut engine = Speaker::empty();
    engine.set_voice("josip").expect("josip");
    let initial = gaps(&engine.say("ona kaka")).longest_ms;
    let inside = gaps(&engine.say("onakaka")).longest_ms;
    info!("josip: silence before k, word-initial {initial} ms, inside a word {inside} ms");
    assert!(initial >= 36.0, "{initial} ms");
    assert!(initial <= inside + 16.0, "{initial} ms, inside a word {inside} ms");
}

#[test]
fn the_hiss_hold_lets_go_where_the_hiss_ends() {
    // Found by the sound alone, the hold of the hissing consonants released
    // over 15 ms into the vowel after them and took 2 to 8 dB off its first
    // 10 to 25 ms above 2 kHz, where a vowel's F2 and F3 say which consonant
    // came before it; it also held the burst of t. Confined to the spans of
    // the sibilants and f that the planner lays out, it leaves every sample
    // from 6 ms after the span as it was.
    use laprdus::audio::boost::{limit_hiss, limit_hiss_in};
    let fs = 22050.0f32;
    let tone = |i: usize| {
        let t = i as f32 / fs;
        0.5 * (2.0 * std::f32::consts::PI * 200.0 * t).sin() + 0.05 * (2.0 * std::f32::consts::PI * 2500.0 * t).sin()
    };
    // a vowel, 80 ms of hiss (white noise, differenced: its weight at the top), a vowel
    let (vowel, hiss) = (2205usize, 1764usize);
    let mut seed = 12345u32;
    let mut last = 0f32;
    let wave: Vec<f32> = (0..2 * vowel + hiss)
        .map(|i| {
            if (vowel..vowel + hiss).contains(&i) {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 8) as f32 / 8_388_608.0 - 1.0;
                let out = 0.4 * (noise - last);
                last = noise;
                out
            } else {
                tone(i)
            }
        })
        .collect();
    let power = |x: &[f32]| x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / x.len() as f64;

    let mut confined = wave.clone();
    let span = vowel..vowel + hiss;
    limit_hiss_in(&mut confined, fs, -10.0, Some(std::slice::from_ref(&span)));
    let held = 10.0
        * (power(&confined[vowel + 220..vowel + hiss - 220]) / power(&wave[vowel + 220..vowel + hiss - 220])).log10();
    info!("the hiss inside its span: {held} dB");
    assert!(held < -3.0, "{held} dB");
    let after = vowel + hiss + 132; // 6 ms
    assert!(confined[after..] == wave[after..], "the vowel after the span is touched");
    assert!(confined[..vowel - 66] == wave[..vowel - 66], "the vowel before the span is touched");

    // by the sound alone the hold reaches into the vowel after it
    let mut free = wave.clone();
    limit_hiss(&mut free, fs, -10.0);
    assert!(free[after..] != wave[after..]);
}

#[test]
fn the_recorded_voices_do_not_clip_at_full_volume() {
    // The recordings touch full scale, and at full volume Vlado and Đedo drove
    // the soft knee of the renderer so hard that above 5 kHz half of Đedo's
    // sound was its distortion (November 2026): the waveshaping residual of a
    // paragraph -31 dB for Đedo, -38 for Vlado, -45 for Josip. A limiter at
    // unity gain now holds the peaks under the knee after the volume
    // (-51, -55, -55 dB measured; the true peak -0.6 to -0.9 dBTP), and an
    // utterance at half volume is what it was. Đedo is made of Josip since
    // 2026-12-01 and Vlado is gone.
    let text = "Dobar dan, kako ste? Danas je lijep dan, pa smo otišli u šetnju uz rijeku.";
    let mut engine = Speaker::empty();
    for voice in ["djedo", "josip"] {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        engine.set_volume(1.0);
        let full = engine.say(text);
        engine.set_volume(0.5);
        let half = engine.say(text);
        assert_eq!(full.len(), half.len(), "{voice}");
        let waveshaping = waveshaping_db(&full, &half);
        info!("{voice}: waveshaping {waveshaping} dB, true peak {} dBFS", dbfs(true_peak(&full)));
        assert!(waveshaping < -45.0, "{voice}: {waveshaping} dB");
        assert!(true_peak(&full) < 32768.0 * 10f64.powf(-0.2 / 20.0), "{voice}");
        assert!(peak(&full) <= (32767.0 * 0.9f32) as i32 + 1, "{voice}"); // under the knee
    }
    engine.set_volume(1.0);
}

#[test]
fn recorded_voices_share_surname_stress_and_vowel_length() {
    const CASES: [(&str, &str); 18] = [
        ("Isaković", "Ìsaković"),
        ("Isakovića", "Ìsakovića"),
        ("Isakovićevima", "Ìsakovićevima"),
        ("Исаковић", "Ìsaković"),
        ("Spasojević", "Spàsojević"),
        ("Spasojevićem", "Spàsojevićem"),
        ("Spasojevićevima", "Spàsojevićevima"),
        ("Спасојевић", "Spàsojević"),
        ("Isaković i Spasojević", "Ìsaković i Spàsojević"),
        ("Knezović", "Knȇzović"),
        ("Knezovića", "Knȇzovića"),
        ("Knezovićevima", "Knȇzovićevima"),
        ("Кнезовић", "Knȇzović"),
        ("Knežević", "Knéžević"),
        ("Kneževićem", "Knéževićem"),
        ("Kneževićevima", "Knéževićevima"),
        ("Кнежевић", "Knéžević"),
        ("Knezović i Knežević", "Knȇzović i Knéžević"),
    ];
    let mut engine = Speaker::empty();
    let mut failures = Failures::new();
    for voice in RECORDED_VOICES {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        for (plain, accented) in CASES {
            let audio = engine.say(plain);
            failures.check(!audio.is_empty(), || format!("{voice}: no audio for {plain}"));
            failures.check(audio == engine.say(accented), || format!("{voice}: {plain} is not {accented}"));
        }
        // Initial stress must not return to a; changing only a's length
        // must make the output longer. The same check protects short o.
        let mut differs = |a: &str, b: &str| {
            failures.check(engine.say(a) != engine.say(b), || format!("{voice}: {a} sounds like {b}"));
        };
        differs("Isaković", "Isàković");
        differs("Spasojević", "Spasòjević");
        differs("Spasojević", "Spasójević");
        differs("Knezović", "Knézović");
        differs("Knežević", "Knȇžević");
        let mut shorter = |a: &str, b: &str| {
            failures
                .check(engine.say(a).len() < engine.say(b).len(), || format!("{voice}: {a} is not shorter than {b}"));
        };
        shorter("Isaković", "Ìsāković");
        shorter("Spasojević", "Spàsōjević");
        shorter("Knȅzović", "Knezović");
        shorter("Knèžević", "Knežević");
    }
    failures.finish();
}

#[test]
fn recorded_voices_pause_between_telephone_groups() {
    let mut josip = Speaker::new("josip");
    josip.set_number_mode(NumberMode::DigitByDigit);
    let spoken = josip.say("00385 91/123-4567");
    assert!(!spoken.is_empty());
    assert!(spoken == josip.say("nula nula tri osam pet, devet jedan, jedan dva tri, četiri pet šest sedam"));
    josip.set_comma_pause(0);
    let without = josip.say("00385911234567");
    josip.set_comma_pause(100);
    let with = josip.say("00385911234567");
    assert_eq!(with.len(), without.len() + 3 * 2205);
    // The plus sign taken by a screen reader: the same groups
    assert!(
        josip.say(" 385 91 123 4567  ") == josip.say("tri osam pet, devet jedan, jedan dva tri, četiri pet šest sedam")
    );
}

/// Recorded voices pause inside a time and before a cell's address.
///
/// The short pauses of a clock time, a numeric date and a cell's address (a
/// listener's report of November 2026; see the formant tests): the recorded
/// voices render the parts of the clause one after another as well.
#[test]
fn recorded_voices_pause_inside_a_time_and_before_a_cells_address() {
    let mut engine = Speaker::empty();
    for voice in ["josip", "djedo", "detence"] {
        engine.set_voice(voice).unwrap_or_else(|error| panic!("{voice}: {error}"));
        let cell = engine.say("Marjan A17");
        assert!(!cell.is_empty(), "{voice}");
        assert!(cell == engine.say("Marjan \u{FDD2} A\u{FDD1} sedamnaest"), "{voice}");
        assert!(cell != engine.say("Marjan A sedamnaest"), "{voice}");
        // NVDA in Excel: the address as two words, two spaces after every item
        assert!(engine.say("Marjan   A 17  ") == cell, "{voice}");
        // Samples of pause at a comma pause of 100 ms: half of it, 1102
        // samples, inside a time or a date, the whole before a cell's address
        for (text, samples) in
            [("Marjan A17", 2205), ("12:30:45", 2 * 1102), ("10.11.2026.", 2 * 1102), ("Dobar dan svima", 0)]
        {
            engine.set_comma_pause(0);
            let without = engine.say(text);
            engine.set_comma_pause(100);
            let with = engine.say(text);
            assert_eq!(with.len(), without.len() + samples, "{voice}: {text}");
        }
        assert!(engine.say("10.11.2026.") == engine.say("10. 11. 2026."), "{voice}");
    }
}

#[test]
fn recorded_voices_speak_currency_signs_and_localized_amounts() {
    let mut josip = Speaker::new("josip");
    let expected = josip.say("minus dvije tisuće petsto zarez nula nula eura");
    assert!(!expected.is_empty());
    assert!(josip.say("−2.500,00 €") == expected);
    assert!(josip.say("Stanje $2,150.00") == josip.say("Stanje dvije tisuće sto pedeset zarez nula nula dolara"));
}

/// Bass, midrange and treble (the maintainer's requests of 2026-12-01 and
/// 2026-12-02): a shelf below 200 Hz, a peak at 1 kHz and a shelf above 4 kHz,
/// -12 dB at 0 to +12 dB at 100, on every voice; 50 leaves the sound exactly
/// as it is, and a raised band is held under the output's ceiling, not
/// clipped.
fn check_tone(voice: &str, text: &str, ceiling: i32) {
    let mut speaker = Speaker::new(voice);
    let plain = speaker.say(text);
    speaker.set_bass(50);
    speaker.set_mid(50);
    speaker.set_treble(50);
    assert!(speaker.say(text) == plain, "{voice}: 50, 50 and 50 change nothing");
    // A raised band is held under the ceiling by the limiter at full volume
    for [bass, mid, treble] in [[100, 100, 100], [50, 100, 50], [100, 50, 100]] {
        speaker.set_bass(bass);
        speaker.set_mid(mid);
        speaker.set_treble(treble);
        let shaped = speaker.say(text);
        assert_eq!(shaped.len(), plain.len(), "{voice} {bass} {mid} {treble}");
        assert!(peak(&shaped) <= ceiling, "{voice} {bass} {mid} {treble}: peak {}", peak(&shaped));
    }
    // The gains are measured 12 dB under full volume, where the limiter, whose
    // gain moves from syllable to syllable, leaves every band as it is. Each
    // setting in its own band: the bass below its corner, the midrange around
    // its peak, the treble above its corner.
    speaker.set_volume(0.25);
    const BANDS: [(f64, f64); 3] = [(40.0, 150.0), (800.0, 1250.0), (5000.0, 10000.0)];
    let levels = |pcm: &[i16]| {
        let spectrum = power_spectrum(pcm);
        BANDS.map(|(low, high)| band_db(&spectrum, low, high))
    };
    speaker.set_bass(50);
    speaker.set_mid(50);
    speaker.set_treble(50);
    let before = levels(&speaker.say(text));
    for setting in [[0, 50, 50], [100, 50, 50], [50, 0, 50], [50, 100, 50], [50, 50, 0], [50, 50, 100], [0, 100, 0]] {
        let [bass, mid, treble] = setting;
        speaker.set_bass(bass);
        speaker.set_mid(mid);
        speaker.set_treble(treble);
        let after = levels(&speaker.say(text));
        let change: Vec<f64> = after.iter().zip(&before).map(|(after, before)| after - before).collect();
        info!(
            "{voice} bass {bass} midrange {mid} treble {treble}: low {:+.1} dB, middle {:+.1} dB, high {:+.1} dB",
            change[0], change[1], change[2]
        );
        let expected = |value: i32| f64::from(value - 50) / 50.0 * 12.0;
        for (band, (change, value)) in change.iter().zip(setting).enumerate() {
            // The other two bands reach a little into each band, and the
            // lowest band reaches up to the bass shelf's corner
            assert!((change - expected(value)).abs() < 4.0, "{voice} {setting:?}: band {band} {change:.1} dB");
        }
    }
}

#[test]
fn bass_midrange_and_treble_shape_the_recorded_voices() {
    // The recorded voices' plain output stays under their knee of 0.9. A text
    // without hissing consonants: Josip's s, š, c and č reach full scale in
    // the recordings, so a raised treble on them can only be held by the
    // limiter (+4 dB above 5 kHz at 100 in a sentence full of them, +8 in
    // this one), where the formant voices' sibilants lie 15 dB under their
    // vowels and have the room.
    check_tone("josip", "Mama ima lala, a Ana je doma.", (32767.0f32 * 0.9) as i32 + 1);
}

/// The bass shelf rings on behind the last sound; the clause fades it out (ISSUES.md I-273).
#[test]
fn a_raised_bass_does_not_end_in_a_tick() {
    for voice in ["josip", "detence", "djedo"] {
        let mut speaker = Speaker::new(voice);
        for bass in [75, 100] {
            speaker.update_params(|params| params.bass = bass);
            let audio = speaker.say("Dobar dan");
            let last = audio.iter().rposition(|&sample| sample != 0).expect("speech");
            let step = audio[last.saturating_sub(40)..].windows(2).map(|w| (i32::from(w[0]) - i32::from(w[1])).abs());
            assert!(step.max().unwrap_or(0) < 700, "{voice} at {bass}");
            assert!(i32::from(audio[last]).abs() < 300, "{voice} at {bass}: {}", audio[last]);
        }
    }
}

/// A line without punctuation is spoken in breath groups: its time grows with its length and not
/// with its square, and a stop ends it at once (ISSUES.md I-272).
#[test]
fn a_long_line_of_a_recorded_voice_can_be_stopped() {
    let mut speaker = Speaker::new("josip");
    // Up to 48 words nothing changes
    let words = |n: usize| vec!["kuća"; n].join(" ");
    let one = speaker.say(&words(40)).len();
    let ten = speaker.say(&words(400)).len();
    assert!((ten as f64 / one as f64 - 10.0).abs() < 1.0, "{ten} of {one}");

    let cancel = speaker.cancel_handle();
    let stopper = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        cancel.cancel();
        std::time::Instant::now()
    });
    let stopped = speaker.synthesize(&words(6000));
    let ended = std::time::Instant::now();
    let asked = stopper.join().expect("the stopping thread");
    assert!(matches!(stopped, Err(Error::Cancelled)));
    let waited = ended.saturating_duration_since(asked);
    assert!(waited < std::time::Duration::from_secs(3), "{waited:?}");
}

#[test]
fn a_long_consonant_over_the_border_of_a_word_is_heard() {
    let pairs: &[(&str, &str)] =
        &[("pod tim uvjetima", "po tim uvjetima"), ("iz sela", "i sela"), ("od toga", "o toga")];
    check_long_consonants("josip", &[("hr", pairs), ("sr", pairs)]);
}

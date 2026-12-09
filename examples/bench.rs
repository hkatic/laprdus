//! Timings of the engine, to compare a change with what was there before:
//!
//! ```text
//! cargo xtask data
//! cargo run --release --example bench
//! ```
//!
//! For each of three voices (a formant voice, a recorded one and a derived
//! one): the time to load the voice, to speak a short phrase (what a screen
//! reader sends most), to speak a paragraph and how many times faster than
//! real time that is, and the time until the first clause of the paragraph is
//! handed over by the streaming synthesis. Then the time of a change of voice
//! and of language. The best of several runs is printed: the least disturbed.
//!
//! Then English, whose lexicon (2 MB) and rules are read when an English
//! text is first spoken in the process: that first phrase is timed once, as
//! a screen reader meets it, and then each accent as above.

use laprdus::engine::Engine;
use laprdus::language::Language;
use std::ops::ControlFlow;
use std::path::Path;
use std::time::{Duration, Instant};

const PHRASE: &str = "Postavke, gumb";
const PARAGRAPH: &str = "Jutros je na zagrebačkom Glavnom kolodvoru vlak iz Splita kasnio četrdeset minuta, \
    a putnici su strpljivo čekali na peronu. Je li itko znao zašto? Nitko nije rekao ništa: razglas je šutio, \
    šalteri su bili zatvoreni, a ploča s polascima pokazivala je samo crtice. Tek oko 8:30 stigla je obavijest \
    da je kvar na pruzi kod Karlovca otklonjen i da će vlak stići za 15 minuta! Ljudi su odahnuli, kupili kavu \
    i novine, pa nastavili čekati, ovaj put malo mirnije.";

const ENGLISH_PHRASE: &str = "Settings, button";
const ENGLISH_PARAGRAPH: &str = "This morning the train from Edinburgh was forty minutes late, and the passengers \
    waited patiently on the platform. Did anyone know why? Nobody said a thing: the announcements were silent, \
    the ticket office was closed, and the departure board showed nothing but dashes. Only at about 8:30 did a \
    notice arrive that the fault on the line near Preston had been cleared and that the train would arrive in \
    15 minutes! People breathed a sigh of relief, bought coffee and a newspaper, and went on waiting, a little \
    more calmly this time.";

fn best(runs: usize, mut run: impl FnMut() -> Duration) -> Duration {
    (0..runs).map(|_| run()).min().unwrap_or_default()
}

fn timed<T>(run: impl FnOnce() -> T) -> (Duration, T) {
    let start = Instant::now();
    let value = run();
    (start.elapsed(), value)
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

fn main() {
    let data = std::env::var("LAPRDUS_DATA").unwrap_or_else(|_| "data/voices".into());
    let data = Path::new(&data);
    let dictionary = Path::new("data/dictionary/internal.json");

    for voice in ["zvonko", "josip", "djedo"] {
        let load = best(5, || {
            timed(|| {
                let mut engine = Engine::new();
                engine.set_voice(voice, data).expect("the voice loads (cargo xtask data)");
                engine.dictionary().load_file(dictionary);
                // The first synthesis pays for what is built on first use.
                engine.synthesize("a").expect("audio");
            })
            .0
        });

        let mut engine = Engine::new();
        engine.set_voice(voice, data).expect("the voice loads");
        engine.dictionary().load_file(dictionary);

        let phrase = best(200, || timed(|| engine.synthesize(PHRASE).expect("audio")).0);
        let mut samples = 0;
        let paragraph = best(10, || {
            let (time, audio) = timed(|| engine.synthesize(PARAGRAPH).expect("audio"));
            samples = audio.len();
            time
        });
        let first_clause = best(10, || {
            let start = Instant::now();
            let mut first = None;
            let _ = engine.synthesize_streaming(PARAGRAPH, 0, |_| {
                first = Some(start.elapsed());
                ControlFlow::Break(())
            });
            first.unwrap_or_default()
        });
        let seconds = samples as f64 / f64::from(laprdus::SAMPLE_RATE);
        println!(
            "{voice:8} load {:7.2} ms | phrase {:6.3} ms | paragraph {:7.2} ms for {seconds:5.2} s ({:5.0}x real time) | first clause {:6.2} ms",
            ms(load),
            ms(phrase),
            ms(paragraph),
            seconds / paragraph.as_secs_f64(),
            ms(first_clause),
        );
    }

    // Changes of voice and of language, as a settings screen or a screen
    // reader's language switching makes them, each followed by a phrase.
    let mut engine = Engine::new();
    let switch = |engine: &mut Engine, from: &str, to: &str| {
        best(5, || {
            engine.set_voice(from, data).expect("the voice loads");
            engine.synthesize(PHRASE).expect("audio");
            timed(|| {
                engine.set_voice(to, data).expect("the voice loads");
                engine.synthesize(PHRASE).expect("audio");
            })
            .0
        })
    };
    for (from, to) in [("zvonko", "josip"), ("josip", "zvonko"), ("detence", "baba"), ("baba", "djedo")] {
        println!("voice {from} -> {to}: {:.2} ms", ms(switch(&mut engine, from, to)));
    }
    engine.set_voice("zvonko", data).expect("the voice loads");
    let language = best(20, || {
        engine.set_language(Some(Language::parse("hr").expect("a language")));
        engine.synthesize(PHRASE).expect("audio");
        timed(|| {
            engine.set_language(Some(Language::parse("sr").expect("a language")));
            engine.synthesize(PHRASE).expect("audio");
        })
        .0
    });
    println!("language hr -> sr: {:.2} ms", ms(language));

    // English: the first phrase of the process reads the lexicon and the
    // rules; nothing English has been spoken before this point
    let mut engine = Engine::new();
    engine.set_voice("zvonko", data).expect("the voice loads");
    engine.set_language(Some(Language::EnglishUs));
    let (first, _) = timed(|| engine.synthesize(ENGLISH_PHRASE).expect("audio"));
    println!("english, first phrase of the process (reads the lexicon): {:.2} ms", ms(first));
    for language in Language::ENGLISH {
        engine.set_language(Some(language));
        let phrase = best(200, || timed(|| engine.synthesize(ENGLISH_PHRASE).expect("audio")).0);
        let mut samples = 0;
        let paragraph = best(10, || {
            let (time, audio) = timed(|| engine.synthesize(ENGLISH_PARAGRAPH).expect("audio"));
            samples = audio.len();
            time
        });
        let first_clause = best(10, || {
            let start = Instant::now();
            let mut first = None;
            let _ = engine.synthesize_streaming(ENGLISH_PARAGRAPH, 0, |_| {
                first = Some(start.elapsed());
                ControlFlow::Break(())
            });
            first.unwrap_or_default()
        });
        let seconds = samples as f64 / f64::from(laprdus::SAMPLE_RATE);
        println!(
            "{:8} phrase {:6.3} ms | paragraph {:7.2} ms for {seconds:5.2} s ({:5.0}x real time) | first clause {:6.2} ms",
            language.code(),
            ms(phrase),
            ms(paragraph),
            seconds / paragraph.as_secs_f64(),
            ms(first_clause),
        );
    }
    let english = best(20, || {
        engine.set_language(Some(Language::Croatian));
        engine.synthesize(PHRASE).expect("audio");
        timed(|| {
            engine.set_language(Some(Language::EnglishGb));
            engine.synthesize(ENGLISH_PHRASE).expect("audio");
        })
        .0
    });
    println!("language hr -> en-GB: {:.2} ms", ms(english));
}

//
//  LaprdusTests.swift
//  LaprdusTests
//

import Foundation
import Testing
@testable import Laprdus

// MARK: - Engine

@Suite(.serialized)
struct EngineTests {

    @Test func voiceRegistryExposesAllVoices() throws {
        let ids = VoiceCatalog.all.map(\.id)
        #expect(ids == ["josip", "detence", "baba", "djedo",
                        "zvonko", "stojan", "mirsad",
                        "orguljas", "dalmacija_klapa", "trubac", "harmonikas",
                        "sevdalija", "sazlija", "lika_velebit", "solunac",
                        "sarajevo_bembasa", "becarac"])
        // Names come from the registry, without a language or a prefix.
        #expect(VoiceCatalog.voice(withID: "djedo")?.displayName == "Đedo")
        #expect(VoiceCatalog.voice(withID: "dalmacija_klapa")?.displayName == "Dalmacija Klapa")
        #expect(VoiceCatalog.voice(withID: "zvonko")?.localizedName == "Zvonko")
    }

    /// The names of 2026-12-01: the formant voices are named in each
    /// language, the recorded voices speak Croatian, Serbian and Bosnian.
    @Test func voicesAreNamedInTheLanguagesTheySpeak() throws {
        let croatian = try #require(Language.language(matching: "hr"))
        let serbian = try #require(Language.language(matching: "sr"))
        let bosnian = try #require(Language.language(matching: "bs"))
        let slovenian = try #require(Language.language(matching: "sl"))
        let stojan = try #require(VoiceCatalog.voice(withID: "stojan"))
        #expect(stojan.name(in: croatian) == "Krešimir")
        #expect(stojan.name(in: serbian) == "Stojan")
        let zvonko = try #require(VoiceCatalog.voice(withID: "zvonko"))
        #expect(zvonko.name(in: slovenian) == "Boštjan")
        let josip = try #require(VoiceCatalog.voice(withID: "josip"))
        #expect(josip.speaks(bosnian))
        #expect(!josip.speaks(slovenian))
        #expect(VoiceCatalog.voice(withID: "dalmacija_klapa")?.speaks(slovenian) == true)
        #expect(VoiceCatalog.voices(for: slovenian).count == 13)
        #expect(VoiceCatalog.voices(for: croatian).count == 17)
        #expect(VoiceCatalog.voice(withID: "djedo")?.baseVoiceID == "josip")
        // Polish (2026-12-01): Janusz, Franciszek, Piotr; not the recorded voices
        let polish = try #require(Language.language(matching: "pl"))
        #expect(zvonko.name(in: polish) == "Janusz")
        #expect(stojan.name(in: polish) == "Franciszek")
        #expect(VoiceCatalog.voice(withID: "mirsad")?.name(in: polish) == "Piotr")
        #expect(!josip.speaks(polish))
        #expect(VoiceCatalog.voices(for: polish).count == 13)
    }

    /// A picker shows the saved voice also where it does not speak the
    /// language (an earlier version could save Josip with Slovenian), once,
    /// in registry order.
    @Test func pickerShowsTheSavedVoiceInEveryLanguage() throws {
        let croatian = try #require(Language.language(matching: "hr"))
        let slovenian = try #require(Language.language(matching: "sl"))
        let slovenianPicker = VoiceCatalog.pickerVoices(for: slovenian, saved: "josip").map(\.id)
        #expect(slovenianPicker.count == 14)
        #expect(slovenianPicker.first == "josip")
        #expect(VoiceCatalog.pickerVoices(for: slovenian, saved: "zvonko").count == 13)
        // An old id is the voice it became
        #expect(VoiceCatalog.pickerVoices(for: slovenian, saved: "vlado").map(\.id).contains("josip"))
        let croatianPicker = VoiceCatalog.pickerVoices(for: croatian, saved: "josip").map(\.id)
        #expect(croatianPicker.count == 17)
        #expect(Set(croatianPicker).count == 17)
    }

    /// A voice's language code is only its native one, and Zvonko is the
    /// default for every language.
    @Test func formantVoicesHaveTheirOwnLanguages() throws {
        #expect(VoiceCatalog.voice(withID: "zvonko")?.languageCode == "hr-HR")
        #expect(VoiceCatalog.voice(withID: "stojan")?.languageCode == "sr-RS")
        #expect(VoiceCatalog.voice(withID: "mirsad")?.languageCode == "bs-BA")
        #expect(VoiceCatalog.defaultVoiceID == "zvonko")
        #expect(VoiceCatalog.defaultVoiceID(forLanguage: "hr-HR") == "zvonko")
        #expect(VoiceCatalog.defaultVoiceID(forLanguage: "sr-RS") == "zvonko")
        #expect(VoiceCatalog.defaultVoiceID(forLanguage: "bs-BA") == "zvonko")
        #expect(VoiceCatalog.defaultVoiceID(forLanguage: "sl-SI") == "zvonko")
        #expect(VoiceCatalog.defaultVoiceID(forLanguage: "pl-PL") == "zvonko")
        #expect(LaprdusEngine.defaultVoiceID == "zvonko")
    }

    @Test func renamedVoiceIDsResolveToTheNewVoices() throws {
        #expect(VoiceCatalog.canonicalVoiceID("vlado") == "josip")
        #expect(VoiceCatalog.canonicalVoiceID("djed") == "djedo")
        #expect(VoiceCatalog.canonicalVoiceID("dijete") == "detence")
        #expect(VoiceCatalog.canonicalVoiceID("baka") == "baba")
        #expect(VoiceCatalog.canonicalVoiceID("klapa") == "dalmacija_klapa")
        #expect(VoiceCatalog.canonicalVoiceID("pjevac") == "lika_velebit")
        #expect(VoiceCatalog.canonicalVoiceID("pevac") == "solunac")
        #expect(VoiceCatalog.canonicalVoiceID("solist") == "sarajevo_bembasa")
        #expect(VoiceCatalog.canonicalVoiceID("zvonko") == "zvonko")
        #expect(VoiceCatalog.voice(withID: "djed")?.id == "djedo")
        #expect(VoiceCatalog.voice(withID: "pjevac")?.isSinging == true)

        // The engine takes the old id too and reports the new one.
        let engine = try LaprdusEngine()
        try engine.loadVoice("djed", dictionaries: .bundledOnly)
        #expect(engine.currentVoice == "djedo")
        #expect(try engine.synthesize("Dobar dan").samples.count > 0)
        try engine.loadVoice("vlado", dictionaries: .bundledOnly)
        #expect(engine.currentVoice == "josip")
    }

    @Test func languagesComeFromTheEngine() throws {
        #expect(Language.all.map(\.code) == [
            "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL", "es-419", "en-US", "en-GB", "en-AU",
        ])
        #expect(Language.all.map(\.shortCode) == ["hr", "sr", "bs", "sl", "pl", "es", "en_us", "en_gb", "en_au"])
        #expect(Language.all.map(\.englishName) == [
            "Croatian", "Serbian", "Bosnian", "Slovenian", "Polish", "Spanish",
            "English (United States)", "English (United Kingdom)", "English (Australia)",
        ])
        #expect(LaprdusEngine.languages.count == 9)
        #expect(Language.language(matching: "sr")?.code == "sr-RS")
        #expect(Language.language(matching: "bs_BA")?.code == "bs-BA")
        #expect(Language.language(matching: "sl")?.code == "sl-SI")
        #expect(Language.language(matching: "sl-SI")?.code == "sl-SI")
        #expect(Language.language(matching: "pl")?.code == "pl-PL")
        #expect(Language.language(matching: "pl_PL")?.code == "pl-PL")
        #expect(Language.language(matching: "sr-Latn-RS")?.code == "sr-RS")
        // One Latin American profile for every Spanish tag (2026-12-03)
        for tag in ["es", "es-419", "es_419", "es-MX", "es-PA", "es-ES"] {
            #expect(Language.language(matching: tag)?.code == "es-419")
        }
        #expect(Language.language(matching: "HR-hr")?.code == "hr-HR")
        #expect(Language.language(matching: "de-DE") == nil)
        #expect(Language.language(matching: "") == nil)
        #expect(Language.language(matching: VoiceCatalog.defaultLanguageCode) != nil)
    }

    /// English is three languages, its accents (2026-12-08): a language of
    /// the app is named with its accent, and English alone is none of them.
    @Test func anEnglishIsNamedWithItsAccent() throws {
        #expect(Language.language(matching: "en-US")?.shortCode == "en_us")
        #expect(Language.language(matching: "en_GB")?.code == "en-GB")
        #expect(Language.language(matching: "en_au")?.code == "en-AU")
        #expect(Language.language(matching: "EN-gb")?.code == "en-GB")
        #expect(Language.language(matching: "en") == nil)
        #expect(Language.language(matching: "en-CA") == nil)
        // The languages of the picker have names of their own
        let names = Set(Language.all.map(\.localizedName))
        #expect(names.count == Language.all.count)
    }

    /// What the system's languages mean for the user, by the engine's rule:
    /// the region chooses the accent; English alone is the English chosen,
    /// else that of the device's region, else American.
    @Test func englishOfTheSystemIsResolvedByTheEngine() throws {
        #expect(Language.spoken(for: "en-GB")?.code == "en-GB")
        #expect(Language.spoken(for: "en-AU", chosenEnglish: "en-US", region: "GB")?.code == "en-AU")
        #expect(Language.spoken(for: "en-NZ")?.code == "en-AU")
        #expect(Language.spoken(for: "en-IE")?.code == "en-GB")
        #expect(Language.spoken(for: "en-CA")?.code == "en-US")
        #expect(Language.spoken(for: "en", chosenEnglish: "en-GB", region: "US")?.code == "en-GB")
        #expect(Language.spoken(for: "en", region: "AU")?.code == "en-AU")
        #expect(Language.spoken(for: "en-HR", region: "HR")?.code == "en-US")
        #expect(Language.spoken(for: "en")?.code == "en-US")
        #expect(Language.spoken(for: "sl-SI", chosenEnglish: "en-GB", region: "AU")?.code == "sl-SI")
        #expect(Language.spoken(for: "sr-Latn-RS")?.code == "sr-RS")
        #expect(Language.spoken(for: "de-DE") == nil)
        // A new installation: the first preferred language Laprdus speaks
        #expect(Language.defaultCode(preferred: ["de-DE", "hr-HR", "en-GB"], region: "DE") == "hr-HR")
        #expect(Language.defaultCode(preferred: ["en-GB", "hr-HR"], region: "HR") == "en-GB")
        #expect(Language.defaultCode(preferred: ["en-HR", "hr-HR"], region: "HR") == "en-US")
        #expect(Language.defaultCode(preferred: ["en", "hr-HR"], region: "AU") == "en-AU")
        #expect(Language.defaultCode(preferred: ["de-DE", "fr-FR"], region: "DE") == "hr-HR")
        #expect(Language.defaultCode(preferred: [], region: nil) == "hr-HR")
    }

    /// Only a language spelled phonemically can be spelled by the sounds of
    /// its letters; Polish, Spanish and English are spelled by the letter
    /// names, and the settings hide the switch for them (the maintainer's
    /// rule of 2026-12-02).
    @Test func onlyAPhonemicLanguageIsSpelledBySound() throws {
        #expect(Language.all.filter(\.spellsBySound).map(\.shortCode) == ["hr", "sr", "bs", "sl"])
        #expect(Language.language(matching: "pl")?.spellsBySound == false)
        #expect(Language.language(matching: "es-419")?.spellsBySound == false)
        #expect(Language.language(matching: "en-GB")?.spellsBySound == false)
    }

    /// Michael, John and Chris are the voices of English, in each accent,
    /// and the three accents do not sound alike: the same text renders
    /// differently in each, and differently from Croatian.
    @Test func englishHasThreeAccentsAndThreeVoices() throws {
        let croatian = try #require(Language.language(matching: "hr"))
        let englishes = try ["en-US", "en-GB", "en-AU"].map { try #require(Language.language(matching: $0)) }
        for english in englishes {
            #expect(VoiceCatalog.voices(for: english).map(\.id) == ["zvonko", "stojan", "mirsad"])
            #expect(VoiceCatalog.voices(for: english).map { $0.name(in: english) } == ["Michael", "John", "Chris"])
            #expect(VoiceCatalog.voice(withID: "josip")?.speaks(english) == false)
            #expect(VoiceCatalog.voice(withID: "dalmacija_klapa")?.speaks(english) == false)
            // The saved voice is listed where it does not speak the language
            #expect(VoiceCatalog.pickerVoices(for: english, saved: "josip").map(\.id)
                == ["josip", "zvonko", "stojan", "mirsad"])
            #expect(english.sampleText.hasPrefix("Hello."))
            #expect(english.isAccent)
            #expect(english.dictionaryCode == "en")
        }
        #expect(!croatian.isAccent)
        #expect(croatian.dictionaryCode == "hr")

        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        let text = "The car is parked far away, by the water."
        var renderings: [[Int16]] = []
        try engine.setLanguage("hr")
        renderings.append(try engine.synthesize(text).samples)
        for english in englishes {
            try engine.setLanguage(english.code)
            #expect(engine.currentLanguage == english.code)
            renderings.append(try engine.synthesize(text).samples)
        }
        for (index, rendering) in renderings.enumerated() {
            #expect(!rendering.isEmpty)
            for other in renderings[..<index] {
                #expect(rendering != other)
            }
        }
        // A recorded voice does not speak English: Michael speaks for it
        try engine.setLanguage("en-GB")
        let michael = try engine.synthesize(text).samples
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        #expect(engine.currentVoice == "josip")
        #expect(try engine.synthesize(text).samples == michael)
    }

    /// Once chosen, the language sticks across voice changes, and every
    /// voice speaks it: Josip reads "1000" as hiljadu in Serbian, so the
    /// Serbian rendering differs from the Croatian one of the same text.
    @Test func chosenLanguageSurvivesVoiceChanges() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        #expect(engine.currentLanguage == "hr-HR")
        #expect(engine.chosenLanguage == nil)
        let croatian = try engine.synthesize("1000 i 200").samples

        try engine.setLanguage("sr-RS")
        #expect(engine.currentLanguage == "sr-RS")
        #expect(engine.chosenLanguage == "sr-RS")
        let serbian = try engine.synthesize("1000 i 200").samples
        #expect(!serbian.isEmpty)
        #expect(serbian != croatian)

        // A voice change keeps the chosen language, a recorded voice included.
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        #expect(engine.currentLanguage == "sr-RS")
        #expect(try engine.synthesize("1000 i 200").samples.count > 0)
        try engine.loadVoice("mirsad", dictionaries: .bundledOnly)
        #expect(engine.currentLanguage == "sr-RS")

        try engine.setLanguage("bs")
        #expect(engine.currentLanguage == "bs-BA")
        try engine.setLanguage("sl")
        #expect(engine.currentLanguage == "sl-SI")
        #expect(try engine.synthesize("Dober dan, kako ste?").samples.count > 0)
        try engine.setLanguage("pl")
        #expect(engine.currentLanguage == "pl-PL")
        #expect(try engine.synthesize("Dzień dobry, jak się masz?").samples.count > 0)
        try engine.setLanguage("es")
        #expect(engine.currentLanguage == "es-419")
        let spanish = try engine.synthesize("1000 i 200").samples
        #expect(!spanish.isEmpty && spanish != croatian && spanish != serbian)
        try engine.setLanguage("bs")
        #expect(throws: LaprdusEngineError.self) {
            try engine.setLanguage("xx-YY")
        }
        #expect(engine.currentLanguage == "bs-BA")
    }

    /// The system voice list: every voice in every language it speaks, each
    /// entry naming both, and the identifiers map back to what they name.
    @Test func providerVoicesCoverEveryVoiceInEveryLanguageItSpeaks() throws {
        let entries = VoiceCatalog.providerVoices
        #expect(entries.count == 89)
        #expect(Set(entries.map(\.identifier)).count == 89)
        for language in Language.all {
            let voices = ["sl": 13, "pl": 13, "es": 3, "en_us": 3, "en_gb": 3, "en_au": 3][language.shortCode] ?? 17
            #expect(entries.filter { $0.language == language }.count == voices)
        }
        // English: Michael, John and Chris in each accent, the accent in the identifier
        #expect(entries.last?.identifier == "com.hrvojekatic.laprdus.mirsad.en_au")
        #expect(entries.filter { $0.language.shortCode == "en_gb" }.map(\.identifier) == [
            "com.hrvojekatic.laprdus.zvonko.en_gb",
            "com.hrvojekatic.laprdus.stojan.en_gb",
            "com.hrvojekatic.laprdus.mirsad.en_gb",
        ])
        #expect(entries.filter { $0.language.shortCode == "en_us" }.map { $0.voice.name(in: $0.language) }
            == ["Michael", "John", "Chris"])
        let johnAustralian = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.stojan.en_au"))
        #expect(johnAustralian.voice.id == "stojan")
        #expect(johnAustralian.language.code == "en-AU")
        // A voice that does not speak English is the default voice in it,
        // and English without its accent names no voice
        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.becarac.en_gb")?.voice.id == "zvonko")
        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.zvonko.en") == nil)
        #expect(!entries.contains { $0.identifier == "com.hrvojekatic.laprdus.josip.sl" })
        #expect(entries.first?.identifier == "com.hrvojekatic.laprdus.josip.hr")
        #expect(entries.contains { $0.identifier == "com.hrvojekatic.laprdus.zvonko.sr" })
        #expect(entries.contains { $0.identifier == "com.hrvojekatic.laprdus.sarajevo_bembasa.bs" })
        #expect(entries.contains { $0.identifier == "com.hrvojekatic.laprdus.zvonko.sl" })
        #expect(!entries.contains { $0.identifier == "com.hrvojekatic.laprdus.josip.pl" })
        // Spanish is the last language before the three Englishes
        #expect(entries.last { $0.language.shortCode == "es" }?.identifier == "com.hrvojekatic.laprdus.mirsad.es")
        #expect(entries.firstIndex { $0.language.shortCode == "es" }! < entries.firstIndex { $0.language.shortCode == "en_us" }!)
        #expect(entries.contains { $0.identifier == "com.hrvojekatic.laprdus.zvonko.pl" })
        #expect(entries.contains { $0.identifier == "com.hrvojekatic.laprdus.becarac.pl" })
        #expect(entries.filter { $0.language.shortCode == "es" }.map { $0.voice.name(in: $0.language) }
            == ["Mateo", "Gabriel", "Rafael"])
        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.becarac.es")?.voice.id == "zvonko")
        // Josip in Slovenian, kept by a host from before 2026-12-01: Zvonko
        let josipSlovenian = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.josip.sl"))
        #expect(josipSlovenian.voice.id == "zvonko")
        #expect(josipSlovenian.language.code == "sl-SI")
        // Đedo in Polish, listed by the first Polish test builds: Zvonko
        let djedoPolish = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.djedo.pl"))
        #expect(djedoPolish.voice.id == "zvonko")
        #expect(djedoPolish.language.code == "pl-PL")

        for entry in entries {
            let resolved = try #require(VoiceCatalog.providerVoice(forIdentifier: entry.identifier))
            #expect(resolved.voice.id == entry.voice.id)
            #expect(resolved.language.code == entry.language.code)
        }

        // An identifier from before 2.0 is the voice in its native language.
        let legacy = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.stojan"))
        #expect(legacy.voice.id == "stojan")
        #expect(legacy.language.code == "sr-RS")
        let renamed = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.djed"))
        #expect(renamed.voice.id == "djedo")
        #expect(renamed.language.code == "sr-RS")
        let renamedWithLanguage = try #require(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.pevac.hr"))
        #expect(renamedWithLanguage.voice.id == "solunac")
        #expect(renamedWithLanguage.language.code == "hr-HR")

        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.example.voice.compact.hr-HR.Other") == nil)
        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.nobody.hr") == nil)
        #expect(VoiceCatalog.providerVoice(forIdentifier: "com.hrvojekatic.laprdus.zvonko.en") == nil)
    }

    @Test func formantVoicesSynthesizeAndSwitchBack() throws {
        let engine = try LaprdusEngine()
        for id in ["zvonko", "stojan", "mirsad"] {
            try engine.loadVoice(id, dictionaries: .bundledOnly)
            #expect(engine.currentVoice == id)
            let chunk = try engine.synthesize("Dobar dan, kako ste?")
            #expect(chunk.samples.count > 22050 / 2)
            #expect(chunk.sampleRate == 22050)
            let spelled = try engine.synthesize("Č", spelled: true)
            #expect(spelled.samples.count > 0)
        }
        // Back to a recorded voice: its data has to be loaded again.
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        let chunk = try engine.synthesize("Dobar dan!")
        #expect(chunk.samples.count > 0)
    }

    /// A spelled character ends with the spelling pause unless the caller
    /// asks to place that pause itself; its length is reported either way,
    /// and ordinary text owes none. The speech extension relies on this to
    /// put only the comma pause between a spelled badge count and the text
    /// after it.
    @Test func spelledTextReportsItsFinalPause() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        let withPause = try engine.synthesize("1", spelled: true)
        let without = try engine.synthesize("1", spelled: true, finalPause: false)
        #expect(withPause.finalPause > 0.2)
        #expect(without.finalPause == withPause.finalPause)
        let pauseSamples = Int(withPause.finalPause * withPause.sampleRate)
        #expect(abs(withPause.samples.count - without.samples.count - pauseSamples) < 50)
        #expect(try engine.synthesize("Tab").finalPause == 0)
    }

    @Test func derivedVoicesReferenceBasePitch() throws {
        let detence = try #require(VoiceCatalog.voice(withID: "detence"))
        #expect(detence.basePitch == 1.5)
        #expect(!detence.isPhysical)
        let josip = try #require(VoiceCatalog.voice(withID: "josip"))
        #expect(josip.isPhysical)
    }

    @Test func synthesizesAudioForCroatianText() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        #expect(engine.isInitialized)
        let chunk = try engine.synthesize("Dobar dan!")
        #expect(chunk.samples.count > 0)
        #expect(chunk.sampleRate == 22050)
        #expect(chunk.channels == 1)
    }

    @Test func synthesizesSpelledCharacter() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        let chunk = try engine.synthesize("Č", spelled: true)
        #expect(chunk.samples.count > 0)
    }

    @Test func switchingToDerivedVoiceWorks() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("baba", dictionaries: .bundledOnly)
        #expect(engine.currentVoice == "baba")
        let chunk = try engine.synthesize("Dobar dan")
        #expect(chunk.samples.count > 0)
    }

    @Test func appliesSettingsWithoutError() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("josip", dictionaries: .bundledOnly)
        var snapshot = SettingsSnapshot()
        snapshot.speed = 1.5
        snapshot.pitch = 1.2
        snapshot.volume = 0.8
        snapshot.numberMode = 1
        snapshot.sentencePause = 250
        engine.apply(snapshot)
        let chunk = try engine.synthesize("Broj 123.")
        #expect(chunk.samples.count > 0)
    }

    /// The volume boost at 75 makes the same text louder without clipping,
    /// for both kinds of voices, 100 is louder still and 0 quieter, and the
    /// volume still scales the result.
    @Test func volumeBoostRaisesTheLevelWithoutClipping() throws {
        let engine = try LaprdusEngine()
        for voice in ["zvonko", "josip"] {
            try engine.loadVoice(voice, dictionaries: .bundledOnly)
            var snapshot = SettingsSnapshot()
            engine.apply(snapshot)
            let plain = try engine.synthesize("Pozivam Marka na mobitel.")
            snapshot.volumeBoost = 75
            engine.apply(snapshot)
            let boosted = try engine.synthesize("Pozivam Marka na mobitel.")
            engine.setTransientParameters(speed: 1.0, userPitch: 1.0, volume: 0.5)
            let half = try engine.synthesize("Pozivam Marka na mobitel.")
            func rms(_ s: [Int16]) -> Double {
                let sum = s.reduce(0.0) { $0 + Double($1) * Double($1) }
                return (sum / Double(max(s.count, 1))).squareRoot()
            }
            #expect(boosted.samples.count == plain.samples.count)
            #expect(rms(boosted.samples) > rms(plain.samples) * 1.15, "boost is louder for \(voice)")
            #expect(boosted.samples.allSatisfy { abs(Int($0)) <= 32000 }, "no clipping for \(voice)")
            #expect(rms(half.samples) < rms(boosted.samples) * 0.6, "volume scales the boost for \(voice)")
            snapshot.volumeBoost = 100
            engine.apply(snapshot)
            let loudest = try engine.synthesize("Pozivam Marka na mobitel.")
            #expect(rms(loudest.samples) > rms(boosted.samples) * 1.3, "100 is the loudest for \(voice)")
            snapshot.volumeBoost = 0
            engine.apply(snapshot)
            let quiet = try engine.synthesize("Pozivam Marka na mobitel.")
            #expect(rms(quiet.samples) < rms(plain.samples) * 0.4, "0 is quieter for \(voice)")
        }
    }

    /// Bass, midrange and treble (2026-12-01, the midrange 2026-12-02)
    /// change the sound of every voice, not its timing, and 50 leaves it
    /// exactly as it is.
    @Test func bassMidrangeAndTrebleShapeEveryVoice() throws {
        let engine = try LaprdusEngine()
        let text = "Mama ima lala, a Ana je doma."
        for voice in ["zvonko", "josip"] {
            try engine.loadVoice(voice, dictionaries: .bundledOnly)
            var snapshot = SettingsSnapshot()
            engine.apply(snapshot)
            let plain = try engine.synthesize(text)
            #expect(!plain.samples.isEmpty)
            for (bass, mid, treble) in [(0, 50, 50), (100, 50, 50), (50, 0, 50), (50, 100, 50), (50, 50, 0), (50, 50, 100)] {
                snapshot.bass = bass
                snapshot.mid = mid
                snapshot.treble = treble
                engine.apply(snapshot)
                let shaped = try engine.synthesize(text)
                let name = "\(voice) bass \(bass) midrange \(mid) treble \(treble)"
                #expect(shaped.samples.count == plain.samples.count, "\(name)")
                #expect(shaped.samples != plain.samples, "\(name)")
            }
            snapshot.bass = SettingsSnapshot.defaultBass
            snapshot.mid = SettingsSnapshot.defaultMid
            snapshot.treble = SettingsSnapshot.defaultTreble
            engine.apply(snapshot)
            #expect(try engine.synthesize(text).samples == plain.samples, "\(voice): 50, 50 and 50 change nothing")
        }
    }

    @Test func formantSettingsChangeTheFormantVoices() throws {
        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        var snapshot = SettingsSnapshot()
        engine.apply(snapshot)
        let normal = try engine.synthesize("Dobar dan, kako ste?")

        // Acceleration 2.0 at speed 1.0 is speed 2.0: about half as long.
        snapshot.acceleration = 2.0
        engine.apply(snapshot)
        let fast = try engine.synthesize("Dobar dan, kako ste?")
        #expect(fast.samples.count < normal.samples.count * 7 / 10)

        // A monotone has the same length and different samples.
        snapshot.acceleration = 1.0
        snapshot.inflectionLevel = 0.0
        engine.apply(snapshot)
        let flat = try engine.synthesize("Dobar dan, kako ste?")
        #expect(flat.samples.count == normal.samples.count)
        #expect(flat.samples != normal.samples)

        // The formant voices take the wider rate range.
        snapshot.inflectionLevel = 0.5
        snapshot.speed = 0.25
        engine.apply(snapshot)
        let slowest = try engine.synthesize("Dobar dan, kako ste?")
        #expect(slowest.samples.count > normal.samples.count * 3)

        // Brightness 0 (the bare pulse) changes the sound, not the timing.
        snapshot.speed = 1.0
        snapshot.brightness = 0
        engine.apply(snapshot)
        let dull = try engine.synthesize("Dobar dan, kako ste?")
        #expect(dull.samples.count == normal.samples.count)
        #expect(dull.samples != normal.samples)
        snapshot.brightness = SettingsSnapshot.defaultBrightness

        // Kind from the registry: no data file means formant, a formant
        // voice with a base voice sings.
        #expect(VoiceCatalog.voice(withID: "zvonko")?.isFormant == true)
        #expect(VoiceCatalog.voice(withID: "josip")?.isFormant == false)
        #expect(VoiceCatalog.voice(withID: "baba")?.isFormant == false)
        #expect(VoiceCatalog.voice(withID: "baba")?.isSinging == false)
        #expect(VoiceCatalog.voice(withID: "dalmacija_klapa")?.isFormant == true)
        #expect(VoiceCatalog.voice(withID: "dalmacija_klapa")?.isSinging == true)
        #expect(VoiceCatalog.voice(withID: "becarac")?.isSinging == true)
        #expect(VoiceCatalog.voice(withID: "zvonko")?.isSinging == false)
        #expect(VoiceCatalog.all.filter(\.isSinging).count == 10)
        #expect(VoiceCatalog.all.filter(\.isFormant).count == 13)
        #expect((VoiceCatalog.voice(withID: "zvonko")?.nominalWordsPerMinute ?? 0) > 100)
    }
}

// MARK: - Dictionary store

struct DictionaryStoreTests {

    private func makeStore() throws -> (DictionaryStore, URL) {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("LaprdusTests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return (DictionaryStore(directory: dir), dir)
    }

    @Test func missingFileYieldsEmptyList() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(try store.load(.main).isEmpty)
    }

    @Test func saveAndLoadRoundTrip() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let entry = DictionaryEntry(
            grapheme: "ZG",
            phoneme: "Ze Ge",
            caseSensitive: true,
            wholeWord: false,
            comment: "Zagreb plates"
        )
        try store.save([entry], type: .main)
        let loaded = try store.load(.main)
        #expect(loaded.count == 1)
        #expect(loaded[0].grapheme == "ZG")
        #expect(loaded[0].phoneme == "Ze Ge")
        #expect(loaded[0].caseSensitive == true)
        #expect(loaded[0].wholeWord == false)
        #expect(loaded[0].comment == "Zagreb plates")
    }

    @Test func writtenFormatMatchesSharedDictionaryFormat() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        try store.save([DictionaryEntry(grapheme: "Facebook", phoneme: "Fejzbuk")], type: .main)
        let data = try Data(contentsOf: store.fileURL(for: .main))
        let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(root["version"] as? String == "1.0")
        let entries = try #require(root["entries"] as? [[String: Any]])
        #expect(entries.count == 1)
        #expect(entries[0]["grapheme"] as? String == "Facebook")
        // An empty comment is omitted from the written file.
        #expect(entries[0]["comment"] == nil)
    }

    /// The keys the engine reads (`Kind::entry_keys()`); the manual shows the
    /// spelling dictionary with the first two. Of such a file the editor listed
    /// nothing, and the next save emptied it (ISSUES.md I-294).
    @Test func entriesWithTheKeysOfTheirKindAreListedAndKept() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let spelling = """
        {"version":"1.0","entries":[
            {"character":".","pronunciation":"točka"},
            {"character":"","grapheme":"+","pronunciation":null,"phoneme":"plus","comment":"znak"},
            {"grapheme":"#","phoneme":"ljestve"},
            {"pronunciation":"nothing to match"},
            5
        ]}
        """
        try Data(spelling.utf8).write(to: store.fileURL(for: .spelling))

        let loaded = try store.load(.spelling)
        #expect(loaded.map(\.grapheme) == [".", "+", "#"])
        #expect(loaded.map(\.phoneme) == ["točka", "plus", "ljestve"])
        #expect(loaded.map(\.comment) == ["", "znak", ""])
        try store.save(loaded + [DictionaryEntry(grapheme: "@", phoneme: "at")], type: .spelling)
        #expect(try store.load(.spelling).map(\.phoneme) == ["točka", "plus", "ljestve", "at"])

        try Data(#"{"entries":[{"emoji":"🐒","text":"majmun"}]}"#.utf8).write(to: store.fileURL(for: .emoji))
        #expect(try store.load(.emoji).map(\.phoneme) == ["majmun"])

        // The keys of one kind are none in another
        try Data(spelling.utf8).write(to: store.fileURL(for: .main))
        #expect(try store.load(.main).map(\.grapheme) == ["+", "#"])
    }

    /// What the engine forgives in a file edited by hand, the editor does too.
    @Test func commentsAndTrailingCommasCostNoEntry() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let json = """
        {"entries": [
            {"grapheme": "a", "phoneme": "b",},   // a note
            /* {"grapheme": "x", "phoneme": "y"}, */
            {"grapheme": "http://c", "phoneme": "d"},
        ]}
        """
        try Data(json.utf8).write(to: store.fileURL(for: .main))
        #expect(try store.load(.main).map(\.grapheme) == ["a", "http://c"])
    }

    /// A file whose content is not known is not written over (ISSUES.md I-294).
    @Test func aFileThatCannotBeReadIsNotWritten() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = store.fileURL(for: .main)
        let entry = DictionaryEntry(grapheme: "e", phoneme: "f")
        let unreadable = [
            // No comma between two entries
            Data(#"{"entries":[{"grapheme":"a","phoneme":"b"} {"grapheme":"c","phoneme":"d"}]}"#.utf8),
            // The č of a Windows code page
            Data(#"{"entries":[{"grapheme":""#.utf8) + Data([0xE8]) + Data(#"aj","phoneme":"b"}]}"#.utf8),
        ]
        for content in unreadable {
            try content.write(to: url)
            #expect(throws: UnreadableDictionaryError.self) { try store.load(.main) }
            #expect(throws: UnreadableDictionaryError.self) { try store.save([entry], type: .main) }
            #expect(try Data(contentsOf: url) == content)
        }

        // An empty file, and one with a line break alone, has nothing to lose
        for content in [Data(), Data("\r\n".utf8)] {
            try content.write(to: url)
            #expect(try store.load(.main).isEmpty)
            try store.save([entry], type: .main)
            #expect(try store.load(.main).map(\.phoneme) == ["f"])
        }
    }

    @Test func dictionaryTypesUseSharedFileNames() {
        #expect(DictionaryType.main.fileName == "user.json")
        #expect(DictionaryType.spelling.fileName == "spelling.json")
        #expect(DictionaryType.emoji.fileName == "emoji.json")
        #expect(DictionaryType.accents.fileName == "accents.json")
        #expect(DictionaryStore.accentLexiconFileName == "accents.json")
    }

    /// Every dictionary has a file for every language and one for each
    /// language, named as the engine reads them (2026-12-01).
    @Test func dictionaryFilesOfALanguageAreNamedAfterIt() throws {
        let croatian = try #require(Language.language(matching: "hr"))
        let serbian = try #require(Language.language(matching: "sr"))
        let bosnian = try #require(Language.language(matching: "bs"))
        let slovenian = try #require(Language.language(matching: "sl"))
        #expect(DictionaryType.main.fileName(for: nil) == "user.json")
        #expect(DictionaryType.main.fileName(for: slovenian) == "user_sl.json")
        #expect(DictionaryType.spelling.fileName(for: croatian) == "spelling_hr.json")
        #expect(DictionaryType.emoji.fileName(for: serbian) == "emoji_sr.json")
        #expect(DictionaryType.accents.fileName(for: bosnian) == "accents_bs.json")
        #expect(DictionaryStore.languages.count == Language.dictionaries.count + 1)
        #expect(DictionaryStore.languages[0] == nil)
        #expect(DictionaryStore.languages.compactMap { $0 }.map(\.shortCode) == ["hr", "sr", "bs", "sl", "pl", "es", "en"])
        // English has one set of files for its three accents
        let english = try #require(Language.dictionary(matching: "en"))
        #expect(english.localizedName == String(localized: "English"))
        #expect(english.englishName == "English")
        #expect(DictionaryType.main.fileName(for: english) == "user_en.json")
        for accent in ["en-US", "en-GB", "en-AU"] {
            let language = try #require(Language.language(matching: accent))
            #expect(DictionaryType.accents.fileName(for: language) == "accents_en.json")
            #expect(Language.dictionary(matching: language.shortCode) == english)
        }
        #expect(Language.dictionary(matching: "sl") == slovenian)
        #expect(Language.dictionary(matching: "de") == nil)

        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(store.fileURL(for: .main).lastPathComponent == "user.json")
        #expect(store.fileURL(for: .main, language: slovenian).lastPathComponent == "user_sl.json")
        #expect(store.fileURL(for: .accents, language: croatian).lastPathComponent == "accents_hr.json")
    }

    /// The file of a language and the file for every language are separate
    /// dictionaries: saving one leaves the others alone.
    @Test func dictionariesOfLanguagesAreKeptApart() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let croatian = try #require(Language.language(matching: "hr"))
        let slovenian = try #require(Language.language(matching: "sl"))

        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Zagreb")], type: .main)
        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge", comment: "sl")], type: .main, language: slovenian)
        #expect(FileManager.default.fileExists(atPath: dir.appendingPathComponent("user.json").path))
        #expect(FileManager.default.fileExists(atPath: dir.appendingPathComponent("user_sl.json").path))
        #expect(!FileManager.default.fileExists(atPath: dir.appendingPathComponent("user_hr.json").path))

        #expect(try store.load(.main).map(\.phoneme) == ["Zagreb"])
        let slovenianEntries = try store.load(.main, language: slovenian)
        #expect(slovenianEntries.map(\.phoneme) == ["Ze Ge"])
        #expect(slovenianEntries.map(\.comment) == ["sl"])
        #expect(try store.load(.main, language: croatian).isEmpty)
        #expect(try store.load(.spelling, language: slovenian).isEmpty)

        // Written in the shared format, as the file for every language is
        let data = try Data(contentsOf: store.fileURL(for: .main, language: slovenian))
        let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(root["version"] as? String == "1.0")
        let raw = try #require(root["entries"] as? [[String: Any]])
        #expect(raw.first?["grapheme"] as? String == "ZG")
        #expect(raw.first?["phoneme"] as? String == "Ze Ge")

        // An accent entry without a language in the file of one language is
        // of that language, as the engine reads it, and is saved with it
        try #"{ "entries": [ { "word": "balk'o:n*" } ] }"#
            .write(to: store.fileURL(for: .accents, language: croatian), atomically: true, encoding: .utf8)
        let accents = try store.load(.accents, language: croatian)
        #expect(accents.map(\.grapheme) == ["balk'o:n*"])
        #expect(accents.map(\.language) == ["hr"])
        try store.save(accents, type: .accents, language: croatian)
        let saved = try Data(contentsOf: store.fileURL(for: .accents, language: croatian))
        let savedRoot = try #require(try JSONSerialization.jsonObject(with: saved) as? [String: Any])
        let savedEntries = try #require(savedRoot["entries"] as? [[String: Any]])
        #expect(savedEntries.first?["word"] as? String == "balk'o:n*")
        #expect(savedEntries.first?["language"] as? String == "hr")
        #expect(try store.load(.accents).isEmpty)
    }

    /// A file of one language that changes, appears or disappears changes
    /// the stamp, so the running speech extension reloads the dictionaries.
    @Test func stampCoversTheFilesOfEveryLanguage() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let slovenian = try #require(Language.language(matching: "sl"))

        let before = store.dictionaryState(userDictionariesEnabled: true)
        #expect(before.stamp == "absent")
        #expect(before.directory == dir)
        #expect(store.dictionaryState(userDictionariesEnabled: false).directory == nil)

        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge")], type: .main, language: slovenian)
        let appeared = store.dictionaryState(userDictionariesEnabled: true)
        #expect(appeared.stamp != before.stamp)
        #expect(appeared.stamp.contains("user_sl.json"))
        // Only the files for every language are listed by type
        #expect(appeared.urls.isEmpty)
        #expect(appeared.accentLexiconURL == nil)

        try store.save([DictionaryEntry(grapheme: "kontr'o:l*")], type: .accents, language: slovenian)
        #expect(store.dictionaryState(userDictionariesEnabled: true).stamp != appeared.stamp)

        try FileManager.default.removeItem(at: store.fileURL(for: .main, language: slovenian))
        try FileManager.default.removeItem(at: store.fileURL(for: .accents, language: slovenian))
        #expect(store.dictionaryState(userDictionariesEnabled: true).stamp == before.stamp)
    }

    /// A user entry in user_sl.json is spoken in Slovenian and not in
    /// Croatian, and goes with the user dictionaries when they are switched
    /// off.
    @Test func userDictionaryOfALanguageAppliesOnlyInThatLanguage() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let slovenian = try #require(Language.language(matching: "sl"))

        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: store.dictionaryState(userDictionariesEnabled: true))
        try engine.setLanguage("sl")
        let plainSlovenian = try engine.synthesize("Kvak").samples
        try engine.setLanguage("hr")
        let plainCroatian = try engine.synthesize("Kvak").samples

        try store.save(
            [DictionaryEntry(grapheme: "Kvak", phoneme: "to je zelo dolga beseda namesto ene kratke")],
            type: .main,
            language: slovenian
        )
        engine.syncDictionaries(store.dictionaryState(userDictionariesEnabled: true))
        try engine.setLanguage("sl")
        let slovenianEntry = try engine.synthesize("Kvak").samples
        try engine.setLanguage("hr")
        let croatianEntry = try engine.synthesize("Kvak").samples
        #expect(slovenianEntry.count > plainSlovenian.count * 2)
        #expect(croatianEntry == plainCroatian)

        // User dictionaries off: the bundled ones alone
        engine.syncDictionaries(store.dictionaryState(userDictionariesEnabled: false))
        try engine.setLanguage("sl")
        #expect(try engine.synthesize("Kvak").samples == plainSlovenian)
    }

    @Test func accentEntryWithWordAndVerbIsLoadedAsBoth() throws {
        // The engine rejects such an entry; the editor shows it as two, so
        // that the next save loses neither half
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        let json = """
        {"entries":[{"word":"k'ontrola","verb":"ur'e:d=i<p","language":"hr","comment":"both"},{"comment":"nothing"}]}
        """
        try json.data(using: .utf8)!.write(to: store.fileURL(for: .accents))

        let loaded = try store.load(.accents)
        #expect(loaded.map(\.grapheme) == ["k'ontrola", "ur'e:d=i<p"])
        #expect(loaded.map(\.isVerb) == [false, true])
        #expect(loaded.map(\.language) == ["hr", "hr"])
        #expect(loaded.map(\.comment) == ["both", "both"])
    }

    @Test func accentEntriesRoundTripThroughTheirOwnKeys() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let entries = [
            DictionaryEntry(grapheme: "kontr'o:l*", comment: "kontróla"),
            DictionaryEntry(grapheme: "ur'e:d=i<p", isVerb: true, language: "hr"),
            DictionaryEntry(grapheme: "dir'ektor*", language: "sr"),
        ]
        try store.save(entries, type: .accents)
        #expect(store.accentLexiconURL == store.fileURL(for: .accents))

        // Written as the engine reads it: word/verb, language, comment
        let data = try Data(contentsOf: store.accentLexiconURL)
        let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let raw = try #require(root["entries"] as? [[String: Any]])
        #expect(raw.count == 3)
        #expect(raw[0]["word"] as? String == "kontr'o:l*")
        #expect(raw[0]["comment"] as? String == "kontróla")
        #expect(raw[0]["language"] == nil)
        #expect(raw[0]["grapheme"] == nil)
        #expect(raw[1]["verb"] as? String == "ur'e:d=i<p")
        #expect(raw[1]["language"] as? String == "hr")
        #expect(raw[2]["word"] as? String == "dir'ektor*")
        #expect(raw[2]["language"] as? String == "sr")

        let loaded = try store.load(.accents)
        #expect(loaded.map(\.grapheme) == ["kontr'o:l*", "ur'e:d=i<p", "dir'ektor*"])
        #expect(loaded.map(\.isVerb) == [false, true, false])
        #expect(loaded.map(\.language) == ["", "hr", "sr"])
        #expect(loaded[0].comment == "kontróla")

        // The saved file is the accent lexicon the engine loads
        let state = store.dictionaryState(userDictionariesEnabled: true)
        #expect(state.accentLexiconURL == store.accentLexiconURL)
        #expect(state.urls[.accents] == nil)
    }

    @Test func accentEntriesAreCheckedByTheEngine() {
        #expect(LaprdusEngine.checkAccentLexicon(
            DictionaryStore.accentLexicon(of: DictionaryEntry(grapheme: "kontr'o:l*"))) == nil)
        #expect(LaprdusEngine.checkAccentLexicon(
            DictionaryStore.accentLexicon(of: DictionaryEntry(grapheme: "ur'e:d=i<p", isVerb: true, language: "bs"))) == nil)
        // No stress mark: refused, with the entry named in the reason
        let reason = LaprdusEngine.checkAccentLexicon(
            DictionaryStore.accentLexicon(of: DictionaryEntry(grapheme: "kontrola")))
        #expect(reason?.hasPrefix("kontrola") == true)
        // A word saved as a verb has no class
        #expect(LaprdusEngine.checkAccentLexicon(
            DictionaryStore.accentLexicon(of: DictionaryEntry(grapheme: "kontr'o:l*", isVerb: true))) != nil)
    }

    @Test func stateIsEmptyWhenUserDictionariesAreDisabled() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge")], type: .main)
        let state = store.dictionaryState(userDictionariesEnabled: false)
        #expect(state.userDictionaryURL == nil)
        #expect(state.stamp == DictionaryState.bundledOnly.stamp)
    }

    @Test func stateIncludesTheAccentLexicon() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let before = store.dictionaryState(userDictionariesEnabled: true)
        #expect(before.accentLexiconURL == nil)
        #expect(before.stamp == "absent")

        try #"{ "entries": [ { "word": "balk'o:n*" } ] }"#
            .write(to: store.accentLexiconURL, atomically: true, encoding: .utf8)
        let after = store.dictionaryState(userDictionariesEnabled: true)
        #expect(after.accentLexiconURL == store.accentLexiconURL)
        #expect(after.urls.isEmpty)
        #expect(after.stamp != before.stamp)
        #expect(store.dictionaryState(userDictionariesEnabled: false).accentLexiconURL == nil)
    }

    @Test func engineAcceptsAnAccentLexicon() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }
        try #"{ "entries": [ { "word": "balk'o:n*" }, { "word": "balkon" } ] }"#
            .write(to: store.accentLexiconURL, atomically: true, encoding: .utf8)

        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: store.dictionaryState(userDictionariesEnabled: true))
        let withLexicon = try engine.synthesize("balkon").samples
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        let without = try engine.synthesize("balkon").samples
        #expect(!withLexicon.isEmpty)
        #expect(withLexicon != without)
    }

    @Test func stateReportsMissingFile() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let state = store.dictionaryState(userDictionariesEnabled: true)
        #expect(state.userDictionaryURL == nil)
        #expect(state.stamp == "absent")
    }

    /// The stamp is what tells the running speech extension that entries were
    /// edited in the app, so editing must change it.
    @Test func stampChangesWhenEntriesAreEdited() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge")], type: .main)
        let first = store.dictionaryState(userDictionariesEnabled: true)
        #expect(first.userDictionaryURL != nil)
        #expect(first.stamp != "absent")

        #expect(store.dictionaryState(userDictionariesEnabled: true).stamp == first.stamp)

        try store.save(
            [
                DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge"),
                DictionaryEntry(grapheme: "Facebook", phoneme: "Fejzbuk"),
            ],
            type: .main
        )
        #expect(store.dictionaryState(userDictionariesEnabled: true).stamp != first.stamp)
    }

    @Test func engineReloadsChangedUserDictionary() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let engine = try LaprdusEngine()
        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Ze Ge")], type: .main)
        try engine.loadVoice("josip", dictionaries: store.dictionaryState(userDictionariesEnabled: true))
        #expect(engine.currentVoice == "josip")

        // A changed dictionary is reloaded without losing the current voice,
        // and an unchanged one is a no-op.
        try store.save([DictionaryEntry(grapheme: "ZG", phoneme: "Zagreb")], type: .main)
        engine.syncDictionaries(store.dictionaryState(userDictionariesEnabled: true))
        #expect(engine.currentVoice == "josip")
        #expect(engine.isInitialized)
        #expect(try engine.synthesize("ZG").samples.count > 0)
    }

    /// Entries added in the spelling dictionary editor have to reach the
    /// engine; they are saved in the same format as pronunciation entries.
    @Test func userSpellingDictionaryIsApplied() throws {
        let (store, dir) = try makeStore()
        defer { try? FileManager.default.removeItem(at: dir) }

        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: store.dictionaryState(userDictionariesEnabled: true))
        let bundled = try engine.synthesize("Q", spelled: true).samples.count

        try store.save(
            [DictionaryEntry(grapheme: "Q", phoneme: "ovo je vrlo dugacak naziv jednog slova")],
            type: .spelling
        )
        engine.syncDictionaries(store.dictionaryState(userDictionariesEnabled: true))
        let custom = try engine.synthesize("Q", spelled: true).samples.count
        #expect(custom > bundled * 2)
    }
}

// MARK: - SSML

/// The system hands the speech extension SSML, so these cover what Spoken
/// Content and VoiceOver actually send, plus the prosody-scoping rules.
struct SSMLParserTests {

    private func text(_ text: String, rate: Float = 1.0, pitch: Float = 1.0, volume: Float = 1.0, spellOut: Bool = false) -> SSMLPart {
        .speech(SSMLSpeech(text: text, rate: rate, pitch: pitch, volume: volume, spellOut: spellOut))
    }

    /// VoiceOver's volume setting arrives as <prosody volume="...dB">; the
    /// extension used to pin the volume to 1.0 and ignore it.
    @Test func readsProsodyVolume() {
        let full = SSMLParser.parse("<speak><prosody pitch=\"+0.0%\" rate=\"100.0%\" volume=\"+0.0dB\">Test</prosody></speak>")
        #expect(full.parts == [text("Test")])
        let half = SSMLParser.parse("<speak><prosody volume=\"-6.02dB\">Test</prosody></speak>")
        #expect(abs((half.speech.first?.volume ?? 0) - 0.5) < 0.01)
        #expect(SSMLParser.parse("<speak><prosody volume=\"50%\">Test</prosody></speak>").speech.first?.volume == 0.5)
        #expect(SSMLParser.parse("<speak><prosody volume=\"0.25\">Test</prosody></speak>").speech.first?.volume == 0.25)
        #expect(SSMLParser.parse("<speak><prosody volume=\"25\">Test</prosody></speak>").speech.first?.volume == 0.25)
        #expect(SSMLParser.parse("<speak><prosody volume=\"silent\">Test</prosody></speak>").speech.first?.volume == 0)
        #expect(SSMLParser.parse("<speak><prosody volume=\"+20dB\">Test</prosody></speak>").speech.first?.volume == 1.0)
        // Nested: the inner one changes the outer one.
        let nested = SSMLParser.parse("<speak><prosody volume=\"50%\"><prosody volume=\"-50%\">Test</prosody></prosody></speak>")
        #expect(abs((nested.speech.first?.volume ?? 0) - 0.25) < 0.001)
    }

    /// The extension logs what the host asked for, never what is spoken: the text
    /// of a <sub> is in its alias (ISSUES.md I-192).
    @Test func theLoggedMarkupHoldsNoText() {
        let ssml = "<speak xml:lang=\"hr-HR\"><prosody rate=\"150%\">Tajna</prosody>"
            + "<sub alias=\"tajna poruka\">TP</sub><!-- tajna --><![CDATA[tajna]]><break time='1s'/></speak>"
        #expect(SSMLParser.markup(in: ssml)
            == "<speak xml:lang=\"hr-HR\"><prosody rate=\"150%\"></prosody><sub alias></sub><break time='1s'/></speak>")
    }

    @Test func readsProsodyRateAndPitch() {
        let utterance = SSMLParser.parse(
            "<speak><prosody rate=\"1.5\" pitch=\"0.75\">Dobar dan</prosody></speak>"
        )
        #expect(utterance.parts == [text("Dobar dan", rate: 1.5, pitch: 0.75)])
    }

    /// Reading markup or source code aloud must not let a literal rate="..."
    /// in the spoken text change how fast the text is read.
    @Test func ignoresAttributesInSpokenText() {
        let escaped = SSMLParser.parse(
            "<speak><prosody rate=\"1.5\">Atribut rate=&quot;2.0&quot; u tekstu</prosody></speak>"
        )
        #expect(escaped.parts == [text("Atribut rate=\"2.0\" u tekstu", rate: 1.5)])

        let unescaped = SSMLParser.parse("<speak>citam rate=\"2.0\" i pitch=\"2.0\" naglas</speak>")
        #expect(unescaped.parts == [text("citam rate=\"2.0\" i pitch=\"2.0\" naglas")])
    }

    @Test func acceptsSingleQuotedAttributes() {
        let utterance = SSMLParser.parse("<speak><prosody rate='fast' pitch='low'>Test</prosody></speak>")
        #expect(utterance.parts == [text("Test", rate: 1.5, pitch: 0.75)])
    }

    @Test func readsRelativePitch() {
        #expect(SSMLParser.parse("<speak><prosody pitch=\"+50%\">Test</prosody></speak>").speech.first?.pitch == 1.5)
        #expect(SSMLParser.parse("<speak><prosody pitch=\"-25%\">Test</prosody></speak>").speech.first?.pitch == 0.75)
    }

    /// VoiceOver wraps every request in a neutral <prosody> and marks a
    /// capital letter with a second one inside it.
    @Test func innerProsodyIsRelativeToTheOuterOne() {
        let capital = SSMLParser.parse(
            "<speak><prosody pitch=\"+0.0%\" rate=\"100.0%\" volume=\"+0.0dB\"><lang xml:lang=\"hr\">"
            + "<voice name=\"\"><prosody pitch=\"+50.0%\"><say-as interpret-as=\"characters\">A</say-as>"
            + "</prosody></voice></lang></prosody></speak>"
        )
        #expect(capital.parts == [text("A", pitch: 1.5, spellOut: true)])

        let nested = SSMLParser.parse(
            "<speak><prosody pitch=\"+20%\" rate=\"150%\"><prosody pitch=\"-50%\">Test</prosody></prosody></speak>"
        )
        #expect(abs((nested.speech.first?.pitch ?? 0) - 0.6) < 0.001)
        #expect(nested.speech.first?.rate == 1.5)
    }

    /// Text under another pitch is a part of its own and keeps that pitch.
    @Test func eachPartKeepsItsOwnPitch() {
        let utterance = SSMLParser.parse(
            "<speak><prosody pitch=\"+0%\">Dugacka recenica <prosody pitch=\"+50%\">A</prosody></prosody></speak>"
        )
        #expect(utterance.parts == [text("Dugacka recenica"), text("A", pitch: 1.5)])
    }

    /// VoiceOver sends the name, the badge count and the type of a button as
    /// one request and marks only the count as characters. Spelling the whole
    /// request read "Ažuriraj sve 5 Button" letter by letter.
    @Test func onlyTheMarkedPartIsSpelled() {
        let utterance = SSMLParser.parse(
            "<speak><prosody pitch=\"+0.0%\" rate=\"100.0%\" volume=\"+0.0dB\"><lang xml:lang=\"hr\">"
            + "<voice name=\"\">Ažuriraj sve</voice>"
            + "<voice name=\"\"><say-as interpret-as=\"characters\">5</say-as></voice>"
            + "<voice name=\"\">Button</voice></lang></prosody></speak>"
        )
        #expect(utterance.parts == [
            text("Ažuriraj sve"),
            .phraseBoundary,
            text("5", spellOut: true),
            .phraseBoundary,
            text("Button"),
        ])
    }

    @Test func otherSayAsKindsAreNotSpelled() {
        let utterance = SSMLParser.parse(
            "<speak>Imam <say-as interpret-as=\"cardinal\">12</say-as> jabuka</speak>"
        )
        #expect(utterance.parts == [text("Imam 12 jabuka")])
    }

    /// The name and the type of a control are separate <voice> elements and
    /// must not run together into one phrase.
    @Test func voiceElementsAreSeparatePhrases() {
        let utterance = SSMLParser.parse(
            "<speak><voice name=\"\">Zrakoplovni mod</voice><voice name=\"\">Tipka za izmjenu</voice>"
            + "<voice name=\"\"><break time=\"500.0ms\"/>isključeno</voice></speak>"
        )
        #expect(utterance.parts == [
            text("Zrakoplovni mod"),
            .phraseBoundary,
            text("Tipka za izmjenu"),
            .pause(seconds: 0.5),
            text("isključeno"),
        ])
    }

    /// Inline elements that change nothing leave a sentence in one piece.
    @Test func inlineElementsDoNotSplitASentence() {
        let utterance = SSMLParser.parse(
            "<speak>Prvi <mark name=\"a\"/>drugi <emphasis>treći</emphasis> četvrti</speak>"
        )
        #expect(utterance.parts == [text("Prvi drugi treći četvrti")])
    }

    @Test func clampsOutOfRangeValues() {
        // The formant voices' range; the engine narrows it for the recorded voices.
        #expect(SSMLParser.parse("<speak><prosody rate=\"9.0\">Test</prosody></speak>").speech.first?.rate == 4.0)
        // A bare number with a sign is a percentage, not ten times the rate
        let signed = SSMLParser.parse("<speak><prosody rate=\"+10\" pitch=\"-20\">Test</prosody></speak>").speech.first
        #expect(signed?.rate == 1.1)
        #expect(signed?.pitch == 0.8)
        #expect(SSMLParser.parse("<speak><prosody rate=\"0.01\">Test</prosody></speak>").speech.first?.rate == 0.25)
        #expect(SSMLParser.parse("<speak><prosody pitch=\"+900%\">Test</prosody></speak>").speech.first?.pitch == 4.0)
    }

    @Test func breakIsAPauseOfItsLength() {
        let timed = SSMLParser.parse(
            "<speak><prosody rate=\"1.0\">Prvi<break time=\"300ms\"/>drugi<break time=\"1.5s\"/></prosody></speak>"
        )
        #expect(timed.parts == [text("Prvi"), .pause(seconds: 0.3), text("drugi"), .pause(seconds: 1.5)])

        let strength = SSMLParser.parse("<speak>Prvi<break strength=\"strong\"/>drugi<break/>treći</speak>")
        #expect(strength.parts == [
            text("Prvi"), .pause(seconds: 0.5), text("drugi"), .pause(seconds: 0.25), text("treći"),
        ])

        let endless = SSMLParser.parse("<speak>Prvi<break time=\"3600s\"/></speak>")
        #expect(endless.parts == [text("Prvi"), .pause(seconds: 10)])
    }

    @Test func plainTextKeepsDefaults() {
        let utterance = SSMLParser.parse("<speak>Samo tekst</speak>")
        #expect(utterance.parts == [text("Samo tekst")])
    }

    @Test func decodesEntitiesWithoutDoubleDecoding() {
        let utterance = SSMLParser.parse("<speak>Ivan &amp;lt; Marko &amp; Ana</speak>")
        #expect(utterance.parts == [text("Ivan &lt; Marko & Ana")])
    }

    /// Numeric references too, as the Speech Dispatcher module of Linux
    /// reads them; what is no reference stays as written.
    @Test func decodesNumericReferences() {
        #expect(SSMLParser.decodeEntities("&#269;&#x161;&#X17E;") == "čšž")
        #expect(SSMLParser.decodeEntities("&amp;#38;") == "&#38;")
        #expect(SSMLParser.decodeEntities("a &gt; b, &quot;c&quot; &apos;d&apos;") == "a > b, \"c\" 'd'")
        for written in ["&nbsp;", "&#0;", "&#xD800;", "&#;", "&bogus;", "& alone", "&", "a&b", "&#99999999;"] {
            #expect(SSMLParser.decodeEntities(written) == written)
        }
    }

    /// What VoiceOver and Spoken Content send stays with this parser; an
    /// application's document with more in it is the engine's.
    @Test func onlyWhatThisParserDoesNotKnowIsTheEngines() {
        for request in [
            "<speak>Samo tekst</speak>",
            "<speak><prosody pitch=\"+0.0%\" rate=\"100.0%\" volume=\"+0.0dB\"><lang xml:lang=\"hr\"><voice name=\"\">"
                + "<prosody pitch=\"+50.0%\"><say-as interpret-as=\"characters\">A</say-as></prosody></voice>"
                + "<voice name=\"\"><break time=\"500.0ms\"/>isključeno</voice></lang></prosody></speak>",
            "<speak>Prvi <mark name=\"a\"/>drugi <p>treći</p> <s>četvrti</s> <phoneme ph=\"x\">peti</phoneme></speak>",
            // The source of a document, read aloud
            "<speak>&lt;emphasis&gt;važno&lt;/emphasis&gt; i emphasis, sub, range=\"high\"</speak>",
        ] {
            #expect(!SSMLParser.needsEngine(for: request), "\(request)")
        }
        for element in [
            "<emphasis>važno</emphasis>", "<sub alias=\"i tako dalje\">itd.</sub>",
            "<say-as interpret-as=\"digits\">123</say-as>", "<say-as interpret-as='date' format='dmy'>1.2.2026</say-as>",
            "<voice name=\"Josip\">Dobar dan</voice>", "<voice gender=\"female\">Dobar dan</voice>",
            "<prosody range=\"high\">Dobar dan</prosody>", "<prosody pitch=\"+2st\">Dobar dan</prosody>",
            "<prosody pitch=\"180Hz\">Dobar dan</prosody>", "<![CDATA[a < b]]>", "<metadata>x</metadata>",
        ] {
            #expect(SSMLParser.needsEngine(for: "<speak>Tekst \(element)</speak>"), "\(element)")
        }
    }

    /// The log line names what a request was made of, never what it said.
    @Test func summaryLeavesTheTextOut() {
        let utterance = SSMLParser.parse(
            "<speak><voice name=\"\">Tajna</voice><voice name=\"\"><say-as interpret-as=\"characters\">5</say-as>"
            + "<break time=\"60ms\"/></voice></speak>"
        )
        #expect(utterance.summary
            == "text 5 rate 1.0 pitch 1.0 volume 1.0 | boundary | spell 1 rate 1.0 pitch 1.0 volume 1.0 | pause 60 ms")
    }
}

// MARK: - SSML, voice tags and the pause between words in the engine

struct MarkupTests {

    private func makeEngine(_ change: (inout SettingsSnapshot) -> Void = { _ in }) throws -> LaprdusEngine {
        let engine = try LaprdusEngine()
        try engine.loadVoice("zvonko", dictionaries: .bundledOnly)
        try engine.setLanguage("hr-HR")
        var settings = SettingsSnapshot()
        change(&settings)
        engine.apply(settings)
        return engine
    }

    /// The parts of a screen reader's request are plain text, whatever they
    /// look like; a document is SSML where it is one.
    @Test func aDocumentIsSpokenAndItsSourceIsRead() throws {
        let engine = try makeEngine()
        let plain = try engine.synthesize("Dobar dan").samples
        let document = "<speak>Dobar dan</speak>"
        #expect(try engine.synthesize(document).samples == plain)
        #expect(try engine.synthesize(document, as: .ssml).samples == plain)
        #expect(try engine.synthesize(document, as: .plain).samples.count > plain.count * 2)
        #expect(try engine.synthesize("Dobar dan", as: .plain).samples == plain)
    }

    /// A "force" setting ignores the value of a document as it ignores the
    /// host's.
    @Test func forcedSettingsHoldInADocument() throws {
        let fast = "<speak><prosody rate=\"200%\">Dobar dan, kako ste?</prosody></speak>"
        let normal = try makeEngine().synthesize("Dobar dan, kako ste?").samples
        #expect(try makeEngine().synthesize(fast).samples.count < normal.count * 3 / 4)
        #expect(try makeEngine { $0.forceSpeed = true }.synthesize(fast).samples == normal)
    }

    /// Off, a tag is text. On, it holds over the parts of one utterance, and
    /// the next one begins from the settings.
    @Test func voiceTagsFollowTheirSwitch() throws {
        let slow = "`vs10 Dobar dan"
        let off = try makeEngine()
        let plain = try off.synthesize("Dobar dan").samples
        #expect(try off.synthesize(slow, as: .plain).samples.count > plain.count)

        let on = try makeEngine { $0.voiceTags = true }
        #expect(try on.synthesize("Dobar dan", as: .plain).samples == plain)
        let slowed = try on.synthesize(slow, as: .plain).samples
        #expect(slowed.count > plain.count * 3 / 2)
        #expect(try on.synthesize("Dobar dan", as: .plain, continues: true).samples == slowed)
        #expect(try on.synthesize("Dobar dan", as: .plain).samples == plain)
        // Another voice, a recorded one from the bundle, for one utterance
        #expect(try on.synthesize("`v5 Dobar dan", as: .plain).samples != plain)
        #expect(on.currentVoice == "zvonko")
        #expect(try on.synthesize("Dobar dan", as: .plain).samples == plain)
    }

    @Test func wordPauseStandsBetweenWords() throws {
        let none = try makeEngine().synthesize("Danas je lijep dan").samples.count
        let paused = try makeEngine { $0.wordPause = 300 }.synthesize("Danas je lijep dan").samples.count
        #expect(Double(paused - none) / 22050 > 0.6)
        let word = try makeEngine().synthesize("Danas").samples
        #expect(try makeEngine { $0.wordPause = 300 }.synthesize("Danas").samples == word)
    }
}

// MARK: - Rate and pitch of a request

/// VoiceOver's rate and pitch scale the Laprdus settings, which are the
/// voice's normal, unless the settings are forced.
struct RequestValueTests {

    @Test func hostRateScalesTheLaprdusRate() {
        #expect(VoiceCatalog.requestValue(setting: 1.5, requested: 1.0, forced: false, voice: "zvonko") == 1.5)
        #expect(VoiceCatalog.requestValue(setting: 1.5, requested: 2.0, forced: false, voice: "zvonko") == 3.0)
        #expect(VoiceCatalog.requestValue(setting: 1.0, requested: 0.75, forced: false, voice: "zvonko") == 0.75)
    }

    @Test func forcedSettingIgnoresTheHost() {
        #expect(VoiceCatalog.requestValue(setting: 1.5, requested: 2.0, forced: true, voice: "zvonko") == 1.5)
        #expect(VoiceCatalog.requestValue(setting: 0.5, requested: 3.0, forced: true, voice: "josip") == 0.5)
    }

    @Test func resultStaysInTheVoiceRange() {
        #expect(VoiceCatalog.requestValue(setting: 3.0, requested: 2.0, forced: false, voice: "zvonko") == 4.0)
        #expect(VoiceCatalog.requestValue(setting: 1.5, requested: 2.0, forced: false, voice: "josip") == 2.0)
        #expect(VoiceCatalog.requestValue(setting: 1.0, requested: .nan, forced: false, voice: "zvonko") == 1.0)
    }
}

// MARK: - Settings

struct SliderScaleTests {
    /// Every slider is a position of 0-100 %, 50 % the normal 1.0 of a
    /// multiplier setting, 0 % and 100 % the ends of its range: the engine's
    /// `slider_value()` and Android's `SettingFormat.value()`, the same numbers.
    @Test func theScaleHasItsEndsAndItsMiddle() {
        for range: ClosedRange<Float> in [0.25...4.0, 0.5...2.0, 0.5...3.0] {
            #expect(VoiceCatalog.sliderValue(position: 50, range: range) == 1.0)
            #expect(VoiceCatalog.sliderValue(position: 0, range: range) == range.lowerBound)
            #expect(abs(VoiceCatalog.sliderValue(position: 100, range: range) - range.upperBound) < 1e-5)
            #expect(VoiceCatalog.sliderPosition(value: 1.0, range: range) == 50)
            #expect(abs(VoiceCatalog.sliderPosition(value: range.lowerBound, range: range)) < 1e-4)
            #expect(abs(VoiceCatalog.sliderPosition(value: range.upperBound, range: range) - 100) < 1e-4)
        }
        #expect(VoiceCatalog.sliderValue(position: 130, range: 0.25...4.0) == 4.0)
        #expect(VoiceCatalog.sliderValue(position: -5, range: 0.25...4.0) == 0.25)
        #expect(VoiceCatalog.sliderValue(position: .nan, range: 0.25...4.0) == 1.0)
        #expect(VoiceCatalog.sliderPosition(value: 9, range: 0.25...4.0) == 100)
        #expect(VoiceCatalog.sliderPosition(value: .nan, range: 0.25...4.0) == 50)
    }

    @Test func theScaleIsGeometric() {
        #expect(abs(VoiceCatalog.sliderValue(position: 75, range: 0.25...4.0) - 2.0) < 1e-5)
        #expect(abs(VoiceCatalog.sliderValue(position: 25, range: 0.25...4.0) - 0.5) < 1e-5)
        #expect(abs(VoiceCatalog.sliderValue(position: 55, range: 0.25...4.0) - 1.148698) < 1e-5)
        #expect(abs(VoiceCatalog.sliderPosition(value: 1.5, range: 0.25...4.0) - 64.624) < 1e-3)
        #expect(abs(VoiceCatalog.sliderValue(position: 25, range: 0.5...3.0) - 0.70710677) < 1e-5)
        for step in 0...20 {
            let position = Float(step * 5)
            for range: ClosedRange<Float> in [0.25...4.0, 0.5...2.0, 0.5...3.0] {
                let value = VoiceCatalog.sliderValue(position: position, range: range)
                #expect(abs(VoiceCatalog.sliderPosition(value: value, range: range) - position) < 1e-3)
            }
        }
    }

    /// 5 ms a step up to 200 ms, 50 ms from there to 2000: the same numbers
    /// as Android's `SettingFormat.wordPause()`.
    @Test func thePauseBetweenWordsIsFineBelow200Milliseconds() {
        let pauses = (0...76).map { VoiceCatalog.wordPause(position: Float($0)) }
        #expect(pauses == Array(stride(from: 0, through: 200, by: 5)) + Array(stride(from: 250, through: 2000, by: 50)))
        for (position, pause) in pauses.enumerated() {
            #expect(abs(VoiceCatalog.wordPausePosition(milliseconds: pause) - Float(position)) < 1e-4)
        }
        // Every pause comes back as it is, one between two steps too.
        #expect((0...2000).allSatisfy {
            VoiceCatalog.wordPause(position: VoiceCatalog.wordPausePosition(milliseconds: $0)) == $0
        })
        #expect(VoiceCatalog.wordPause(position: 90) == 2000)
        #expect(VoiceCatalog.wordPause(position: -3) == 0)
        #expect(VoiceCatalog.wordPause(position: .nan) == 0)
        #expect(VoiceCatalog.wordPausePosition(milliseconds: 9000) == 76)
        #expect(VoiceCatalog.wordPausePosition(milliseconds: -1) == 0)
    }
}

struct SettingsTests {

    @Test func snapshotHasExpectedDefaults() throws {
        let suiteName = "LaprdusTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let snapshot = SettingsSnapshot.load(from: defaults)
        #expect(snapshot.defaultVoice == VoiceCatalog.defaultVoiceID)
        #expect(snapshot.defaultVoice == "zvonko")
        #expect(snapshot.language == VoiceCatalog.defaultLanguageCode)
        #expect(Language.language(matching: snapshot.language) != nil)
        #expect(snapshot.speed == 1.0)
        #expect(snapshot.pitch == 1.0)
        #expect(snapshot.volume == 1.0)
        #expect(snapshot.forceSpeed == false)
        #expect(snapshot.emojiEnabled == false)
        #expect(snapshot.inflectionLevel == 0.5)
        #expect(snapshot.acceleration == 1.0)
        #expect(snapshot.headSize == 50)
        #expect(snapshot.breathiness == 50)
        #expect(snapshot.roughness == 50)
        #expect(snapshot.brightness == 50)
        #expect(snapshot.bass == 50)
        #expect(snapshot.mid == 50)
        #expect(snapshot.treble == 50)
        #expect(snapshot.sentencePause == 100)
        #expect(snapshot.commaPause == 100)
        #expect(snapshot.newlinePause == 100)
        #expect(snapshot.wordPause == 0)
        #expect(snapshot.voiceTags == false)
        #expect(snapshot.numberMode == 0)
        #expect(snapshot.userDictionariesEnabled == true)
    }

    @Test func storePersistsChanges() throws {
        let suiteName = "LaprdusTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let store = SettingsStore(defaults: defaults)
        store.speed = 1.7
        store.inflectionLevel = 0.2
        store.brightness = 20
        store.bass = 30
        store.mid = 65
        store.treble = 85
        store.wordPause = 150
        store.voiceTags = true
        store.defaultVoice = "stojan"
        store.language = "bs-BA"

        let reloaded = SettingsSnapshot.load(from: defaults)
        #expect(reloaded.speed == 1.7)
        #expect(reloaded.inflectionLevel == 0.2)
        #expect(reloaded.brightness == 20)
        #expect(defaults.integer(forKey: "brightness") == 20)
        #expect(reloaded.bass == 30)
        #expect(reloaded.treble == 85)
        #expect(defaults.integer(forKey: "bass") == 30)
        #expect(defaults.integer(forKey: "treble") == 85)
        #expect(store.snapshot.bass == 30)
        #expect(store.snapshot.treble == 85)
        #expect(SettingsStore(defaults: defaults).treble == 85)
        #expect(reloaded.mid == 65)
        #expect(defaults.integer(forKey: "mid") == 65)
        #expect(SettingsStore(defaults: defaults).mid == 65)
        #expect(reloaded.wordPause == 150)
        #expect(reloaded.voiceTags)
        #expect(defaults.integer(forKey: "word_pause") == 150)
        #expect(defaults.bool(forKey: "voice_tags"))
        #expect(store.snapshot.wordPause == 150)
        #expect(store.snapshot.voiceTags)
        #expect(SettingsStore(defaults: defaults).wordPause == 150)
        #expect(SettingsStore(defaults: defaults).voiceTags)
        #expect(reloaded.defaultVoice == "stojan")
        #expect(reloaded.language == "bs-BA")
        #expect(defaults.string(forKey: "language") == "bs-BA")
    }

    /// Settings of the first betas hold the old voice ids and no language; a
    /// corrupted suite may hold anything.
    @Test func storedValuesAreNormalized() throws {
        let suiteName = "LaprdusTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }

        defaults.set("djed", forKey: SettingsKey.defaultVoice)
        #expect(SettingsSnapshot.load(from: defaults).defaultVoice == "djedo")
        defaults.set("pjevac", forKey: SettingsKey.defaultVoice)
        #expect(SettingsSnapshot.load(from: defaults).defaultVoice == "lika_velebit")
        defaults.set("nobody", forKey: SettingsKey.defaultVoice)
        #expect(SettingsSnapshot.load(from: defaults).defaultVoice == "zvonko")

        defaults.set("sr", forKey: SettingsKey.language)
        #expect(SettingsSnapshot.load(from: defaults).language == "sr-RS")
        defaults.set("en-US", forKey: SettingsKey.language)
        #expect(SettingsSnapshot.load(from: defaults).language == VoiceCatalog.defaultLanguageCode)

        // The voice quality settings are clamped to 0-100 and default to 50.
        defaults.set(140, forKey: SettingsKey.headSize)
        #expect(SettingsSnapshot.load(from: defaults).headSize == 100)
        defaults.set(-3, forKey: SettingsKey.headSize)
        #expect(SettingsSnapshot.load(from: defaults).headSize == 0)
        defaults.removeObject(forKey: SettingsKey.headSize)
        #expect(SettingsSnapshot.load(from: defaults).headSize == 50)

        // The volume boost, too. While it has no level saved, the switch it
        // was before counts: on is 75, off is 50.
        #expect(SettingsSnapshot.load(from: defaults).volumeBoost == 50)
        defaults.set(true, forKey: SettingsKey.volumeBoostSwitch)
        #expect(SettingsSnapshot.load(from: defaults).volumeBoost == 75)
        defaults.set(false, forKey: SettingsKey.volumeBoostSwitch)
        #expect(SettingsSnapshot.load(from: defaults).volumeBoost == 50)
        defaults.set(true, forKey: SettingsKey.volumeBoostSwitch)
        defaults.set(30, forKey: SettingsKey.volumeBoost)
        #expect(SettingsSnapshot.load(from: defaults).volumeBoost == 30)
        defaults.set(140, forKey: SettingsKey.volumeBoost)
        #expect(SettingsSnapshot.load(from: defaults).volumeBoost == 100)
        defaults.removeObject(forKey: SettingsKey.volumeBoost)
        defaults.removeObject(forKey: SettingsKey.volumeBoostSwitch)

        // The pause between words keeps to the range of the other pauses.
        defaults.set(9000, forKey: SettingsKey.wordPause)
        #expect(SettingsSnapshot.load(from: defaults).wordPause == 2000)
        defaults.set(-1, forKey: SettingsKey.wordPause)
        #expect(SettingsSnapshot.load(from: defaults).wordPause == 0)

        // So are bass, midrange and treble.
        defaults.set(250, forKey: SettingsKey.bass)
        defaults.set(101, forKey: SettingsKey.mid)
        defaults.set(-40, forKey: SettingsKey.treble)
        #expect(SettingsSnapshot.load(from: defaults).bass == 100)
        #expect(SettingsSnapshot.load(from: defaults).mid == 100)
        #expect(SettingsSnapshot.load(from: defaults).treble == 0)
        defaults.removeObject(forKey: SettingsKey.bass)
        defaults.removeObject(forKey: SettingsKey.mid)
        defaults.removeObject(forKey: SettingsKey.treble)
        #expect(SettingsSnapshot.load(from: defaults).bass == 50)
        #expect(SettingsSnapshot.load(from: defaults).mid == 50)
        #expect(SettingsSnapshot.load(from: defaults).treble == 50)
    }
}

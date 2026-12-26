// SSMLParser.swift - Minimal SSML handling for AVSpeechSynthesisProviderRequest.
// The system hands the utterance to the provider as SSML; Laprdus synthesizes
// plain text, so the request is cut into the parts that are spoken separately,
// each with its own prosody.
//
// It knows what VoiceOver and Spoken Content send. A document with more in it
// (`needsEngine(for:)`) is read by the engine's own reader,
// src/common/markup/ssml.rs, which gives the same samples for what is here;
// change the values of the two together.
//
// Used only by the LaprdusVoices extension, but it lives in Shared so the
// app-hosted test bundle can reach it.

import Foundation

/// A stretch of text that is spoken in one go, with one rate and one pitch.
struct SSMLSpeech: Equatable {
    var text = ""
    /// Rate multiplier (1.0 = normal) from the <prosody rate="..."> around it.
    var rate: Float = 1.0
    /// Pitch multiplier (1.0 = normal) from the <prosody pitch="..."> around it.
    var pitch: Float = 1.0
    /// Volume (1.0 = full) from the <prosody volume="..."> around it: the
    /// host's volume, VoiceOver's own volume setting among others.
    var volume: Float = 1.0
    /// The host asked for this text to be spelled out
    /// (<say-as interpret-as="characters">).
    var spellOut = false
}

enum SSMLPart: Equatable {
    case speech(SSMLSpeech)
    /// <break>: silence of the given length.
    case pause(seconds: Double)
    /// Two elements that are separate phrases (<voice>, <p>, <s>) follow each
    /// other with no <break> between them.
    case phraseBoundary
}

/// A request in the order it has to be heard.
///
/// One request is not one phrase with one set of attributes. VoiceOver
/// describes an item as a row of <voice> elements (name, value, type), puts
/// <break> between some of them, and marks only a part of it as characters to
/// spell: a badge count next to a button name is such a part. Each part
/// therefore carries its own attributes.
struct SSMLUtterance {
    var parts: [SSMLPart] = []

    var speech: [SSMLSpeech] {
        parts.compactMap { part in
            if case .speech(let speech) = part { return speech }
            return nil
        }
    }

    /// The parts with the spoken text left out, for logging.
    var summary: String {
        parts.map { part in
            switch part {
            case .speech(let speech):
                return "\(speech.spellOut ? "spell" : "text") \(speech.text.count)"
                    + " rate \(speech.rate) pitch \(speech.pitch) volume \(speech.volume)"
            case .pause(let seconds):
                return "pause \(Int((seconds * 1000).rounded())) ms"
            case .phraseBoundary:
                return "boundary"
            }
        }.joined(separator: " | ")
    }
}

enum SSMLParser {

    /// Elements whose content is a phrase of its own.
    private static let phraseElements: Set<String> = ["speak", "voice", "p", "s"]

    /// Longest silence a single <break> may ask for.
    private static let longestBreak = 10.0

    static func parse(_ ssml: String) -> SSMLUtterance {
        var utterance = SSMLUtterance()
        guard let regex = try? NSRegularExpression(pattern: "<[^>]+>") else { return utterance }

        // <prosody> elements nest, and each one is relative to the one around
        // it: VoiceOver wraps everything in a neutral `pitch="+0.0%"` and marks
        // a capital letter with an inner `pitch="+50.0%"`. Attributes are only
        // ever read from tags, never from the spoken text itself — reading
        // markup or source code aloud otherwise let a literal rate="..." in
        // the content change the speech rate.
        var prosody = [SSMLSpeech()]
        var sayAs: [Bool] = []
        var run = ""
        var runStyle = SSMLSpeech()
        var phraseEnded = false

        func style() -> SSMLSpeech {
            var style = prosody.last ?? SSMLSpeech()
            style.spellOut = sayAs.contains(true)
            return style
        }

        func flush() {
            var speech = runStyle
            speech.text = decodeEntities(run).trimmingCharacters(in: .whitespacesAndNewlines)
            run = ""
            guard !speech.text.isEmpty else { return }
            if phraseEnded, case .speech = utterance.parts.last {
                utterance.parts.append(.phraseBoundary)
            }
            phraseEnded = false
            utterance.parts.append(.speech(speech))
        }

        func add(text: Substring) {
            guard !text.isEmpty else { return }
            // Text under other attributes than the text before it is a part
            // of its own. Inline elements that change nothing (<mark>,
            // <emphasis>, <lang>) leave the sentence in one piece.
            let current = style()
            if current != runStyle {
                flush()
                runStyle = current
            }
            run += text
        }

        var position = ssml.startIndex
        for match in regex.matches(in: ssml, range: NSRange(ssml.startIndex..., in: ssml)) {
            guard let tagRange = Range(match.range, in: ssml) else { continue }
            add(text: ssml[position..<tagRange.lowerBound])
            position = tagRange.upperBound

            let tag = String(ssml[tagRange])
            let closing = tag.hasPrefix("</")
            let selfClosing = tag.hasSuffix("/>")
            let name = elementName(of: tag)

            switch name {
            case "prosody":
                if closing {
                    if prosody.count > 1 { prosody.removeLast() }
                } else if !selfClosing {
                    var level = prosody.last ?? SSMLSpeech()
                    if let rate = firstAttribute("rate", inTags: [tag]) {
                        level.rate = clamp(level.rate * rateMultiplier(from: rate))
                    }
                    if let pitch = firstAttribute("pitch", inTags: [tag]) {
                        level.pitch = clamp(level.pitch * pitchMultiplier(from: pitch))
                    }
                    if let volume = firstAttribute("volume", inTags: [tag]) {
                        level.volume = volumeLevel(from: volume, outer: level.volume)
                    }
                    prosody.append(level)
                }
            case "say-as":
                if closing {
                    if !sayAs.isEmpty { sayAs.removeLast() }
                } else if !selfClosing {
                    sayAs.append(isCharacters(tag))
                }
            case "break":
                if !closing {
                    flush()
                    utterance.parts.append(.pause(seconds: breakLength(of: tag)))
                }
            case _ where phraseElements.contains(name):
                flush()
                phraseEnded = true
            default:
                break
            }
        }
        add(text: ssml[position...])
        flush()
        return utterance
    }

    /// Whether a request has something in it that only the engine's own reader
    /// knows: emphasis, a replacement for a text, digits or a date, another
    /// voice, the range of the pitch, or a pitch in semitones or hertz. An
    /// application writes those; VoiceOver does not.
    static func needsEngine(for ssml: String) -> Bool {
        if ssml.contains("<![CDATA[") { return true }
        guard let regex = try? NSRegularExpression(pattern: "<[^>]+>") else { return false }
        return regex.matches(in: ssml, range: NSRange(ssml.startIndex..., in: ssml)).contains { match in
            guard let range = Range(match.range, in: ssml) else { return false }
            let tag = String(ssml[range])
            func has(_ attribute: String) -> Bool {
                firstAttribute(attribute, inTags: [tag])?.trimmingCharacters(in: .whitespaces).isEmpty == false
            }
            switch elementName(of: tag) {
            case "emphasis", "sub", "metadata", "desc", "lexicon":
                return true
            case "say-as":
                return has("interpret-as") && !isCharacters(tag)
            case "voice":
                return has("name") || has("gender") || has("age")
            case "prosody":
                let pitch = firstAttribute("pitch", inTags: [tag])?.lowercased().trimmingCharacters(in: .whitespaces) ?? ""
                return has("range") || pitch.hasSuffix("st") || pitch.hasSuffix("hz")
            default:
                return false
            }
        }
    }

    /// The name of the element a tag belongs to, in small letters.
    private static func elementName(of tag: String) -> String {
        tag.dropFirst(tag.hasPrefix("</") ? 2 : 1)
            .prefix { $0.isLetter || $0.isNumber || $0 == "-" || $0 == ":" || $0 == "_" }
            .lowercased()
    }

    /// A `<say-as>` that asks for its text to be spelled.
    private static func isCharacters(_ tag: String) -> Bool {
        firstAttribute("interpret-as", inTags: [tag])?.lowercased() == "characters"
    }

    /// The attributes `markup(in:)` names with their values: what a host asks for.
    /// The others can hold text, as the `alias` of `<sub>` does.
    private static let loggedAttributes: Set<String> = [
        "rate", "pitch", "volume", "range", "contour", "time", "strength", "level",
        "interpret-as", "format", "xml:lang", "gender", "age", "version",
    ]

    /// The tags of an SSML string with the spoken text left out, for logging: each
    /// is written anew from its name and the attributes of `loggedAttributes`, so
    /// that no text of the user's reaches the log (ISSUES.md I-192).
    static func markup(in ssml: String) -> String {
        guard let tagRegex = try? NSRegularExpression(pattern: "<[^>]+>"),
              let attributeRegex = try? NSRegularExpression(
                pattern: "([\\w:-]+)\\s*=\\s*(\"[^\"]*\"|'[^']*')"
              )
        else { return "" }
        let range = NSRange(ssml.startIndex..., in: ssml)
        var written = ""
        for match in tagRegex.matches(in: ssml, range: range) {
            guard let tagRange = Range(match.range, in: ssml) else { continue }
            let tag = String(ssml[tagRange])
            let name = elementName(of: tag)
            // A comment or a CDATA section, whose text is the user's
            guard !name.isEmpty else { continue }
            written += (tag.hasPrefix("</") ? "</" : "<") + name
            for attribute in attributeRegex.matches(in: tag, range: NSRange(tag.startIndex..., in: tag)) {
                guard let keyRange = Range(attribute.range(at: 1), in: tag),
                      let valueRange = Range(attribute.range(at: 2), in: tag)
                else { continue }
                let key = tag[keyRange].lowercased()
                written += loggedAttributes.contains(key) ? " \(key)=\(tag[valueRange])" : " \(key)"
            }
            written += tag.hasSuffix("/>") ? "/>" : ">"
        }
        return written
    }

    /// Length of a <break>: `time="500ms"` / `time="1.5s"`, or the SSML
    /// `strength` scale. A bare <break/> is a medium one.
    private static func breakLength(of tag: String) -> Double {
        if let time = firstAttribute("time", inTags: [tag])?.lowercased().trimmingCharacters(in: .whitespaces) {
            var seconds: Double?
            if time.hasSuffix("ms") {
                seconds = Double(time.dropLast(2)).map { $0 / 1000 }
            } else if time.hasSuffix("s") {
                seconds = Double(time.dropLast())
            }
            if let seconds, seconds.isFinite {
                return min(max(seconds, 0), longestBreak)
            }
        }
        switch firstAttribute("strength", inTags: [tag])?.lowercased() {
        case "none": return 0
        case "x-weak": return 0.05
        case "weak": return 0.1
        case "strong": return 0.5
        case "x-strong": return 1.0
        default: return 0.25
        }
    }

    /// First value of `name` across the given tags. Both quote styles are
    /// accepted; the lookbehind keeps "rate" from matching inside another
    /// attribute name such as x-rate.
    private static func firstAttribute(_ name: String, inTags tags: [String]) -> String? {
        let pattern = "(?<![-\\w])\(name)\\s*=\\s*(?:\"([^\"]*)\"|'([^']*)')"
        guard let regex = try? NSRegularExpression(pattern: pattern, options: .caseInsensitive) else {
            return nil
        }
        for tag in tags {
            let range = NSRange(tag.startIndex..., in: tag)
            guard let match = regex.firstMatch(in: tag, range: range) else { continue }
            for group in 1...2 {
                if let valueRange = Range(match.range(at: group), in: tag) {
                    return String(tag[valueRange])
                }
            }
        }
        return nil
    }

    /// "50%" → 0.5, "+10%" → 1.1, "1.5" → 1.5. "+10" is no value of SSML's; it
    /// is taken for "+10%", as the volume's is, and not for ten times the rate.
    private static func multiplier(from value: String) -> Float {
        let percent = value.hasSuffix("%")
        guard let number = Float(percent ? String(value.dropLast()) : value) else { return 1.0 }
        if value.hasPrefix("+") || value.hasPrefix("-") { return clamp(1.0 + number / 100.0) }
        return clamp(percent ? number / 100.0 : number)
    }

    /// "50%" → 0.5, "+10%" → 1.1, "1.5" → 1.5, plus the SSML keyword scale.
    private static func rateMultiplier(from value: String) -> Float {
        let lowered = value.lowercased().trimmingCharacters(in: .whitespaces)
        switch lowered {
        case "x-slow": return 0.5
        case "slow": return 0.75
        case "medium", "default": return 1.0
        case "fast": return 1.5
        case "x-fast": return 2.0
        default: break
        }
        return multiplier(from: lowered)
    }

    /// "+50%" → 1.5, "-25%" → 0.75, "150%" → 1.5, plus SSML keywords.
    private static func pitchMultiplier(from value: String) -> Float {
        let lowered = value.lowercased().trimmingCharacters(in: .whitespaces)
        switch lowered {
        case "x-low": return 0.5
        case "low": return 0.75
        case "medium", "default": return 1.0
        case "high": return 1.5
        case "x-high": return 2.0
        default: break
        }
        return multiplier(from: lowered)
    }

    /// The volume a <prosody volume="..."> asks for, 0 to 1, with 1 the
    /// full level. An absolute value replaces the one around it ("50%",
    /// "50" and "0.5" are all half the full level, as are the SSML keywords;
    /// AVSpeechUtterance's volume of 0 to 1 arrives as one of these), a
    /// relative one ("+6dB", "-50%") changes it. Not a multiplier like the
    /// rate and the pitch: the engine's volume has a ceiling.
    static func volumeLevel(from value: String, outer: Float) -> Float {
        let lowered = value.lowercased().trimmingCharacters(in: .whitespaces)
        switch lowered {
        case "silent": return 0
        case "x-soft": return 0.2
        case "soft": return 0.4
        case "medium": return 0.7
        case "loud": return 0.9
        case "x-loud", "default": return 1.0
        default: break
        }
        let relative = lowered.hasPrefix("+") || lowered.hasPrefix("-")
        if lowered.hasSuffix("db") {
            guard let decibels = Float(lowered.dropLast(2)), decibels.isFinite else { return outer }
            return clampVolume(outer * powf(10, decibels / 20))
        }
        if lowered.hasSuffix("%") {
            guard let percent = Float(lowered.dropLast()), percent.isFinite else { return outer }
            return clampVolume(relative ? outer * (1 + percent / 100) : percent / 100)
        }
        guard let number = Float(lowered), number.isFinite else { return outer }
        if relative {
            // A bare signed number is a change on the 0 to 100 scale.
            return clampVolume(outer + number / 100)
        }
        // 0 to 1 (an AVSpeechUtterance volume) or 0 to 100 (the SSML scale).
        return clampVolume(number > 1 ? number / 100 : number)
    }

    private static func clampVolume(_ value: Float) -> Float {
        guard value.isFinite else { return 1.0 }
        return min(max(value, 0), 1)
    }

    /// The widest range any voice takes (the formant voices'); the engine
    /// narrows it to 0.5...2.0 for the recorded voices itself.
    private static func clamp(_ value: Float) -> Float {
        min(max(value, 0.25), 4.0)
    }

    /// The text with its character references read, in one pass: the five
    /// named ones of XML and the numeric ones (`&#269;`, `&#x161;`). Anything
    /// else is left as it is written, and `&amp;lt;` is `&lt;`. The Speech
    /// Dispatcher module of Linux reads them the same way (`decode_entities`
    /// in `src/platform/linux/speechd/src/main.rs`).
    static func decodeEntities(_ text: String) -> String {
        let named: [Substring: Character] = ["amp": "&", "lt": "<", "gt": ">", "quot": "\"", "apos": "'"]
        var result = ""
        var rest = Substring(text)
        while let ampersand = rest.firstIndex(of: "&") {
            result += rest[..<ampersand]
            rest = rest[ampersand...]
            let window = rest.dropFirst().prefix(11)
            if let semicolon = window.firstIndex(of: ";") {
                let name = rest[rest.index(after: rest.startIndex)..<semicolon]
                var character = named[name]
                if character == nil, name.first == "#" {
                    let number = name.dropFirst()
                    let value = number.first == "x" || number.first == "X"
                        ? UInt32(number.dropFirst(), radix: 16) : UInt32(number, radix: 10)
                    if let value, value != 0, let scalar = Unicode.Scalar(value) {
                        character = Character(scalar)
                    }
                }
                if let character {
                    result.append(character)
                    rest = rest[rest.index(after: semicolon)...]
                    continue
                }
            }
            result.append("&")
            rest = rest.dropFirst()
        }
        result += rest
        return result
    }
}

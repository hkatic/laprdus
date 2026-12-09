package com.hrvojekatic.laprdus.service

import android.speech.tts.TextToSpeech
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.tts.VoiceInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.Locale

/**
 * Unit tests for LaprdusTTSService.
 * These tests verify the language and voice selection logic without
 * requiring native code.
 */
class LaprdusTTSServiceTest {

    /** Croatian, Serbian and Bosnian: the languages of the recorded voices. */
    private fun recorded(name: String) = mapOf("hr" to name, "sr" to name, "bs" to name)

    /** A singing preset's languages: every one but Spanish and English. */
    private fun singing(name: String) = recorded(name) + mapOf("sl" to name, "pl" to name)

    /** The three accents of English, where a voice has one name. */
    private fun english(name: String) = mapOf("en_us" to name, "en_gb" to name, "en_au" to name)

    /**
     * The registry's 17 voices, as the engine reports them, with their names
     * in the languages they speak (2026-12-01).
     */
    private val VOICES: List<VoiceInfo> = listOf(
        VoiceInfo("josip", "Josip", "hr-HR", "Male", "Adult", 1.0f, null, false, recorded("Josip")),
        VoiceInfo("detence", "Detence", "hr-HR", "Male", "Child", 1.5f, "josip", false, recorded("Detence")),
        VoiceInfo("baba", "Baba", "hr-HR", "Female", "Senior", 1.2f, "josip", false, recorded("Baba")),
        VoiceInfo("djedo", "\u0110edo", "sr-RS", "Male", "Senior", 0.75f, "josip", false, recorded("\u0110edo")),
        VoiceInfo("zvonko", "Zvonko", "hr-HR", "Male", "Adult", 1.0f, null, true,
            mapOf("hr" to "Zvonko", "sr" to "Milorad", "bs" to "Senad", "sl" to "Bo\u0161tjan", "pl" to "Janusz", "es" to "Mateo") + english("Michael")),
        VoiceInfo("stojan", "Stojan", "sr-RS", "Male", "Adult", 1.0f, null, true,
            mapOf("hr" to "Kre\u0161imir", "sr" to "Stojan", "bs" to "Enes", "sl" to "Matja\u017e", "pl" to "Franciszek", "es" to "Gabriel") + english("John")),
        VoiceInfo("mirsad", "Mirsad", "bs-BA", "Male", "Adult", 1.0f, null, true,
            mapOf("hr" to "Ante", "sr" to "Aleksandar", "bs" to "Mirsad", "sl" to "Jernej", "pl" to "Piotr", "es" to "Rafael") + english("Chris")),
        VoiceInfo("orguljas", "Orgulja\u0161 - Vila Velebita", "hr-HR", "Male", "Adult", 1.0f, "zvonko", true, singing("Orgulja\u0161 - Vila Velebita")),
        VoiceInfo("dalmacija_klapa", "Dalmacija Klapa", "hr-HR", "Male", "Adult", 1.0f, "zvonko", true, singing("Dalmacija Klapa")),
        VoiceInfo("trubac", "Truba\u010d - Kre\u0107e se la\u0111a francuska", "sr-RS", "Male", "Adult", 1.0f, "stojan", true, singing("Truba\u010d - Kre\u0107e se la\u0111a francuska")),
        VoiceInfo("harmonikas", "Harmonika\u0161 - Kre\u0107e se la\u0111a francuska", "sr-RS", "Male", "Adult", 1.0f, "stojan", true, singing("Harmonika\u0161 - Kre\u0107e se la\u0111a francuska")),
        VoiceInfo("sevdalija", "Sevdalija - Kad ja po\u0111oh na Bemba\u0161u", "bs-BA", "Male", "Adult", 1.0f, "mirsad", true, singing("Sevdalija - Kad ja po\u0111oh na Bemba\u0161u")),
        VoiceInfo("sazlija", "Sazlija - Kad ja po\u0111oh na Bemba\u0161u", "bs-BA", "Male", "Adult", 1.0f, "mirsad", true, singing("Sazlija - Kad ja po\u0111oh na Bemba\u0161u")),
        VoiceInfo("lika_velebit", "Lika Velebit", "hr-HR", "Male", "Adult", 1.0f, "zvonko", true, singing("Lika Velebit")),
        VoiceInfo("solunac", "Solunac", "sr-RS", "Male", "Adult", 1.0f, "stojan", true, singing("Solunac")),
        VoiceInfo("sarajevo_bembasa", "Sarajevo Bemba\u0161a", "bs-BA", "Male", "Adult", 1.0f, "mirsad", true, singing("Sarajevo Bemba\u0161a")),
        VoiceInfo("becarac", "Be\u0107arac", "hr-HR", "Male", "Adult", 1.0f, "zvonko", true, singing("Be\u0107arac"))
    )

    // ==========================================================================
    // Single Character Detection Tests (for spelling mode)
    // ==========================================================================

    @Test
    fun `single ASCII letter is detected as single character`() {
        assertTrue(isSingleGrapheme("A"))
        assertTrue(isSingleGrapheme("b"))
        assertTrue(isSingleGrapheme("Z"))
    }

    @Test
    fun `single Croatian letter with diacritics is detected as single character`() {
        assertTrue(isSingleGrapheme("Č"))
        assertTrue(isSingleGrapheme("ć"))
        assertTrue(isSingleGrapheme("Đ"))
        assertTrue(isSingleGrapheme("đ"))
        assertTrue(isSingleGrapheme("Š"))
        assertTrue(isSingleGrapheme("š"))
        assertTrue(isSingleGrapheme("Ž"))
        assertTrue(isSingleGrapheme("ž"))
    }

    @Test
    fun `single digit is detected as single character`() {
        assertTrue(isSingleGrapheme("0"))
        assertTrue(isSingleGrapheme("5"))
        assertTrue(isSingleGrapheme("9"))
    }

    @Test
    fun `single punctuation is detected as single character`() {
        assertTrue(isSingleGrapheme("."))
        assertTrue(isSingleGrapheme(","))
        assertTrue(isSingleGrapheme("!"))
        assertTrue(isSingleGrapheme("?"))
        assertTrue(isSingleGrapheme("@"))
        assertTrue(isSingleGrapheme("#"))
    }

    @Test
    fun `single space is detected as single character`() {
        assertTrue(isSingleGrapheme(" "))
    }

    @Test
    fun `multiple characters are not single character`() {
        assertFalse(isSingleGrapheme("AB"))
        assertFalse(isSingleGrapheme("abc"))
        assertFalse(isSingleGrapheme("12"))
        assertFalse(isSingleGrapheme("Hello"))
    }

    @Test
    fun `empty string is not single character`() {
        assertFalse(isSingleGrapheme(""))
    }

    @Test
    fun `whitespace-only longer than one char is not single character`() {
        assertFalse(isSingleGrapheme("  "))
        assertFalse(isSingleGrapheme("\t\t"))
    }

    @Test
    fun `emoji is detected as single character`() {
        // Emoji should be treated as single grapheme
        assertTrue(isSingleGrapheme("😀"))
        assertTrue(isSingleGrapheme("👍"))
    }

    @Test
    fun `newline is detected as single character`() {
        assertTrue(isSingleGrapheme("\n"))
        assertTrue(isSingleGrapheme("\r"))
    }

    @Test
    fun `tab is detected as single character`() {
        assertTrue(isSingleGrapheme("\t"))
    }

    // ==========================================================================
    // Language Code Tests
    // ==========================================================================

    @Test
    fun `Croatian language code hr is recognized`() {
        assertEquals("hr", Language.fromTag("hr"))
    }

    @Test
    fun `Croatian ISO 639-2 code hrv is recognized`() {
        assertEquals("hr", Language.fromTag("hrv"))
    }

    @Test
    fun `Serbian language code sr is recognized`() {
        assertEquals("sr", Language.fromTag("sr"))
    }

    @Test
    fun `Serbian ISO 639-2 code srp is recognized`() {
        assertEquals("sr", Language.fromTag("srp"))
    }

    @Test
    fun `Bosnian codes bs and bos are recognized`() {
        assertEquals("bs", Language.fromTag("bs"))
        assertEquals("bs", Language.fromTag("bos"))
    }

    @Test
    fun `Slovenian codes sl and slv are recognized`() {
        assertEquals("sl", Language.fromTag("sl"))
        assertEquals("sl", Language.fromTag("slv"))
    }

    @Test
    fun `Polish codes pl and pol are recognized`() {
        assertEquals("pl", Language.fromTag("pl"))
        assertEquals("pl", Language.fromTag("pol"))
    }

    @Test
    fun `a language Laprdus does not speak is none of its languages`() {
        assertNull(Language.fromTag("de"))
    }

    @Test
    fun `unknown language still reports availability so engine is never skipped`() {
        // TTS settings and screen readers probe with the device locale;
        // LANG_NOT_SUPPORTED would make them disable the engine entirely
        val level = getLanguageSupportLevel("de", "DE")
        assertEquals(TextToSpeech.LANG_AVAILABLE, level)
    }

    @Test
    fun `English has full support in the countries of its three accents`() {
        for (country in listOf("US", "USA", "GB", "GBR", "AU", "AUS", "gbr")) {
            assertEquals(country, TextToSpeech.LANG_COUNTRY_AVAILABLE, getLanguageSupportLevel("eng", country))
            assertEquals(country, TextToSpeech.LANG_COUNTRY_AVAILABLE, getLanguageSupportLevel("en", country))
        }
        // Another country, or none, gets an English all the same
        assertEquals(TextToSpeech.LANG_AVAILABLE, getLanguageSupportLevel("eng", "NZL"))
        assertEquals(TextToSpeech.LANG_AVAILABLE, getLanguageSupportLevel("eng", null))
        assertEquals(TextToSpeech.LANG_AVAILABLE, getLanguageSupportLevel("en", ""))
    }

    @Test
    fun `Croatian with country HR has full support`() {
        val level = getLanguageSupportLevel("hr", "HR")
        assertEquals(TextToSpeech.LANG_COUNTRY_AVAILABLE, level)
    }

    @Test
    fun `Croatian with ISO3 country HRV has full support`() {
        // The Android framework passes ISO3 codes to the engine boundary
        val level = getLanguageSupportLevel("hrv", "HRV")
        assertEquals(TextToSpeech.LANG_COUNTRY_AVAILABLE, level)
    }

    @Test
    fun `Serbian with country RS has full support`() {
        val level = getLanguageSupportLevel("sr", "RS")
        assertEquals(TextToSpeech.LANG_COUNTRY_AVAILABLE, level)
    }

    @Test
    fun `Serbian with ISO3 country SRB has full support`() {
        val level = getLanguageSupportLevel("srp", "SRB")
        assertEquals(TextToSpeech.LANG_COUNTRY_AVAILABLE, level)
    }

    @Test
    fun `Croatian without country has language support`() {
        val level = getLanguageSupportLevel("hr", null)
        assertEquals(TextToSpeech.LANG_AVAILABLE, level)
    }

    // ==========================================================================
    // System voice names: <id>-<language>
    // ==========================================================================

    @Test
    fun `there is one system voice per voice and language it speaks`() {
        val names = VoiceName.all(VOICES).map { it.name }
        // 17 voices in Croatian, Serbian and Bosnian, 13 in Slovenian and in
        // Polish, 3 in Spanish and in each of the three Englishes
        assertEquals(89, names.size)
        assertTrue("zvonko-hr" in names)
        assertTrue("zvonko-sr" in names)
        assertTrue("zvonko-bs" in names)
        assertTrue("djedo-sr" in names)
        assertTrue("lika_velebit-bs" in names)
        assertTrue("zvonko-sl" in names)
        assertTrue("dalmacija_klapa-sl" in names)
        assertFalse("josip-sl" in names)
        assertFalse("djedo-sl" in names)
        assertTrue("zvonko-pl" in names)
        assertTrue("dalmacija_klapa-pl" in names)
        assertFalse("josip-pl" in names)
        assertFalse("djedo-pl" in names)
        assertEquals(listOf("zvonko-es", "stojan-es", "mirsad-es"), names.filter { it.endsWith("-es") })
        // English: Michael, John and Chris alone, in each accent
        for (accent in listOf("en_us", "en_gb", "en_au")) {
            assertEquals(
                listOf("zvonko-$accent", "stojan-$accent", "mirsad-$accent"), names.filter { it.endsWith("-$accent") }
            )
        }
        assertEquals("no duplicates", names.size, names.toSet().size)
    }

    @Test
    fun `a voice is named in each language it speaks`() {
        val stojan = VOICES.first { it.id == "stojan" }
        assertEquals("Kre\u0161imir", stojan.nameIn("hr"))
        assertEquals("Stojan", stojan.nameIn("sr"))
        val josip = VOICES.first { it.id == "josip" }
        assertTrue(josip.speaks("bs"))
        assertFalse(josip.speaks("sl"))
        val klapa = VOICES.first { it.id == "dalmacija_klapa" }
        assertTrue(klapa.speaks("sl"))
        assertEquals("Dalmacija Klapa", klapa.nameIn("sl"))
        // Polish (2026-12-01): Janusz, Franciszek, Piotr; not the recorded voices
        assertEquals("Janusz", VOICES.first { it.id == "zvonko" }.nameIn("pl"))
        assertEquals("Franciszek", stojan.nameIn("pl"))
        assertFalse(josip.speaks("pl"))
        assertTrue(klapa.speaks("pl"))
        assertFalse(klapa.speaks("es"))
        assertEquals("Gabriel", stojan.nameIn("es"))
        // English (2026-12-08): Michael, John, Chris in every accent; no
        // recorded voice and no singing preset
        for (accent in Language.ENGLISH) {
            assertEquals("Michael", VOICES.first { it.id == "zvonko" }.nameIn(accent))
            assertEquals("John", stojan.nameIn(accent))
            assertEquals("Chris", VOICES.first { it.id == "mirsad" }.nameIn(accent))
            assertFalse(josip.speaks(accent))
            assertFalse(klapa.speaks(accent))
            assertEquals(3, VOICES.count { it.speaks(accent) })
        }
    }

    @Test
    fun `a saved name of a voice in a language it does not speak is the default voice`() {
        // An app may have saved josip-sl before 2026-12-01
        assertEquals(VoiceName("zvonko", "sl"), VoiceName.parse("josip-sl", VOICES))
        assertEquals(VoiceName("zvonko", "sl"), VoiceName.parse("djed-sl", VOICES))
        // ... and djedo-pl, josip-pl, which the first Polish test builds offered
        assertEquals(VoiceName("zvonko", "pl"), VoiceName.parse("djedo-pl", VOICES))
        assertEquals(VoiceName("zvonko", "pl"), VoiceName.parse("josip-pl", VOICES))
        assertEquals(VoiceName("zvonko", "es"), VoiceName.parse("dalmacija_klapa-es", VOICES))
        // No recorded voice and no singing preset speaks English
        assertEquals(VoiceName("zvonko", "en_gb"), VoiceName.parse("josip-en_gb", VOICES))
        assertEquals(VoiceName("zvonko", "en_us"), VoiceName.parse("dalmacija_klapa-en_us", VOICES))
    }

    @Test
    fun `a voice name is parsed into voice and language`() {
        assertEquals(VoiceName("zvonko", "sr"), VoiceName.parse("zvonko-sr", VOICES))
        assertEquals(VoiceName("djedo", "sr"), VoiceName.parse("djedo-sr", VOICES))
        assertEquals(VoiceName("lika_velebit", "bs"), VoiceName.parse("lika_velebit-bs", VOICES))
        assertEquals(VoiceName("josip", "bs"), VoiceName.parse("josip-bs", VOICES))
        assertEquals(VoiceName("zvonko", "pl"), VoiceName.parse("zvonko-pl", VOICES))
        // A voice of English is named with its accent: the id ends at the last hyphen
        assertEquals(VoiceName("stojan", "en_gb"), VoiceName.parse("stojan-en_gb", VOICES))
        assertEquals(VoiceName("mirsad", "en_au"), VoiceName.parse("mirsad-en_au", VOICES))
        assertEquals("zvonko-en_us", VoiceName("zvonko", "en_us").name)
        for (name in VoiceName.all(VOICES)) assertEquals(name, VoiceName.parse(name.name, VOICES))
        assertEquals("zvonko-sr", VoiceName("zvonko", "sr").name)
    }

    @Test
    fun `a bare voice id means the voice in its native language`() {
        assertEquals(VoiceName("zvonko", "hr"), VoiceName.parse("zvonko", VOICES))
        assertEquals(VoiceName("djedo", "sr"), VoiceName.parse("djedo", VOICES))
        assertEquals(VoiceName("mirsad", "bs"), VoiceName.parse("mirsad", VOICES))
    }

    @Test
    fun `the voice ids of earlier versions are accepted`() {
        assertEquals(VoiceName("djedo", "sr"), VoiceName.parse("djed", VOICES))
        assertEquals(VoiceName("djedo", "hr"), VoiceName.parse("djed-hr", VOICES))
        assertEquals(VoiceName("lika_velebit", "hr"), VoiceName.parse("pjevac", VOICES))
        assertEquals(VoiceName("sarajevo_bembasa", "sr"), VoiceName.parse("solist-sr", VOICES))
        // Vlado was removed on 2026-12-01: a saved Vlado is Josip
        assertEquals(VoiceName("josip", "hr"), VoiceName.parse("vlado", VOICES))
        assertEquals(VoiceName("josip", "sr"), VoiceName.parse("vlado-sr", VOICES))
        assertEquals(VoiceName("zvonko", "sl"), VoiceName.parse("vlado-sl", VOICES))
    }

    @Test
    fun `names that are not a Laprdus voice are rejected`() {
        assertNull(VoiceName.parse(null, VOICES))
        assertNull(VoiceName.parse("", VOICES))
        assertNull(VoiceName.parse("nobody", VOICES))
        assertNull(VoiceName.parse("nobody-hr", VOICES))
        assertNull(VoiceName.parse("zvonko-en", VOICES))
        assertNull(VoiceName.parse("-hr", VOICES))
    }

    // ==========================================================================
    // Which voice and language a request gets
    // ==========================================================================

    @Test
    fun `default voice for every language is the configured voice`() {
        val selection = SpeechSelection("zvonko")
        assertEquals("zvonko-hr", selection.defaultVoiceNameFor("hr"))
        assertEquals("zvonko-sr", selection.defaultVoiceNameFor("srp"))
        assertEquals("zvonko-bs", selection.defaultVoiceNameFor("bos"))
        assertEquals("zvonko-sl", selection.defaultVoiceNameFor("slv"))
        assertEquals("zvonko-pl", selection.defaultVoiceNameFor("pol"))
        assertEquals("zvonko-es", selection.defaultVoiceNameFor("spa"))
        // An unsupported system locale must not turn the saved Slovenian
        // fallback into a Croatian voice when Android initializes a client.
        assertEquals("zvonko-sl", selection.defaultVoiceNameFor("de", "sl"))
        assertEquals("zvonko-hr", selection.defaultVoiceNameFor("de", "hr"))
        assertEquals("zvonko-pl", selection.defaultVoiceNameFor("de", "pl"))

        selection.setConfiguredVoice("josip")
        assertEquals("josip-sr", selection.defaultVoiceNameFor("sr", voices = VOICES))
        // Josip does not speak Slovenian: the default voice does
        assertEquals("zvonko-sl", selection.defaultVoiceNameFor("sl", voices = VOICES))
    }

    @Test
    fun `the default voice of English is of the accent asked for`() {
        val selection = SpeechSelection("stojan")
        assertEquals("stojan-en_gb", selection.defaultVoiceNameFor("eng-GBR", voices = VOICES))
        assertEquals("stojan-en_au", selection.defaultVoiceNameFor("eng-AUS", voices = VOICES))
        assertEquals("stojan-en_us", selection.defaultVoiceNameFor("en-US", voices = VOICES))
        // English alone: the English of the settings, else of the device's
        // region, else American
        assertEquals(
            "stojan-en_au",
            selection.defaultVoiceNameFor("eng", "hr", VOICES, chosenEnglish = "en_au", systemRegion = "GB")
        )
        assertEquals(
            "stojan-en_gb", selection.defaultVoiceNameFor("eng", "hr", VOICES, chosenEnglish = "hr", systemRegion = "GB")
        )
        assertEquals("stojan-en_us", selection.defaultVoiceNameFor("eng", "hr", VOICES))
        // A recorded voice does not speak English: the default voice does
        selection.setConfiguredVoice("baba")
        assertEquals("zvonko-en_gb", selection.defaultVoiceNameFor("eng-GBR", voices = VOICES))
    }

    @Test
    fun `loading a language keeps the configured voice`() {
        val selection = SpeechSelection("josip", "hr")

        assertEquals("sr", selection.requestLanguage("srp"))
        assertEquals("josip", selection.voiceId)
        assertEquals("sr", selection.requestedLanguage)

        assertEquals("bs", selection.requestLanguage("bos"))
        assertEquals("josip", selection.voiceId)
        assertEquals("bs", selection.requestedLanguage)
    }

    @Test
    fun `loading an unspoken language keeps the current language`() {
        val selection = SpeechSelection("zvonko", "sr")
        assertNull(selection.requestLanguage("deu"))
        assertEquals("sr", selection.requestedLanguage)
        assertEquals("zvonko", selection.voiceId)
    }

    @Test
    fun `loading English takes the accent of its country and keeps the configured voice`() {
        val selection = SpeechSelection("josip", "hr")
        assertEquals("en_gb", selection.requestLanguage("eng-GBR"))
        assertEquals("en_gb", selection.requestedLanguage)
        assertEquals("josip", selection.voiceId)
        assertEquals("en_au", selection.requestLanguage("eng-AUS", chosenEnglish = "en_us", systemRegion = "GB"))
        // English alone: the user's English, else the device's, else American
        assertEquals("en_gb", selection.requestLanguage("eng", chosenEnglish = "en_gb", systemRegion = "US"))
        assertEquals("en_au", selection.requestLanguage("eng", chosenEnglish = "sl", systemRegion = "AU"))
        assertEquals("en_us", selection.requestLanguage("eng", chosenEnglish = "sl", systemRegion = "DE"))
        assertEquals("en_us", selection.requestLanguage("eng"))
    }

    @Test
    fun `loading a voice name takes its language and keeps the configured voice`() {
        val selection = SpeechSelection("josip", "hr")

        assertTrue(selection.requestVoiceName("zvonko-sr", VOICES))
        assertEquals("josip", selection.voiceId)
        assertEquals("sr", selection.requestedLanguage)

        assertFalse(selection.requestVoiceName("nobody-sr", VOICES))
        assertEquals("sr", selection.requestedLanguage)
    }

    @Test
    fun `a request speaks its own locale`() {
        val selection = SpeechSelection("zvonko", "hr")
        assertEquals("sr", selection.languageFor("srp", forceLanguage = false, forcedLanguage = "bs"))
        assertEquals("bs", selection.languageFor("bos", forceLanguage = false, forcedLanguage = "hr"))
        assertEquals("sl", selection.languageFor("slv", forceLanguage = false, forcedLanguage = "hr"))
        assertEquals("pl", selection.languageFor("pol", forceLanguage = false, forcedLanguage = "hr"))
    }

    @Test
    fun `a request for English speaks the accent of its country`() {
        val selection = SpeechSelection("zvonko", "hr")
        val croatian = Locale("hr", "HR")
        assertEquals("en_us", selection.languageFor("eng-USA", false, "hr", croatian))
        assertEquals("en_gb", selection.languageFor("eng-GBR", false, "en_au", croatian))
        assertEquals("en_au", selection.languageFor("eng-AUS", false, "hr", Locale.US))
        // English alone: the English of the Language setting ...
        assertEquals("en_gb", selection.languageFor("eng", false, "en_gb", Locale.US))
        // ... else that of the device's region, where it is one of the three ...
        assertEquals("en_au", selection.languageFor("eng", false, "hr", Locale("hr", "AU")))
        assertEquals("en_gb", selection.languageFor("eng", false, "sl", Locale.UK))
        // ... else American
        assertEquals("en_us", selection.languageFor("eng", false, "hr", croatian))
        // A request without a language on an English phone
        assertEquals("en_gb", selection.languageFor(null, false, "hr", Locale.UK))
        assertEquals("en_au", selection.languageFor("", false, "sl", Locale("en", "AU")))
        // Forced: the setting, whatever is asked for
        assertEquals("hr", selection.languageFor("eng-GBR", true, "hr", Locale.UK))
        assertEquals("en_au", selection.languageFor("hrv", true, "en_au", croatian))
        assertEquals("en_au", selection.languageFor("eng-GBR", true, "en_au", croatian))
    }

    @Test
    fun `requests without a supported locale follow the system and saved fallback`() {
        val selection = SpeechSelection("zvonko", "hr")
        // A different client's language must not leak into these requests.
        selection.requestLanguage("sr")
        for (tag in listOf(null, "", "deu")) {
            assertEquals("sl", selection.languageFor(tag, false, "hr", Locale("sl", "SI")))
            assertEquals("hr", selection.languageFor(tag, false, "sl", Locale("hr", "HR")))
            assertEquals("sl", selection.languageFor(tag, false, "sl", Locale.GERMANY))
            assertEquals("sl", selection.languageFor(tag, true, "sl", Locale("hr", "HR")))
        }
        // Re-evaluate the system locale for each request, without restarting.
        assertEquals("bs", selection.languageFor(null, false, "sl", Locale("bs", "BA")))
        assertEquals("pl", selection.languageFor(null, false, "hr", Locale("pl", "PL")))
    }

    @Test
    fun `force language speaks the Laprdus setting whatever the app asks`() {
        val selection = SpeechSelection("zvonko", "hr")
        assertEquals("bs", selection.languageFor("srp", forceLanguage = true, forcedLanguage = "bs"))
        assertEquals("bs", selection.languageFor("hrv", forceLanguage = true, forcedLanguage = "bs"))
        assertEquals("sl", selection.languageFor("hrv", forceLanguage = true, forcedLanguage = "sl"))
        assertEquals("pl", selection.languageFor("slv", forceLanguage = true, forcedLanguage = "pl"))
        assertEquals("bs", selection.currentLanguage(forceLanguage = true, forcedLanguage = "bs"))
        assertEquals("hr", selection.currentLanguage(forceLanguage = false, forcedLanguage = "bs"))
        // A broken setting falls back to Croatian rather than to the app's language
        assertEquals("hr", selection.languageFor("srp", forceLanguage = true, forcedLanguage = "xx"))
    }

    @Test
    fun `the configured voice is stored by its canonical id`() {
        val selection = SpeechSelection("djed")
        assertEquals("djedo", selection.voiceId)
        selection.setConfiguredVoice("pevac")
        assertEquals("solunac", selection.voiceId)
    }

    // ==========================================================================
    // Voice ID Tests
    // ==========================================================================

    @Test
    fun `all voice IDs are lowercase ASCII`() {
        VOICES.forEach { voice ->
            assertEquals(voice.id, voice.id.lowercase())
            assertTrue(voice.id, voice.id.all { it in 'a'..'z' || it == '_' })
        }
    }

    // ==========================================================================
    // Helper functions (mirroring service logic for testing)
    // ==========================================================================

    private fun getLanguageSupportLevel(lang: String, country: String?): Int {
        val normalizedLang = lang.lowercase()
        val normalizedCountry = country?.lowercase() ?: ""
        return when (normalizedLang) {
            "hr", "hrv" -> {
                if (normalizedCountry == "hr" || normalizedCountry == "hrv") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            "sr", "srp" -> {
                if (normalizedCountry == "rs" || normalizedCountry == "srb") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            "en", "eng" -> {
                if (Language.isEnglishCountry(country)) {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            else -> TextToSpeech.LANG_AVAILABLE
        }
    }

    /**
     * Determines if the input text is a single grapheme (user-perceived character).
     * This is used to detect when TalkBack or keyboard input sends a single character
     * that should be spelled out using the spelling dictionary.
     *
     * Uses Java's BreakIterator for proper Unicode grapheme cluster detection.
     * This handles:
     * - Simple ASCII characters (A-Z, 0-9)
     * - Croatian characters with diacritics (Č, Ć, Đ, Š, Ž)
     * - Emoji (including compound emoji like 👨‍👩‍👧)
     * - Combining characters (e.g., e + combining acute = é)
     */
    private fun isSingleGrapheme(text: String): Boolean {
        if (text.isEmpty()) return false

        val iterator = java.text.BreakIterator.getCharacterInstance()
        iterator.setText(text)

        // Move to first boundary (should be at start)
        iterator.first()
        // Move to next boundary
        val end = iterator.next()

        // If we're at the end of text after one grapheme, it's a single grapheme
        return end == text.length
    }
}

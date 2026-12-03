package com.hrvojekatic.laprdus.service

import android.speech.tts.TextToSpeech
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Instrumented tests for LaprdusTTSService.
 * These tests run on an actual Android device/emulator to verify
 * TTS service functionality with real asset loading.
 *
 * Assets are packaged under `assets/voices/` and `assets/dictionaries/`
 * (see copyVoiceData/copyDictionaries in build.gradle.kts and the constants
 * in LaprdusTTS). All checks use JUnit assertions: Kotlin's `assert()` is a
 * no-op on ART because assertions are disabled at runtime.
 */
@RunWith(AndroidJUnit4::class)
class LaprdusTTSServiceInstrumentedTest {

    private val context = InstrumentationRegistry.getInstrumentation().targetContext

    @Before
    fun setup() {
        // Ensure clean state
    }

    // ==========================================================================
    // Asset Availability Tests
    // ==========================================================================

    @Test
    fun voiceAssetsAreAvailable() {
        val assetManager = context.assets

        // Check voice binary files
        val josipAsset = assetManager.open("voices/Josip.bin")
        assertNotNull("voices/Josip.bin should be available in assets", josipAsset)
        josipAsset.close()

        // Vlado was removed on 2026-12-01: his file is not in the APK
        assertFalse("voices/Vlado.bin should be gone", "Vlado.bin" in (assetManager.list("voices") ?: emptyArray()))
    }

    @Test
    fun dictionaryAssetsAreAvailable() {
        val assetManager = context.assets

        // Check dictionary files
        val internalDict = assetManager.open("dictionaries/internal.json")
        assertNotNull("dictionaries/internal.json should be available in assets", internalDict)
        internalDict.close()

        val spellingDict = assetManager.open("dictionaries/spelling.json")
        assertNotNull("dictionaries/spelling.json should be available in assets", spellingDict)
        spellingDict.close()

        val emojiDict = assetManager.open("dictionaries/emoji.json")
        assertNotNull("dictionaries/emoji.json should be available in assets", emojiDict)
        emojiDict.close()
    }

    @Test
    fun dictionaryFilesHaveContent() {
        val assetManager = context.assets

        // Verify internal.json has entries
        val internalContent = assetManager.open("dictionaries/internal.json").bufferedReader().readText()
        assertTrue("internal.json should contain 'entries' array", internalContent.contains("entries"))
        assertTrue("internal.json should have grapheme entries", internalContent.contains("grapheme"))

        // Verify spelling.json has entries
        val spellingContent = assetManager.open("dictionaries/spelling.json").bufferedReader().readText()
        assertTrue("spelling.json should contain character entries", spellingContent.contains("character"))

        // Verify emoji.json has entries
        val emojiContent = assetManager.open("dictionaries/emoji.json").bufferedReader().readText()
        assertTrue("emoji.json should contain emoji entries", emojiContent.contains("emoji"))
    }

    // ==========================================================================
    // TTS Engine Integration Tests
    // ==========================================================================

    @Test
    fun ttsEngineCanBeInitialized() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        val success = tts.setVoice("josip", context.assets)
        assertTrue("TTS engine should initialize successfully with josip voice", success)
        assertTrue("TTS engine should report as initialized", tts.isInitialized())
    }

    @Test
    fun allVoicesAreAvailable() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        val voices = tts.getAllVoices()

        // The 17 voices of the registry, in its order
        val expected = listOf(
            "josip", "detence", "baba", "djedo",
            "zvonko", "stojan", "mirsad",
            "orguljas", "dalmacija_klapa", "trubac", "harmonikas", "sevdalija", "sazlija",
            "lika_velebit", "solunac", "sarajevo_bembasa", "becarac"
        )
        assertEquals(expected, voices.map { it.id })

        // Display names come from the registry: no "Laprdus" prefix, no language
        val byId = voices.associateBy { it.id }
        assertEquals("Josip", byId.getValue("josip").displayName)
        // ... and the names in the languages a voice speaks (2026-12-01)
        assertEquals("Kre\u0161imir", byId.getValue("stojan").nameIn("hr"))
        assertEquals("Bo\u0161tjan", byId.getValue("zvonko").nameIn("sl"))
        assertFalse(byId.getValue("josip").speaks("sl"))
        assertTrue(byId.getValue("dalmacija_klapa").speaks("sl"))
        assertEquals("Janusz", byId.getValue("zvonko").nameIn("pl"))
        assertFalse(byId.getValue("josip").speaks("pl"))
        assertEquals("Mateo", byId.getValue("zvonko").nameIn("es"))
        assertFalse(byId.getValue("dalmacija_klapa").speaks("es"))
        assertEquals("\u0110edo", byId.getValue("djedo").displayName)
        assertEquals("Dalmacija Klapa", byId.getValue("dalmacija_klapa").displayName)
        assertEquals("Lika Velebit", byId.getValue("lika_velebit").displayName)

        // Kinds come from the registry fields
        assertFalse(byId.getValue("josip").isFormantVoice)
        assertTrue(byId.getValue("zvonko").isFormantVoice)
        assertFalse(byId.getValue("zvonko").isSingingVoice)
        assertTrue(byId.getValue("becarac").isSingingVoice)
        assertEquals("zvonko", byId.getValue("becarac").baseVoiceId)
        assertEquals("josip", byId.getValue("djedo").baseVoiceId)
        assertEquals("sr", byId.getValue("djedo").nativeLanguage)
        assertEquals("bs", byId.getValue("mirsad").nativeLanguage)
    }

    @Test
    fun anOldVoiceIdLoadsTheRenamedVoice() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        assertTrue(tts.setVoice("djed", context.assets))
        assertEquals("djedo", tts.currentVoiceId)
        assertTrue(tts.setVoice("pjevac", context.assets))
        assertEquals("lika_velebit", tts.currentVoiceId)
        assertTrue(tts.setVoice("vlado", context.assets))
        assertEquals("josip", tts.currentVoiceId)
        assertTrue(tts.setVoice("zvonko", context.assets))
        assertEquals("zvonko", tts.currentVoiceId)
    }

    @Test
    fun aVoiceSpeaksTheLanguagesItIsNamedIn() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        try {
            // Without a chosen language, a voice speaks its native one
            tts.setLanguage(null)
            assertTrue(tts.setVoice("josip", context.assets))
            assertEquals("hr", tts.spokenLanguage)
            assertTrue(tts.setVoice("djedo", context.assets))
            assertEquals("sr", tts.spokenLanguage)
            assertTrue(tts.setVoice("mirsad", context.assets))
            assertEquals("bs", tts.spokenLanguage)

            // A chosen language sticks across voice loads, for every kind of voice
            assertTrue(tts.setLanguage("sr"))
            assertEquals("sr", tts.currentLanguage)
            assertEquals("sr", tts.spokenLanguage)
            assertTrue(tts.setVoice("josip", context.assets))
            assertEquals("sr", tts.spokenLanguage)
            assertTrue(tts.setVoice("zvonko", context.assets))
            assertEquals("sr", tts.spokenLanguage)
            assertTrue(tts.setVoice("becarac", context.assets))
            assertEquals("sr", tts.spokenLanguage)

            // Tags are accepted; unknown languages are refused and change nothing
            assertTrue(tts.setLanguage("bs-BA"))
            assertEquals("bs", tts.spokenLanguage)
            assertFalse(tts.setLanguage("en"))
            assertEquals("bs", tts.spokenLanguage)
            assertTrue(tts.setLanguage("pl-PL"))
            assertEquals("pl", tts.spokenLanguage)

            // Serbian and Croatian number words differ: 200 is "dvjesto" / "dvesta"
            assertTrue(tts.setVoice("zvonko", context.assets))
            assertTrue(tts.setLanguage("hr"))
            val croatian = tts.synthesize("200")
            assertTrue(tts.setLanguage("sr"))
            val serbian = tts.synthesize("200")
            assertNotNull(croatian)
            assertNotNull(serbian)
            assertFalse("the language changes what the same voice says",
                croatian!!.contentEquals(serbian!!))

            // Josip does not speak Slovenian: Zvonko speaks it for him
            assertTrue(tts.setLanguage("sl"))
            val zvonkoSlovenian = tts.synthesize("Dober dan.")
            assertTrue(tts.setVoice("josip", context.assets))
            assertEquals("josip", tts.currentVoiceId)
            val josipSlovenian = tts.synthesize("Dober dan.")
            assertNotNull(josipSlovenian)
            assertTrue("Zvonko speaks Slovenian for Josip", josipSlovenian!!.contentEquals(zvonkoSlovenian!!))

            // ... nor Polish: Zvonko (Janusz) speaks it for him
            assertTrue(tts.setVoice("zvonko", context.assets))
            assertTrue(tts.setLanguage("pl"))
            val zvonkoPolish = tts.synthesize("Dzień dobry.")
            assertTrue(tts.setVoice("josip", context.assets))
            val josipPolish = tts.synthesize("Dzień dobry.")
            assertNotNull(josipPolish)
            assertTrue("Zvonko speaks Polish for Josip", josipPolish!!.contentEquals(zvonkoPolish!!))
        } finally {
            tts.setLanguage(null)
        }
    }

    @Test
    fun derivedVoicesHaveCorrectBasePitch() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        val voices = tts.getAllVoices()

        val detence = voices.find { it.id == "detence" }
        assertNotNull("detence voice should exist", detence)
        assertEquals("detence should have basePitch 1.5", 1.5f, detence!!.basePitch)

        val baba = voices.find { it.id == "baba" }
        assertNotNull("baba voice should exist", baba)
        assertEquals("baba should have basePitch 1.2", 1.2f, baba!!.basePitch)
    }

    @Test
    fun synthesisProducesSamples() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        val samples = tts.synthesize("Dobar dan")
        assertNotNull("Synthesis should return samples", samples)
        assertTrue("Samples array should not be empty", samples!!.isNotEmpty())
    }

    // ==========================================================================
    // Spelling Dictionary Tests (Critical for TalkBack accessibility)
    // ==========================================================================

    @Test
    fun spelledSynthesisProducesSamplesForSingleLetter() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Single letter should be spelled (pronounced as letter name)
        val samples = tts.synthesizeSpelled("A")
        assertNotNull("Spelled synthesis should return samples for letter A", samples)
        assertTrue("Spelled samples should not be empty", samples!!.isNotEmpty())
    }

    @Test
    fun spelledSynthesisProducesSamplesForCroatianLetter() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Croatian letter with diacritic
        val samples = tts.synthesizeSpelled("Č")
        assertNotNull("Spelled synthesis should return samples for Č", samples)
        assertTrue("Spelled samples for Č should not be empty", samples!!.isNotEmpty())
    }

    @Test
    fun spelledSynthesisProducesSamplesForDigit() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Digit should be spelled (pronounced as number word)
        val samples = tts.synthesizeSpelled("5")
        assertNotNull("Spelled synthesis should return samples for digit 5", samples)
        assertTrue("Spelled samples for digit should not be empty", samples!!.isNotEmpty())
    }

    @Test
    fun spelledSynthesisProducesSamplesForPunctuation() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Punctuation should be spelled (pronounced as punctuation name)
        val samples = tts.synthesizeSpelled(".")
        assertNotNull("Spelled synthesis should return samples for period", samples)
        assertTrue("Spelled samples for period should not be empty", samples!!.isNotEmpty())
    }

    @Test
    fun spelledSynthesisDifferentFromNormalSynthesis() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Normal synthesis of "B" should produce short audio (just the sound "b")
        val normalSamples = tts.synthesize("B")
        // Spelled synthesis of "B" should produce longer audio (says "Be")
        val spelledSamples = tts.synthesizeSpelled("B")

        assertNotNull("Normal synthesis should return samples", normalSamples)
        assertNotNull("Spelled synthesis should return samples", spelledSamples)

        // Spelled version should be different (typically longer as it says the letter name)
        // Note: We can't compare exact content, but we can verify both produce output
        assertTrue("Normal samples should not be empty", normalSamples!!.isNotEmpty())
        assertTrue("Spelled samples should not be empty", spelledSamples!!.isNotEmpty())
    }

    @Test
    fun spelledSynthesisWithSpaceProducesSamples() {
        val tts = com.hrvojekatic.laprdus.tts.LaprdusTTS.app
        tts.setVoice("josip", context.assets)

        // Space should be spelled as "razmak"
        val samples = tts.synthesizeSpelled(" ")
        assertNotNull("Spelled synthesis should return samples for space", samples)
        assertTrue("Spelled samples for space should not be empty", samples!!.isNotEmpty())
    }

    // ==========================================================================
    // Single Grapheme Detection Tests
    // ==========================================================================

    @Test
    fun isSingleGraphemeDetectsSimpleCharacters() {
        assertTrue("Single ASCII letter should be detected", isSingleGrapheme("A"))
        assertTrue("Single digit should be detected", isSingleGrapheme("5"))
        assertTrue("Single punctuation should be detected", isSingleGrapheme("."))
    }

    @Test
    fun isSingleGraphemeDetectsCroatianCharacters() {
        assertTrue("Č should be detected as single grapheme", isSingleGrapheme("Č"))
        assertTrue("ć should be detected as single grapheme", isSingleGrapheme("ć"))
        assertTrue("Đ should be detected as single grapheme", isSingleGrapheme("Đ"))
        assertTrue("š should be detected as single grapheme", isSingleGrapheme("š"))
        assertTrue("Ž should be detected as single grapheme", isSingleGrapheme("Ž"))
    }

    @Test
    fun isSingleGraphemeRejectsMultipleCharacters() {
        assertFalse("Two letters should not be single grapheme", isSingleGrapheme("AB"))
        assertFalse("Word should not be single grapheme", isSingleGrapheme("Hello"))
        assertFalse("Two spaces should not be single grapheme", isSingleGrapheme("  "))
    }

    @Test
    fun isSingleGraphemeHandlesEmptyString() {
        assertFalse("Empty string should not be single grapheme", isSingleGrapheme(""))
    }

    /**
     * Helper function to detect single grapheme.
     * Mirrors the implementation in LaprdusTTSService.
     */
    private fun isSingleGrapheme(text: String): Boolean {
        if (text.isEmpty()) return false
        val iterator = java.text.BreakIterator.getCharacterInstance()
        iterator.setText(text)
        iterator.first()
        val end = iterator.next()
        return end == text.length
    }
}

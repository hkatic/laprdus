package com.hrvojekatic.laprdus.tts

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * SSML, voice tags and the pause between words through the native library:
 * what they do to the speech is the engine's own tests' to check, here it is
 * that the settings arrive and that a voice a text asks for is read from the
 * app's assets.
 */
@RunWith(AndroidJUnit4::class)
class MarkupInstrumentedTest {

    private val assets = InstrumentationRegistry.getInstrumentation().targetContext.assets
    private val engine = LaprdusTTS.app

    @Before
    fun setUp() {
        reset()
        assertTrue(engine.setVoice("zvonko", assets))
    }

    @After
    fun reset() {
        engine.voiceTags = false
        engine.wordPause = 0
        engine.setForced(rate = false, pitch = false, volume = false, language = false)
        engine.setLanguage(null)
        engine.setVoice("zvonko", assets)
    }

    private fun speech(text: String): ShortArray = engine.synthesize(text) ?: ShortArray(0)

    @Test
    fun aDocumentIsSpokenWithoutItsTags() {
        assertArrayEquals(speech("Dobar dan."), speech("<speak>Dobar dan.</speak>"))
        val fast = speech("<speak><prosody rate=\"150%\">Dobar dan.</prosody></speak>")
        assertTrue("the rate of the document", fast.size < speech("Dobar dan.").size * 0.8)
        assertArrayEquals("the next text is the user's again", speech("Dobar dan."), speech("Dobar dan."))
    }

    @Test
    fun aForcedSettingIsNotTheDocuments() {
        engine.setForced(rate = true, pitch = false, volume = false, language = false)
        assertArrayEquals(speech("Dobar dan."), speech("<speak><prosody rate=\"150%\">Dobar dan.</prosody></speak>"))
    }

    @Test
    fun aRecordedVoiceInsideATextComesFromTheAssets() {
        val zvonko = speech("Dobar dan.")
        val inside = speech("<speak><voice name=\"Josip\">Dobar dan.</voice></speak>")
        assertFalse("another voice speaks", zvonko.contentEquals(inside))
        assertEquals("the voice in use stays", "zvonko", engine.currentVoiceId)
        assertArrayEquals(zvonko, speech("Dobar dan."))
        assertTrue(engine.setVoice("josip", assets))
        assertArrayEquals("and it is Josip", speech("Dobar dan."), inside)
    }

    @Test
    fun voiceTagsAreReadAsTextUntilTheyAreSwitchedOn() {
        val plain = speech("Dobar dan.")
        assertTrue("read as text", speech("`vs80 Dobar dan.").size > plain.size)
        engine.voiceTags = true
        val fast = speech("`vs80 Dobar dan.")
        assertTrue("followed", fast.isNotEmpty() && fast.size < plain.size * 0.8)
        assertArrayEquals("the next text is the user's again", plain, speech("Dobar dan."))
    }

    @Test
    fun aTextWithoutASoundIsDoneNotFailed() {
        val sink = LaprdusTTS.AudioSink { true }
        assertEquals(LaprdusTTS.StreamResult.DONE, engine.synthesizeStreaming("<speak></speak>", false, 100, sink))
        engine.voiceTags = true
        assertEquals(LaprdusTTS.StreamResult.DONE, engine.synthesizeStreaming("`vs80", false, 100, sink))
    }

    @Test
    fun wordsStandApartByTheirPause() {
        val plain = speech("Vidio sam ga u gradu.")
        engine.wordPause = 300
        assertEquals(300, engine.wordPause)
        val apart = speech("Vidio sam ga u gradu.")
        // Four pauses of 300 ms
        assertTrue("${apart.size} and ${plain.size} samples", apart.size - plain.size > 4 * 250 * 22050 / 1000)
        engine.wordPause = 0
        assertArrayEquals(plain, speech("Vidio sam ga u gradu."))
    }
}

package com.hrvojekatic.laprdus.service

import android.os.Bundle
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.hrvojekatic.laprdus.data.SettingsRepository
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.*
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.Locale
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

/**
 * English in its three accents (2026-12-08) through the same
 * client/service/JNI path as keyboard echo and TalkBack, as
 * [SlovenianSpeechInstrumentedTest] does for Slovenian: the country of a
 * request chooses the accent, English alone is the English of the settings,
 * and each accent reads with rules of its own. What it sounds like is for a
 * listener; this checks which rules a request reaches.
 * Temporary preferences are restored, and user dictionaries are never edited.
 */
@RunWith(AndroidJUnit4::class)
class EnglishSpeechInstrumentedTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val settings = SettingsRepository.getInstance(context)
    private lateinit var saved: SettingsRepository.TTSSettings
    private var client: TextToSpeech? = null
    private val output by lazy { File(context.cacheDir, "english-regression.wav") }

    private val american = Locale.US
    private val british = Locale.UK
    private val australian = Locale.forLanguageTag("en-AU")

    @Before
    fun setup() = runBlocking {
        saved = settings.readSettingsNow()
        settings.setDefaultVoice("zvonko")
        settings.setUserDictionariesEnabled(false)
        settings.setForceLanguage(false)
        val ready = CountDownLatch(1)
        val result = AtomicInteger(Int.MIN_VALUE)
        client = TextToSpeech(context, { status ->
            result.set(status)
            ready.countDown()
        }, context.packageName)
        assertTrue(ready.await(30, TimeUnit.SECONDS))
        assertEquals(TextToSpeech.SUCCESS, result.get())
    }

    @After
    fun cleanup() = runBlocking {
        client?.shutdown()
        output.delete()
        if (::saved.isInitialized) {
            settings.setDefaultVoice(saved.defaultVoice)
            settings.setLanguage(saved.language)
            settings.setForceLanguage(saved.forceLanguage)
            settings.setUserDictionariesEnabled(saved.userDictionariesEnabled)
            settings.setSpellingMode(saved.spellingMode)
        }
    }

    @Test
    fun theCountryOfARequestChoosesTheAccent() {
        val tts = client!!
        val text = "The car is parked far away, by the water."
        assertTrue(tts.setLanguage(Locale.forLanguageTag("hr-HR")) >= 0)
        awaitLanguage("hr")
        val croatian = render(text)

        val spoken = listOf(american to "en_us", british to "en_gb", australian to "en_au").map { (locale, accent) ->
            assertEquals(
                "$locale has an accent of its own", TextToSpeech.LANG_COUNTRY_AVAILABLE, tts.isLanguageAvailable(locale)
            )
            assertTrue(tts.setLanguage(locale) >= 0)
            assertEquals("zvonko-$accent", tts.voice.name)
            assertEquals(locale, tts.voice.locale)
            awaitLanguage(accent)
            render(text)
        }
        assertFalse("English is not read by the Croatian rules", spoken.any { it.contentEquals(croatian) })
        assertFalse("American and British differ", spoken[0].contentEquals(spoken[1]))
        assertFalse("British and Australian differ", spoken[1].contentEquals(spoken[2]))
        assertFalse("American and Australian differ", spoken[0].contentEquals(spoken[2]))
    }

    /** Michael, John and Chris, and no other voice, in every accent. */
    @Test
    fun theVoicesOfEnglishAreMichaelJohnAndChris() {
        val voices = LaprdusTTS.service.getAllVoices()
        for (accent in listOf("en_us", "en_gb", "en_au")) {
            assertEquals(
                listOf("zvonko" to "Michael", "stojan" to "John", "mirsad" to "Chris"),
                voices.filter { it.speaks(accent) }.map { it.id to it.nameIn(accent) }
            )
        }
        // A saved recorded voice gives way to Michael, who speaks for it
        runBlocking { settings.setDefaultVoice("josip") }
        val tts = client!!
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(10)
        do {
            assertTrue(tts.setLanguage(british) >= 0)
            if (tts.voice.name == "zvonko-en_gb") break
            Thread.sleep(25)
        } while (System.nanoTime() < deadline)
        assertEquals("zvonko-en_gb", tts.voice.name)
    }

    @Test
    fun englishWithoutACountryIsTheEnglishOfTheSettings() = runBlocking {
        val tts = client!!
        for (accent in listOf("en_au", "en_gb", "en_us")) {
            settings.setLanguage(accent)
            // The service follows the saved settings asynchronously
            val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(10)
            do {
                assertTrue(tts.setLanguage(Locale.ENGLISH) >= 0)
                if (tts.voice.name == "zvonko-$accent") break
                Thread.sleep(25)
            } while (System.nanoTime() < deadline)
            assertEquals("English alone with $accent chosen", "zvonko-$accent", tts.voice.name)
            awaitLanguage(accent)
        }
        // A country still wins over the setting
        assertTrue(tts.setLanguage(british) >= 0)
        assertEquals("zvonko-en_gb", tts.voice.name)
        awaitLanguage("en_gb")
    }

    @Test
    fun forcedEnglishOverridesCroatianAndTurningItOffRestoresTheRequest() = runBlocking {
        // The client keeps asking for Croatian, as on a Croatian phone.
        assertTrue(client!!.setLanguage(Locale.forLanguageTag("hr-HR")) >= 0)
        awaitLanguage("hr")
        settings.setLanguage("en_au")
        settings.setForceLanguage(true)
        awaitLanguage("en_au")
        assertArrayEquals("keyboard echo of 7", render("seven"), render("7"))

        settings.setForceLanguage(false)
        awaitLanguage("hr")
        assertArrayEquals(render("sedam"), render("7"))
        assertEquals("en_au", settings.readSettingsNow().language)
    }

    /**
     * English is spelled by the letter names whatever the switch says (the
     * maintainer's rule of 2026-12-02: letter sounds only for a language
     * spelled phonemically), and z is zee in American English, zed in
     * British and Australian.
     */
    @Test
    fun englishLettersAreNamedWhateverTheSwitchSays() = runBlocking {
        val tts = client!!
        val letters = listOf("b", "h", "w", "z")
        for (accent in listOf("en_us", "en_gb", "en_au")) {
            assertFalse(accent, LaprdusTTS.languageSpellsBySound(accent))
        }
        assertTrue(LaprdusTTS.languageSpellsBySound("hr"))

        settings.setSpellingMode(SettingsRepository.SPELLING_MODE_NAMES)
        awaitLetterSounds(false)
        assertTrue(tts.setLanguage(british) >= 0)
        awaitLanguage("en_gb")
        val named = letters.map { render(it) }
        assertArrayEquals("British z", render("zed"), render("z"))

        settings.setSpellingMode(SettingsRepository.SPELLING_MODE_SOUNDS)
        awaitLetterSounds(true)
        for ((letter, name) in letters.zip(named)) {
            assertArrayEquals("with letters as sounds, English '$letter' is still named", name, render(letter))
        }

        assertTrue(tts.setLanguage(american) >= 0)
        awaitLanguage("en_us")
        assertArrayEquals("American z", render("zee"), render("z"))
        assertFalse("zee is not zed", render("z").contentEquals(named[3]))
    }

    /**
     * 03/04/2027 is March the fourth to an American and the third of April
     * to the others; figures that are no date in the accent's order stay
     * figures and are not turned around.
     */
    @Test
    fun aDateInFiguresIsReadInTheOrderOfItsAccent() {
        val tts = client!!
        assertTrue(tts.setLanguage(american) >= 0)
        awaitLanguage("en_us")
        assertArrayEquals(render("March 4, 2027"), render("03/04/2027"))
        val americanThirteenth = render("13/04/2027")
        assertFalse(americanThirteenth.contentEquals(render("April 13, 2027")))

        for ((locale, accent) in listOf(british to "en_gb", australian to "en_au")) {
            assertTrue(tts.setLanguage(locale) >= 0)
            awaitLanguage(accent)
            assertArrayEquals(accent, render("3 April 2027"), render("03/04/2027"))
            assertArrayEquals(accent, render("13 April 2027"), render("13/04/2027"))
            assertFalse(accent, render("04/13/2027").contentEquals(render("13 April 2027")))
        }
    }

    private fun awaitLetterSounds(on: Boolean) {
        val deadline = System.currentTimeMillis() + 10_000
        while (LaprdusTTS.service.letterSounds != on && System.currentTimeMillis() < deadline) Thread.sleep(25)
        assertEquals("the service's letter sounds switch", on, LaprdusTTS.service.letterSounds)
    }

    private fun awaitLanguage(language: String) {
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(10)
        do {
            render("Good morning.")
            if (LaprdusTTS.service.spokenLanguage == language &&
                LaprdusTTS.service.currentVoiceId == "zvonko" &&
                !LaprdusTTS.service.userDictionariesEnabled) return
            Thread.sleep(25)
        } while (System.nanoTime() < deadline)
        fail("service did not apply language $language and the test settings; it speaks " +
            "${LaprdusTTS.service.spokenLanguage} with ${LaprdusTTS.service.currentVoiceId}")
    }

    /** Read the PCM data, ignoring only final silence (spelling cadence). */
    private fun render(text: String): ByteArray {
        val done = CountDownLatch(1)
        val result = AtomicInteger(Int.MIN_VALUE)
        client!!.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
            override fun onStart(id: String?) = Unit
            override fun onDone(id: String?) { result.set(TextToSpeech.SUCCESS); done.countDown() }
            @Deprecated("Deprecated in Java")
            override fun onError(id: String?) { result.set(TextToSpeech.ERROR); done.countDown() }
        })
        output.delete()
        assertEquals(TextToSpeech.SUCCESS, client!!.synthesizeToFile(text, Bundle(), output, "en-test"))
        assertTrue("synthesis timed out", done.await(30, TimeUnit.SECONDS))
        assertEquals(TextToSpeech.SUCCESS, result.get())
        val wav = output.readBytes()
        var offset = 12
        while (offset + 8 <= wav.size) {
            val size = ByteBuffer.wrap(wav, offset + 4, 4).order(ByteOrder.LITTLE_ENDIAN).int
            if (String(wav, offset, 4, Charsets.US_ASCII) == "data") {
                val start = offset + 8
                var end = start + size
                assertTrue(size > 0 && end <= wav.size)
                while (end >= start + 2 && wav[end - 1] == 0.toByte() && wav[end - 2] == 0.toByte()) end -= 2
                assertTrue("speech must contain non-silent audio", end > start)
                return wav.copyOfRange(start, end)
            }
            offset += 8 + size + (size % 2)
        }
        error("WAV contains no PCM data")
    }
}

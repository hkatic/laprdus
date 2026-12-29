package com.hrvojekatic.laprdus.service

import android.content.Context
import android.os.Bundle
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryRepository
import com.hrvojekatic.laprdus.data.DictionaryType
import com.hrvojekatic.laprdus.data.SettingsRepository
import com.hrvojekatic.laprdus.data.storage.LaprdusStorage
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.Locale
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

/**
 * End-to-end check of the Laprdus TTS engine through the public
 * [TextToSpeech] client API, exactly as TalkBack or any other app uses it:
 * bind to the engine by package name, wait for `onInit`, select Croatian,
 * and synthesize an utterance into a WAV file.
 *
 * Uses only public API and no DataStore or repository state, so it can run
 * next to the storage tests without interfering with them; the one exception,
 * [aSlovenianUserEntryAppliesInSlovenianOnly], writes a user dictionary file
 * through the app's repository and puts back the file and the setting it
 * found. The
 * instrumentation runs inside the app's own process, so the client binds to
 * [LaprdusTTSService] in-process and package visibility is not a concern.
 * Precondition: no other client should be driving the engine while this
 * runs (TalkBack is normally idle while the instrumentation has focus), and
 * each test selects its own language/voice before asserting.
 */
@RunWith(AndroidJUnit4::class)
class LaprdusTTSEngineEndToEndTest {

    private val context: Context = InstrumentationRegistry.getInstrumentation().targetContext

    private var tts: TextToSpeech? = null
    private lateinit var outputFile: File

    @Before
    fun setup() {
        outputFile = File(context.cacheDir, OUTPUT_FILE_NAME)
        outputFile.delete()
    }

    @After
    fun cleanup() {
        tts?.shutdown()
        tts = null
        outputFile.delete()
    }

    // ==========================================================================
    // Engine discovery and initialization
    // ==========================================================================

    @Test
    fun engineInitializesSuccessfully() {
        val engine = connectEngine()

        val engines = engine.engines.orEmpty().map { it.name }
        Log.i(TAG, "Installed TTS engines: $engines (default: ${engine.defaultEngine})")
        assertTrue(
            "the TextToSpeech client must list ${context.packageName} among installed engines; found $engines",
            engines.contains(context.packageName)
        )
    }

    @Test
    fun engineExposesEveryVoiceInEveryLanguageItSpeaks() {
        val engine = connectEngine()
        assertTrue(engine.setLanguage(CROATIAN) >= 0)

        val voices = engine.voices
        assertNotNull("getVoices() must not fail for the connected engine", voices)
        val names = voices!!.map { it.name }
        // One system voice per voice and language it speaks: 17 voices in hr,
        // sr and bs, 13 in sl and in pl (the recorded voices do not speak them),
        // 3 in es (the singing ones do not either), and the three formant
        // voices in each of the three Englishes
        assertEquals("89 system voices expected, got $names", 89, names.size)
        for ((accent, tag) in listOf("en_us" to "en-US", "en_gb" to "en-GB", "en_au" to "en-AU")) {
            assertEquals(
                listOf("zvonko-$accent", "stojan-$accent", "mirsad-$accent").sorted(),
                names.filter { it.endsWith("-$accent") }.sorted()
            )
            assertEquals(Locale.forLanguageTag(tag), voices.first { it.name == "stojan-$accent" }.locale)
        }
        for (id in VOICE_IDS) {
            for (language in listOf("hr", "sr", "bs", "sl", "pl", "es")) {
                val expected = when (language) {
                    "sl", "pl" -> id !in RECORDED_VOICE_IDS
                    "es" -> id in SPANISH_VOICE_IDS
                    else -> true
                }
                assertEquals("voice '$id-$language' in $names", expected, names.contains("$id-$language"))
            }
        }
        val serbianZvonko = voices.first { it.name == "zvonko-sr" }
        assertEquals(Locale.forLanguageTag("sr-RS"), serbianZvonko.locale)
        val bosnianJosip = voices.first { it.name == "josip-bs" }
        assertEquals(Locale.forLanguageTag("bs-BA"), bosnianJosip.locale)
        val polishZvonko = voices.first { it.name == "zvonko-pl" }
        assertEquals(Locale.forLanguageTag("pl-PL"), polishZvonko.locale)
        val spanishZvonko = voices.first { it.name == "zvonko-es" }
        assertEquals(Locale.forLanguageTag("es-419"), spanishZvonko.locale)
    }

    @Test
    fun defaultVoiceOfEveryLanguageIsTheConfiguredVoice() {
        val engine = connectEngine()

        assertTrue(engine.setLanguage(SERBIAN) >= 0)
        val serbian = engine.voice
        assertNotNull("setLanguage(sr-RS) must select a voice", serbian)
        assertTrue("the Serbian default is the configured voice in Serbian, got ${serbian!!.name}",
            serbian.name.endsWith("-sr"))

        assertTrue(engine.setLanguage(CROATIAN) >= 0)
        val croatian = engine.voice
        assertNotNull(croatian)
        assertTrue(croatian!!.name.endsWith("-hr"))
        // The voice itself does not change with the language
        assertEquals(serbian.name.removeSuffix("-sr"), croatian.name.removeSuffix("-hr"))
    }

    // ==========================================================================
    // Language selection
    // ==========================================================================

    @Test
    fun croatianAndSerbianAreAvailable() {
        val engine = connectEngine()

        val croatian = engine.setLanguage(CROATIAN)
        assertTrue("setLanguage(hr-HR) must not report missing data or unsupported; got $croatian", croatian >= 0)

        val serbian = engine.isLanguageAvailable(SERBIAN)
        assertTrue("isLanguageAvailable(sr-RS) must be non-negative; got $serbian", serbian >= 0)
    }

    // ==========================================================================
    // Synthesis
    // ==========================================================================

    @Test
    fun synthesizeToFileProducesWavAudio() {
        val engine = connectEngine()
        assertTrue(engine.setLanguage(CROATIAN) >= 0)

        val done = CountDownLatch(1)
        val outcome = AtomicReference<String>("pending")
        engine.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
            override fun onStart(utteranceId: String?) = Unit

            override fun onDone(utteranceId: String?) {
                if (utteranceId == UTTERANCE_ID) {
                    outcome.set("done")
                    done.countDown()
                }
            }

            @Deprecated("Deprecated in Java")
            override fun onError(utteranceId: String?) {
                if (utteranceId == UTTERANCE_ID) {
                    outcome.set("error")
                    done.countDown()
                }
            }

            override fun onError(utteranceId: String?, errorCode: Int) {
                if (utteranceId == UTTERANCE_ID) {
                    outcome.set("error($errorCode)")
                    done.countDown()
                }
            }
        })

        val queued = engine.synthesizeToFile("Dobar dan", Bundle(), outputFile, UTTERANCE_ID)
        assertEquals("synthesizeToFile must be accepted", TextToSpeech.SUCCESS, queued)

        assertTrue(
            "synthesis did not finish within $SYNTHESIS_TIMEOUT_SECONDS s",
            done.await(SYNTHESIS_TIMEOUT_SECONDS, TimeUnit.SECONDS)
        )
        assertEquals("utterance must complete without error", "done", outcome.get())

        assertTrue("output file must exist", outputFile.isFile)
        val size = outputFile.length()
        Log.i(TAG, "Synthesized ${outputFile.name}: $size bytes")
        assertTrue("output file should contain audio, was $size bytes", size > MIN_WAV_BYTES)

        // The framework writes a RIFF/WAVE header in front of the PCM data.
        val header = outputFile.inputStream().use { it.readNBytesCompat(12) }
        assertEquals("RIFF", String(header, 0, 4, Charsets.US_ASCII))
        assertEquals("WAVE", String(header, 8, 4, Charsets.US_ASCII))
    }

    /**
     * An empty text written to a file is done, and the file has no sound in it.
     * Before the fix the framework threw as it wrote the file's header, and the
     * service's process ended with that (ISSUES.md I-291).
     */
    @Test
    fun anEmptyTextIsWrittenToAFile() {
        val engine = connectEngine()
        assertTrue(engine.setLanguage(CROATIAN) >= 0)

        assertEquals("the header alone", WAV_HEADER_BYTES, render(engine, "").size)
        assertTrue("the next text is spoken", render(engine, "Dobar dan").size > MIN_WAV_BYTES)
    }

    // ==========================================================================
    // User dictionaries by language (2026-12-01)
    // ==========================================================================

    /**
     * An entry of the user's Slovenian pronunciation dictionary
     * (`user_sl.json`, written through the repository as the dictionary
     * screen writes it) is applied while Slovenian is spoken and not in
     * Croatian. The user dictionaries are switched on and "Force language"
     * off for the test (with it on, the service speaks the Language setting
     * whatever the request asks for: a phone set to Slovenian spoke the
     * Croatian request in Slovenian, 2026-12-02); the file and the settings
     * are put back afterwards.
     */
    @Test
    fun aSlovenianUserEntryAppliesInSlovenianOnly() = runBlocking {
        val settings = SettingsRepository.getInstance(context)
        val savedSettings = settings.readSettingsNow()
        val file = File(LaprdusStorage.dictionaryDir(context), DictionaryType.MAIN.fileName("sl"))
        val savedFile = if (file.isFile) file.readBytes() else null
        val repository = DictionaryRepository.create(context)
        val entry = DictionaryEntry(grapheme = USER_WORD, phoneme = USER_REPLACEMENT)
        try {
            settings.setUserDictionariesEnabled(true)
            settings.setForceLanguage(false)
            repository.loadDictionary(DictionaryType.MAIN, "sl").getOrThrow()
            repository.saveEntry(entry).getOrThrow()
            val engine = connectEngine()

            // The service reloads its dictionaries when the file is written,
            // on a thread of its own.
            assertTrue(engine.setLanguage(SLOVENIAN) >= 0)
            val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(DICTIONARY_TIMEOUT_SECONDS)
            while (!render(engine, USER_WORD).contentEquals(render(engine, USER_REPLACEMENT))) {
                if (System.nanoTime() > deadline) fail("the entry of user_sl.json is not applied in Slovenian")
                Thread.sleep(100)
            }

            // The service follows "Force language" asynchronously too: the
            // entry must stop applying within the same time
            assertTrue(engine.setLanguage(CROATIAN) >= 0)
            val croatianDeadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(DICTIONARY_TIMEOUT_SECONDS)
            while (render(engine, USER_WORD).contentEquals(render(engine, USER_REPLACEMENT))) {
                if (System.nanoTime() > croatianDeadline) fail("the entry of user_sl.json must not apply in Croatian")
                Thread.sleep(100)
            }
        } finally {
            // Deleting the entry also makes the service reload its dictionaries
            repository.deleteEntry(entry.id)
            if (savedFile != null) file.writeBytes(savedFile) else file.delete()
            settings.setUserDictionariesEnabled(savedSettings.userDictionariesEnabled)
            settings.setForceLanguage(savedSettings.forceLanguage)
        }
    }

    /**
     * I-23: the service's engine outlives the service. An entry written while
     * no client was bound (the service stopped) must be heard by the next
     * client, without another write. Before the fix the restarted service
     * found its voice loaded, kept the dictionaries it had and dropped the
     * count of writes it started with. Where another client (TalkBack) keeps
     * the service running, the service reloads on the write itself and this
     * passes too.
     */
    @Test
    fun anEntryWrittenWhileTheServiceIsStoppedIsHeard() = runBlocking {
        val settings = SettingsRepository.getInstance(context)
        val savedSettings = settings.readSettingsNow()
        val file = File(LaprdusStorage.dictionaryDir(context), DictionaryType.MAIN.fileName("sl"))
        val savedFile = if (file.isFile) file.readBytes() else null
        val repository = DictionaryRepository.create(context)
        val entry = DictionaryEntry(grapheme = USER_WORD, phoneme = USER_REPLACEMENT)
        try {
            settings.setUserDictionariesEnabled(true)
            settings.setForceLanguage(false)

            // The engine loads its voice and dictionaries, then the client goes
            val first = connectEngine()
            assertTrue(first.setLanguage(SLOVENIAN) >= 0)
            render(first, USER_WORD)
            first.shutdown()
            tts = null
            Thread.sleep(SERVICE_STOP_MILLIS)

            repository.loadDictionary(DictionaryType.MAIN, "sl").getOrThrow()
            repository.saveEntry(entry).getOrThrow()

            val engine = connectEngine()
            assertTrue(engine.setLanguage(SLOVENIAN) >= 0)
            val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(DICTIONARY_TIMEOUT_SECONDS)
            while (!render(engine, USER_WORD).contentEquals(render(engine, USER_REPLACEMENT))) {
                if (System.nanoTime() > deadline) {
                    fail("an entry written while the service was stopped is not heard after it starts again")
                }
                Thread.sleep(100)
            }
        } finally {
            repository.deleteEntry(entry.id)
            if (savedFile != null) file.writeBytes(savedFile) else file.delete()
            settings.setUserDictionariesEnabled(savedSettings.userDictionariesEnabled)
            settings.setForceLanguage(savedSettings.forceLanguage)
        }
    }

    /**
     * An app that hands the service an SSML document gets the document spoken,
     * not its tags, and a document without words is done, not an error.
     */
    @Test
    fun anSsmlDocumentIsSpokenNotRead() {
        val engine = connectEngine()
        assertTrue(engine.setLanguage(CROATIAN) >= 0)
        val plain = render(engine, "Dobar dan.")
        assertTrue(plain.contentEquals(render(engine, "<speak version=\"1.1\">Dobar dan.</speak>")))
        render(engine, "<speak><mark name=\"kraj\"/></speak>")
    }

    // ==========================================================================
    // Helpers
    // ==========================================================================

    /** The WAV file of [text], synthesized by [engine]. */
    private fun render(engine: TextToSpeech, text: String): ByteArray {
        val done = CountDownLatch(1)
        val outcome = AtomicReference("pending")
        engine.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
            override fun onStart(utteranceId: String?) = Unit

            override fun onDone(utteranceId: String?) {
                outcome.set("done")
                done.countDown()
            }

            @Deprecated("Deprecated in Java")
            override fun onError(utteranceId: String?) {
                outcome.set("error")
                done.countDown()
            }
        })
        outputFile.delete()
        assertEquals(TextToSpeech.SUCCESS, engine.synthesizeToFile(text, Bundle(), outputFile, UTTERANCE_ID))
        assertTrue("synthesis timed out", done.await(SYNTHESIS_TIMEOUT_SECONDS, TimeUnit.SECONDS))
        assertEquals("done", outcome.get())
        return outputFile.readBytes()
    }

    /** Binds to the Laprdus engine and waits for a successful onInit. */
    private fun connectEngine(): TextToSpeech {
        val initialized = CountDownLatch(1)
        val status = AtomicInteger(Int.MIN_VALUE)
        val engine = TextToSpeech(
            context,
            TextToSpeech.OnInitListener { result ->
                status.set(result)
                initialized.countDown()
            },
            context.packageName
        )
        tts = engine

        assertTrue(
            "onInit was not delivered within $INIT_TIMEOUT_SECONDS s",
            initialized.await(INIT_TIMEOUT_SECONDS, TimeUnit.SECONDS)
        )
        assertEquals("engine must initialize with SUCCESS", TextToSpeech.SUCCESS, status.get())
        return engine
    }

    /** Reads up to [count] bytes; InputStream.readNBytes needs API 33. */
    private fun java.io.InputStream.readNBytesCompat(count: Int): ByteArray {
        val buffer = ByteArray(count)
        var total = 0
        while (total < count) {
            val read = read(buffer, total, count - total)
            if (read < 0) break
            total += read
        }
        return buffer.copyOf(total)
    }

    private companion object {
        const val TAG = "LaprdusE2ETest"
        const val OUTPUT_FILE_NAME = "e2e.wav"
        const val UTTERANCE_ID = "e2e"
        const val INIT_TIMEOUT_SECONDS = 30L
        const val SYNTHESIS_TIMEOUT_SECONDS = 30L
        const val MIN_WAV_BYTES = 1000L
        const val WAV_HEADER_BYTES = 44
        const val DICTIONARY_TIMEOUT_SECONDS = 10L
        /** Time for the framework to unbind and destroy a service with no client. */
        const val SERVICE_STOP_MILLIS = 2000L
        /** A word no dictionary has, and what the user's Slovenian dictionary makes of it. */
        const val USER_WORD = "laprdusovapreizkusnabeseda"
        const val USER_REPLACEMENT = "jabolko"
        val CROATIAN: Locale = Locale("hr", "HR")
        val SERBIAN: Locale = Locale("sr", "RS")
        val SLOVENIAN: Locale = Locale.forLanguageTag("sl-SI")

        /** The recorded voices, which speak Croatian, Serbian and Bosnian. */
        val RECORDED_VOICE_IDS = setOf("josip", "detence", "baba", "djedo")

        /** The voices that speak Spanish (2026-12-03). */
        val SPANISH_VOICE_IDS = setOf("zvonko", "stojan", "mirsad")

        /** The 17 voice ids of the registry, in its order. */
        val VOICE_IDS = listOf(
            "josip", "detence", "baba", "djedo",
            "zvonko", "stojan", "mirsad",
            "orguljas", "dalmacija_klapa", "trubac", "harmonikas", "sevdalija", "sazlija",
            "lika_velebit", "solunac", "sarajevo_bembasa", "becarac"
        )
    }
}

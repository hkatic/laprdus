package com.hrvojekatic.laprdus.data

import androidx.datastore.core.CorruptionException
import androidx.datastore.core.DataStore
import androidx.datastore.core.handlers.ReplaceFileCorruptionHandler
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.MutablePreferences
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.PreferencesFileSerializer
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.mutablePreferencesOf
import androidx.datastore.preferences.core.stringPreferencesKey
import com.hrvojekatic.laprdus.data.migration.DirectBootMigrationException
import com.hrvojekatic.laprdus.data.migration.LegacyMigrator
import com.hrvojekatic.laprdus.data.migration.MigrationCrashPoint
import com.hrvojekatic.laprdus.data.migration.MigrationResult
import com.hrvojekatic.laprdus.data.migration.OneShotCrashInjector
import com.hrvojekatic.laprdus.data.migration.SettingsMigrator
import com.hrvojekatic.laprdus.data.migration.SimulatedMigrationCrashException
import com.hrvojekatic.laprdus.data.storage.StorageLogger
import com.hrvojekatic.laprdus.tts.Language
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.IOException

/**
 * Unit tests for SettingsRepository.
 * Tests cover all settings including new force toggles and restore default methods,
 * the advanced settings, and the legacy-storage migration gate (values migrated on
 * first read, re-arming after unlock, contained migration failures, corruption handling).
 * Uses a fresh DataStore for each test to ensure isolation.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class SettingsRepositoryTest {

    @get:Rule
    val tempFolder = TemporaryFolder()

    private val testDispatcher = UnconfinedTestDispatcher()
    private val testScope = TestScope(testDispatcher + Job())

    private lateinit var testDataStore: DataStore<Preferences>
    private lateinit var repository: SettingsRepository

    @Before
    fun setup() {
        // Create a fresh DataStore for each test using temp folder
        testDataStore = PreferenceDataStoreFactory.create(
            scope = testScope,
            produceFile = { tempFolder.newFile("test_settings.preferences_pb") }
        )
        repository = SettingsRepository(testDataStore)
    }

    @After
    fun cleanup() {
        // Cancel the test scope to clean up the DataStore
        testScope.cancel()
    }

    // ==========================================================================
    // Voice Settings Tests
    // ==========================================================================

    @Test
    fun `defaultVoice returns zvonko when not set`() = runTest {
        val defaultVoice = repository.defaultVoice.first()
        assertEquals("zvonko", SettingsRepository.DEFAULT_VOICE)
        assertEquals(SettingsRepository.DEFAULT_VOICE, defaultVoice)
    }

    @Test
    fun `setDefaultVoice persists voice id`() = runTest {
        repository.setDefaultVoice("stojan")
        val voice = repository.defaultVoice.first()
        assertEquals("stojan", voice)
    }

    @Test
    fun `a saved voice id of an earlier version reads as the renamed voice`() = runTest {
        // Written by version 1.0 / build 11, before the voices were renamed
        testDataStore.edit { it[KEY_DEFAULT_VOICE] = "djed" }

        assertEquals("djedo", repository.defaultVoice.first())
        assertEquals("djedo", repository.allSettings.first().defaultVoice)
        assertEquals("djedo", repository.readSettingsNow().defaultVoice)
        // Read-time only: the store keeps what it had until the next write
        assertEquals("djed", testDataStore.data.first()[KEY_DEFAULT_VOICE])
    }

    @Test
    fun `every old voice id reads as its new one`() = runTest {
        val renamed = mapOf(
            "vlado" to "josip", "djed" to "djedo", "dijete" to "detence", "baka" to "baba",
            "klapa" to "dalmacija_klapa", "pjevac" to "lika_velebit",
            "pevac" to "solunac", "solist" to "sarajevo_bembasa"
        )
        for ((old, new) in renamed) {
            testDataStore.edit { it[KEY_DEFAULT_VOICE] = old }
            assertEquals(old, new, repository.defaultVoice.first())
        }
    }

    @Test
    fun `setDefaultVoice saves an old id as the renamed voice`() = runTest {
        repository.setDefaultVoice("pjevac")
        assertEquals("lika_velebit", testDataStore.data.first()[KEY_DEFAULT_VOICE])
        assertEquals("lika_velebit", repository.defaultVoice.first())
    }

    // ==========================================================================
    // Language Settings Tests
    // ==========================================================================

    @Test
    fun `language defaults to the device language or Croatian`() = runTest {
        val expected = Language.deviceDefault()
        assertTrue(expected in Language.ALL)
        assertEquals(expected, SettingsRepository.DEFAULT_LANGUAGE)
        assertEquals(expected, repository.language.first())
        assertEquals(expected, repository.allSettings.first().language)
    }

    @Test
    fun `setLanguage persists the short code`() = runTest {
        repository.setLanguage("sr")
        assertEquals("sr", repository.language.first())
        assertEquals("sr", testDataStore.data.first()[KEY_LANGUAGE])

        // A tag is accepted and stored as the short code
        repository.setLanguage("bs-BA")
        assertEquals("bs", repository.language.first())
        repository.setLanguage("hrv")
        assertEquals("hr", repository.language.first())
        repository.setLanguage("pl-PL")
        assertEquals("pl", repository.language.first())
        repository.setLanguage("pol")
        assertEquals("pl", repository.language.first())
        // English is saved as its accent
        repository.setLanguage("en_gb")
        assertEquals("en_gb", repository.language.first())
        repository.setLanguage("en-AU")
        assertEquals("en_au", repository.language.first())
    }

    @Test
    fun `setLanguage ignores a language Laprdus does not speak`() = runTest {
        repository.setLanguage("sr")
        repository.setLanguage("de")
        repository.setLanguage("")
        assertEquals("sr", repository.language.first())
    }

    @Test
    fun `a stored language that is not a language reads as the default`() = runTest {
        testDataStore.edit { it[KEY_LANGUAGE] = "klingon" }
        assertEquals(SettingsRepository.DEFAULT_LANGUAGE, repository.language.first())
        assertEquals(SettingsRepository.DEFAULT_LANGUAGE, repository.allSettings.first().language)
    }

    // ==========================================================================
    // Speed Settings Tests
    // ==========================================================================

    @Test
    fun `speed returns default 1_0 when not set`() = runTest {
        val speed = repository.speed.first()
        assertEquals(SettingsRepository.DEFAULT_SPEED, speed)
    }

    @Test
    fun `setSpeed clamps value below 0_25 to 0_25`() = runTest {
        // The repository takes the formant voices' range; the engine narrows
        // it to 0.5 - 2.0 for the recorded voices.
        repository.setSpeed(0.1f)
        val speed = repository.speed.first()
        assertEquals(0.25f, speed)
    }

    @Test
    fun `setSpeed clamps value above 4_0 to 4_0`() = runTest {
        repository.setSpeed(5.0f)
        val speed = repository.speed.first()
        assertEquals(4.0f, speed)
    }

    @Test
    fun `setSpeed persists valid values`() = runTest {
        repository.setSpeed(1.5f)
        val speed = repository.speed.first()
        assertEquals(1.5f, speed)
    }

    // ==========================================================================
    // Pitch Settings Tests
    // ==========================================================================

    @Test
    fun `pitch returns default 1_0 when not set`() = runTest {
        val pitch = repository.pitch.first()
        assertEquals(SettingsRepository.DEFAULT_PITCH, pitch)
    }

    @Test
    fun `setPitch clamps value below 0_25 to 0_25`() = runTest {
        repository.setPitch(0.1f)
        val pitch = repository.pitch.first()
        assertEquals(0.25f, pitch)
    }

    @Test
    fun `setPitch clamps value above 4_0 to 4_0`() = runTest {
        repository.setPitch(5.0f)
        val pitch = repository.pitch.first()
        assertEquals(4.0f, pitch)
    }

    @Test
    fun `setPitch persists valid values`() = runTest {
        repository.setPitch(1.3f)
        val pitch = repository.pitch.first()
        assertEquals(1.3f, pitch)
    }

    // ==========================================================================
    // Volume Settings Tests
    // ==========================================================================

    @Test
    fun `volume returns default 1_0 when not set`() = runTest {
        val volume = repository.volume.first()
        assertEquals(SettingsRepository.DEFAULT_VOLUME, volume)
    }

    @Test
    fun `setVolume clamps value below 0_0 to 0_0`() = runTest {
        repository.setVolume(-1.0f)
        val volume = repository.volume.first()
        assertEquals(0.0f, volume)
    }

    @Test
    fun `setVolume clamps value above 1_0 to 1_0`() = runTest {
        repository.setVolume(2.0f)
        val volume = repository.volume.first()
        assertEquals(1.0f, volume)
    }

    @Test
    fun `setVolume persists valid values`() = runTest {
        repository.setVolume(0.7f)
        val volume = repository.volume.first()
        assertEquals(0.7f, volume)
    }

    // ==========================================================================
    // Force Speed Settings Tests
    // ==========================================================================

    @Test
    fun `forceSpeed returns false when not set`() = runTest {
        val forceSpeed = repository.forceSpeed.first()
        assertFalse(forceSpeed)
    }

    @Test
    fun `setForceSpeed persists true value`() = runTest {
        repository.setForceSpeed(true)
        val forceSpeed = repository.forceSpeed.first()
        assertTrue(forceSpeed)
    }

    @Test
    fun `setForceSpeed persists false value`() = runTest {
        repository.setForceSpeed(true)
        repository.setForceSpeed(false)
        val forceSpeed = repository.forceSpeed.first()
        assertFalse(forceSpeed)
    }

    // ==========================================================================
    // Force Pitch Settings Tests
    // ==========================================================================

    @Test
    fun `forcePitch returns false when not set`() = runTest {
        val forcePitch = repository.forcePitch.first()
        assertFalse(forcePitch)
    }

    @Test
    fun `setForcePitch persists value`() = runTest {
        repository.setForcePitch(true)
        val forcePitch = repository.forcePitch.first()
        assertTrue(forcePitch)
    }

    // ==========================================================================
    // Volume Boost Tests
    // ==========================================================================

    @Test
    fun `volumeBoost is the level as it is when not set`() = runTest {
        assertEquals(50, repository.volumeBoost.first())
        assertEquals(50, repository.allSettings.first().volumeBoost)
    }

    @Test
    fun `setVolumeBoost persists value`() = runTest {
        for ((value, expected) in listOf(75 to 75, 0 to 0, 100 to 100, 140 to 100, -5 to 0, 50 to 50)) {
            repository.setVolumeBoost(value)
            assertEquals(expected, repository.volumeBoost.first())
            assertEquals(expected, repository.allSettings.first().volumeBoost)
        }
    }

    /** The volume boost was a switch until 2026-12-31, under a key of its own. */
    @Test
    fun `a saved volume boost switch is read as a level until a level is saved`() = runTest {
        val switch = booleanPreferencesKey("volume_boost")
        for ((saved, expected) in listOf(true to 75, false to 50)) {
            testDataStore.edit { it[switch] = saved }
            assertEquals(expected, repository.volumeBoost.first())
            assertEquals(expected, repository.allSettings.first().volumeBoost)
        }
        testDataStore.edit { it[switch] = true }
        repository.setVolumeBoost(50)
        assertEquals(50, repository.volumeBoost.first())
        assertEquals(50, repository.allSettings.first().volumeBoost)
    }

    // ==========================================================================
    // Force Volume Settings Tests
    // ==========================================================================

    @Test
    fun `forceVolume returns false when not set`() = runTest {
        val forceVolume = repository.forceVolume.first()
        assertFalse(forceVolume)
    }

    @Test
    fun `setForceVolume persists value`() = runTest {
        repository.setForceVolume(true)
        val forceVolume = repository.forceVolume.first()
        assertTrue(forceVolume)
    }

    // ==========================================================================
    // Force Language Settings Tests
    // ==========================================================================

    @Test
    fun `forceLanguage returns false when not set`() = runTest {
        val forceLanguage = repository.forceLanguage.first()
        assertFalse(forceLanguage)
    }

    @Test
    fun `setForceLanguage persists value`() = runTest {
        repository.setForceLanguage(true)
        val forceLanguage = repository.forceLanguage.first()
        assertTrue(forceLanguage)
    }

    // ==========================================================================
    // Restore Default Methods Tests
    // ==========================================================================

    @Test
    fun `restoreDefaultSpeed restores speed to 1_0`() = runTest {
        repository.setSpeed(1.8f)
        repository.restoreDefaultSpeed()
        val speed = repository.speed.first()
        assertEquals(SettingsRepository.DEFAULT_SPEED, speed)
    }

    @Test
    fun `restoreDefaultPitch restores pitch to 1_0`() = runTest {
        repository.setPitch(0.6f)
        repository.restoreDefaultPitch()
        val pitch = repository.pitch.first()
        assertEquals(SettingsRepository.DEFAULT_PITCH, pitch)
    }

    @Test
    fun `restoreDefaultVolume restores volume to 1_0`() = runTest {
        repository.setVolume(0.3f)
        repository.restoreDefaultVolume()
        val volume = repository.volume.first()
        assertEquals(SettingsRepository.DEFAULT_VOLUME, volume)
    }

    // ==========================================================================
    // Combined Settings Tests
    // ==========================================================================

    @Test
    fun `allSettings returns correct combined values`() = runTest {
        repository.setDefaultVoice("detence")
        repository.setSpeed(1.5f)
        repository.setPitch(0.8f)
        repository.setVolume(0.9f)
        repository.setForceSpeed(true)
        repository.setForcePitch(false)
        repository.setForceVolume(true)
        repository.setForceLanguage(true)

        val settings = repository.allSettings.first()

        assertEquals("detence", settings.defaultVoice)
        assertEquals(1.5f, settings.speed)
        assertEquals(0.8f, settings.pitch)
        assertEquals(0.9f, settings.volume)
        assertTrue(settings.forceSpeed)
        assertFalse(settings.forcePitch)
        assertTrue(settings.forceVolume)
        assertTrue(settings.forceLanguage)
    }

    @Test
    fun `allSettings returns defaults when nothing is set`() = runTest {
        val settings = repository.allSettings.first()

        assertEquals(SettingsRepository.DEFAULT_VOICE, settings.defaultVoice)
        assertEquals(SettingsRepository.DEFAULT_SPEED, settings.speed)
        assertEquals(SettingsRepository.DEFAULT_PITCH, settings.pitch)
        assertEquals(SettingsRepository.DEFAULT_VOLUME, settings.volume)
        assertEquals(SettingsRepository.DEFAULT_FORCE_SPEED, settings.forceSpeed)
        assertEquals(SettingsRepository.DEFAULT_FORCE_PITCH, settings.forcePitch)
        assertEquals(SettingsRepository.DEFAULT_FORCE_VOLUME, settings.forceVolume)
        assertEquals(SettingsRepository.DEFAULT_FORCE_LANGUAGE, settings.forceLanguage)
    }

    // ==========================================================================
    // Formant Voice Settings Tests (inflection level, acceleration)
    // ==========================================================================

    @Test
    fun `inflectionLevel defaults to the measured contour`() = runTest {
        assertEquals(0.5f, repository.inflectionLevel.first(), 0.0001f)
        assertEquals(1.0f, repository.acceleration.first(), 0.0001f)
    }

    @Test
    fun `setInflectionLevel persists and clamps`() = runTest {
        repository.setInflectionLevel(0.8f)
        assertEquals(0.8f, repository.inflectionLevel.first(), 0.0001f)
        repository.setInflectionLevel(3.0f)
        assertEquals(1.0f, repository.inflectionLevel.first(), 0.0001f)
        repository.setInflectionLevel(-1.0f)
        assertEquals(0.0f, repository.inflectionLevel.first(), 0.0001f)
    }

    @Test
    fun `setAcceleration persists and clamps`() = runTest {
        repository.setAcceleration(2.0f)
        assertEquals(2.0f, repository.acceleration.first(), 0.0001f)
        repository.setAcceleration(9.0f)
        assertEquals(3.0f, repository.acceleration.first(), 0.0001f)
        repository.setAcceleration(0.1f)
        assertEquals(0.5f, repository.acceleration.first(), 0.0001f)
    }

    @Test
    fun `speed and pitch accept the formant voice range`() = runTest {
        repository.setSpeed(4.0f)
        assertEquals(4.0f, repository.speed.first(), 0.0001f)
        repository.setSpeed(0.1f)
        assertEquals(0.25f, repository.speed.first(), 0.0001f)
        repository.setPitch(0.25f)
        assertEquals(0.25f, repository.pitch.first(), 0.0001f)
        repository.setPitch(5.0f)
        assertEquals(4.0f, repository.pitch.first(), 0.0001f)
    }

    @Test
    fun `allSettings includes the formant voice settings`() = runTest {
        repository.setInflectionLevel(0.25f)
        repository.setAcceleration(1.5f)
        val settings = repository.allSettings.first()
        assertEquals(0.25f, settings.inflectionLevel, 0.0001f)
        assertEquals(1.5f, settings.acceleration, 0.0001f)
    }

    // ==========================================================================
    // Voice Quality Settings Tests (head size, breathiness, roughness, brightness)
    // ==========================================================================

    @Test
    fun `voice quality defaults to the voice as it is`() = runTest {
        assertEquals(50, repository.headSize.first())
        assertEquals(50, repository.breathiness.first())
        assertEquals(50, repository.roughness.first())
        assertEquals(50, repository.brightness.first())
        val settings = repository.allSettings.first()
        assertEquals(SettingsRepository.DEFAULT_HEAD_SIZE, settings.headSize)
        assertEquals(SettingsRepository.DEFAULT_BREATHINESS, settings.breathiness)
        assertEquals(SettingsRepository.DEFAULT_ROUGHNESS, settings.roughness)
        assertEquals(SettingsRepository.DEFAULT_BRIGHTNESS, settings.brightness)
    }

    @Test
    fun `setHeadSize persists and clamps`() = runTest {
        repository.setHeadSize(75)
        assertEquals(75, repository.headSize.first())
        repository.setHeadSize(150)
        assertEquals(100, repository.headSize.first())
        repository.setHeadSize(-5)
        assertEquals(0, repository.headSize.first())
    }

    @Test
    fun `setBreathiness persists and clamps`() = runTest {
        repository.setBreathiness(25)
        assertEquals(25, repository.breathiness.first())
        repository.setBreathiness(101)
        assertEquals(100, repository.breathiness.first())
        repository.setBreathiness(-1)
        assertEquals(0, repository.breathiness.first())
    }

    @Test
    fun `setRoughness persists and clamps`() = runTest {
        repository.setRoughness(10)
        assertEquals(10, repository.roughness.first())
        repository.setRoughness(1000)
        assertEquals(100, repository.roughness.first())
        repository.setRoughness(-100)
        assertEquals(0, repository.roughness.first())
    }

    @Test
    fun `setBrightness persists and clamps`() = runTest {
        repository.setBrightness(90)
        assertEquals(90, repository.brightness.first())
        repository.setBrightness(200)
        assertEquals(100, repository.brightness.first())
        repository.setBrightness(-50)
        assertEquals(0, repository.brightness.first())
    }

    @Test
    fun `allSettings includes the voice quality settings`() = runTest {
        repository.setHeadSize(40)
        repository.setBreathiness(60)
        repository.setRoughness(10)
        repository.setBrightness(90)
        val settings = repository.allSettings.first()
        assertEquals(40, settings.headSize)
        assertEquals(60, settings.breathiness)
        assertEquals(10, settings.roughness)
        assertEquals(90, settings.brightness)
    }

    // ==========================================================================
    // Bass, Midrange and Treble Tests
    // ==========================================================================

    @Test
    fun `bass, midrange and treble default to the sound as it is`() = runTest {
        assertEquals(50, SettingsRepository.DEFAULT_BASS)
        assertEquals(50, SettingsRepository.DEFAULT_MID)
        assertEquals(50, SettingsRepository.DEFAULT_TREBLE)
        assertEquals(SettingsRepository.DEFAULT_BASS, repository.bass.first())
        assertEquals(SettingsRepository.DEFAULT_MID, repository.mid.first())
        assertEquals(SettingsRepository.DEFAULT_TREBLE, repository.treble.first())
        val settings = repository.allSettings.first()
        assertEquals(SettingsRepository.DEFAULT_BASS, settings.bass)
        assertEquals(SettingsRepository.DEFAULT_MID, settings.mid)
        assertEquals(SettingsRepository.DEFAULT_TREBLE, settings.treble)
    }

    @Test
    fun `setMid persists and clamps`() = runTest {
        repository.setMid(65)
        assertEquals(65, repository.mid.first())
        repository.setMid(250)
        assertEquals(100, repository.mid.first())
        repository.setMid(-3)
        assertEquals(0, repository.mid.first())
    }

    @Test
    fun `setBass persists and clamps`() = runTest {
        repository.setBass(80)
        assertEquals(80, repository.bass.first())
        repository.setBass(101)
        assertEquals(100, repository.bass.first())
        repository.setBass(-1)
        assertEquals(0, repository.bass.first())
    }

    @Test
    fun `setTreble persists and clamps`() = runTest {
        repository.setTreble(30)
        assertEquals(30, repository.treble.first())
        repository.setTreble(500)
        assertEquals(100, repository.treble.first())
        repository.setTreble(-20)
        assertEquals(0, repository.treble.first())
    }

    @Test
    fun `bass, midrange and treble are kept apart and survive a new repository`() = runTest {
        repository.setBass(70)
        repository.setMid(35)
        repository.setTreble(20)
        repository.setBrightness(60)
        val settings = SettingsRepository(testDataStore).allSettings.first()
        assertEquals(70, settings.bass)
        assertEquals(35, settings.mid)
        assertEquals(20, settings.treble)
        assertEquals(60, settings.brightness)
        assertEquals(SettingsRepository.DEFAULT_HEAD_SIZE, settings.headSize)
    }

    // ==========================================================================
    // Don't Ask Default TTS Settings Tests
    // ==========================================================================

    @Test
    fun `dontAskDefaultTts returns false when not set`() = runTest {
        val dontAsk = repository.dontAskDefaultTts.first()
        assertFalse(dontAsk)
    }

    @Test
    fun `setDontAskDefaultTts persists true value`() = runTest {
        repository.setDontAskDefaultTts(true)
        val dontAsk = repository.dontAskDefaultTts.first()
        assertTrue(dontAsk)
    }

    @Test
    fun `setDontAskDefaultTts persists false value`() = runTest {
        repository.setDontAskDefaultTts(true)
        repository.setDontAskDefaultTts(false)
        val dontAsk = repository.dontAskDefaultTts.first()
        assertFalse(dontAsk)
    }

    // ==========================================================================
    // Emoji Settings Tests
    // ==========================================================================

    @Test
    fun `emojiEnabled returns false when not set`() = runTest {
        val emoji = repository.emojiEnabled.first()
        assertFalse(emoji)  // Default is false
    }

    @Test
    fun `setEmojiEnabled persists true value`() = runTest {
        repository.setEmojiEnabled(true)
        val emoji = repository.emojiEnabled.first()
        assertTrue(emoji)
    }

    @Test
    fun `setEmojiEnabled persists false value after toggling`() = runTest {
        repository.setEmojiEnabled(true)
        repository.setEmojiEnabled(false)
        val emoji = repository.emojiEnabled.first()
        assertFalse(emoji)
    }

    // ==========================================================================
    // Pause Settings Tests
    // ==========================================================================

    @Test
    fun `sentencePause returns default 100 when not set`() = runTest {
        val pause = repository.sentencePause.first()
        assertEquals(SettingsRepository.DEFAULT_SENTENCE_PAUSE, pause)
    }

    @Test
    fun `setSentencePause persists valid values`() = runTest {
        repository.setSentencePause(350)
        val pause = repository.sentencePause.first()
        assertEquals(350, pause)
    }

    @Test
    fun `setSentencePause clamps negative values to 0`() = runTest {
        repository.setSentencePause(-50)
        val pause = repository.sentencePause.first()
        assertEquals(0, pause)
    }

    @Test
    fun `setSentencePause clamps values above 2000 to 2000`() = runTest {
        repository.setSentencePause(5000)
        val pause = repository.sentencePause.first()
        assertEquals(2000, pause)
    }

    @Test
    fun `commaPause returns default 100 when not set`() = runTest {
        val pause = repository.commaPause.first()
        assertEquals(SettingsRepository.DEFAULT_COMMA_PAUSE, pause)
    }

    @Test
    fun `setCommaPause persists valid values`() = runTest {
        repository.setCommaPause(75)
        val pause = repository.commaPause.first()
        assertEquals(75, pause)
    }

    @Test
    fun `setCommaPause clamps values to the 0 to 2000 range`() = runTest {
        repository.setCommaPause(-1)
        assertEquals(0, repository.commaPause.first())

        repository.setCommaPause(2001)
        assertEquals(2000, repository.commaPause.first())

        repository.setCommaPause(2000)
        assertEquals(2000, repository.commaPause.first())
    }

    @Test
    fun `newlinePause returns default 100 when not set`() = runTest {
        val pause = repository.newlinePause.first()
        assertEquals(SettingsRepository.DEFAULT_NEWLINE_PAUSE, pause)
    }

    @Test
    fun `setNewlinePause persists valid values`() = runTest {
        repository.setNewlinePause(600)
        val pause = repository.newlinePause.first()
        assertEquals(600, pause)
    }

    @Test
    fun `setNewlinePause clamps values to the 0 to 2000 range`() = runTest {
        repository.setNewlinePause(Int.MIN_VALUE)
        assertEquals(0, repository.newlinePause.first())

        repository.setNewlinePause(Int.MAX_VALUE)
        assertEquals(2000, repository.newlinePause.first())

        repository.setNewlinePause(0)
        assertEquals(0, repository.newlinePause.first())
    }

    @Test
    fun `there is no pause between words until one is set`() = runTest {
        assertEquals(0, repository.wordPause.first())
        assertEquals(0, repository.allSettings.first().wordPause)
        repository.setWordPause(250)
        assertEquals(250, repository.wordPause.first())
        assertEquals(250, repository.allSettings.first().wordPause)
        repository.setWordPause(Int.MAX_VALUE)
        assertEquals(2000, repository.wordPause.first())
        repository.setWordPause(Int.MIN_VALUE)
        assertEquals(0, repository.wordPause.first())
    }

    @Test
    fun `the voice tags are off until they are switched on`() = runTest {
        assertEquals(false, repository.voiceTags.first())
        assertEquals(false, repository.allSettings.first().voiceTags)
        repository.setVoiceTags(true)
        assertEquals(true, repository.voiceTags.first())
        assertEquals(true, repository.allSettings.first().voiceTags)
        repository.setVoiceTags(false)
        assertEquals(false, repository.allSettings.first().voiceTags)
    }

    // ==========================================================================
    // Number Mode Settings Tests
    // ==========================================================================

    @Test
    fun `numberMode returns whole numbers mode when not set`() = runTest {
        val mode = repository.numberMode.first()
        assertEquals(SettingsRepository.DEFAULT_NUMBER_MODE, mode)
        assertEquals(0, mode)
    }

    @Test
    fun `setNumberMode persists digit by digit mode`() = runTest {
        repository.setNumberMode(1)
        val mode = repository.numberMode.first()
        assertEquals(1, mode)
    }

    @Test
    fun `setNumberMode persists whole numbers mode after toggling`() = runTest {
        repository.setNumberMode(1)
        repository.setNumberMode(0)
        val mode = repository.numberMode.first()
        assertEquals(0, mode)
    }

    @Test
    fun `setNumberMode clamps values to the 0 to 1 range`() = runTest {
        repository.setNumberMode(-3)
        assertEquals(0, repository.numberMode.first())

        repository.setNumberMode(7)
        assertEquals(1, repository.numberMode.first())
    }

    // ==========================================================================
    // User Dictionaries Settings Tests
    // ==========================================================================

    @Test
    fun `userDictionariesEnabled returns true when not set`() = runTest {
        val enabled = repository.userDictionariesEnabled.first()
        assertTrue(enabled)  // Default is true
    }

    @Test
    fun `setUserDictionariesEnabled persists false value`() = runTest {
        repository.setUserDictionariesEnabled(false)
        val enabled = repository.userDictionariesEnabled.first()
        assertFalse(enabled)
    }

    @Test
    fun `setUserDictionariesEnabled persists true value after toggling`() = runTest {
        repository.setUserDictionariesEnabled(false)
        repository.setUserDictionariesEnabled(true)
        val enabled = repository.userDictionariesEnabled.first()
        assertTrue(enabled)
    }

    @Test
    fun `allSettings includes advanced and dictionary settings`() = runTest {
        repository.setEmojiEnabled(true)
        repository.setInflectionLevel(0.2f)
        repository.setSentencePause(250)
        repository.setCommaPause(150)
        repository.setNewlinePause(300)
        repository.setNumberMode(1)
        repository.setUserDictionariesEnabled(false)

        val settings = repository.allSettings.first()

        assertTrue(settings.emojiEnabled)
        assertEquals(0.2f, settings.inflectionLevel)
        assertEquals(250, settings.sentencePause)
        assertEquals(150, settings.commaPause)
        assertEquals(300, settings.newlinePause)
        assertEquals(1, settings.numberMode)
        assertFalse(settings.userDictionariesEnabled)
    }

    @Test
    fun `allSettings advanced values default when nothing is set`() = runTest {
        val settings = repository.allSettings.first()

        assertEquals(SettingsRepository.DEFAULT_EMOJI_ENABLED, settings.emojiEnabled)
        assertEquals(SettingsRepository.DEFAULT_INFLECTION_LEVEL, settings.inflectionLevel)
        assertEquals(SettingsRepository.DEFAULT_SENTENCE_PAUSE, settings.sentencePause)
        assertEquals(SettingsRepository.DEFAULT_COMMA_PAUSE, settings.commaPause)
        assertEquals(SettingsRepository.DEFAULT_NEWLINE_PAUSE, settings.newlinePause)
        assertEquals(SettingsRepository.DEFAULT_NUMBER_MODE, settings.numberMode)
        assertEquals(SettingsRepository.DEFAULT_USER_DICTIONARIES_ENABLED, settings.userDictionariesEnabled)
        assertEquals(SettingsRepository.TTSSettings(), settings)
    }

    // ==========================================================================
    // readSettingsNow Tests
    // ==========================================================================

    @Test
    fun `readSettingsNow returns the current values without a migrator`() = runTest {
        repository.setDefaultVoice("baba")
        repository.setSpeed(1.2f)
        repository.setForceVolume(true)
        repository.setCommaPause(400)

        val settings = repository.readSettingsNow()

        assertEquals("baba", settings.defaultVoice)
        assertEquals(1.2f, settings.speed)
        assertTrue(settings.forceVolume)
        assertEquals(400, settings.commaPause)
        assertEquals(repository.allSettings.first(), settings)
        assertNull(repository.lastMigrationResult)
        assertNull(repository.storageError.value)
    }

    @Test
    fun `readSettingsNow returns defaults on an empty store`() = runTest {
        assertEquals(SettingsRepository.TTSSettings(), repository.readSettingsNow())
    }

    @Test
    fun `readSettingsNow does not run the migration`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))

        val beforeMigration = migrated.readSettingsNow()

        assertEquals("the bounded startup read must not wait for the migration", SettingsRepository.TTSSettings(), beforeMigration)
        assertNull(migrated.lastMigrationResult)
        assertTrue("legacy file must be untouched", legacy.isFile)

        // The regular flows still migrate on their first collection.
        assertEquals("stojan", migrated.allSettings.first().defaultVoice)
        assertEquals("stojan", migrated.readSettingsNow().defaultVoice)
        assertFalse(legacy.exists())
    }

    // ==========================================================================
    // A store of version 1.0 (SettingsVersion, I-110)
    // ==========================================================================

    @Test
    fun `an unforced rate and pitch of 1_0 read as normal`() = runTest {
        testDataStore.edit {
            it[KEY_DEFAULT_VOICE] = "baba"
            it[KEY_SPEED] = 1.8f
            it[KEY_PITCH] = 1.3f
            it[KEY_SENTENCE_PAUSE] = 250
        }
        val before = testDataStore.data.first()

        for (settings in listOf(repository.readSettingsNow(), repository.allSettings.first())) {
            assertEquals(1.0f, settings.speed)
            assertEquals(1.0f, settings.pitch)
            assertEquals("baba", settings.defaultVoice)
            assertEquals(250, settings.sentencePause)
        }
        assertEquals(1.0f, repository.speed.first())
        assertEquals("a reading writes nothing", before, testDataStore.data.first())
    }

    @Test
    fun `a forced rate of 1_0 is kept and the unforced pitch is not`() = runTest {
        testDataStore.edit {
            it[KEY_SPEED] = 1.8f
            it[KEY_FORCE_SPEED] = true
            it[KEY_PITCH] = 1.3f
        }

        val settings = repository.allSettings.first()

        assertEquals(1.8f, settings.speed)
        assertTrue(settings.forceSpeed)
        assertEquals(1.0f, settings.pitch)
    }

    @Test
    fun `no later change brings the unused rate of 1_0 back`() = runTest {
        testDataStore.edit { it[KEY_SPEED] = 1.8f }

        repository.setPitch(1.2f)
        assertEquals(1.0f, repository.speed.first())
        assertEquals("a pitch set now is the user's", 1.2f, repository.pitch.first())

        repository.setForceSpeed(true)
        repository.setForceSpeed(false)
        assertEquals(1.0f, repository.speed.first())

        // And a rate set now stays, though it is not forced
        repository.setSpeed(1.4f)
        assertEquals(1.4f, repository.speed.first())
        assertEquals(1.4f, repository.readSettingsNow().speed)
    }

    @Test
    fun `forcing the rate of 1_0 in 2_0 does not bring the old value back`() = runTest {
        testDataStore.edit { it[KEY_SPEED] = 1.8f }

        repository.setForceSpeed(true)

        assertEquals(1.0f, repository.speed.first())
    }

    @Test
    fun `a store a beta of 2_0 wrote keeps its rate`() = runTest {
        // What only 2.0 writes: a setting of its own, a voice of its own, a
        // rate beyond the slider of 1.0
        val traces = listOf<(MutablePreferences) -> Unit>(
            { it[KEY_LANGUAGE] = "sr" },
            { it[KEY_DEFAULT_VOICE] = "zvonko" },
            { it[KEY_PITCH] = 2.6f },
        )
        for (trace in traces) {
            testDataStore.edit {
                it.clear()
                it[KEY_SPEED] = 1.8f
                trace(it)
            }
            assertEquals(1.8f, repository.speed.first())
            repository.setVolume(0.5f)
            assertEquals(1.8f, repository.speed.first())
        }
    }

    @Test
    fun `an unused rate of 1_0 does not arrive with the migration`() = runTest {
        val old = mutablePreferencesOf(KEY_SPEED to 1.8f, KEY_SENTENCE_PAUSE to 250).toPreferences()

        // Into an empty store
        val legacy = legacyFile()
        seedLegacy(old, legacy)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))
        assertEquals(1.0f, migrated.speed.first())
        assertEquals(250, migrated.sentencePause.first())

        // And into one the user has changed something in since
        testDataStore.edit { it.clear() }
        repository.setCommaPause(300)
        seedLegacy(old, legacy)
        val later = SettingsRepository(testDataStore, migratorOver(legacy))
        assertEquals(1.0f, later.speed.first())
        assertEquals(250, later.sentencePause.first())
        assertEquals(300, later.commaPause.first())
        assertFalse(legacy.exists())
    }

    // ==========================================================================
    // Legacy Storage Migration Tests
    // ==========================================================================

    @Test
    fun `legacy values are visible on the first read through the flows`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))

        val settings = migrated.allSettings.first()

        assertEquals("stojan", settings.defaultVoice)
        assertEquals(1.5f, settings.speed)
        assertTrue(settings.forceSpeed)
        assertEquals(250, settings.sentencePause)
        assertEquals(1, settings.numberMode)
        assertEquals(MigrationResult.Migrated(LEGACY_PREFS.asMap().size), migrated.lastMigrationResult)
        assertNull(migrated.storageError.value)
        assertFalse("legacy file must be gone after migration", legacy.exists())

        // Every individual flow reads the same migrated store.
        assertEquals("stojan", migrated.defaultVoice.first())
        assertEquals(1.5f, migrated.speed.first())
        assertTrue(migrated.forceSpeed.first())
        assertEquals(250, migrated.sentencePause.first())
        assertEquals(1, migrated.numberMode.first())
    }

    @Test
    fun `values written before the migration win over legacy values`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        // Written through a repository without a migrator, i.e. already in the target store.
        repository.setSpeed(0.8f)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))

        val settings = migrated.allSettings.first()

        assertEquals(0.8f, settings.speed)
        assertEquals("stojan", settings.defaultVoice)
        assertEquals(MigrationResult.Migrated(LEGACY_PREFS.asMap().size - 1), migrated.lastMigrationResult)
        assertFalse(legacy.exists())
    }

    @Test
    fun `setters run the migration before writing`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))

        migrated.setPitch(0.6f)

        assertEquals(MigrationResult.Migrated(LEGACY_PREFS.asMap().size), migrated.lastMigrationResult)
        assertFalse(legacy.exists())
        val settings = migrated.allSettings.first()
        assertEquals(0.6f, settings.pitch)
        assertEquals("stojan", settings.defaultVoice)
        assertEquals(1.5f, settings.speed)
    }

    @Test
    fun `onUserUnlocked re-arms the migration after a locked start`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        var unlocked = false
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy) { unlocked })

        val locked = migrated.allSettings.first()

        assertEquals(SettingsRepository.DEFAULT_VOICE, locked.defaultVoice)
        assertEquals(SettingsRepository.DEFAULT_SPEED, locked.speed)
        assertEquals(SettingsRepository.TTSSettings(), locked)
        assertEquals(MigrationResult.SkippedLocked, migrated.lastMigrationResult)
        assertNull("a locked start is not an error", migrated.storageError.value)
        assertTrue("legacy data must survive a locked start", legacy.isFile)

        unlocked = true
        migrated.onUserUnlocked()

        val afterUnlock = migrated.allSettings.first()
        assertEquals("stojan", afterUnlock.defaultVoice)
        assertEquals(1.5f, afterUnlock.speed)
        assertTrue(afterUnlock.forceSpeed)
        assertEquals(MigrationResult.Migrated(LEGACY_PREFS.asMap().size), migrated.lastMigrationResult)
        assertNull(migrated.storageError.value)
        assertFalse(legacy.exists())
    }

    @Test
    fun `onUserUnlocked without a migrator is a no-op`() = runTest {
        repository.setDefaultVoice("djedo")

        repository.onUserUnlocked()

        assertEquals("djedo", repository.defaultVoice.first())
        assertNull(repository.lastMigrationResult)
    }

    @Test
    fun `onUserUnlocked after a completed migration does not migrate a reappearing legacy file twice`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))
        assertEquals("stojan", migrated.allSettings.first().defaultVoice)
        migrated.setDefaultVoice("baba")

        // A restored backup brings the legacy file back; the re-armed migration
        // must not overwrite what the user changed since (target wins).
        seedLegacy(LEGACY_PREFS, legacy)
        migrated.onUserUnlocked()

        val settings = migrated.allSettings.first()
        assertEquals("baba", settings.defaultVoice)
        assertEquals(1.5f, settings.speed)
        assertEquals(MigrationResult.Migrated(0), migrated.lastMigrationResult)
        assertFalse(legacy.exists())
    }

    // ==========================================================================
    // Migration Failure Containment Tests
    // ==========================================================================

    @Test
    fun `a throwing migrator is contained and reported through storageError`() = runTest {
        val migrator = object : LegacyMigrator(isUserUnlocked = { true }, logger = StorageLogger.None) {
            override suspend fun performMigration(): MigrationResult {
                throw DirectBootMigrationException("boom")
            }
        }
        val contained = SettingsRepository(testDataStore, migrator)

        val settings = contained.allSettings.first()

        assertEquals(SettingsRepository.TTSSettings(), settings)
        assertEquals("boom", contained.storageError.value)
        assertTrue(
            "a contained failure is reported as RetryLater",
            contained.lastMigrationResult is MigrationResult.RetryLater
        )
        assertFalse(migrator.isDone)

        // Setters keep working on the current store; the failure is never re-thrown at callers.
        contained.setSpeed(1.5f)
        assertEquals(1.5f, contained.speed.first())
        assertEquals("boom", contained.storageError.value)
        // The failed attempt is rate-limited, so later calls see RetryLater instead of a new throw.
        assertTrue(
            "expected RetryLater but was ${contained.lastMigrationResult}",
            contained.lastMigrationResult is MigrationResult.RetryLater
        )
    }

    @Test
    fun `an unexpected exception from the migrator is contained as well`() = runTest {
        val migrator = object : LegacyMigrator(isUserUnlocked = { true }, logger = StorageLogger.None) {
            override suspend fun performMigration(): MigrationResult {
                throw IOException("disk on fire")
            }
        }
        val contained = SettingsRepository(testDataStore, migrator)

        assertEquals(SettingsRepository.TTSSettings(), contained.allSettings.first())
        assertEquals("disk on fire", contained.storageError.value)
        assertTrue(contained.lastMigrationResult is MigrationResult.RetryLater)
        // The unexpected failure is rate-limited like an expected one: the next
        // read does not re-run the migrator but still reports RetryLater.
        assertEquals(SettingsRepository.TTSSettings(), contained.allSettings.first())
        assertTrue(contained.lastMigrationResult is MigrationResult.RetryLater)
    }

    @Test
    fun `a successful migration after a failure clears storageError`() = runTest {
        var now = 0L
        var fail = true
        val migrator = object : LegacyMigrator(
            isUserUnlocked = { true },
            logger = StorageLogger.None,
            clock = { now }
        ) {
            override suspend fun performMigration(): MigrationResult {
                if (fail) throw DirectBootMigrationException("boom")
                return MigrationResult.Migrated(1)
            }
        }
        val recovering = SettingsRepository(testDataStore, migrator)

        recovering.allSettings.first()
        assertEquals("boom", recovering.storageError.value)

        fail = false
        recovering.allSettings.first()
        assertTrue(recovering.lastMigrationResult is MigrationResult.RetryLater)
        assertEquals("still reported while rate-limited", "boom", recovering.storageError.value)

        now = LegacyMigrator.DEFAULT_RETRY_INTERVAL_NANOS + 1
        recovering.allSettings.first()
        assertEquals(MigrationResult.Migrated(1), recovering.lastMigrationResult)
        assertNull(recovering.storageError.value)
    }

    @Test
    fun `quarantined corrupt legacy data yields defaults without an error`() = runTest {
        val legacy = legacyFile()
        legacy.parentFile!!.mkdirs()
        legacy.writeBytes(CORRUPT_BYTES)
        val migrated = SettingsRepository(testDataStore, migratorOver(legacy))

        val settings = migrated.allSettings.first()

        assertEquals(SettingsRepository.TTSSettings(), settings)
        assertEquals(MigrationResult.QuarantinedCorrupt, migrated.lastMigrationResult)
        assertNull(migrated.storageError.value)
        assertFalse(legacy.exists())
        assertTrue(File(legacy.parentFile, legacy.name + SettingsMigrator.CORRUPT_SUFFIX).isFile)
    }

    @Test
    fun `a simulated crash propagates and the next read converges`() = runTest {
        val legacy = legacyFile()
        seedLegacy(LEGACY_PREFS, legacy)
        val injector = OneShotCrashInjector(MigrationCrashPoint.SETTINGS_AFTER_COMMIT)
        val migrator = SettingsMigrator(
            legacyFile = { legacy },
            target = testDataStore,
            isUserUnlocked = { true },
            faultInjector = injector,
            logger = StorageLogger.None
        )
        val crashing = SettingsRepository(testDataStore, migrator)

        val crash = assertSuspendThrows(SimulatedMigrationCrashException::class.java) {
            crashing.allSettings.first()
        }

        assertEquals(MigrationCrashPoint.SETTINGS_AFTER_COMMIT, crash.point)
        assertNull("a simulated crash is not a storage error", crashing.storageError.value)
        assertNull(crashing.lastMigrationResult)
        assertTrue("the legacy file survives a crash after the commit", legacy.isFile)

        // The next collector (or the restarted process) finishes the job.
        val settings = crashing.allSettings.first()
        assertEquals("stojan", settings.defaultVoice)
        assertEquals(1.5f, settings.speed)
        assertEquals(MigrationResult.Migrated(0), crashing.lastMigrationResult)
        assertFalse(legacy.exists())
    }

    // ==========================================================================
    // Corruption Handler Tests
    // ==========================================================================

    @Test
    fun `garbage in the store file yields defaults through the corruption handler`() = runTest {
        val corruptFile = tempFolder.newFile("corrupt_settings.preferences_pb")
        corruptFile.writeBytes(CORRUPT_BYTES)
        val corruptStore = PreferenceDataStoreFactory.create(
            corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
            scope = testScope,
            produceFile = { corruptFile }
        )
        val recovered = SettingsRepository(corruptStore)

        val settings = recovered.allSettings.first()

        assertEquals(SettingsRepository.TTSSettings(), settings)
        assertEquals(SettingsRepository.TTSSettings(), recovered.readSettingsNow())
        assertNull(recovered.storageError.value)

        // The handler replaced the file, so the store keeps working and persists again.
        recovered.setDefaultVoice("stojan")
        assertEquals("stojan", recovered.defaultVoice.first())
        val onDisk = corruptFile.inputStream().use { PreferencesFileSerializer.readFrom(it) }
        assertEquals("stojan", onDisk[KEY_DEFAULT_VOICE])
    }

    @Test
    fun `garbage in the store file without a corruption handler fails the read`() = runTest {
        val corruptFile = tempFolder.newFile("unhandled_corrupt_settings.preferences_pb")
        corruptFile.writeBytes(CORRUPT_BYTES)
        val corruptStore = PreferenceDataStoreFactory.create(
            scope = testScope,
            produceFile = { corruptFile }
        )
        val unprotected = SettingsRepository(corruptStore)

        // Documents why the production store is created with ReplaceFileCorruptionHandler.
        assertSuspendThrows(CorruptionException::class.java) { unprotected.allSettings.first() }
        assertTrue("an unhandled corruption leaves the file as it was", corruptFile.readBytes().contentEquals(CORRUPT_BYTES))
    }

    // ==========================================================================
    // Migration Test Helpers
    // ==========================================================================

    /** Legacy DataStore file in a simulated credential-encrypted files directory. */
    private fun legacyFile(): File =
        File(tempFolder.root, "ce/datastore/laprdus_settings.preferences_pb")

    /** Writes [prefs] as a legacy DataStore file without opening a DataStore on it. */
    private suspend fun seedLegacy(prefs: Preferences, file: File) {
        file.parentFile!!.mkdirs()
        file.outputStream().use { PreferencesFileSerializer.writeTo(prefs, it) }
        assertTrue("seeding must produce a regular file", file.isFile)
    }

    private fun migratorOver(legacy: File, isUserUnlocked: () -> Boolean = { true }): SettingsMigrator =
        SettingsMigrator(
            legacyFile = { legacy },
            target = testDataStore,
            isUserUnlocked = isUserUnlocked,
            logger = StorageLogger.None
        )

    /** assertThrows for suspending code: returns the thrown [type] or fails. */
    private suspend fun <T : Throwable> assertSuspendThrows(type: Class<T>, block: suspend () -> Unit): T {
        val thrown = try {
            block()
            null
        } catch (e: Throwable) {
            e
        }
        assertNotNull("expected ${type.simpleName} to be thrown", thrown)
        assertTrue("expected ${type.simpleName} but got $thrown", type.isInstance(thrown))
        return type.cast(thrown)
    }

    companion object {
        // Same names and types as the private keys in SettingsRepository.
        private val KEY_DEFAULT_VOICE = stringPreferencesKey("default_voice")
        private val KEY_LANGUAGE = stringPreferencesKey("language")
        private val KEY_SPEED = floatPreferencesKey("speed")
        private val KEY_PITCH = floatPreferencesKey("pitch")
        private val KEY_FORCE_SPEED = booleanPreferencesKey("force_speed")
        private val KEY_SENTENCE_PAUSE = intPreferencesKey("sentence_pause")
        private val KEY_NUMBER_MODE = intPreferencesKey("number_mode")

        /** Legacy content: one key of every preference type, all non-default. */
        private val LEGACY_PREFS: Preferences = mutablePreferencesOf(
            KEY_DEFAULT_VOICE to "stojan",
            KEY_SPEED to 1.5f,
            KEY_FORCE_SPEED to true,
            KEY_SENTENCE_PAUSE to 250,
            KEY_NUMBER_MODE to 1
        ).toPreferences()

        /**
         * Protobuf tags with wire type 7, which does not exist: every parser
         * rejects them, unlike random bytes that may decode as unknown fields.
         */
        private val CORRUPT_BYTES = byteArrayOf(0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F)
    }
}

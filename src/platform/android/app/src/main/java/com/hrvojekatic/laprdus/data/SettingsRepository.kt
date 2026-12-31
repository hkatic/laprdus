package com.hrvojekatic.laprdus.data

import android.content.Context
import androidx.annotation.VisibleForTesting
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.MutablePreferences
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import com.hrvojekatic.laprdus.data.migration.MigrationResult
import com.hrvojekatic.laprdus.data.migration.LegacyMigrator
import com.hrvojekatic.laprdus.data.migration.SettingsMigrator
import com.hrvojekatic.laprdus.data.migration.SimulatedMigrationCrashException
import com.hrvojekatic.laprdus.data.storage.LaprdusStorage
import com.hrvojekatic.laprdus.data.storage.StorageLogger
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.tts.SystemLanguage
import java.util.Locale
import com.hrvojekatic.laprdus.tts.VoiceInfo
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withContext

/**
 * Repository for persisting TTS settings using Jetpack DataStore.
 * Stores user preferences for voice, speed, pitch, volume, and force settings.
 *
 * The production store lives in device-protected storage (see
 * [LaprdusStorage]) so the TTS service can read it on the lock screen before
 * the first unlock. Settings written by older versions into
 * credential-encrypted storage are migrated by [SettingsMigrator] on first
 * access after the user unlocks; migration problems are contained here and
 * reported through [storageError], never thrown at callers.
 *
 * For testing, use the constructor that accepts a DataStore directly.
 */
class SettingsRepository internal constructor(
    private val dataStore: DataStore<Preferences>,
    private val migrator: LegacyMigrator? = null,
    private val logger: StorageLogger = StorageLogger.None,
    private val deviceLocale: () -> Locale = { Locale.getDefault() },
) {

    companion object {
        // Preference keys
        private val KEY_DEFAULT_VOICE = stringPreferencesKey("default_voice")
        private val KEY_LANGUAGE = stringPreferencesKey("language")
        private val KEY_SPEED = floatPreferencesKey("speed")
        private val KEY_PITCH = floatPreferencesKey("pitch")
        private val KEY_VOLUME = floatPreferencesKey("volume")
        private val KEY_VOLUME_BOOST = intPreferencesKey("volume_boost_level")
        /** The volume boost was a switch until 2026-12-31; read while there is no level. */
        private val KEY_VOLUME_BOOST_SWITCH = booleanPreferencesKey("volume_boost")

        // Force settings keys
        private val KEY_FORCE_SPEED = booleanPreferencesKey("force_speed")
        private val KEY_FORCE_PITCH = booleanPreferencesKey("force_pitch")
        private val KEY_FORCE_VOLUME = booleanPreferencesKey("force_volume")
        private val KEY_FORCE_LANGUAGE = booleanPreferencesKey("force_language")

        // Advanced settings keys
        private val KEY_EMOJI_ENABLED = booleanPreferencesKey("emoji_enabled")
        private val KEY_INFLECTION_LEVEL = floatPreferencesKey("inflection_level")
        private val KEY_ACCELERATION = floatPreferencesKey("acceleration")
        // Voice quality keys (shared with Apple): 0-100 each, 50 = the voice as it is
        private val KEY_HEAD_SIZE = intPreferencesKey("head_size")
        private val KEY_BREATHINESS = intPreferencesKey("breathiness")
        private val KEY_ROUGHNESS = intPreferencesKey("roughness")
        private val KEY_BRIGHTNESS = intPreferencesKey("brightness")
        // Bass, midrange and treble: 0-100 each, 50 = the sound as it is
        private val KEY_BASS = intPreferencesKey("bass")
        private val KEY_MID = intPreferencesKey("mid")
        private val KEY_TREBLE = intPreferencesKey("treble")
        private val KEY_SENTENCE_PAUSE = intPreferencesKey("sentence_pause")
        private val KEY_COMMA_PAUSE = intPreferencesKey("comma_pause")
        private val KEY_NEWLINE_PAUSE = intPreferencesKey("newline_pause")
        private val KEY_WORD_PAUSE = intPreferencesKey("word_pause")
        private val KEY_VOICE_TAGS = booleanPreferencesKey("voice_tags")
        private val KEY_NUMBER_MODE = intPreferencesKey("number_mode")
        private val KEY_SPELLING_SPEED = intPreferencesKey("spelling_speed")
        private val KEY_SPELLING_MODE = stringPreferencesKey("spelling_mode")

        // Default TTS dialog preference
        private val KEY_DONT_ASK_DEFAULT_TTS = booleanPreferencesKey("dont_ask_default_tts")

        // User dictionaries setting
        private val KEY_USER_DICTIONARIES_ENABLED = booleanPreferencesKey("user_dictionaries_enabled")

        // Default values
        /** The default voice of every language: Zvonko. */
        const val DEFAULT_VOICE = "zvonko"
        /**
         * The default of the Language setting ("hr", "sr", "bs", "sl", "pl" or "es"): the
         * device's language when Laprdus speaks it, else Croatian.
         */
        val DEFAULT_LANGUAGE: String get() = Language.deviceDefault()
        const val DEFAULT_SPEED = 1.0f
        const val DEFAULT_PITCH = 1.0f
        const val DEFAULT_VOLUME = 1.0f
        /** Volume boost, 0-100: 50 = the level as it is. */
        const val DEFAULT_VOLUME_BOOST = 50
        /** What the volume boost was while it was a switch, turned on: as loud as it gets without distortion. */
        const val VOLUME_BOOST_SWITCHED_ON = 75
        const val DEFAULT_FORCE_SPEED = false
        const val DEFAULT_FORCE_PITCH = false
        const val DEFAULT_FORCE_VOLUME = false
        const val DEFAULT_FORCE_LANGUAGE = false

        // Advanced settings defaults
        const val DEFAULT_EMOJI_ENABLED = false
        const val DEFAULT_INFLECTION_LEVEL = 0.5f
        const val DEFAULT_ACCELERATION = 1.0f
        val ACCELERATION_RANGE = 0.5f..3.0f
        /** Speed and pitch the repository accepts; the engine narrows it for the recorded voices. */
        val SPEED_PITCH_RANGE = 0.25f..4.0f
        /**
         * Voice quality (head size, breathiness, roughness, brightness), after
         * the voice-parameter model of a classic formant synthesizer: 0-100 each, 50 = the voice as it is.
         */
        const val DEFAULT_HEAD_SIZE = 50
        const val DEFAULT_BREATHINESS = 50
        const val DEFAULT_ROUGHNESS = 50
        const val DEFAULT_BRIGHTNESS = 50
        val VOICE_QUALITY_RANGE = 0..100
        /**
         * Bass, midrange and treble: 0-100 like the voice quality settings
         * ([VOICE_QUALITY_RANGE]), 50 = the sound exactly as it is; a shelf
         * below 200 Hz, a peak at 1 kHz (500 Hz to 2 kHz) and a shelf above
         * 4 kHz, each from -12 dB at 0 to +12 dB at 100.
         */
        const val DEFAULT_BASS = 50
        const val DEFAULT_MID = 50
        const val DEFAULT_TREBLE = 50
        const val DEFAULT_SENTENCE_PAUSE = 100
        const val DEFAULT_COMMA_PAUSE = 100
        const val DEFAULT_NEWLINE_PAUSE = 100
        const val DEFAULT_WORD_PAUSE = 0
        const val DEFAULT_VOICE_TAGS = false
        const val DEFAULT_NUMBER_MODE = 0  // Whole numbers
        const val DEFAULT_SPELLING_SPEED = 50
        val SPELLING_SPEED_RANGE = 0..100
        /** Spelling modes: letter names ("be", "ce") or the sound of each letter. */
        const val SPELLING_MODE_NAMES = "names"
        const val SPELLING_MODE_SOUNDS = "sounds"
        const val DEFAULT_SPELLING_MODE = SPELLING_MODE_SOUNDS

        // Default TTS dialog defaults
        const val DEFAULT_DONT_ASK_DEFAULT_TTS = false

        // User dictionaries defaults
        const val DEFAULT_USER_DICTIONARIES_ENABLED = true

        @Volatile
        private var instance: SettingsRepository? = null

        /**
         * The process-wide repository over the device-protected settings store.
         * Shared by the UI (via Hilt) and the TTS service, so there is exactly
         * one DataStore instance and one migrator per process.
         */
        fun getInstance(context: Context): SettingsRepository {
            instance?.let { return it }
            synchronized(this) {
                instance?.let { return it }
                return SettingsRepository(
                    dataStore = LaprdusStorage.settingsDataStore(context),
                    migrator = LaprdusStorage.settingsMigrator(context),
                    logger = LaprdusStorage.logger("SettingsRepository"),
                    deviceLocale = { SystemLanguage.locale(context.applicationContext) }
                ).also { instance = it }
            }
        }

        @VisibleForTesting
        fun resetInstanceForTesting() {
            synchronized(this) { instance = null }
        }
    }

    // ==========================================================================
    // Migration and error reporting
    // ==========================================================================

    private val _storageError = MutableStateFlow<String?>(null)

    /** Human-readable description of the last storage/migration failure, or null. */
    val storageError: StateFlow<String?> = _storageError.asStateFlow()

    /** Result of the most recent migration attempt (diagnostics and tests). */
    @Volatile
    var lastMigrationResult: MigrationResult? = null
        private set

    /**
     * Runs the legacy-storage migration if it is still pending, on the IO
     * dispatcher. Never throws (except for simulated crashes in debug/test
     * builds): failures are logged, published to [storageError], reported as
     * [MigrationResult.RetryLater], and retried on a later call.
     */
    internal suspend fun ensureMigrated(): MigrationResult? {
        val migrator = migrator ?: return null
        return withContext(Dispatchers.IO) {
            try {
                val result = migrator.migrateIfNeeded()
                when (result) {
                    is MigrationResult.Migrated -> {
                        if (result.itemCount > 0) {
                            logger.info("Migrated ${result.itemCount} settings key(s) to device-protected storage")
                        }
                        _storageError.value = null
                    }
                    is MigrationResult.RetryLater -> {
                        logger.warn("Settings migration postponed: ${result.cause.message}")
                    }
                    MigrationResult.QuarantinedCorrupt -> {
                        logger.warn("Legacy settings were corrupt and have been set aside; defaults are in use")
                        _storageError.value = null
                    }
                    MigrationResult.NotNeeded, MigrationResult.SkippedLocked -> Unit
                }
                lastMigrationResult = result
                result
            } catch (e: SimulatedMigrationCrashException) {
                throw e
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                logger.error("Settings migration failed; continuing with current settings", e)
                _storageError.value = e.message ?: e.javaClass.simpleName
                MigrationResult.RetryLater(e).also { lastMigrationResult = it }
            }
        }
    }

    /** Re-enables the migration after the user unlocked the device. */
    fun onUserUnlocked() {
        migrator?.rearm()
    }

    /**
     * Current settings without waiting for a pending migration. Used for the
     * service's bounded startup read; the regular flows deliver migrated values
     * as soon as the migration completes.
     */
    suspend fun readSettingsNow(): TTSSettings =
        SettingsVersion.current(dataStore.data.first()).toSettings()

    /**
     * All reads go through the migration gate so callers never see
     * pre-migration defaults, and see a store of 1.0 as [SettingsVersion]
     * reads it.
     */
    private val prefs: Flow<Preferences> = flow {
        ensureMigrated()
        emitAll(dataStore.data.map(SettingsVersion::current))
    }

    /** Every change goes through here, so that a store of 1.0 becomes 2.0's with the first one. */
    private suspend fun change(block: (MutablePreferences) -> Unit) {
        dataStore.edit { preferences ->
            SettingsVersion.bringUpToDate(preferences)
            block(preferences)
        }
    }

    // ==========================================================================
    // Voice Settings
    // ==========================================================================

    /**
     * Flow of the default voice ID: the voice that speaks, in every
     * language. A saved id of an earlier version ("djed", "pjevac", ...)
     * reads as the renamed voice's id ("djedo", "lika_velebit").
     */
    val defaultVoice: Flow<String> = prefs
        .map { preferences -> preferences.defaultVoice() }

    /**
     * Set the default voice
     * @param voiceId Voice ID: "zvonko", "stojan", "mirsad", "josip",
     *   "detence", "baba", "djedo" or a singing preset; an old id is saved
     *   as the renamed voice's
     */
    suspend fun setDefaultVoice(voiceId: String) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_DEFAULT_VOICE] = VoiceInfo.normalizeId(voiceId)
        }
    }

    // ==========================================================================
    // Language Settings
    // ==========================================================================

    /**
     * Flow of the language setting ("hr", "sr", "bs", "sl", "pl" or "es"): the language of the
     * in-app playback, and of every app when the language is forced. A voice
     * that does not speak it is spoken for by Zvonko.
     */
    val language: Flow<String> = prefs
        .map { preferences -> preferences.language() }

    /**
     * Set the language.
     * @param language "hr", "sr", "bs", "sl", "pl" or "es" (a tag such as "hr-HR" or "srp" is
     *   accepted); anything else is ignored
     */
    suspend fun setLanguage(language: String) {
        val code = Language.fromTag(language) ?: return
        ensureMigrated()
        change { preferences ->
            preferences[KEY_LANGUAGE] = code
        }
    }

    // ==========================================================================
    // Speed Settings
    // ==========================================================================

    /**
     * Flow of the speech speed setting (0.5 - 2.0; formant voices 0.25 - 4.0)
     */
    val speed: Flow<Float> = prefs
        .map { preferences ->
            preferences[KEY_SPEED] ?: DEFAULT_SPEED
        }

    /**
     * Set the speech speed
     * @param speed Speed factor (0.5 - 2.0; formant voices 0.25 - 4.0)
     */
    suspend fun setSpeed(speed: Float) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_SPEED] = speed.coerceIn(SPEED_PITCH_RANGE)
        }
    }

    // ==========================================================================
    // Pitch Settings
    // ==========================================================================

    /**
     * Flow of the pitch setting (0.5 - 2.0; formant voices 0.25 - 4.0)
     */
    val pitch: Flow<Float> = prefs
        .map { preferences ->
            preferences[KEY_PITCH] ?: DEFAULT_PITCH
        }

    /**
     * Set the pitch
     * @param pitch Pitch factor (0.5 - 2.0; formant voices 0.25 - 4.0)
     */
    suspend fun setPitch(pitch: Float) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_PITCH] = pitch.coerceIn(SPEED_PITCH_RANGE)
        }
    }

    // ==========================================================================
    // Volume Settings
    // ==========================================================================

    /**
     * Flow of the volume setting (0.0 - 1.0)
     */
    val volume: Flow<Float> = prefs
        .map { preferences ->
            preferences[KEY_VOLUME] ?: DEFAULT_VOLUME
        }

    /**
     * Set the volume
     * @param volume Volume level (0.0 - 1.0)
     */
    suspend fun setVolume(volume: Float) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_VOLUME] = volume.coerceIn(0.0f, 1.0f)
        }
    }

    // ==========================================================================
    // Force Speed Settings
    // ==========================================================================

    /**
     * Flow of the force speed setting.
     * When enabled, Laprdus speed settings override application-provided speed.
     */
    val forceSpeed: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_FORCE_SPEED] ?: DEFAULT_FORCE_SPEED
        }

    /**
     * Set whether to force Laprdus speed settings over application settings.
     * @param enabled True to force Laprdus speed settings
     */
    suspend fun setForceSpeed(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_FORCE_SPEED] = enabled
        }
    }

    // ==========================================================================
    // Force Pitch Settings
    // ==========================================================================

    /**
     * Flow of the force pitch setting.
     * When enabled, Laprdus pitch settings override application-provided pitch.
     */
    val forcePitch: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_FORCE_PITCH] ?: DEFAULT_FORCE_PITCH
        }

    /**
     * Set whether to force Laprdus pitch settings over application settings.
     * @param enabled True to force Laprdus pitch settings
     */
    suspend fun setForcePitch(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_FORCE_PITCH] = enabled
        }
    }

    // ==========================================================================
    // Volume Boost
    // ==========================================================================

    /**
     * Flow of the volume boost (0-100, default 50): 50 the level as it is,
     * 0 quieter, 75 louder and still clean, 100 the loudest, with distortion.
     */
    val volumeBoost: Flow<Int> = prefs
        .map { preferences -> preferences.volumeBoost() }

    /**
     * Set the volume boost.
     * @param value 0-100, 50 = the level as it is
     */
    suspend fun setVolumeBoost(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_VOLUME_BOOST] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    // ==========================================================================
    // Force Volume Settings
    // ==========================================================================

    /**
     * Flow of the force volume setting.
     * When enabled, Laprdus volume settings override multimedia volume.
     */
    val forceVolume: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_FORCE_VOLUME] ?: DEFAULT_FORCE_VOLUME
        }

    /**
     * Set whether to force Laprdus volume settings over multimedia volume.
     * @param enabled True to force Laprdus volume settings
     */
    suspend fun setForceVolume(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_FORCE_VOLUME] = enabled
        }
    }

    // ==========================================================================
    // Force Language Settings
    // ==========================================================================

    /**
     * Flow of the force language setting.
     * When enabled, every app is spoken in the language of the [language]
     * setting, whatever language the app asked for. Otherwise the app's
     * requested language is spoken (with the configured voice either way).
     */
    val forceLanguage: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_FORCE_LANGUAGE] ?: DEFAULT_FORCE_LANGUAGE
        }

    /**
     * Set whether to speak the [language] setting regardless of the language apps request.
     * @param enabled True to force the chosen language
     */
    suspend fun setForceLanguage(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_FORCE_LANGUAGE] = enabled
        }
    }

    // ==========================================================================
    // Emoji Settings
    // ==========================================================================

    /**
     * Flow of the emoji enabled setting.
     * When enabled, emojis are converted to their text representations.
     * Disabled by default.
     */
    val emojiEnabled: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_EMOJI_ENABLED] ?: DEFAULT_EMOJI_ENABLED
        }

    /**
     * Set whether emoji processing is enabled.
     * @param enabled True to enable emoji to text conversion
     */
    suspend fun setEmojiEnabled(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_EMOJI_ENABLED] = enabled
        }
    }

    // ==========================================================================
    // Inflection Settings
    // ==========================================================================

    /**
     * Flow of the inflection level of the formant voices (0.0 - 1.0).
     * 0.0 is a monotone, 0.5 (default) the measured pitch movements, 1.0
     * twice those movements. The recorded voices ignore it.
     */
    val inflectionLevel: Flow<Float> = prefs
        .map { preferences ->
            preferences[KEY_INFLECTION_LEVEL] ?: DEFAULT_INFLECTION_LEVEL
        }

    /**
     * Set the inflection level of the formant voices.
     * @param level 0.0 (monotone) to 1.0 (maximum), 0.5 as measured
     */
    suspend fun setInflectionLevel(level: Float) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_INFLECTION_LEVEL] = level.coerceIn(0.0f, 1.0f)
        }
    }

    /**
     * Flow of the acceleration of the formant voices (0.5 - 3.0).
     * A multiplier on the speech rate, so the top of the rate slider reaches
     * a higher (or lower) rate. 1.0 (default) leaves the rate alone.
     */
    val acceleration: Flow<Float> = prefs
        .map { preferences ->
            preferences[KEY_ACCELERATION] ?: DEFAULT_ACCELERATION
        }

    /**
     * Set the acceleration of the formant voices.
     * @param acceleration Rate multiplier (0.5 - 3.0)
     */
    suspend fun setAcceleration(acceleration: Float) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_ACCELERATION] = acceleration.coerceIn(ACCELERATION_RANGE)
        }
    }

    // ==========================================================================
    // Voice Quality Settings (head size, breathiness, roughness, brightness)
    // ==========================================================================

    /**
     * Flow of the head size (0-100, default 50): the length of the vocal
     * tract, 0 40 % longer (formants x0.71), 50 the voice as it is,
     * 100 30 % shorter (formants x1.4). Every voice.
     */
    val headSize: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_HEAD_SIZE] ?: DEFAULT_HEAD_SIZE
        }

    /**
     * Set the head size.
     * @param value 0-100, 50 = the voice as it is
     */
    suspend fun setHeadSize(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_HEAD_SIZE] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    /**
     * Flow of the breathiness (0-100, default 50): 0 a pressed, hard voice
     * without breath, 50 the voice as it is, 100 a whisper. Formant voices
     * only.
     */
    val breathiness: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_BREATHINESS] ?: DEFAULT_BREATHINESS
        }

    /**
     * Set the breathiness.
     * @param value 0-100, 50 = the voice as it is
     */
    suspend fun setBreathiness(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_BREATHINESS] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    /**
     * Flow of the roughness (0-100, default 50): the voice's jitter and
     * shimmer, 0 none, 50 the voice as it is, 100 eight times as much and,
     * above 50, a rasp. Formant voices only.
     */
    val roughness: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_ROUGHNESS] ?: DEFAULT_ROUGHNESS
        }

    /**
     * Set the roughness.
     * @param value 0-100, 50 = the voice as it is
     */
    suspend fun setRoughness(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_ROUGHNESS] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    /**
     * Flow of the brightness (0-100, default 50): the tone, 0 dull, 50 the
     * voice as it is, 100 sharp (formant voices: the source emphasis;
     * recorded voices: a tilt around 1.5 kHz).
     */
    val brightness: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_BRIGHTNESS] ?: DEFAULT_BRIGHTNESS
        }

    /**
     * Set the brightness.
     * @param value 0-100, 50 = the voice as it is
     */
    suspend fun setBrightness(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_BRIGHTNESS] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    // ==========================================================================
    // Bass, Midrange and Treble
    // ==========================================================================

    /**
     * Flow of the bass (0-100, default 50): a low shelf at 200 Hz, -12 dB at
     * 0, the sound exactly as it is at 50, +12 dB at 100. Every voice.
     */
    val bass: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_BASS] ?: DEFAULT_BASS
        }

    /**
     * Set the bass.
     * @param value 0-100, 50 = the sound as it is
     */
    suspend fun setBass(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_BASS] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    /**
     * Flow of the midrange (0-100, default 50): a peak at 1 kHz (half of it at
     * 500 Hz and 2 kHz), -12 dB at 0, the sound exactly as it is at 50,
     * +12 dB at 100. Every voice.
     */
    val mid: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_MID] ?: DEFAULT_MID
        }

    /**
     * Set the midrange.
     * @param value 0-100, 50 = the sound as it is
     */
    suspend fun setMid(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_MID] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    /**
     * Flow of the treble (0-100, default 50): a high shelf at 4 kHz, -12 dB
     * at 0, the sound exactly as it is at 50, +12 dB at 100. Every voice.
     */
    val treble: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_TREBLE] ?: DEFAULT_TREBLE
        }

    /**
     * Set the treble.
     * @param value 0-100, 50 = the sound as it is
     */
    suspend fun setTreble(value: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_TREBLE] = value.coerceIn(VOICE_QUALITY_RANGE)
        }
    }

    // ==========================================================================
    // Pause Settings
    // ==========================================================================

    /**
     * Flow of the sentence pause setting (milliseconds).
     * Pause duration after sentence-ending punctuation (. ! ?).
     */
    val sentencePause: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_SENTENCE_PAUSE] ?: DEFAULT_SENTENCE_PAUSE
        }

    /**
     * Set the sentence pause duration.
     * @param pauseMs Pause duration in milliseconds (0-2000)
     */
    suspend fun setSentencePause(pauseMs: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_SENTENCE_PAUSE] = pauseMs.coerceIn(0, 2000)
        }
    }

    /**
     * Flow of the comma pause setting (milliseconds).
     */
    val commaPause: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_COMMA_PAUSE] ?: DEFAULT_COMMA_PAUSE
        }

    /**
     * Set the comma pause duration.
     * @param pauseMs Pause duration in milliseconds (0-2000)
     */
    suspend fun setCommaPause(pauseMs: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_COMMA_PAUSE] = pauseMs.coerceIn(0, 2000)
        }
    }

    /**
     * Flow of the newline pause setting (milliseconds).
     */
    val newlinePause: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_NEWLINE_PAUSE] ?: DEFAULT_NEWLINE_PAUSE
        }

    /**
     * Set the newline pause duration.
     * @param pauseMs Pause duration in milliseconds (0-2000)
     */
    suspend fun setNewlinePause(pauseMs: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_NEWLINE_PAUSE] = pauseMs.coerceIn(0, 2000)
        }
    }

    /**
     * Flow of the pause between words (milliseconds, default 0: none).
     */
    val wordPause: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_WORD_PAUSE] ?: DEFAULT_WORD_PAUSE
        }

    /**
     * Set the pause between words.
     * @param pauseMs Pause duration in milliseconds (0-2000)
     */
    suspend fun setWordPause(pauseMs: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_WORD_PAUSE] = pauseMs.coerceIn(0, 2000)
        }
    }

    // ==========================================================================
    // Voice Tags
    // ==========================================================================

    /**
     * Flow of the voice tags switch (default off): whether a backquote and a
     * short code in a text changes the voice or is read as text.
     */
    val voiceTags: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_VOICE_TAGS] ?: DEFAULT_VOICE_TAGS
        }

    /**
     * Switch the voice tags on or off.
     */
    suspend fun setVoiceTags(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_VOICE_TAGS] = enabled
        }
    }

    // ==========================================================================
    // Number Mode Settings
    // ==========================================================================

    /**
     * Flow of the number processing mode.
     * 0 = Whole numbers (default): "123" -> "sto dvadeset tri"
     * 1 = Digit by digit: "123" -> "jedan dva tri"
     */
    val numberMode: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_NUMBER_MODE] ?: DEFAULT_NUMBER_MODE
        }

    /**
     * Set the number processing mode.
     * @param mode 0 for whole numbers, 1 for digit by digit
     */
    suspend fun setNumberMode(mode: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_NUMBER_MODE] = mode.coerceIn(0, 1)
        }
    }

    // ==========================================================================
    // Spelling Settings
    // ==========================================================================

    /**
     * Flow of the spelling cadence (0-100, default 50): lower values add
     * longer pauses after each character without changing the speech rate.
     */
    val spellingSpeed: Flow<Int> = prefs
        .map { preferences ->
            preferences[KEY_SPELLING_SPEED] ?: DEFAULT_SPELLING_SPEED
        }

    /**
     * Set the spelling speed.
     * @param percent Speed of spelled characters in percent (0-100)
     */
    suspend fun setSpellingSpeed(percent: Int) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_SPELLING_SPEED] = percent.coerceIn(SPELLING_SPEED_RANGE)
        }
    }

    /**
     * Flow of the spelling mode: [SPELLING_MODE_SOUNDS] (the default) reads
     * letters by their sounds, [SPELLING_MODE_NAMES] by their names. Polish
     * is read by the names either way (`LaprdusTTS.languageSpellsBySound`).
     */
    val spellingMode: Flow<String> = prefs
        .map { preferences ->
            preferences[KEY_SPELLING_MODE] ?: DEFAULT_SPELLING_MODE
        }

    /**
     * Set the spelling mode.
     * @param mode [SPELLING_MODE_NAMES] or [SPELLING_MODE_SOUNDS]; anything else is names
     */
    suspend fun setSpellingMode(mode: String) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_SPELLING_MODE] =
                if (mode == SPELLING_MODE_SOUNDS) SPELLING_MODE_SOUNDS else SPELLING_MODE_NAMES
        }
    }

    // ==========================================================================
    // Don't Ask Default TTS Settings
    // ==========================================================================

    /**
     * Flow of the "don't ask about default TTS" setting.
     * When true, the app won't show the default TTS dialog on launch.
     */
    val dontAskDefaultTts: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_DONT_ASK_DEFAULT_TTS] ?: DEFAULT_DONT_ASK_DEFAULT_TTS
        }

    /**
     * Set whether to suppress the default TTS dialog.
     * @param enabled True to never show the dialog again
     */
    suspend fun setDontAskDefaultTts(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_DONT_ASK_DEFAULT_TTS] = enabled
        }
    }

    // ==========================================================================
    // User Dictionaries Settings
    // ==========================================================================

    /**
     * Flow of the user dictionaries enabled setting.
     * When enabled, the user pronunciation dictionary (user.json) is applied during synthesis.
     * Enabled by default.
     */
    val userDictionariesEnabled: Flow<Boolean> = prefs
        .map { preferences ->
            preferences[KEY_USER_DICTIONARIES_ENABLED] ?: DEFAULT_USER_DICTIONARIES_ENABLED
        }

    /**
     * Set whether user dictionaries are enabled.
     * @param enabled True to apply user dictionaries during synthesis
     */
    suspend fun setUserDictionariesEnabled(enabled: Boolean) {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_USER_DICTIONARIES_ENABLED] = enabled
        }
    }

    // ==========================================================================
    // Restore Default Methods
    // ==========================================================================

    /**
     * Restore speech rate to default value (1.0)
     */
    suspend fun restoreDefaultSpeed() {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_SPEED] = DEFAULT_SPEED
        }
    }

    /**
     * Restore pitch to default value (1.0)
     */
    suspend fun restoreDefaultPitch() {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_PITCH] = DEFAULT_PITCH
        }
    }

    /**
     * Restore volume to default value (1.0)
     */
    suspend fun restoreDefaultVolume() {
        ensureMigrated()
        change { preferences ->
            preferences[KEY_VOLUME] = DEFAULT_VOLUME
        }
    }

    // ==========================================================================
    // Combined Settings
    // ==========================================================================

    /**
     * Data class for all TTS settings
     */
    data class TTSSettings(
        val defaultVoice: String = DEFAULT_VOICE,
        /** The language spoken in the app and, when forced, everywhere: "hr", "sr", "bs", "sl", "pl" or "es". */
        val language: String = DEFAULT_LANGUAGE,
        val speed: Float = DEFAULT_SPEED,
        val pitch: Float = DEFAULT_PITCH,
        val volume: Float = DEFAULT_VOLUME,
        /** Louder or quieter speech, 0-100, 50 = the level as it is; the volume still scales it. */
        val volumeBoost: Int = DEFAULT_VOLUME_BOOST,
        val forceSpeed: Boolean = DEFAULT_FORCE_SPEED,
        val forcePitch: Boolean = DEFAULT_FORCE_PITCH,
        val forceVolume: Boolean = DEFAULT_FORCE_VOLUME,
        val forceLanguage: Boolean = DEFAULT_FORCE_LANGUAGE,
        // Advanced settings
        val emojiEnabled: Boolean = DEFAULT_EMOJI_ENABLED,
        val inflectionLevel: Float = DEFAULT_INFLECTION_LEVEL,
        val acceleration: Float = DEFAULT_ACCELERATION,
        /** Voice quality, 0-100 each, 50 = the voice as it is. */
        val headSize: Int = DEFAULT_HEAD_SIZE,
        val breathiness: Int = DEFAULT_BREATHINESS,
        val roughness: Int = DEFAULT_ROUGHNESS,
        val brightness: Int = DEFAULT_BRIGHTNESS,
        /** Bass, midrange and treble, 0-100 each, 50 = the sound as it is. */
        val bass: Int = DEFAULT_BASS,
        val mid: Int = DEFAULT_MID,
        val treble: Int = DEFAULT_TREBLE,
        val sentencePause: Int = DEFAULT_SENTENCE_PAUSE,
        val commaPause: Int = DEFAULT_COMMA_PAUSE,
        val newlinePause: Int = DEFAULT_NEWLINE_PAUSE,
        val wordPause: Int = DEFAULT_WORD_PAUSE,
        val numberMode: Int = DEFAULT_NUMBER_MODE,
        /** Whether voice tags in a text are followed instead of read. */
        val voiceTags: Boolean = DEFAULT_VOICE_TAGS,
        val spellingSpeed: Int = DEFAULT_SPELLING_SPEED,
        val spellingMode: String = DEFAULT_SPELLING_MODE,
        // Dictionary settings
        val userDictionariesEnabled: Boolean = DEFAULT_USER_DICTIONARIES_ENABLED
    )

    /**
     * Flow of all settings combined
     */
    val allSettings: Flow<TTSSettings> = prefs.map { preferences -> preferences.toSettings() }

    /**
     * The saved voice, with an id of an earlier version mapped to the renamed
     * voice's. Read-time only (idempotent, no write), so a store that cannot
     * be written still loads the right voice.
     */
    private fun Preferences.defaultVoice(): String =
        VoiceInfo.normalizeId(this[KEY_DEFAULT_VOICE] ?: DEFAULT_VOICE)

    /** The saved language; a value that is not a language reads as the default. */
    private fun Preferences.language(): String =
        Language.fromTag(this[KEY_LANGUAGE]) ?: Language.deviceDefault(deviceLocale())

    private fun Preferences.volumeBoost(): Int = this[KEY_VOLUME_BOOST]
        ?: if (this[KEY_VOLUME_BOOST_SWITCH] == true) VOLUME_BOOST_SWITCHED_ON else DEFAULT_VOLUME_BOOST

    private fun Preferences.toSettings(): TTSSettings = TTSSettings(
        defaultVoice = defaultVoice(),
        language = language(),
        speed = this[KEY_SPEED] ?: DEFAULT_SPEED,
        pitch = this[KEY_PITCH] ?: DEFAULT_PITCH,
        volume = this[KEY_VOLUME] ?: DEFAULT_VOLUME,
        volumeBoost = volumeBoost(),
        forceSpeed = this[KEY_FORCE_SPEED] ?: DEFAULT_FORCE_SPEED,
        forcePitch = this[KEY_FORCE_PITCH] ?: DEFAULT_FORCE_PITCH,
        forceVolume = this[KEY_FORCE_VOLUME] ?: DEFAULT_FORCE_VOLUME,
        forceLanguage = this[KEY_FORCE_LANGUAGE] ?: DEFAULT_FORCE_LANGUAGE,
        emojiEnabled = this[KEY_EMOJI_ENABLED] ?: DEFAULT_EMOJI_ENABLED,
        inflectionLevel = this[KEY_INFLECTION_LEVEL] ?: DEFAULT_INFLECTION_LEVEL,
        acceleration = this[KEY_ACCELERATION] ?: DEFAULT_ACCELERATION,
        headSize = this[KEY_HEAD_SIZE] ?: DEFAULT_HEAD_SIZE,
        breathiness = this[KEY_BREATHINESS] ?: DEFAULT_BREATHINESS,
        roughness = this[KEY_ROUGHNESS] ?: DEFAULT_ROUGHNESS,
        brightness = this[KEY_BRIGHTNESS] ?: DEFAULT_BRIGHTNESS,
        bass = this[KEY_BASS] ?: DEFAULT_BASS,
        mid = this[KEY_MID] ?: DEFAULT_MID,
        treble = this[KEY_TREBLE] ?: DEFAULT_TREBLE,
        sentencePause = this[KEY_SENTENCE_PAUSE] ?: DEFAULT_SENTENCE_PAUSE,
        commaPause = this[KEY_COMMA_PAUSE] ?: DEFAULT_COMMA_PAUSE,
        newlinePause = this[KEY_NEWLINE_PAUSE] ?: DEFAULT_NEWLINE_PAUSE,
        wordPause = this[KEY_WORD_PAUSE] ?: DEFAULT_WORD_PAUSE,
        numberMode = this[KEY_NUMBER_MODE] ?: DEFAULT_NUMBER_MODE,
        voiceTags = this[KEY_VOICE_TAGS] ?: DEFAULT_VOICE_TAGS,
        spellingSpeed = this[KEY_SPELLING_SPEED] ?: DEFAULT_SPELLING_SPEED,
        spellingMode = this[KEY_SPELLING_MODE] ?: DEFAULT_SPELLING_MODE,
        userDictionariesEnabled = this[KEY_USER_DICTIONARIES_ENABLED] ?: DEFAULT_USER_DICTIONARIES_ENABLED
    )
}

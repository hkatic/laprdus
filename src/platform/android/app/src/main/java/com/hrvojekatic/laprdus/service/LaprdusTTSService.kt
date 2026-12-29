package com.hrvojekatic.laprdus.service

import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.res.Configuration
import android.media.AudioFormat
import android.speech.tts.SynthesisCallback
import android.speech.tts.SynthesisRequest
import android.speech.tts.TextToSpeech
import android.speech.tts.TextToSpeechService
import android.speech.tts.Voice
import android.util.Log
import androidx.core.content.ContextCompat
import com.hrvojekatic.laprdus.BuildConfig
import com.hrvojekatic.laprdus.data.DictionaryRepository
import com.hrvojekatic.laprdus.data.SettingsRepository
import com.hrvojekatic.laprdus.data.migration.DictionaryMigrator
import com.hrvojekatic.laprdus.data.migration.MigrationResult
import com.hrvojekatic.laprdus.data.migration.SimulatedMigrationCrashException
import com.hrvojekatic.laprdus.data.storage.LaprdusStorage
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.tts.SystemLanguage
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import com.hrvojekatic.laprdus.tts.VoiceInfo
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.retryWhen
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import java.io.File
import java.text.BreakIterator
import java.util.Locale

/**
 * Android TextToSpeechService implementation for system-wide TTS.
 * Speaks Croatian (hr-HR), Serbian (sr-RS), Bosnian (bs-BA), Slovenian (sl-SI) and Polish
 * (pl-PL) with every voice: the system sees one voice per (voice x language), named
 * `<id>-<language>` (`zvonko-hr`, `djedo-sr`, `lika_velebit-bs`).
 *
 * This service allows other apps to use Laprdus as their TTS engine. The
 * voice that speaks is always the one configured in Laprdus's settings;
 * apps choose the language (with `setLanguage()`, `setVoice()` or the
 * locale of each request), unless "Force language" is on, in which case the
 * language from Laprdus's settings is spoken everywhere. See
 * [SpeechSelection].
 *
 * Direct Boot: the service is declared `directBootAware`, so screen readers
 * can use it on the lock screen after a restart, before the user's first
 * unlock. All state it needs (settings DataStore, user dictionaries) lives in
 * device-protected storage via [LaprdusStorage]; voice data and bundled
 * dictionaries come from APK assets. Data written by older versions into
 * credential-encrypted storage is migrated once the user unlocks.
 *
 * Failure policy: storage and migration problems are never fatal, the engine
 * keeps speaking with defaults. Only "no voice can be loaded at all" is
 * surfaced as [LaprdusEngineUnavailableException] from the synthesis path so
 * the system can fall back to another engine (see [EngineRuntime]).
 */
class LaprdusTTSService : TextToSpeechService() {

    companion object {
        private const val TAG = "LaprdusTTSService"
        /**
         * Length of the pieces of audio handed to the framework: 90 ms is
         * 3968 bytes, under the 4096 the service has always written at once
         * (and under SynthesisCallback.getMaxBufferSize()).
         */
        private const val AUDIO_CHUNK_MS = 90
        private const val FALLBACK_VOICE = EngineRuntime.DEFAULT_FALLBACK_VOICE
        private const val STARTUP_READ_TIMEOUT_MS = 2_000L
        private const val SETTINGS_RETRY_DELAY_MS = 5_000L
        private const val UNLOCK_RETRY_DELAY_MS = 30_000L
        private const val MAX_UNLOCK_RETRIES = 5
    }

    /**
     * Debug-only logging. Utterance text passes through here — including
     * everything a screen reader speaks on the lock screen — and R8 keeps
     * android.util.Log calls in release builds, so these are compiled out
     * instead. The message is a lambda so it is not even built in release.
     */
    private inline fun logDebug(message: () -> String) {
        if (BuildConfig.DEBUG) Log.d(TAG, message())
    }

    @Volatile
    private var tts: LaprdusTTS? = null

    /** The configured voice and the language apps asked for. */
    private val selection = SpeechSelection(FALLBACK_VOICE)

    /** The configured voice (canonical id); what the engine should have loaded. */
    private var currentVoiceId: String
        get() = selection.voiceId
        set(value) = selection.setConfiguredVoice(value)

    /**
     * A saved voice the engine could not load (the fallback speaks instead),
     * so that a request does not try it again until the setting changes.
     */
    @Volatile
    private var unloadableVoiceId: String? = null

    // Assigned in onCreate: a Service has no base context in its constructor,
    // so these must not be property initializers.
    private lateinit var settingsRepo: SettingsRepository
    private lateinit var dictionaryMigrator: DictionaryMigrator
    private lateinit var dictionaryDir: File
    private lateinit var engineRuntime: EngineRuntime

    // Cached settings (avoids blocking on every synthesis)
    @Volatile
    private var cachedSettings: SettingsRepository.TTSSettings? = null
    @Volatile
    private var unlockHandled = false
    private var unlockReceiver: BroadcastReceiver? = null
    private val settingsScope = CoroutineScope(Dispatchers.IO + SupervisorJob())

    /**
     * The system locale, read once (it is a call to a system service) and
     * again after a configuration change, instead of on every utterance.
     */
    @Volatile
    private var systemLocaleCache: Locale? = null

    private fun systemLocale(): Locale =
        systemLocaleCache ?: SystemLanguage.locale(this).also { systemLocaleCache = it }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        systemLocaleCache = null
    }

    override fun onCreate() {
        // Order matters: super.onCreate() synchronously calls onLoadLanguage(),
        // which loads the voice AND the user dictionary, so everything that
        // load depends on (settings, storage objects, pending migrations) must
        // be in place first. System.loadLibrary() runs in the LaprdusTTS
        // companion object init (class loading) and needs no Context.
        // The service has an engine of its own; the app's screens use another.
        val engine = LaprdusTTS.service
        tts = engine

        val app = applicationContext
        settingsRepo = SettingsRepository.getInstance(app)
        dictionaryMigrator = LaprdusStorage.dictionaryMigrator(app)
        dictionaryDir = LaprdusStorage.dictionaryDir(app)
        SpeechRequestLog.setLogFlagFile(File(dictionaryDir, LaprdusStorage.DEBUG_SPEECH_LOG_RELATIVE_PATH))
        engineRuntime = EngineRuntime(
            engine = ServiceSpeechEngine(),
            crashMarkerFile = LaprdusStorage.engineCrashMarkerFile(app),
            logger = LaprdusStorage.logger(TAG)
        )

        // Register first, then check: a broadcast between the two cannot be missed.
        registerUnlockReceiver()
        val startupSettings = readSettingsBlocking()
        cachedSettings = startupSettings
        currentVoiceId = startupSettings.defaultVoice
        selection.requestLanguage(Language.effective(
            startupSettings.forceLanguage, startupSettings.language, systemLocale()
        ))
        // Every voice the engine loads gets the user dictionaries from here.
        engine.userDictionaryDir = dictionaryDir
        applyEngineSettings(startupSettings)

        val unlocked = LaprdusStorage.isUserUnlocked(app)
        Log.i(TAG, "Service created (userUnlocked=$unlocked)")

        // Keep settings current; the collector also re-applies values once a
        // pending migration completes. A failing store is retried, never abandoned.
        settingsScope.launch {
            settingsRepo.allSettings
                .distinctUntilChanged()
                .retryWhen { e, _ ->
                    if (e is SimulatedMigrationCrashException) {
                        false
                    } else {
                        Log.e(TAG, "Settings flow failed; retrying in $SETTINGS_RETRY_DELAY_MS ms", e)
                        delay(SETTINGS_RETRY_DELAY_MS)
                        true
                    }
                }
                .collect { settings ->
                    val previous = cachedSettings
                    cachedSettings = settings
                    applyEngineSettings(settings)
                    followSettingsChanges(previous, settings)
                }
        }

        // A dictionary edited in the app is heard on the next utterance. The
        // first count is not dropped: the engine outlives the service, and a
        // file written while no service ran is read here (I-23).
        settingsScope.launch {
            DictionaryRepository.changes.collect {
                if (tts?.reloadDictionariesIfStale(assets) == true) {
                    logDebug { "User dictionaries changed; reloaded them" }
                }
            }
        }

        super.onCreate()
        logDebug { "Service created" }
        initializeEngine()

        // The post-unlock migration (and the reload it may trigger) runs only
        // after the initial engine configuration above, so the two cannot interleave.
        if (unlocked) {
            onUserUnlocked()
        }
    }

    /**
     * Handle service restart after process kill.
     * Returns START_STICKY to ensure service is restarted if killed.
     */
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        logDebug { "onStartCommand called, intent: $intent, flags: $flags" }

        // Ensure engine is initialized (handles process restart case)
        val engine = tts
        if (engine == null || !engine.isInitialized()) {
            logDebug { "Engine not initialized, reinitializing..." }
            initializeEngine()
        }

        // Call super to let TextToSpeechService handle standard behavior
        val result = super.onStartCommand(intent, flags, startId)

        // Return START_STICKY so service is restarted if killed
        return Service.START_STICKY
    }

    /**
     * Bounded read of the device-protected settings store for startup.
     * Never throws and never waits longer than [STARTUP_READ_TIMEOUT_MS]: the
     * read runs on [settingsScope] and is abandoned (not cancelled) on timeout;
     * the settings collector corrects the cached value later if needed.
     */
    private fun readSettingsBlocking(): SettingsRepository.TTSSettings {
        return try {
            val pending = settingsScope.async { settingsRepo.readSettingsNow() }
            runBlocking { withTimeoutOrNull(STARTUP_READ_TIMEOUT_MS) { pending.await() } }
                ?: SettingsRepository.TTSSettings().also {
                    Log.w(TAG, "Settings read timed out; using defaults until the store responds")
                }
        } catch (e: Exception) {
            Log.e(TAG, "Could not read settings; using defaults", e)
            SettingsRepository.TTSSettings()
        }
    }

    /**
     * Initialize the TTS engine with the saved voice and user dictionaries.
     * Called from onCreate and onStartCommand to handle process restart.
     * Never throws: storage problems degrade to defaults.
     */
    private fun initializeEngine() {
        if (tts == null) {
            tts = LaprdusTTS.service
        }

        val settings = cachedSettings ?: readSettingsBlocking().also { cachedSettings = it }
        currentVoiceId = settings.defaultVoice

        // Initialize with saved voice using setVoice (unless onLoadLanguage,
        // called from super.onCreate(), has just loaded it).
        // This ensures proper loading, pitch settings, and user dictionaries
        try {
            val success = ensureConfiguredVoiceLoaded()
            if (success) {
                logDebug { "Engine initialized with $currentVoiceId voice" }
            } else {
                Log.e(TAG, "Failed to initialize engine with $currentVoiceId voice")
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to initialize engine", e)
        }
    }

    /** Applies the advanced settings to the native engine. */
    private fun applyEngineSettings(settings: SettingsRepository.TTSSettings) {
        val engine = tts ?: return
        try {
            engine.applySettings(settings)
        } catch (e: Exception) {
            Log.e(TAG, "Failed to apply engine settings", e)
        }
    }

    /**
     * The app has an engine of its own, so what the user changes there
     * reaches the service through the saved settings: a newly chosen voice
     * is loaded at once (TalkBack speaks with it from the next utterance, as
     * the user expects after picking it), a newly chosen or newly forced
     * language is spoken at once, and switching the user dictionaries on or
     * off reloads the dictionaries.
     */
    private fun followSettingsChanges(
        previous: SettingsRepository.TTSSettings?,
        settings: SettingsRepository.TTSSettings
    ) {
        if (previous == null) return
        try {
            if (settings.defaultVoice != previous.defaultVoice) {
                logDebug { "Saved voice changed to ${settings.defaultVoice}; loading it" }
                if (setVoiceAndLoadUserDictionaries(settings.defaultVoice)) {
                    currentVoiceId = settings.defaultVoice
                    unloadableVoiceId = null
                } else {
                    Log.e(TAG, "Failed to load the newly chosen voice ${settings.defaultVoice}")
                    unloadableVoiceId = settings.defaultVoice
                }
            } else if (settings.userDictionariesEnabled != previous.userDictionariesEnabled) {
                tts?.reloadDictionaries(assets)
            }
            if (settings.forceLanguage != previous.forceLanguage ||
                (settings.forceLanguage && settings.language != previous.language)
            ) {
                // Every request sets its language again; this keeps the
                // engine right for anything that reads it in between.
                val language = selection.currentLanguage(settings.forceLanguage, settings.language)
                logDebug { "Language setting changed; speaking $language" }
                tts?.setLanguage(language)
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to follow a settings change", e)
        }
    }

    // ==========================================================================
    // Direct Boot: unlock handling and legacy-storage migration
    // ==========================================================================

    private fun registerUnlockReceiver() {
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context?, intent: Intent?) {
                if (intent?.action == Intent.ACTION_USER_UNLOCKED) {
                    Log.i(TAG, "User unlocked; credential-encrypted storage is now available")
                    onUserUnlocked()
                }
            }
        }
        unlockReceiver = receiver
        ContextCompat.registerReceiver(
            this,
            receiver,
            IntentFilter(Intent.ACTION_USER_UNLOCKED),
            ContextCompat.RECEIVER_NOT_EXPORTED
        )
    }

    private fun unregisterUnlockReceiver() {
        val receiver = unlockReceiver ?: return
        unlockReceiver = null
        try {
            unregisterReceiver(receiver)
        } catch (_: IllegalArgumentException) {
            // Already unregistered
        }
    }

    /**
     * Runs once per process after the user is unlocked (immediately when the
     * service starts unlocked, otherwise on ACTION_USER_UNLOCKED).
     */
    private fun onUserUnlocked() {
        if (unlockHandled) return
        unlockHandled = true
        unregisterUnlockReceiver()
        settingsScope.launch { runUnlockPath() }
    }

    /**
     * Migrates legacy credential-encrypted data (settings and dictionaries)
     * into device-protected storage and reloads the user dictionaries when
     * they changed. Idempotent; retried a few times when storage is not ready.
     */
    private suspend fun runUnlockPath(attempt: Int = 0) {
        settingsRepo.onUserUnlocked()
        val settingsResult = settingsRepo.ensureMigrated()
        val dictionaryResult = migrateDictionaries()
        Log.i(TAG, "Post-unlock migration: settings=$settingsResult, dictionaries=$dictionaryResult")

        // Apply migrated settings right away, including the saved default voice,
        // instead of waiting for the collector.
        var reloadVoiceId = currentVoiceId
        if (settingsResult is MigrationResult.Migrated && settingsResult.itemCount > 0) {
            val migrated = try {
                settingsRepo.readSettingsNow()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Log.e(TAG, "Could not re-read settings after migration", e)
                null
            }
            if (migrated != null) {
                cachedSettings = migrated
                applyEngineSettings(migrated)
                reloadVoiceId = migrated.defaultVoice
            }
        }

        val dictionariesChanged =
            dictionaryResult is MigrationResult.Migrated && dictionaryResult.itemCount > 0
        val voiceChanged = reloadVoiceId != currentVoiceId
        if (dictionariesChanged || voiceChanged) {
            if (setVoiceAndLoadUserDictionaries(reloadVoiceId)) {
                currentVoiceId = reloadVoiceId
            } else {
                Log.e(TAG, "Failed to reload voice $reloadVoiceId after unlock")
            }
        }

        val retry = settingsResult is MigrationResult.RetryLater ||
            dictionaryResult is MigrationResult.RetryLater
        if (retry && attempt < MAX_UNLOCK_RETRIES) {
            delay(UNLOCK_RETRY_DELAY_MS)
            runUnlockPath(attempt + 1)
        }
    }

    private suspend fun migrateDictionaries(): MigrationResult {
        return try {
            // No rearm(): a migration already completed in this process (e.g. by
            // the dictionary screen) does not need to run again.
            dictionaryMigrator.migrateIfNeeded()
        } catch (e: SimulatedMigrationCrashException) {
            throw e
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Log.e(TAG, "Dictionary migration failed; user dictionaries stay unavailable until retried", e)
            MigrationResult.RetryLater(e)
        }
    }

    // ==========================================================================
    // Voice and dictionary loading
    // ==========================================================================

    /**
     * Set voice and reload user dictionaries.
     * The engine loads the bundled dictionaries and then the user's entries
     * (from [LaprdusTTS.userDictionaryDir], set in onCreate) as one step.
     */
    private fun setVoiceAndLoadUserDictionaries(voiceId: String): Boolean {
        val engine = tts ?: return false
        return engine.setVoice(voiceId, assets)
    }

    /** Adapter that lets [EngineRuntime] drive the native engine. */
    private inner class ServiceSpeechEngine : SpeechEngine {
        override fun setVoice(voiceId: String): Boolean {
            if (tts == null) {
                tts = LaprdusTTS.service
            }
            return try {
                setVoiceAndLoadUserDictionaries(voiceId)
            } catch (e: Exception) {
                Log.e(TAG, "Exception loading voice $voiceId", e)
                false
            }
        }
    }

    override fun onDestroy() {
        logDebug { "Service destroyed" }
        unregisterUnlockReceiver()
        settingsScope.cancel()
        // The service's engine stays loaded for the next start of the service
        // in this process; the app's screens have an engine of their own.
        tts = null
        super.onDestroy()
    }

    /**
     * Called when the user removes the app from recent tasks.
     * We do NOT stop the service - it should continue running for TTS.
     * The android:stopWithTask="false" in manifest also helps with this.
     */
    override fun onTaskRemoved(rootIntent: Intent?) {
        logDebug { "Task removed, service continues running" }
        // Do NOT call super.onTaskRemoved() or stopSelf()
        // The TTS service should continue running independently of the app task

        // Ensure engine is still initialized
        if (tts == null || tts?.isInitialized() != true) {
            logDebug { "Reinitializing engine after task removal" }
            initializeEngine()
        }
    }

    /**
     * Check if a language is supported.
     * Supports Croatian (hr), Serbian (sr), Bosnian (bs), Slovenian (sl),
     * Polish (pl) and Latin American Spanish (es-419): a Spanish request of
     * any other region is spoken by the same profile, so it gets the language
     * alone, not the country.
     *
     * The Android framework passes ISO3 codes on this boundary ("hrv"/"HRV",
     * "srp"/"SRB", "bos"/"BIH", "slv"/"SVN", "pol"/"POL", "spa"/"419"), while apps may pass ISO2 ("hr"/"HR"), so both
     * are accepted.
     *
     * For any other language this deliberately still reports LANG_AVAILABLE
     * instead of LANG_NOT_SUPPORTED: TTS settings and screen readers probe
     * with the device locale, and on a negative answer some of them (e.g.
     * Honor MagicOS settings) disable the engine entirely even though the
     * user explicitly selected it. Other engines apply the same
     * "never silent" fallback - synthesis proceeds with the default voice.
     */
    override fun onIsLanguageAvailable(lang: String, country: String?, variant: String?): Int {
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
            "bs", "bos" -> {
                if (normalizedCountry == "ba" || normalizedCountry == "bih") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            "sl", "slv" -> {
                if (normalizedCountry == "si" || normalizedCountry == "svn") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            "pl", "pol" -> {
                if (normalizedCountry == "pl" || normalizedCountry == "pol") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            "es", "spa" -> {
                if (normalizedCountry == "419") {
                    TextToSpeech.LANG_COUNTRY_AVAILABLE
                } else {
                    TextToSpeech.LANG_AVAILABLE
                }
            }
            // English (2026-12-08): the country chooses the accent, General
            // American, Standard Southern British or General Australian;
            // another country gets the accent nearest to it, or the user's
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
     * Get the current language configuration: the language the service
     * speaks now (the one apps asked for, or the forced one), not the voice's
     * native language. The framework expects ISO3 language and country codes.
     */
    override fun onGetLanguage(): Array<String> {
        val settings = cachedSettings ?: SettingsRepository.TTSSettings()
        return Language.iso3(selection.currentLanguage(settings.forceLanguage, settings.language))
    }

    /**
     * Load the specified language: the configured voice is kept and only
     * the engine's language changes (Zvonko speaks for a voice that does not
     * speak it).
     * A language Laprdus does not speak leaves the current language, matching
     * the availability contract of onIsLanguageAvailable. The engine is
     * loaded here when it has no voice yet (the framework calls this from
     * super.onCreate()).
     */
    override fun onLoadLanguage(lang: String, country: String?, variant: String?): Int {
        val available = onIsLanguageAvailable(lang, country, variant)
        val chosen = (cachedSettings ?: SettingsRepository.TTSSettings()).language
        val language = selection.requestLanguage(Language.tag(lang, country), chosen, systemLocale().country)

        return try {
            if (!ensureConfiguredVoiceLoaded()) {
                Log.e(TAG, "Failed to load voice $currentVoiceId for language $lang")
                return TextToSpeech.LANG_NOT_SUPPORTED
            }
            val settings = cachedSettings ?: SettingsRepository.TTSSettings()
            tts?.setLanguage(selection.currentLanguage(settings.forceLanguage, settings.language))
            logDebug { "Loaded language: $lang (${language ?: "not spoken, kept the current one"}) with voice: $currentVoiceId" }
            available
        } catch (e: Exception) {
            Log.e(TAG, "Failed to load language", e)
            TextToSpeech.LANG_NOT_SUPPORTED
        }
    }

    /**
     * Loads the configured voice (and its dictionaries) unless the engine
     * already has it. An engine that has it, from a service that ran
     * before in this process, reads the dictionaries again if a file was
     * written or the switch changed since it read them (I-23).
     */
    private fun ensureConfiguredVoiceLoaded(): Boolean {
        val engine = tts ?: return false
        if (engine.isInitialized() && engine.currentVoiceId == currentVoiceId) {
            if (engine.reloadDictionariesIfStale(assets)) {
                logDebug { "User dictionaries written since the engine read them; reloaded them" }
            }
            return true
        }
        return setVoiceAndLoadUserDictionaries(currentVoiceId)
    }

    /**
     * Get all available voices: every Laprdus voice in every language it
     * speaks, named `<id>-<language>` with that language's locale (80 in
     * all: the recorded voices do not speak Slovenian, Polish and Spanish, the
     * singing ones Spanish).
     */
    override fun onGetVoices(): List<Voice> {
        val voices = mutableListOf<Voice>()
        val engine = tts ?: return voices

        val all = engine.getAllVoices()
        for (name in VoiceName.all(all)) {
            val info = all.first { it.id == name.voiceId }
            // Determine quality based on voice type
            val quality = if (info.isPhysicalVoice) {
                Voice.QUALITY_HIGH
            } else {
                Voice.QUALITY_NORMAL
            }
            voices.add(
                Voice(
                    name.name,
                    Language.locale(name.language),
                    quality,
                    Voice.LATENCY_NORMAL,
                    false,
                    emptySet()
                )
            )
        }

        logDebug { "Returning ${voices.size} voices" }
        return voices
    }

    /**
     * Check if a voice name is valid: `<id>-<language>`, a bare id (the
     * voice's native language), or an id of an earlier version.
     */
    override fun onIsValidVoiceName(voiceName: String?): Int {
        val engine = tts ?: return TextToSpeech.ERROR
        return if (VoiceName.parse(voiceName, engine.getAllVoices()) != null) {
            TextToSpeech.SUCCESS
        } else {
            TextToSpeech.ERROR
        }
    }

    /**
     * Load a specific voice. The name's language becomes the requested
     * language; the voice that speaks stays the configured one (the
     * framework attaches a voice name to every request once an app has
     * called setLanguage(), so honouring it would keep an app on the voice
     * it saw first after the user has chosen another in Laprdus's settings).
     */
    override fun onLoadVoice(voiceName: String?): Int {
        val engine = tts ?: return TextToSpeech.ERROR
        if (!selection.requestVoiceName(voiceName, engine.getAllVoices())) {
            Log.e(TAG, "Unknown voice: $voiceName")
            return TextToSpeech.ERROR
        }

        return try {
            if (!ensureConfiguredVoiceLoaded()) {
                Log.e(TAG, "Failed to load voice $currentVoiceId")
                return TextToSpeech.ERROR
            }
            val settings = cachedSettings ?: SettingsRepository.TTSSettings()
            engine.setLanguage(selection.currentLanguage(settings.forceLanguage, settings.language))
            logDebug { "Loaded voice: $voiceName (speaking ${selection.requestedLanguage} with $currentVoiceId)" }
            TextToSpeech.SUCCESS
        } catch (e: Exception) {
            Log.e(TAG, "Exception loading voice", e)
            TextToSpeech.ERROR
        }
    }

    /**
     * Get the default voice name for a language: the configured voice in
     * that language (the effective language for one Laprdus does not speak).
     */
    override fun onGetDefaultVoiceNameFor(
        lang: String,
        country: String?,
        variant: String?
    ): String {
        val settings = cachedSettings ?: SettingsRepository.TTSSettings()
        return selection.defaultVoiceNameFor(
            Language.tag(lang, country), Language.effective(settings.forceLanguage, settings.language, systemLocale()),
            tts?.getAllVoices() ?: emptyList(), settings.language, systemLocale().country
        )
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
     *
     * @param text The text to check
     * @return true if the text contains exactly one grapheme cluster
     */
    private fun isSingleGrapheme(text: String): Boolean {
        if (text.isEmpty()) return false

        val iterator = BreakIterator.getCharacterInstance()
        iterator.setText(text)

        // Move to first boundary (should be at start)
        iterator.first()
        // Move to next boundary
        val end = iterator.next()

        // If we're at the end of text after one grapheme, it's a single grapheme
        return end == text.length
    }

    /**
     * Synthesize text to speech with the configured voice, in the language
     * of the request's locale (the Laprdus language setting when the
     * language is forced). Respects the other force settings too.
     *
     * When a single character is detected (common when TalkBack navigates character-by-character
     * or when typing on the keyboard), uses spelled synthesis mode which pronounces the character
     * by its name (e.g., "A" -> "A", "Č" -> "Če", "." -> "točka").
     */
    override fun onSynthesizeText(request: SynthesisRequest, callback: SynthesisCallback) {
        val receivedAt = SpeechRequestLog.now()
        var engine = tts

        // Attempt recovery if the engine is not ready (handles process restart).
        // Deliberately NOT wrapped in try/catch: when no voice can be loaded at
        // all, EngineRuntime throws LaprdusEngineUnavailableException so the
        // process dies and the TTS framework reports the failure to the client.
        if (engine == null || !engine.isInitialized()) {
            Log.w(TAG, "Engine not initialized, attempting recovery...")
            when (val ready = engineRuntime.ensureReady(currentVoiceId)) {
                is EngineRuntime.ReadyResult.Ready -> {
                    if (ready.usedFallback) unloadableVoiceId = currentVoiceId
                    currentVoiceId = ready.voiceId
                    engine = tts
                }
                EngineRuntime.ReadyResult.Unavailable -> {
                    callback.error()
                    return
                }
            }
        }

        if (engine == null || !engine.isInitialized()) {
            Log.e(TAG, "Engine not initialized after recovery attempt")
            callback.error()
            return
        }

        // Get text to synthesize
        val text = request.charSequenceText?.toString() ?: ""
        SpeechRequestLog.begin(receivedAt)

        logDebug { "Synthesizing: ${text.take(50)}..." }

        try {
            // Use cached settings (non-blocking) - falls back to defaults if not yet loaded
            val settings = cachedSettings ?: SettingsRepository.TTSSettings()

            // Nothing may change the voice, rate or pitch between setting them
            // and synthesizing (a voice chosen in the app or a dictionary
            // edited there is loaded from another thread).
            val useSpelledMode = isSingleGrapheme(text)
            var spokenLanguage = ""
            var synthesisNanos = 0L
            var firstAudioNanos = 0L
            var started = false
            var startFailed = false
            var interrupted = false
            var audioBytes = 0L
            var sampleRate = 22050
            // The audio goes to the framework clause by clause, as soon as
            // each clause is rendered, so a long text starts speaking after
            // its first clause; and when the framework refuses it (the
            // request was stopped: the user touched the screen), the engine
            // stops there. It used to render the whole text first, and the
            // next request waited for that.
            val outcome = engine.exclusive {
                // The configured voice always speaks (the request's voice
                // name, if any, only names a language; see onLoadVoice). A
                // voice that failed to load is not retried on every request.
                val savedVoice = settings.defaultVoice
                if (savedVoice != currentVoiceId && savedVoice != unloadableVoiceId) {
                    logDebug { "Loading the configured voice: $savedVoice" }
                    if (setVoiceAndLoadUserDictionaries(savedVoice)) {
                        currentVoiceId = savedVoice
                        unloadableVoiceId = null
                    } else {
                        Log.e(TAG, "Failed to switch to the configured voice: $savedVoice")
                        unloadableVoiceId = savedVoice
                    }
                }

                // The language: the request's locale, or the Laprdus setting
                // when the language is forced. Zvonko speaks for a voice that
                // does not speak it.
                val language = selection.languageFor(
                    Language.tag(request.language, request.country),
                    settings.forceLanguage, settings.language, systemLocale()
                )
                engine.setLanguage(language)
                spokenLanguage = language

                // Rate and pitch: Android asks relative to normal (100 = 1.0),
                // and the Laprdus settings are the normal, so TalkBack's rate
                // scales the Laprdus rate; a forced setting ignores the app.
                // The acceleration multiplies the rate on top of that.
                engine.speed = VoiceInfo.requestValue(
                    settings.speed, request.speechRate / 100f, settings.forceSpeed, currentVoiceId
                )
                engine.pitch = VoiceInfo.requestValue(
                    settings.pitch, request.pitch / 100f, settings.forcePitch, currentVoiceId
                )
                logDebug { "Voice $currentVoiceId, language $language, rate ${engine.speed}, pitch ${engine.pitch} (forced: ${settings.forceLanguage}, ${settings.forceSpeed}, ${settings.forcePitch})" }

                // Apply volume - use Laprdus settings if force is enabled, reset to 1.0 if not
                engine.volume = if (settings.forceVolume) settings.volume else 1.0f

                // The sink below runs inside the engine and must not call it
                sampleRate = engine.sampleRate
                val synthesisStart = SpeechRequestLog.now()
                if (useSpelledMode) logDebug { "Using spelled synthesis for single character: '$text'" }
                // Spelled mode for single characters (TalkBack accessibility)
                engine.synthesizeStreaming(text, useSpelledMode, AUDIO_CHUNK_MS) { audio ->
                    if (!started) {
                        synthesisNanos = SpeechRequestLog.now() - synthesisStart
                        val result = callback.start(sampleRate, AudioFormat.ENCODING_PCM_16BIT, 1)
                        if (result != TextToSpeech.SUCCESS) {
                            // A stop that came before the first sound
                            logDebug { "Callback start refused: $result" }
                            startFailed = true
                            return@synthesizeStreaming false
                        }
                        started = true
                        firstAudioNanos = SpeechRequestLog.now() - receivedAt
                    }
                    val writeResult = callback.audioAvailable(audio, 0, audio.size)
                    if (writeResult != TextToSpeech.SUCCESS) {
                        logDebug { "audioAvailable returned: $writeResult" }
                        interrupted = true
                        return@synthesizeStreaming false
                    }
                    audioBytes += audio.size
                    true
                }
            }

            if (startFailed) {
                callback.error()
                return
            }
            if (!started && outcome == LaprdusTTS.StreamResult.FAILED) {
                Log.e(TAG, "Synthesis returned no samples")
                callback.error()
                return
            }
            // A text nothing in which has a sound (an empty one, SSML without
            // words, a voice tag alone) is done, not failed. The framework is
            // told of its start all the same: where the client has it written
            // to a file, done() makes the header of the file from what start()
            // said, and throws without it. An empty text was answered with
            // done() alone, outside this try, so that exception ended the
            // process, and the screen reader's voice with it (ISSUES.md I-291).
            if (!started && outcome == LaprdusTTS.StreamResult.DONE &&
                callback.start(sampleRate, AudioFormat.ENCODING_PCM_16BIT, 1) != TextToSpeech.SUCCESS
            ) {
                callback.error()
                return
            }

            logDebug { "Synthesized ${audioBytes / 2} samples (spelled=$useSpelledMode, $outcome)" }
            SpeechRequestLog.record(
                SpeechRequestLog.Entry(
                    text = text,
                    language = spokenLanguage,
                    spelled = useSpelledMode,
                    receivedAtNanos = receivedAt,
                    synthesisNanos = synthesisNanos,
                    firstAudioNanos = firstAudioNanos,
                    interrupted = interrupted || outcome == LaprdusTTS.StreamResult.STOPPED,
                    audioMillis = audioBytes / 2 * 1000L / sampleRate,
                )
            )

            callback.done()
            engineRuntime.onSynthesisSucceeded()
            logDebug { "Synthesis complete" }

        } catch (e: Exception) {
            Log.e(TAG, "Exception during synthesis", e)
            callback.error()
        } finally {
            SpeechRequestLog.end()
        }
    }

    /**
     * Stop any ongoing synthesis.
     */
    override fun onStop() {
        logDebug { "Stop requested" }
        SpeechRequestLog.recordStop()
        tts?.cancel()
    }
}

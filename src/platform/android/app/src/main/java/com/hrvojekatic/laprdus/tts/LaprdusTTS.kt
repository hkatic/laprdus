package com.hrvojekatic.laprdus.tts

import android.content.res.AssetManager
import android.util.Log
import com.hrvojekatic.laprdus.data.DictionaryRepository
import com.hrvojekatic.laprdus.data.SettingsRepository
import java.io.File

/**
 * JNI wrapper for the native LaprdusTTS engine.
 *
 * There are two engines, one per client: [service] for the speech service
 * (TalkBack and every other app) and [app] for the app's own screens. Each
 * has its own voice, rate, pitch, volume and dictionaries, so nothing one
 * of them sets ever reaches the other. Both are thread-safe.
 *
 * Audio output format: 16-bit PCM, 22050 Hz, mono
 */
class LaprdusTTS private constructor() {

    companion object {
        private const val TAG = "LaprdusTTS"

        // Number mode constants (matches C++ enum)
        const val NUMBER_MODE_WHOLE = 0
        const val NUMBER_MODE_DIGIT = 1

        init {
            try {
                System.loadLibrary("laprdus")
                Log.i(TAG, "Native library loaded successfully")
            } catch (e: UnsatisfiedLinkError) {
                Log.e(TAG, "Failed to load native library: ${e.message}")
                throw e
            }
        }

        /**
         * Get the library version string from native code
         */
        @JvmStatic
        external fun nativeGetVersion(): String

        @JvmStatic
        private external fun nativeCheckAccentLexicon(json: String): String?

        /**
         * Check accent lexicon JSON (a whole file or one entry wrapped as
         * `{"entries":[...]}`) with the engine's own parser, without loading
         * it anywhere. The dictionary editor calls this before saving.
         *
         * @return null when every entry is accepted, otherwise the reason the
         *   first rejected entry was refused (English, from the engine)
         */
        fun checkAccentLexicon(json: String): String? = nativeCheckAccentLexicon(json)

        @JvmStatic
        private external fun nativeLanguageSpellsBySound(tag: String): Boolean

        /**
         * Whether the engine can spell a language ([Language] code) by the
         * sounds of its letters: only a language spelled phonemically
         * (Croatian, Serbian, Bosnian, Slovenian). Polish is spelled by the
         * letter names whatever [letterSounds] says (the maintainer's rule of
         * 2026-12-02), so the settings screen does not show the switch then.
         */
        fun languageSpellsBySound(tag: String): Boolean = nativeLanguageSpellsBySound(tag)

        @JvmStatic
        private external fun nativeDictionaryEntries(json: String): String?

        /**
         * The entries of a dictionary file as the engine finds them, each as
         * the text of a JSON object: also in a file that is not JSON, where a
         * slip costs the entry it is in and no other. The dictionary editor
         * reads such a file with it, and so lists what is spoken.
         */
        fun dictionaryEntries(json: String): List<String> =
            nativeDictionaryEntries(json).orEmpty().split('\u001E').filter { it.isNotEmpty() }

        const val DEFAULT_INFLECTION_LEVEL = 0.5f
        const val DEFAULT_ACCELERATION = 1.0f
        val ACCELERATION_RANGE = 0.5f..3.0f
        /**
         * Voice quality (head size, breathiness, roughness, brightness), bass,
         * midrange and treble: 0-100, 50 = the voice as it is.
         */
        const val DEFAULT_VOICE_QUALITY = 50
        val VOICE_QUALITY_RANGE = 0..100

        /** The engine of the speech service: TalkBack and every other app. */
        val service: LaprdusTTS by lazy { LaprdusTTS() }

        /**
         * The engine of the app's own screens (the preview and the settings).
         * What the app sets here never changes what TalkBack says, and
         * TalkBack's requests never change the preview.
         */
        val app: LaprdusTTS by lazy { LaprdusTTS() }

        /**
         * Get the library version
         */
        fun getVersion(): String = nativeGetVersion()

        /**
         * The canonical id of a saved voice id: the ids of earlier versions
         * ("djed", "klapa", "pjevac", "pevac", "solist") give the renamed
         * voice's id, so a saved id compares with the voice list.
         */
        fun normalizeVoiceId(id: String): String = VoiceInfo.normalizeId(id)
    }

    // ==========================================================================
    // Native method declarations
    // ==========================================================================

    private external fun nativeCreate(): Long
    private external fun nativeShutdown(handle: Long)
    private external fun nativeIsInitialized(handle: Long): Boolean
    private external fun nativeSynthesize(handle: Long, text: String): ShortArray?
    private external fun nativeSetSpeed(handle: Long, speed: Float)
    private external fun nativeSetPitch(handle: Long, pitch: Float)
    private external fun nativeSetUserPitch(handle: Long, pitch: Float)
    private external fun nativeSetVolume(handle: Long, volume: Float)
    private external fun nativeSetVolumeBoost(handle: Long, value: Int)
    private external fun nativeSetInflectionLevel(handle: Long, level: Float)
    private external fun nativeSetAcceleration(handle: Long, acceleration: Float)
    private external fun nativeSetHeadSize(handle: Long, value: Int)
    private external fun nativeSetBreathiness(handle: Long, value: Int)
    private external fun nativeSetRoughness(handle: Long, value: Int)
    private external fun nativeSetBrightness(handle: Long, value: Int)
    private external fun nativeSetBass(handle: Long, value: Int)
    private external fun nativeSetMid(handle: Long, value: Int)
    private external fun nativeSetTreble(handle: Long, value: Int)
    private external fun nativeSetVoiceTags(handle: Long, enabled: Boolean)
    private external fun nativeSetHostLocks(handle: Long, rate: Boolean, pitch: Boolean, volume: Boolean, language: Boolean)
    private external fun nativeGetNominalWpm(voiceId: String): Float
    private external fun nativeGetSampleRate(handle: Long): Int
    private external fun nativeCancel(handle: Long)
    private external fun nativeSynthesizeStreaming(handle: Long, text: String, chunkMs: Int, spelled: Boolean, sink: AudioSink): Int
    private external fun nativeGetVoiceCount(): Int
    private external fun nativeGetVoiceInfo(index: Int): VoiceInfo?
    private external fun nativeSetVoice(handle: Long, voiceId: String, assetManager: AssetManager): String?
    private external fun nativeSetLanguage(handle: Long, tag: String?): Boolean
    private external fun nativeGetLanguage(handle: Long): String
    private external fun nativeSynthesizeSpelled(handle: Long, text: String): ShortArray?

    // Dictionaries: every kind and language, loaded by the engine itself
    private external fun nativeLoadBundledDictionaries(handle: Long, assetManager: AssetManager): Boolean
    private external fun nativeLoadUserDictionaries(handle: Long, dir: String): String?
    private external fun nativeClearUserDictionaries(handle: Long)

    // Emoji
    private external fun nativeSetEmojiEnabled(handle: Long, enabled: Boolean)
    private external fun nativeIsEmojiEnabled(handle: Long): Boolean

    // Pause settings methods
    private external fun nativeSetSentencePause(handle: Long, pauseMs: Int)
    private external fun nativeSetCommaPause(handle: Long, pauseMs: Int)
    private external fun nativeSetNewlinePause(handle: Long, pauseMs: Int)
    private external fun nativeSetWordPause(handle: Long, pauseMs: Int)
    private external fun nativeSetSpellingPause(handle: Long, pauseMs: Int)
    private external fun nativeGetSentencePause(handle: Long): Int
    private external fun nativeGetCommaPause(handle: Long): Int
    private external fun nativeGetNewlinePause(handle: Long): Int
    private external fun nativeGetWordPause(handle: Long): Int
    private external fun nativeGetSpellingPause(handle: Long): Int

    // Spelling speed and mode methods
    private external fun nativeSetSpellingSpeed(handle: Long, percent: Int)
    private external fun nativeGetSpellingSpeed(handle: Long): Int
    private external fun nativeSetLetterSounds(handle: Long, enabled: Boolean)
    private external fun nativeGetLetterSounds(handle: Long): Boolean

    // Number mode methods
    private external fun nativeSetNumberMode(handle: Long, mode: Int)
    private external fun nativeGetNumberMode(handle: Long): Int

    // ==========================================================================
    // Public Kotlin API
    // ==========================================================================

    /** This object's native engine; it lives as long as the process. */
    private val handle: Long = nativeCreate()

    private val clientLock = Any()

    /** The settings [applySettings] last gave the engine; guarded by [clientLock]. */
    private var appliedSettings: SettingsRepository.TTSSettings? = null

    /**
     * Runs [block] with this engine to itself: no other thread can change
     * its voice, rate, pitch, volume or dictionaries in between, so "set the
     * request's rate and pitch, then synthesize" happens as one step.
     * [setVoice] and [reloadDictionaries] take it too. [cancel] does not wait
     * for it.
     */
    fun <T> exclusive(block: () -> T): T = synchronized(clientLock) { block() }

    /**
     * The folder with the user's own dictionaries (device-protected storage,
     * so the lock screen has them), set by this engine's client: a file of
     * each kind for every language and one for each language (`user.json`,
     * `user_sl.json`, `spelling_hr.json`, `accents_bs.json`). [setVoice] and
     * [reloadDictionaries] load them on top of the bundled dictionaries; null
     * loads none.
     */
    @Volatile
    var userDictionaryDir: File? = null

    /** Whether the user's own dictionaries are used (the settings switch). */
    @Volatile
    var userDictionariesEnabled: Boolean = true

    /**
     * What this engine last read its dictionaries from, or null before it
     * first read them. The engines outlive the service and the screens that
     * use them, so a client that starts again in the same process may find
     * dictionaries older than the files (I-23): [dictionariesStale] tells.
     */
    @Volatile
    private var dictionariesRead: DictionarySource? = null

    private fun currentDictionarySource() =
        DictionarySource(DictionaryRepository.changes.value, userDictionaryDir, userDictionariesEnabled)

    /**
     * Whether the dictionaries the engine has are older than what it would
     * read now: a user dictionary was written, or the folder or the switch
     * changed, since it read them. False before any voice is loaded: the
     * first [setVoice] reads them.
     */
    val dictionariesStale: Boolean
        get() = DictionarySource.isStale(dictionariesRead, isInitialized(), currentDictionarySource())

    /**
     * The canonical id of the voice this engine has loaded (an old id given
     * to [setVoice] reads back as the renamed voice's), or null before the
     * first [setVoice].
     */
    @Volatile
    var currentVoiceId: String? = null
        private set

    /**
     * The language chosen with [setLanguage] ("hr", "sr", "bs", "sl", "pl" or "es"), or null
     * when a voice speaks its native language. [spokenLanguage] is what
     * the engine speaks at the moment.
     */
    @Volatile
    var currentLanguage: String? = null
        private set

    /**
     * Shutdown the TTS engine and release resources
     */
    fun shutdown() {
        Log.d(TAG, "Shutting down")
        exclusive {
            nativeShutdown(handle)
            currentVoiceId = null
            currentLanguage = null
        }
    }

    /**
     * Check if the engine is initialized and ready for synthesis
     */
    fun isInitialized(): Boolean = nativeIsInitialized(handle)

    /**
     * Synthesize text to audio samples
     * @param text UTF-8 text to synthesize (Croatian or Serbian)
     * @return Array of 16-bit PCM samples at 22050 Hz, or null on error
     */
    fun synthesize(text: String): ShortArray? {
        if (text.isBlank()) {
            return ShortArray(0)
        }
        return nativeSynthesize(handle, text)
    }

    /**
     * Speech rate/speed (0.25 - 4.0, default 1.0).
     * The recorded voices narrow it to 0.5 - 2.0 and time-stretch with Sonic;
     * the formant voices apply it at the source and multiply it by
     * [acceleration].
     */
    var speed: Float = 1.0f
        set(value) {
            field = value.coerceIn(VoiceInfo.FORMANT_RANGE)
            nativeSetSpeed(handle, field)
        }

    /**
     * User pitch preference (0.25 - 4.0, default 1.0).
     * The recorded voices narrow it to 0.5 - 2.0 and use a formant-preserving
     * pitch shift that keeps the voice character.
     */
    var pitch: Float = 1.0f
        set(value) {
            field = value.coerceIn(VoiceInfo.FORMANT_RANGE)
            nativeSetUserPitch(handle, field)
        }

    /**
     * Volume level (0.0 - 1.0, default 1.0)
     */
    var volume: Float = 1.0f
        set(value) {
            field = value.coerceIn(0.0f, 1.0f)
            nativeSetVolume(handle, field)
        }

    /**
     * Volume boost (0-100, default 50, the level as it is): louder speech
     * for noisy places and the phone's earpiece, clean up to 75 and with
     * distortion above it; quieter below 50. [volume] still scales the result.
     */
    var volumeBoost: Int = SettingsRepository.DEFAULT_VOLUME_BOOST
        set(value) {
            field = value.coerceIn(0, 100)
            nativeSetVolumeBoost(handle, field)
        }

    /**
     * Voice tags (default off): a backquote and a short code in the text
     * itself changes the rate, the pitch or the voice to the end of the
     * utterance. Off, they are read as text.
     */
    var voiceTags: Boolean = false
        set(value) {
            field = value
            nativeSetVoiceTags(handle, field)
        }

    /**
     * Whose values an app's SSML may not change: with [rate] forced, a
     * `<prosody rate="...">` changes nothing, and so on. Voice tags are the
     * user's own and work regardless.
     */
    fun setForced(rate: Boolean, pitch: Boolean, volume: Boolean, language: Boolean) =
        nativeSetHostLocks(handle, rate, pitch, volume, language)

    /**
     * Inflection level of the formant voices (0.0 - 1.0, default 0.5):
     * 0.0 is a monotone, 0.5 the measured pitch movements, 1.0 twice those.
     * The recorded voices ignore it.
     */
    var inflectionLevel: Float = DEFAULT_INFLECTION_LEVEL
        set(value) {
            field = value.coerceIn(0.0f, 1.0f)
            nativeSetInflectionLevel(handle, field)
        }

    /**
     * Acceleration of the formant voices (0.5 - 3.0, default 1.0): a
     * multiplier on [speed], so the top of the rate slider reaches a higher
     * (or lower) rate. The recorded voices ignore it.
     */
    var acceleration: Float = DEFAULT_ACCELERATION
        set(value) {
            field = value.coerceIn(ACCELERATION_RANGE)
            nativeSetAcceleration(handle, field)
        }

    /**
     * Head size (0-100, default 50), after the voice-parameter model of a classic formant synthesizer: the
     * length of the vocal tract, 0 40 % longer (formants x0.71), 50
     * the voice as it is, 100 30 % shorter (formants x1.4). Every voice.
     */
    var headSize: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetHeadSize(handle, field)
        }

    /**
     * Breathiness (0-100, default 50): 0 a pressed, hard voice without
     * breath, 50 the voice as it is, 100 a whisper. Formant voices only.
     */
    var breathiness: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetBreathiness(handle, field)
        }

    /**
     * Roughness (0-100, default 50): the voice's jitter and shimmer, 0 none,
     * 50 the voice as it is, 100 eight times as much and, above 50, a rasp.
     * Formant voices only.
     */
    var roughness: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetRoughness(handle, field)
        }

    /**
     * Brightness (0-100, default 50): the tone, 0 dull, 50 the voice as it
     * is, 100 sharp (formant voices: the source emphasis; recorded voices: a
     * tilt around 1.5 kHz).
     */
    var brightness: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetBrightness(handle, field)
        }

    /**
     * Bass (0-100, default 50): a low shelf at 200 Hz, -12 dB at 0, the
     * sound exactly as it is at 50, +12 dB at 100. Every voice.
     */
    var bass: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetBass(handle, field)
        }

    /**
     * Midrange (0-100, default 50): a peak at 1 kHz (half of it at 500 Hz and
     * 2 kHz), -12 dB at 0, the sound exactly as it is at 50, +12 dB at 100.
     * Every voice.
     */
    var mid: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetMid(handle, field)
        }

    /**
     * Treble (0-100, default 50): a high shelf at 4 kHz, -12 dB at 0, the
     * sound exactly as it is at 50, +12 dB at 100. Every voice.
     */
    var treble: Int = DEFAULT_VOICE_QUALITY
        set(value) {
            field = value.coerceIn(VOICE_QUALITY_RANGE)
            nativeSetTreble(handle, field)
        }

    /**
     * Words per minute a voice speaks at speed 1.0 and acceleration 1.0
     * (0 for an unknown voice).
     */
    fun getNominalWpm(voiceId: String): Float = nativeGetNominalWpm(voiceId)

    /**
     * Get the audio sample rate (always 22050 Hz)
     */
    val sampleRate: Int
        get() = if (isInitialized()) nativeGetSampleRate(handle) else 22050

    /**
     * Stops the synthesis this engine is busy with, from any thread and
     * without waiting for it: [synthesize] and [synthesizeSpelled] then
     * return null and [synthesizeStreaming] [StreamResult.STOPPED]. A call
     * made while nothing is being synthesized stops nothing.
     */
    fun cancel() {
        nativeCancel(handle)
    }

    /**
     * Receives the audio of [synthesizeStreaming]: 16-bit little-endian mono
     * PCM at [sampleRate]. Returns false to stop the synthesis. Called on the
     * synthesizing thread with the engine held: it must not call this engine.
     */
    fun interface AudioSink {
        fun onAudio(audio: ByteArray): Boolean
    }

    enum class StreamResult { DONE, STOPPED, FAILED }

    /**
     * Synthesizes [text] ([spelled]: character by character) and hands the
     * audio to [sink] clause by clause, in pieces of at most [chunkMs], as
     * soon as each clause is rendered: the first sound of a long text does
     * not wait for the rest, and a stop ([cancel], or the sink returning
     * false) ends the work there.
     */
    fun synthesizeStreaming(text: String, spelled: Boolean, chunkMs: Int, sink: AudioSink): StreamResult {
        if (if (spelled) text.isEmpty() else text.isBlank()) return StreamResult.DONE
        return when (nativeSynthesizeStreaming(handle, text, chunkMs, spelled, sink)) {
            0 -> StreamResult.DONE
            1 -> StreamResult.STOPPED
            else -> StreamResult.FAILED
        }
    }

    /**
     * Get the number of available voices
     */
    fun getVoiceCount(): Int = nativeGetVoiceCount()

    /**
     * Get voice information by index, with the voice's names in the
     * languages it speaks ([VoiceInfo.names])
     * @param index Voice index (0 to voiceCount-1)
     * @return VoiceInfo or null if index is out of bounds (or the native
     *   side could not build it, which it logs)
     */
    fun getVoiceInfo(index: Int): VoiceInfo? = nativeGetVoiceInfo(index)

    /**
     * Get all available voices, each with its names in the languages it
     * speaks
     */
    fun getAllVoices(): List<VoiceInfo> = (0 until getVoiceCount()).mapNotNull { getVoiceInfo(it) }

    /**
     * Set the active voice for synthesis.
     * For derived voices (child, grandma, grandpa), this also applies the
     * appropriate pitch. The voice speaks the language chosen with
     * [setLanguage], or its native one when none was chosen.
     *
     * @param voiceId Voice ID ("zvonko", "josip", "djedo", "lika_velebit", ...);
     *   the ids of earlier versions ("djed", "pjevac", ...) are accepted and
     *   [currentVoiceId] then holds the renamed voice's id
     * @param assetManager Asset manager to load voice data
     * @return true if voice was set successfully
     */
    fun setVoice(voiceId: String, assetManager: AssetManager): Boolean = exclusive {
        Log.d(TAG, "Setting voice: $voiceId")
        val canonicalId = nativeSetVoice(handle, voiceId, assetManager)
        if (canonicalId != null) {
            currentVoiceId = canonicalId
            loadAllDictionaries(assetManager)
        }
        canonicalId != null
    }

    /**
     * Choose the language spoken from now on, independently of
     * the voice: "hr", "sr", "bs", "sl", "pl" or "es" (a tag such as "hr-HR", "hrv" or "srp"
     * is accepted too). It sticks across [setVoice] calls. Null goes back
     * to each voice's native language.
     *
     * @return false for a language Laprdus does not speak (nothing changes)
     */
    fun setLanguage(language: String?): Boolean = exclusive {
        val code = if (language == null) null else (Language.fromTag(language) ?: return@exclusive false)
        if (code == currentLanguage) return@exclusive true
        val ok = nativeSetLanguage(handle, code)
        if (ok) currentLanguage = code
        ok
    }

    /**
     * The language the engine speaks at the moment ("hr", "sr", "bs", "sl", "pl" or "es"):
     * the chosen one, else the loaded voice's native one.
     */
    val spokenLanguage: String
        get() = Language.fromTag(nativeGetLanguage(handle)) ?: Language.DEFAULT

    /**
     * Reload the bundled dictionaries and the user's on top of them, so an
     * edited user dictionary, or switching the user dictionaries on or off,
     * takes effect without reloading the voice.
     *
     * @return false when no voice is loaded yet (the next [setVoice] loads them)
     */
    fun reloadDictionaries(assetManager: AssetManager): Boolean = exclusive {
        if (!isInitialized()) return@exclusive false
        loadAllDictionaries(assetManager)
        true
    }

    /**
     * [reloadDictionaries] if the dictionaries are stale ([dictionariesStale]):
     * what a client calls when it starts, and when a dictionary is written.
     *
     * @return true when the dictionaries were read again
     */
    fun reloadDictionariesIfStale(assetManager: AssetManager): Boolean {
        if (!dictionariesStale) return false
        return exclusive {
            // Checked again under the lock: another thread may have read them
            if (!dictionariesStale) return@exclusive false
            loadAllDictionaries(assetManager)
            true
        }
    }

    /**
     * The bundled dictionaries from the assets, then the user's from
     * [userDictionaryDir] (none when [userDictionariesEnabled] is off), each
     * replacing what the engine had of them. The engine reads every kind
     * (pronunciation, spelling, emoji, accents) for every language and for
     * each language, and layers them itself: while a language is spoken its
     * own file comes before the file for every language, and the user's
     * entries before the bundled ones.
     */
    private fun loadAllDictionaries(assetManager: AssetManager) {
        // Taken before reading: a file written while they are read moves
        // the count past this, and the next check reads them again.
        dictionariesRead = currentDictionarySource()
        if (nativeLoadBundledDictionaries(handle, assetManager)) {
            Log.i(TAG, "Bundled dictionaries loaded")
        } else {
            Log.e(TAG, "Failed to load the bundled dictionaries from the assets")
        }

        val dir = userDictionaryDir
        if (dir == null || !userDictionariesEnabled) {
            nativeClearUserDictionaries(handle)
            return
        }
        // The report says what was read of the accent lexicon; the other
        // kinds are replacements the engine takes as they are.
        val report = nativeLoadUserDictionaries(handle, dir.path).orEmpty()
        Log.i(TAG, "User dictionaries loaded; accent lexicon: ${report.ifEmpty { "none" }}")
    }

    /**
     * Applies the saved settings that every utterance shares: everything but
     * the voice, the rate, the pitch and the volume, which each client sets
     * itself. The user dictionaries switch takes effect on the next
     * [setVoice] or [reloadDictionaries].
     */
    fun applySettings(settings: SettingsRepository.TTSSettings) = exclusive {
        // Every setter is a native call that waits for a synthesis in
        // progress (TalkBack's speech, on the service's engine): set only
        // what changed since the last call.
        val last = appliedSettings
        if (last == null || last.volumeBoost != settings.volumeBoost) volumeBoost = settings.volumeBoost
        if (last == null || last.emojiEnabled != settings.emojiEnabled) emojiEnabled = settings.emojiEnabled
        if (last == null || last.inflectionLevel != settings.inflectionLevel) inflectionLevel = settings.inflectionLevel
        if (last == null || last.acceleration != settings.acceleration) acceleration = settings.acceleration
        if (last == null || last.headSize != settings.headSize) headSize = settings.headSize
        if (last == null || last.breathiness != settings.breathiness) breathiness = settings.breathiness
        if (last == null || last.roughness != settings.roughness) roughness = settings.roughness
        if (last == null || last.brightness != settings.brightness) brightness = settings.brightness
        if (last == null || last.bass != settings.bass) bass = settings.bass
        if (last == null || last.mid != settings.mid) mid = settings.mid
        if (last == null || last.treble != settings.treble) treble = settings.treble
        if (last == null || last.sentencePause != settings.sentencePause) sentencePause = settings.sentencePause
        if (last == null || last.commaPause != settings.commaPause) commaPause = settings.commaPause
        if (last == null || last.newlinePause != settings.newlinePause) newlinePause = settings.newlinePause
        if (last == null || last.wordPause != settings.wordPause) wordPause = settings.wordPause
        if (last == null || last.numberMode != settings.numberMode) numberMode = settings.numberMode
        if (last == null || last.voiceTags != settings.voiceTags) voiceTags = settings.voiceTags
        if (last == null || last.forceSpeed != settings.forceSpeed || last.forcePitch != settings.forcePitch ||
            last.forceVolume != settings.forceVolume || last.forceLanguage != settings.forceLanguage
        ) {
            setForced(settings.forceSpeed, settings.forcePitch, settings.forceVolume, settings.forceLanguage)
        }
        if (last == null || last.spellingSpeed != settings.spellingSpeed) spellingSpeed = settings.spellingSpeed
        if (last == null || last.spellingMode != settings.spellingMode) {
            letterSounds = settings.spellingMode == SettingsRepository.SPELLING_MODE_SOUNDS
        }
        userDictionariesEnabled = settings.userDictionariesEnabled
        appliedSettings = settings
    }

    /**
     * Synthesize text in spelling mode (character by character)
     * Each character is converted to its pronunciation using the spelling dictionary.
     *
     * @param text UTF-8 text to spell
     * @return Array of 16-bit PCM samples at 22050 Hz, or null on error
     */
    fun synthesizeSpelled(text: String): ShortArray? {
        // Only an empty string is skipped: whitespace has spelling entries (" " -> "razmak")
        if (text.isEmpty()) {
            return ShortArray(0)
        }
        return nativeSynthesizeSpelled(handle, text)
    }

    // ==========================================================================
    // Emoji
    // ==========================================================================

    /**
     * Enable/disable emoji to text conversion
     * When enabled, emojis are converted to their text representations.
     * Disabled by default.
     */
    var emojiEnabled: Boolean
        set(value) {
            nativeSetEmojiEnabled(handle, value)
        }
        get() = nativeIsEmojiEnabled(handle)

    // ==========================================================================
    // Pause Settings
    // ==========================================================================

    /**
     * Pause duration after sentence-ending punctuation (. ! ?) in milliseconds
     * Range: 0-2000, default 100
     */
    var sentencePause: Int
        get() = nativeGetSentencePause(handle)
        set(value) {
            nativeSetSentencePause(handle, value.coerceIn(0, 2000))
        }

    /**
     * Pause duration after commas in milliseconds
     * Range: 0-2000, default 100
     */
    var commaPause: Int
        get() = nativeGetCommaPause(handle)
        set(value) {
            nativeSetCommaPause(handle, value.coerceIn(0, 2000))
        }

    /**
     * Pause duration for newlines in milliseconds
     * Range: 0-2000, default 100
     */
    var newlinePause: Int
        get() = nativeGetNewlinePause(handle)
        set(value) {
            nativeSetNewlinePause(handle, value.coerceIn(0, 2000))
        }

    /**
     * Pause between words in milliseconds
     * Range: 0-2000, default 0 (none)
     */
    var wordPause: Int
        get() = nativeGetWordPause(handle)
        set(value) {
            nativeSetWordPause(handle, value.coerceIn(0, 2000))
        }

    /**
     * Pause duration between spelled characters in milliseconds
     * Range: 0-2000, default 200
     */
    var spellingPause: Int
        get() = nativeGetSpellingPause(handle)
        set(value) {
            nativeSetSpellingPause(handle, value.coerceIn(0, 2000))
        }

    /**
     * Spelling cadence: lower values add longer pauses after each character.
     * 100 adds no extra pause. Characters keep the normal speech rate.
     * Range: 0-100, default 50
     */
    var spellingSpeed: Int
        get() = nativeGetSpellingSpeed(handle)
        set(value) {
            nativeSetSpellingSpeed(handle, value.coerceIn(0, 100))
        }

    /**
     * How letters are read when spelling: true the sound of each letter (the
     * default), false the letter names ("be", "ce", "de"). A language spelled
     * by the names alone (Polish, [languageSpellsBySound]) is read by the
     * names either way.
     */
    var letterSounds: Boolean
        get() = nativeGetLetterSounds(handle)
        set(value) {
            nativeSetLetterSounds(handle, value)
        }

    // ==========================================================================
    // Number Processing Mode
    // ==========================================================================

    /**
     * Number processing mode:
     * - NUMBER_MODE_WHOLE (0): "123" -> "sto dvadeset tri" (default)
     * - NUMBER_MODE_DIGIT (1): "123" -> "jedan dva tri"
     */
    var numberMode: Int
        get() = nativeGetNumberMode(handle)
        set(value) {
            nativeSetNumberMode(handle, value.coerceIn(NUMBER_MODE_WHOLE, NUMBER_MODE_DIGIT))
        }
}

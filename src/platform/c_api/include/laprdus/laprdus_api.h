// -*- coding: utf-8 -*-
// laprdus_api.h - Public C API for LaprdusTTS
// Croatian Text-to-Speech Engine

#ifndef LAPRDUS_API_H
#define LAPRDUS_API_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// =============================================================================
// Platform-specific export macros
// =============================================================================

#if defined(_WIN32) || defined(_WIN64)
    #ifdef LAPRDUS_EXPORTS
        #define LAPRDUS_API __declspec(dllexport)
    #else
        #define LAPRDUS_API __declspec(dllimport)
    #endif
    #define LAPRDUS_CALL __stdcall
#else
    #define LAPRDUS_API __attribute__((visibility("default")))
    #define LAPRDUS_CALL
#endif

// =============================================================================
// Opaque handle type
// =============================================================================

typedef struct LaprdusEngine* LaprdusHandle;
typedef struct LaprdusStream* LaprdusStreamHandle;

// =============================================================================
// Error codes
// =============================================================================

typedef enum LaprdusError {
    LAPRDUS_OK = 0,
    LAPRDUS_ERROR_INVALID_HANDLE = -1,
    LAPRDUS_ERROR_NOT_INITIALIZED = -2,
    LAPRDUS_ERROR_INVALID_PATH = -3,
    LAPRDUS_ERROR_LOAD_FAILED = -4,
    LAPRDUS_ERROR_SYNTHESIS_FAILED = -5,
    LAPRDUS_ERROR_OUT_OF_MEMORY = -6,
    LAPRDUS_ERROR_CANCELLED = -7,
    LAPRDUS_ERROR_INVALID_PARAMETER = -8,
    LAPRDUS_ERROR_DECRYPTION_FAILED = -9,
    LAPRDUS_ERROR_FILE_NOT_FOUND = -10,
    LAPRDUS_ERROR_INVALID_FORMAT = -11
} LaprdusError;

// =============================================================================
// Audio format info
// =============================================================================

typedef struct LaprdusAudioFormat {
    uint32_t sample_rate;       // Samples per second (typically 22050)
    uint16_t bits_per_sample;   // Bits per sample (typically 16)
    uint16_t channels;          // Number of channels (typically 1 = mono)
} LaprdusAudioFormat;

// =============================================================================
// Voice parameters
// =============================================================================

typedef struct LaprdusVoiceParams {
    float speed;    // Speech rate: 0.5 - 2.0, default 1.0
    float pitch;    // Base pitch: 0.5 - 2.0, default 1.0
    float volume;   // Volume: 0.0 - 1.0, default 1.0
} LaprdusVoiceParams;

// =============================================================================
// Voice information
// =============================================================================

typedef struct LaprdusVoiceInfo {
    const char* id;              // Internal ID, plain ASCII: "josip", "djedo", "lika_velebit"
    const char* display_name;    // Name in the native language: "Josip", "Đedo", "Dalmacija Klapa", "Stojan"
                                 // (in another language: laprdus_get_voice_name)
    const char* language_code;   // Native language: "hr-HR", "sr-RS" or "bs-BA" (see laprdus_voice_speaks)
    uint16_t language_lcid;      // Windows LCID of the native language: 0x041A, 0x081A or 0x141A
    const char* gender;          // "Male" or "Female"
    const char* age;             // "Child", "Adult", or "Senior"
    float base_pitch;            // Base pitch multiplier (1.0 for normal)
    const char* base_voice_id;   // Base voice ID for derived voices (NULL if physical)
    const char* data_filename;   // Phoneme data file (NULL for formant voices, which need none)
} LaprdusVoiceInfo;

// =============================================================================
// Language information
// =============================================================================

typedef struct LaprdusLanguageInfo {
    const char* code;            // "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL", "es-419"
    const char* short_code;      // "hr", "sr", "bs", "sl", "pl", "es"
    uint16_t lcid;               // Windows LCID: 0x041A, 0x081A, 0x141A, 0x0424, 0x0415, 0x580A
    const char* english_name;    // "Croatian", "Serbian", "Bosnian", "Slovenian", "Polish", "Spanish"
    const char* native_name;     // "Hrvatski", "Srpski", "Bosanski", "Slovenščina", "Polski", "Español"
} LaprdusLanguageInfo;

// =============================================================================
// Lifecycle Functions
// =============================================================================

/**
 * Create a new TTS engine instance.
 * @return Handle to the engine, or NULL on failure.
 */
LAPRDUS_API LaprdusHandle LAPRDUS_CALL laprdus_create(void);

/**
 * Destroy an engine instance and free all resources.
 * @param handle Engine handle to destroy.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_destroy(LaprdusHandle handle);

/**
 * Initialize the engine from a packed phoneme data file. No voice of the
 * registry is in use then: the recordings speak every language, at their own
 * pitch times laprdus_set_pitch(), until laprdus_set_voice() chooses one.
 * @param handle Engine handle.
 * @param phoneme_data_path Path to the phonemes.bin file.
 * @param decryption_key Optional decryption key (NULL if not encrypted).
 * @param key_size Size of decryption key in bytes (0 if not encrypted).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_init_from_file(
    LaprdusHandle handle,
    const char* phoneme_data_path,
    const uint8_t* decryption_key,
    size_t key_size
);

/**
 * Initialize the engine from a memory buffer (for embedded resources).
 * @param handle Engine handle.
 * @param data Pointer to packed phoneme data.
 * @param data_size Size of data in bytes.
 * @param decryption_key Optional decryption key (NULL if not encrypted).
 * @param key_size Size of decryption key in bytes (0 if not encrypted).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_init_from_memory(
    LaprdusHandle handle,
    const uint8_t* data,
    size_t data_size,
    const uint8_t* decryption_key,
    size_t key_size
);

/**
 * Initialize from individual WAV files in a directory (development mode).
 * @param handle Engine handle.
 * @param phoneme_dir Path to directory containing PHONEME_*.wav files.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_init_from_directory(
    LaprdusHandle handle,
    const char* phoneme_dir
);

/**
 * Check if the engine is initialized and ready for synthesis.
 * @param handle Engine handle.
 * @return Non-zero if initialized, zero otherwise.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_is_initialized(LaprdusHandle handle);

// =============================================================================
// Voice Configuration
// =============================================================================

/**
 * Set voice parameters.
 *
 * Sets the speed, pitch and volume of the structure, and every other
 * parameter back to its default, with one exception: the pauses after a
 * sentence, a comma and a new line and between words stay as they were set
 * (see laprdus_set_sentence_pause, laprdus_set_comma_pause,
 * laprdus_set_newline_pause and laprdus_set_word_pause), and the getters of
 * those pauses go on answering them. The spelling pause goes back to its default.
 * The pitch is the one the voice in use speaks with, as laprdus_get_voice_params()
 * answers it. Another voice has its own times the last laprdus_set_pitch(), so
 * a pitch meant for every voice goes there.
 * @param handle Engine handle.
 * @param params Pointer to voice parameters structure.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_voice_params(
    LaprdusHandle handle,
    const LaprdusVoiceParams* params
);

/**
 * Get current voice parameters.
 * @param handle Engine handle.
 * @param out_params Pointer to structure to receive parameters.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_get_voice_params(
    LaprdusHandle handle,
    LaprdusVoiceParams* out_params
);

/**
 * Set speech speed.
 * Recorded voices accept 0.5 - 4.0, formant voices 0.25 - 4.0. It is
 * multiplied by the acceleration (laprdus_set_acceleration).
 * @param handle Engine handle.
 * @param speed Speed factor (default 1.0).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_speed(
    LaprdusHandle handle,
    float speed
);

/**
 * Get the speech speed (see laprdus_set_speed). After
 * laprdus_load_user_config() it is the user's own rate, which a host scales
 * by the rate it asks for (the host's normal rate keeps it as it is).
 * @param handle Engine handle.
 * @return Speed factor (1.0 for an invalid handle).
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_get_speed(LaprdusHandle handle);

/**
 * Set voice character pitch (shifts formants).
 * Use this for derived voices (child, grandma, grandpa).
 * Note: This causes chipmunk effect - changes voice character.
 * For user pitch preference, use laprdus_set_user_pitch instead.
 * @param handle Engine handle.
 * @param pitch Pitch factor (0.25 - 4.0, default 1.0).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_pitch(
    LaprdusHandle handle,
    float pitch
);

/**
 * Set user pitch preference (preserves formants).
 * Use this for user-controlled pitch adjustment.
 * Note: This does NOT cause chipmunk effect - preserves voice character.
 * For voice character changes, use laprdus_set_pitch instead.
 * Recorded voices accept 0.5 - 2.0, formant voices 0.25 - 4.0.
 * @param handle Engine handle.
 * @param pitch Pitch factor (default 1.0).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_user_pitch(
    LaprdusHandle handle,
    float pitch
);

/**
 * Get the user pitch preference (see laprdus_set_user_pitch). After
 * laprdus_load_user_config() it is the user's own pitch, which a host
 * scales by the pitch it asks for.
 * @param handle Engine handle.
 * @return Pitch factor (1.0 for an invalid handle).
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_get_user_pitch(LaprdusHandle handle);

/**
 * Set volume.
 * @param handle Engine handle.
 * @param volume Volume level (0.0 - 1.0, default 1.0).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_volume(
    LaprdusHandle handle,
    float volume
);

/**
 * Set the volume boost of every voice: louder or quieter speech. 50, the
 * default, leaves the level as it is. Below it the speech gets quieter, to
 * -12 dB at 0. Above it the speech is driven through a gain and a peak
 * limiter: up to 75 it gets louder without distortion (about 6 dB on the
 * formant voices, 1 dB on the recorded ones, which are at full scale
 * already), for a phone's earpiece in traffic or a quiet laptop speaker; from
 * there to 100 it goes on getting louder by 7 to 8 dB, and distorts. The volume
 * (laprdus_set_volume) still scales the result, so a host's volume
 * control keeps working.
 * Until 2026-12-31 this was a switch of 0 and 1; 1 sounded as 75 does.
 * @param handle Engine handle.
 * @param value Volume boost (0 to 100, default 50; clamped).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_volume_boost(
    LaprdusHandle handle,
    int value
);

/**
 * Get the volume boost (see laprdus_set_volume_boost).
 * @param handle Engine handle.
 * @return Volume boost, 0 to 100 (50 for an invalid handle).
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_get_volume_boost(LaprdusHandle handle);

/**
 * Switch the voice tags in the text on or off (off by default): a backquote
 * and a short code, after the annotations of Eloquence, such as `vs75 (the
 * rate), `vb60 (the pitch), `v2 (the voice), `p500 (a pause of 500 ms). The
 * numbers are positions of the Laprdus sliders, 0-100 with 50 as normal. What
 * a tag sets holds to the end of the utterance. The tags are listed in
 * docs/laprdus.md. Off, they are read out as any other text.
 * @param handle Engine handle.
 * @param enabled 1 to follow the tags, 0 to read them out.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_voice_tags(
    LaprdusHandle handle,
    int enabled
);

/**
 * Get the switch of the voice tags (see laprdus_set_voice_tags).
 * @param handle Engine handle.
 * @return 1 when the tags are followed, 0 when not or for an invalid handle.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_get_voice_tags(LaprdusHandle handle);

/**
 * Choose which values of an application's SSML the user's settings overrule
 * (the "Force" switches of a settings screen): with one locked, <prosody
 * rate="..."> and the like change nothing. Voice tags still do, since the
 * user switched those on. laprdus_load_user_config() sets the first three from
 * settings.json.
 * @param handle Engine handle.
 * @param rate, pitch, volume 1 to ignore those attributes of <prosody>.
 * @param language 1 to ignore xml:lang: the host has chosen the language.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_host_locks(
    LaprdusHandle handle,
    int rate,
    int pitch,
    int volume,
    int language
);

/**
 * Tell the engine that the host plays a silence of its own now, between the
 * last text and one that goes on the same utterance (LAPRDUS_TEXT_CONTINUES),
 * so that the user's pause between words is not added to it. Call it on the
 * thread that synthesizes.
 * @param handle Engine handle.
 * @param length_ms A negative number for a silence that is as long as it has
 *        to be, as a <break> of SSML is. Otherwise its length: a longer pause
 *        between words is still kept, and the next text begins with what is
 *        missing.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_note_host_pause(
    LaprdusHandle handle,
    int32_t length_ms
);

/**
 * Set the inflection level of every voice (on the singing presets it sets
 * the depth of the vibrato, 0 switches it off): how large the pitch
 * movements are. 0.0 is a monotone, 0.5 (the default) the movements as
 * measured on real speech, 1.0 twice those movements.
 * @param handle Engine handle.
 * @param level Inflection level (0.0 - 1.0, default 0.5).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_inflection_level(
    LaprdusHandle handle,
    float level
);

/**
 * Get the inflection level (see laprdus_set_inflection_level).
 * @param handle Engine handle.
 * @return Inflection level, or 0.5 for an invalid handle.
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_get_inflection_level(LaprdusHandle handle);

/**
 * Voice quality, four settings of 0-100 after the voice-parameter model of
 * a classic formant synthesizer; 50 (the default of each) is the voice as its tables define
 * it. Head size is the length of the vocal tract, for every voice: every
 * formant is multiplied by 0.71 at 0 (a longer tract, a deeper voice) and by
 * 1.4 at 100 (a shorter tract, a higher voice). Breathiness runs from a
 * pressed, hard voice at 0 to a whisper at 100 (no voicing, only breath
 * through the vocal tract); roughness scales the jitter
 * and shimmer (0 none, 100 eight times) and, above 50, adds diplophonia,
 * every second glottal period shorter and weaker (formant voices).
 * Brightness is the tone, for every voice: a tilt of the whole output
 * (0 the top folded away from an 800 Hz pivot, which also softens s and š,
 * 100 the top above 1.5 kHz tripled), and for the formant voices the source emphasis too (0 the bare
 * pulse, 100 the sharpest). Out-of-range values are clamped.
 * @param handle Engine handle.
 * @param value Setting (0 - 100, default 50).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_head_size(LaprdusHandle handle, int value);
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_breathiness(LaprdusHandle handle, int value);
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_roughness(LaprdusHandle handle, int value);
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_brightness(LaprdusHandle handle, int value);

/**
 * Get a voice quality setting (see laprdus_set_head_size).
 * @param handle Engine handle.
 * @return The setting (0 - 100), or 50 for an invalid handle.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_get_head_size(LaprdusHandle handle);
LAPRDUS_API int LAPRDUS_CALL laprdus_get_breathiness(LaprdusHandle handle);
LAPRDUS_API int LAPRDUS_CALL laprdus_get_roughness(LaprdusHandle handle);
LAPRDUS_API int LAPRDUS_CALL laprdus_get_brightness(LaprdusHandle handle);

/**
 * Bass, midrange and treble of every voice, 0-100 (bass and treble since
 * 2026-12-01, midrange since 2026-12-02): a shelf below 200 Hz (bass), a peak
 * at 1 kHz, half of it at 500 Hz and 2 kHz (midrange), and a shelf above
 * 4 kHz (treble), from -12 dB at 0 to +12 dB at 100; 50 (the default of each)
 * leaves the sound exactly as it is. The output's limiter holds what they
 * raise. Out-of-range values are clamped.
 * @param handle Engine handle.
 * @param value Setting (0 - 100, default 50).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_bass(LaprdusHandle handle, int value);
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_mid(LaprdusHandle handle, int value);
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_treble(LaprdusHandle handle, int value);

/**
 * Get the bass, the midrange or the treble (see laprdus_set_bass).
 * @param handle Engine handle.
 * @return The setting (0 - 100), or 50 for an invalid handle.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_get_bass(LaprdusHandle handle);
LAPRDUS_API int LAPRDUS_CALL laprdus_get_mid(LaprdusHandle handle);
LAPRDUS_API int LAPRDUS_CALL laprdus_get_treble(LaprdusHandle handle);

/**
 * Set the acceleration of every voice: a multiplier applied to the speech
 * speed, so the top of a host's rate range reaches a higher (or lower)
 * rate. 1.0 (the default) leaves the speed alone; 2.0 doubles it. The
 * product of speed and acceleration is limited to 0.25 - 8.0 (the recorded
 * voices stop at 4.0).
 * @param handle Engine handle.
 * @param acceleration Rate multiplier (0.5 - 3.0, default 1.0).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_acceleration(
    LaprdusHandle handle,
    float acceleration
);

/**
 * Get the acceleration (see laprdus_set_acceleration).
 * @param handle Engine handle.
 * @return Acceleration, or 1.0 for an invalid handle.
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_get_acceleration(LaprdusHandle handle);

/**
 * Words per minute a voice speaks at speed 1.0 and acceleration 1.0, so a
 * user interface can show rate limits in words per minute
 * (nominal_wpm * speed * acceleration). Measured on running text.
 * @param voice_id Voice ID ("zvonko", "josip", ...), or NULL for the
 *                 reference formant voice.
 * @return Words per minute, or 0.0 for an unknown voice.
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_get_nominal_wpm(const char* voice_id);

// =============================================================================
// Voice Selection
// =============================================================================

/**
 * Get the number of available voices.
 * @return Number of voices.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_voice_count(void);

/**
 * Get voice information by index.
 * @param index Voice index (0 to count-1).
 * @param out_info Pointer to receive voice information.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_get_voice_info(
    uint32_t index,
    LaprdusVoiceInfo* out_info
);

/**
 * Get voice information by ID.
 * @param voice_id Voice ID string (e.g., "josip").
 * @param out_info Pointer to receive voice information.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_get_voice_info_by_id(
    const char* voice_id,
    LaprdusVoiceInfo* out_info
);

/**
 * Set the active voice for synthesis.
 * For physical voices, this loads the voice's phoneme data.
 * For derived voices, this loads the base voice's data and applies pitch offset.
 * @param handle Engine handle.
 * @param voice_id Voice ID to activate.
 * @param data_directory Directory containing voice .bin files.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_voice(
    LaprdusHandle handle,
    const char* voice_id,
    const char* data_directory
);

/**
 * Get the currently active voice ID (the canonical id, even when the voice
 * was set by one of the ids of earlier versions).
 * @param handle Engine handle.
 * @return Voice ID string, or NULL if no voice is set.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_current_voice(LaprdusHandle handle);

/**
 * Id of the default voice of every language and platform: "zvonko".
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_default_voice(void);

/**
 * The name of a voice in a language: the formant voices have one in each
 * ("Krešimir" is stojan in Croatian, "Mateo" zvonko in Spanish), every
 * other voice has its display name in each language it speaks.
 * @param voice_id Voice ID (ids of earlier versions are accepted).
 * @param language Language tag or name, as laprdus_set_language() takes it;
 *        NULL or "" gives the name in the voice's native language
 *        (LaprdusVoiceInfo.display_name).
 * @return Static UTF-8 string, valid for the life of the program; NULL for
 *         an unknown voice or language, or a language the voice does not
 *         speak.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_voice_name(
    const char* voice_id,
    const char* language
);

/**
 * Whether a voice speaks a language. The formant voices speak every language,
 * the singing presets every one but Spanish; Josip, Detence, Baba and Đedo
 * speak Croatian, Serbian and Bosnian.
 * @param voice_id Voice ID (ids of earlier versions are accepted).
 * @param language Language tag or name, as laprdus_set_language() takes it.
 * @return 1 if it does, 0 if it does not, LAPRDUS_ERROR_INVALID_PARAMETER for
 *         NULL or an unknown voice or language.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_voice_speaks(
    const char* voice_id,
    const char* language
);

/**
 * The voice that speaks now: the current voice, or, in a language it does
 * not speak (a recorded voice in Slovenian), the default voice that speaks
 * for it. laprdus_get_current_voice() still returns the current voice, which
 * speaks again as soon as a language it speaks is set.
 * @param handle Engine handle.
 * @return Voice ID string, or NULL if no voice is set.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_speaking_voice(LaprdusHandle handle);

// =============================================================================
// Language Selection
// =============================================================================
//
// The language chooses the text front end (letter-to-sound rules, accent
// lexicon, letter names) and the number words (tisuća / hiljada / tisoč); the
// voice chooses the sound. A voice speaks its native language
// (LaprdusVoiceInfo.language_code) until laprdus_set_language() asks for
// another; the chosen language then stays across laprdus_set_voice() calls.
// A voice speaks the languages laprdus_voice_speaks() names; in another one
// (a recorded voice in Slovenian) the default voice speaks for it until a
// language it speaks is set again (laprdus_get_speaking_voice()). Recordings
// loaded without a voice ID (laprdus_init_from_file() and the like) speak
// every language but Spanish, which Zvonko speaks for them.
//
// Spanish is one profile, Latin American (es-419): every tag of Spanish
// ("es", "es-MX", "es-PA", "es-ES") chooses it, with no difference in sound.

/**
 * Number of languages (6: Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish).
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_language_count(void);

/**
 * Information about a language by index (0 = Croatian, 1 = Serbian,
 * 2 = Bosnian, 3 = Slovenian, 4 = Polish, 5 = Spanish).
 * @param index Language index (0 to count-1).
 * @param out_info Pointer to receive the language information.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_get_language_info(
    uint32_t index,
    LaprdusLanguageInfo* out_info
);

/**
 * Set the language spoken by the current voice and by every voice set
 * after it. A voice that does not speak it keeps its place, and the default
 * voice speaks for it until a language it speaks is set.
 * @param handle Engine handle.
 * @param language Language tag or name, in any case: "hr", "hr-HR",
 *        "hr_HR", "hrv", "sr", "sr-Latn-RS", "srp", "bs", "bs-BA", "bos",
 *        "sl", "sl-SI", "slv", "pl", "pl-PL", "pol", "es", "es-419", "spa",
 *        "Croatian", "hrvatski", "Slovenian", "slovenščina", "Polish", "polski",
 *        "Spanish", ... NULL or "" returns to the voice's
 *        native language, now and after every later voice change.
 * @return LAPRDUS_OK, or LAPRDUS_ERROR_INVALID_PARAMETER for an unknown tag.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_language(
    LaprdusHandle handle,
    const char* language
);

/**
 * Language spoken at the moment, as "hr-HR", "sr-RS", "bs-BA", "sl-SI",
 * "pl-PL", "es-419", "en-US", "en-GB" or "en-AU".
 * @param handle Engine handle.
 * @return Language code, or NULL for an invalid handle.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_language(LaprdusHandle handle);

/**
 * Whether the letters of a language may be spelled by their sounds: 1 for
 * Croatian, Serbian, Bosnian and Slovenian, whose spelling is phonemic; 0 for
 * Polish, Spanish and English, which are spelled by the names of their letters
 * in both spelling modes.
 * A settings screen hides its "letters by their sounds" switch while such a
 * language is the one chosen. Needs no handle.
 * @param language A language tag or name, as laprdus_set_language() takes it.
 * @return 1 or 0, or LAPRDUS_ERROR_INVALID_PARAMETER for NULL or an unknown tag.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_language_spells_by_sound(const char* language);

/**
 * The language a host's tag means, where English without a region is the
 * user's own choice among the three English accents: "en-US" (General
 * American), "en-GB" (Standard Southern British) and "en-AU" (General
 * Australian) are three languages here. English with a region is the accent
 * of that region, or the reference accent nearest to it ("en-NZ" is "en-AU",
 * "en-IE" "en-GB", "en-CA" "en-US": a choice of the engine's, not a claim
 * about those accents); English alone ("en", "eng", "English", "en-001") is
 * chosen_english when that names an English accent, else the accent of
 * system_region when it is "US", "GB" or "AU", else "en-US". Every other tag
 * is what laprdus_set_language() makes of it. Needs no handle.
 * @param language A language tag or name, as laprdus_set_language() takes it.
 * @param chosen_english The English the user chose in the settings ("en-GB"),
 *        or NULL.
 * @param system_region The region of the system ("AU"), or NULL.
 * @return The language's code (static, UTF-8), which laprdus_set_language()
 *         takes, or NULL for NULL or an unknown tag.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_resolve_language(
    const char* language,
    const char* chosen_english,
    const char* system_region
);

/**
 * The code in the names of a language's dictionary files: "sl" for
 * user_sl.json, emoji_sl.json and accents_sl.json. The three English accents
 * share one set of files, "en" (user_en.json), so a dictionary editor lists
 * English once; an accent entry may still name one accent by its short code
 * ("en_gb"). Needs no handle.
 * @param language A language tag or name, as laprdus_set_language() takes it.
 * @return The code (static, UTF-8), or NULL for NULL or an unknown tag.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_dictionary_code(const char* language);

// =============================================================================
// Synthesis Functions
// =============================================================================

/**
 * Synthesize text to audio.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to synthesize.
 * @param out_samples Pointer to receive allocated audio sample buffer.
 *                    Caller must free with laprdus_free_buffer().
 * @param out_format Pointer to receive audio format information.
 * @return Number of samples on success, negative error code on failure.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize(
    LaprdusHandle handle,
    const char* text,
    int16_t** out_samples,
    LaprdusAudioFormat* out_format
);

/**
 * Synthesize text to a caller-provided buffer.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to synthesize.
 * @param buffer Pre-allocated buffer for audio samples.
 * @param buffer_size Size of buffer in samples.
 * @param out_format Pointer to receive audio format information.
 * @return Number of samples written on success, negative error code on failure.
 *         If buffer is too small, returns required size as positive number
 *         and sets *out_format but doesn't write audio.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize_to_buffer(
    LaprdusHandle handle,
    const char* text,
    int16_t* buffer,
    size_t buffer_size,
    LaprdusAudioFormat* out_format
);

/**
 * Free a buffer allocated by laprdus_synthesize().
 * @param buffer Buffer to free.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_free_buffer(int16_t* buffer);

/**
 * Stop the synthesis the handle is busy with. This is the one function that
 * may be called from another thread while the handle's own thread is inside
 * a synthesis call: that call then returns LAPRDUS_ERROR_CANCELLED at its
 * next check (between clauses, spelled characters and about every second of
 * rendered sound). Every synthesis call starts with the request cleared, so
 * a call made before the synthesis begins stops nothing; the caller has to
 * remember such a stop itself.
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_cancel(LaprdusHandle handle);

/**
 * Receives the audio of laprdus_synthesize_streaming().
 * @param samples 16-bit mono samples at the default format's rate; valid
 *                during the call only.
 * @param count Number of samples.
 * @param user_data The pointer given to laprdus_synthesize_streaming().
 * @return 0 to go on, non-zero to stop the synthesis.
 */
typedef int (LAPRDUS_CALL *LaprdusAudioCallback)(const int16_t* samples, size_t count, void* user_data);

/**
 * Synthesize text and hand the audio over clause by clause, as soon as each
 * clause is rendered, so the first sound of a long text does not wait for
 * the rest. The callback is called on the calling thread.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to synthesize.
 * @param chunk_ms Length of the pieces handed over, in milliseconds; 0 hands
 *                 every clause over whole.
 * @param callback Receives the audio; a non-zero result stops the synthesis.
 * @param user_data Passed to the callback.
 * @return Number of samples handed over on success, LAPRDUS_ERROR_CANCELLED
 *         when the callback or laprdus_cancel() stopped it, another negative
 *         error code on failure.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize_streaming(
    LaprdusHandle handle,
    const char* text,
    uint32_t chunk_ms,
    LaprdusAudioCallback callback,
    void* user_data
);

/**
 * What a text is, for laprdus_synthesize_streaming_ex(). The functions without
 * flags take a text as LAPRDUS_TEXT_AUTO.
 */
typedef enum LaprdusTextFlags {
    /** SSML when the text is a whole <speak> document, else plain text. */
    LAPRDUS_TEXT_AUTO = 0,
    /** Plain text whatever it looks like: a screen reader's text, which may be
     *  the source of a document the user is reading. */
    LAPRDUS_TEXT_PLAIN = 1,
    /** SSML, whole or not, wrapped by the host around the user's text: a line
     *  break in it is the text's own. */
    LAPRDUS_TEXT_SSML = 2,
    /** With one of the others: the text goes on the utterance of the call
     *  before it, so what its voice tags have set still holds. */
    LAPRDUS_TEXT_CONTINUES = 4
} LaprdusTextFlags;

/**
 * laprdus_synthesize_streaming() for a host that knows what its text is.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to synthesize.
 * @param flags LaprdusTextFlags, combined with |.
 * @param chunk_ms Length of the pieces handed over, in milliseconds; 0 hands
 *                 every clause over whole.
 * @param callback Receives the audio; a non-zero result stops the synthesis.
 * @param user_data Passed to the callback.
 * @return As laprdus_synthesize_streaming().
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize_streaming_ex(
    LaprdusHandle handle,
    const char* text,
    uint32_t flags,
    uint32_t chunk_ms,
    LaprdusAudioCallback callback,
    void* user_data
);

// =============================================================================
// Streaming Synthesis
// =============================================================================

/**
 * Begin streaming synthesis of text.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to synthesize.
 * @return Stream handle, or NULL on failure.
 */
LAPRDUS_API LaprdusStreamHandle LAPRDUS_CALL laprdus_stream_begin(
    LaprdusHandle handle,
    const char* text
);

/**
 * Read the next chunk of audio from a stream.
 * @param stream Stream handle.
 * @param buffer Buffer to receive audio samples.
 * @param max_samples Maximum number of samples to read.
 * @return Number of samples read, 0 if complete, negative on error.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_stream_read(
    LaprdusStreamHandle stream,
    int16_t* buffer,
    size_t max_samples
);

/**
 * Get the progress of a streaming synthesis (0.0 to 1.0).
 * @param stream Stream handle.
 * @return Progress as a float between 0.0 and 1.0.
 */
LAPRDUS_API float LAPRDUS_CALL laprdus_stream_progress(LaprdusStreamHandle stream);

/**
 * Check if a stream has completed.
 * @param stream Stream handle.
 * @return Non-zero if complete, zero otherwise.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_stream_is_complete(LaprdusStreamHandle stream);

/**
 * Destroy a stream handle.
 * @param stream Stream handle to destroy.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_stream_destroy(LaprdusStreamHandle stream);

// =============================================================================
// Utility Functions
// =============================================================================

/**
 * Get the last error message for an engine.
 * @param handle Engine handle.
 * @return Error message string (do not free). It stays valid until the engine has another
 *         message and this function is called again, or until the engine is destroyed.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_error_message(LaprdusHandle handle);

/**
 * Get the library version string.
 * @return Version string in format "major.minor.patch".
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_version(void);

/**
 * Get the default audio format.
 * @param out_format Pointer to receive format information.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_get_default_format(LaprdusAudioFormat* out_format);

/**
 * Convert an error code to a human-readable string.
 * @param error Error code.
 * @return String description of the error.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_error_to_string(LaprdusError error);

// =============================================================================
// Dictionaries in layers
// =============================================================================
//
// Every kind of dictionary (pronunciation, spelling, emoji; the user's accent
// lexicon too) has a file for every language and may have one for each
// language next to it, named after it with the language's short code:
// internal.json and internal_sl.json, user.json and user_hr.json,
// accents.json and accents_sl.json (since 2026-12-01). While a language is
// spoken its own file's entries come before those for every language, and
// the user's before the bundled ones: a pronunciation entry of the user's
// wins over a bundled one for the same text. The bundled files are
// internal.json (dictionary.json in an installation of an earlier
// version), spelling.json and emoji.json; the user's are user.json,
// spelling.json, emoji.json and accents.json in the configuration
// directory (laprdus_get_config_directory).

/**
 * Load every bundled dictionary of a directory: internal.json (or
 * dictionary.json), spelling.json and emoji.json, each with the files of
 * single languages next to it (internal_sl.json, emoji_sl.json). Replaces
 * the bundled entries; the user's stay.
 * @param handle Engine handle.
 * @param directory The directory of the files.
 * @return LAPRDUS_OK, or LAPRDUS_ERROR_LOAD_FAILED when one of the three is
 *         missing (the others are loaded all the same).
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_bundled_dictionaries(
    LaprdusHandle handle,
    const char* directory
);

/**
 * Load the user's dictionaries of a directory: user.json, spelling.json,
 * emoji.json and accents.json, each with the files of single languages
 * (user_sl.json, accents_hr.json). They replace the user's entries loaded
 * before; a file that is missing is no entries. What was read of the accent
 * lexicon: laprdus_get_accent_lexicon_report(). A pronunciation, spelling or
 * emoji file that a hand edit left short of JSON keeps every entry that can
 * be read: laprdus_get_user_dictionary_report(). Whether the user switched
 * the dictionaries off is the host's to check (settings.json's
 * dictionaries.user_enabled; laprdus_load_user_config() checks it).
 * @param handle Engine handle.
 * @param directory The directory, or NULL for the configuration directory.
 * @return LAPRDUS_OK, or LAPRDUS_ERROR_INVALID_PATH without a directory.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_user_dictionaries(
    LaprdusHandle handle,
    const char* directory
);

/**
 * Remove the user's dictionaries of every kind and language, the accent
 * lexicon too: the bundled ones alone are used.
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_clear_user_dictionaries(LaprdusHandle handle);

/**
 * The user's pronunciation, spelling and emoji files of the last load that
 * were not JSON, each with what the parser stopped at and how many of its
 * entries were read, for example
 * "user.json: expected `,` or `]` at line 7 column 9; 12 of 13 entries read";
 * several files are joined by "; ". Such a file keeps every entry that is a
 * JSON object by itself; a missing quote or brace costs its entry and not the
 * entries after it. A file whose only departures from JSON are trailing
 * commas and comments (// to the end of the line, and slash-star comments)
 * is read whole and is not named. The accent lexicon has its own report,
 * laprdus_get_accent_lexicon_report().
 * @param handle Engine handle.
 * @return A string valid until the next load; "" when every file was read
 *         whole, or nothing was loaded.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_user_dictionary_report(LaprdusHandle handle);

// =============================================================================
// Dictionary Functions
// =============================================================================

/**
 * Load the bundled pronunciation dictionary from a JSON file, with the files
 * of single languages next to it (internal_sl.json next to internal.json);
 * replaces the bundled entries.
 * Dictionary entries replace text before phoneme mapping.
 * @param handle Engine handle.
 * @param dictionary_path Path to the dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Load the bundled pronunciation dictionary from memory; it replaces the
 * bundled entries, those of single languages too.
 * @param handle Engine handle.
 * @param json_content JSON content as a string.
 * @param length Length of the content (0 for null-terminated).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_dictionary_from_memory(
    LaprdusHandle handle,
    const char* json_content,
    size_t length
);

/**
 * Append pronunciation dictionary entries from a JSON file to the bundled
 * entries for every language (after them; the user's dictionaries of
 * laprdus_load_user_dictionaries come before them).
 * Keeps existing entries and adds new ones from the file.
 * The bundled entries for every language do not reach Spanish, so these do not
 * either; a user's dictionary for every language does.
 * @param handle Engine handle.
 * @param dictionary_path Path to the dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_append_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Clear all entries from the pronunciation dictionary (bundled and the user's).
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_clear_dictionary(LaprdusHandle handle);

// =============================================================================
// Spelling Dictionary Functions (for character-by-character pronunciation)
// =============================================================================

/**
 * Load the bundled spelling dictionary from a JSON file, with the files of
 * single languages next to it (spelling_sl.json; replaces every entry, the
 * user's too). It names digits, punctuation and symbols for
 * spelling mode ("." -> "točka"); the letters of the alphabet are named by
 * the engine itself, in the language spoken (laprdus_set_language; "b" -> "be", Serbian
 * "š" -> "ša"), or spelled by their sounds (laprdus_set_spelling_mode).
 * @param handle Engine handle.
 * @param dictionary_path Path to the spelling dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_spelling_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Load a spelling dictionary from memory.
 * @param handle Engine handle.
 * @param json_content JSON content as a string.
 * @param length Length of the content (0 for null-terminated).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_spelling_dictionary_from_memory(
    LaprdusHandle handle,
    const char* json_content,
    size_t length
);

/**
 * Append the user's spelling dictionary from a JSON file. The user's entries
 * win over the bundled ones and over the built-in letter names; when letters
 * are spelled by their sounds, an entry that is merely a letter's name
 * ("be", "jot") gives way to the sound, any other entry is spoken as written.
 * Keeps existing entries and adds new ones from the file.
 * @param handle Engine handle.
 * @param dictionary_path Path to the spelling dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_append_spelling_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Add one spelling entry of the user's (replaces the user's existing entry
 * for the character). Same standing as the entries of
 * laprdus_append_spelling_dictionary.
 * @param handle Engine handle.
 * @param character UTF-8 character.
 * @param pronunciation UTF-8 text spoken for it when spelling.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_add_spelling_entry(
    LaprdusHandle handle,
    const char* character,
    const char* pronunciation
);

/**
 * Clear all entries from the spelling dictionary (bundled and the user's).
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_clear_spelling_dictionary(LaprdusHandle handle);

/**
 * Synthesize text in spelling mode (character by character): letters by
 * their names or sounds (laprdus_set_spelling_mode), other characters by
 * the spelling dictionary, at the spelling speed (laprdus_set_spelling_speed)
 * with a pause after each character, including the last. Speech rate is unchanged.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to spell.
 * @param out_samples Pointer to receive allocated audio sample buffer.
 *                    Caller must free with laprdus_free_buffer().
 * @param out_format Pointer to receive audio format information.
 * @return Number of samples on success, negative error code on failure.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize_spelled(
    LaprdusHandle handle,
    const char* text,
    int16_t** out_samples,
    LaprdusAudioFormat* out_format
);

/**
 * Spell text as laprdus_synthesize_spelled() does, with a choice about the
 * silence after the last character. That silence (the spelling pause plus
 * the spelling speed's share of the character's duration) is what keeps
 * spelled characters apart; a host that times what follows a spelled
 * character itself leaves it out and adds the reported length only when
 * another character or ordinary speech follows. NVDA's delayed character
 * descriptions put their own pause between a character and its description:
 * with the Laprdus pause left out, that pause alone sets the delay.
 * @param handle Engine handle.
 * @param text UTF-8 encoded text to spell.
 * @param final_pause Non-zero to append the silence after the last
 *                    character (as laprdus_synthesize_spelled() does),
 *                    zero to leave it out.
 * @param out_final_pause_ms Receives the length of that silence in
 *                    milliseconds, whether or not it was appended; may be NULL.
 * @param out_samples Pointer to receive allocated audio sample buffer.
 *                    Caller must free with laprdus_free_buffer().
 * @param out_format Pointer to receive audio format information.
 * @return Number of samples on success, negative error code on failure.
 */
LAPRDUS_API int32_t LAPRDUS_CALL laprdus_synthesize_spelled_ex(
    LaprdusHandle handle,
    const char* text,
    int final_pause,
    uint32_t* out_final_pause_ms,
    int16_t** out_samples,
    LaprdusAudioFormat* out_format
);

// =============================================================================
// Emoji Dictionary Functions
// =============================================================================

/**
 * Load an emoji dictionary from a JSON file.
 * The emoji dictionary maps emoji characters to their spoken text. A
 * dictionary of another language lying next to it, named after the
 * language's short code (emoji_sl.json and emoji_pl.json next to emoji.json,
 * the Slovenian and Polish names), is loaded with it and used while that language is spoken; the
 * user's entries (laprdus_append_emoji_dictionary) win in every language.
 * @param handle Engine handle.
 * @param dictionary_path Path to the emoji dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_emoji_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Load an emoji dictionary from memory.
 * @param handle Engine handle.
 * @param json_content JSON content as a string.
 * @param length Length of the content (0 for null-terminated).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_emoji_dictionary_from_memory(
    LaprdusHandle handle,
    const char* json_content,
    size_t length
);

/**
 * Append emoji dictionary entries from a JSON file.
 * Keeps existing entries and adds new ones from the file.
 * @param handle Engine handle.
 * @param dictionary_path Path to the emoji dictionary JSON file.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_append_emoji_dictionary(
    LaprdusHandle handle,
    const char* dictionary_path
);

/**
 * Clear all entries from the emoji dictionary.
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_clear_emoji_dictionary(LaprdusHandle handle);

// =============================================================================
// Accent Lexicon Functions (the user's accent entries)
// =============================================================================

/**
 * Load the user's accent lexicon from a JSON file, replacing the current one.
 * The entries use the notation of the built-in lexicon (docs/formant.md,
 * "Stress"):
 *   { "entries": [ { "word": "kontr'o:l*" }, { "word": "sign'a:l|a|u|om" },
 *                  { "verb": "ur'e:d=i<p" }, { "verb": "dijel:i", "language": "hr" } ] }
 * "word" is a word, a stem (*) or a paradigm (|); "verb" a whole stem or a
 * root with a long ije; "language" (hr, sr, bs, sl, pl, es) limits an entry to one language (laprdus_set_language).
 * Spanish takes "word" entries alone, one apostrophe before the stressed vowel, and only from an
 * entry that names it or from accents_es.json: an entry without a language is not used in Spanish.
 * A Slovenian "word" is written in the notation of the Slovenian lexicon (mésto, člôvek, p'əs, d'é:la*).
 * Every voice uses it, and it is kept across voice changes. The file is parsed
 * once; a bad entry is skipped, and laprdus_get_accent_lexicon_report() tells what was
 * accepted and what was wrong with the first bad entry.
 * @param handle Engine handle.
 * @param lexicon_path Path to the accent lexicon JSON file.
 * @return LAPRDUS_OK if at least one entry was accepted, error code otherwise.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_accent_lexicon(
    LaprdusHandle handle,
    const char* lexicon_path
);

/**
 * Load the user's accent lexicon from memory, replacing the current one.
 * @param handle Engine handle.
 * @param json_content JSON content as a string.
 * @param length Length of the content (0 for null-terminated).
 * @return LAPRDUS_OK if at least one entry was accepted, error code otherwise.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_accent_lexicon_from_memory(
    LaprdusHandle handle,
    const char* json_content,
    size_t length
);

/**
 * Remove the user's accent lexicon.
 * @param handle Engine handle.
 */
LAPRDUS_API void LAPRDUS_CALL laprdus_clear_accent_lexicon(LaprdusHandle handle);

/**
 * What the last accent lexicon load accepted and rejected, for example
 * "12 words, 3 verbs; 1 rejected (first: kontrola: no stress or length mark)".
 * @param handle Engine handle.
 * @return A string valid until the next load; "" if nothing was loaded.
 */
LAPRDUS_API const char* LAPRDUS_CALL laprdus_get_accent_lexicon_report(LaprdusHandle handle);

/**
 * Check accent lexicon JSON without loading it anywhere, for an editor that
 * wants to refuse a malformed entry before it is saved. The content is a whole
 * file or one entry wrapped the same way: {"entries":[{"word":"kontr'o:l*"}]}.
 * Needs no engine handle.
 * @param json_content JSON content as a string.
 * @param length Length of the content (0 for null-terminated).
 * @param message Receives the reason the first rejected entry was refused
 *        (UTF-8, as in laprdus_get_accent_lexicon_report()); "" when every
 *        entry was accepted. May be NULL.
 * @param message_size Size of the message buffer.
 * @return The number of rejected entries (0 when every entry was accepted),
 *         or -1 when json_content is NULL.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_check_accent_lexicon(
    const char* json_content,
    size_t length,
    char* message,
    size_t message_size
);

/**
 * Enable or disable emoji processing.
 * When enabled, emojis are converted to their text representations.
 * Disabled by default on all platforms.
 * @param handle Engine handle.
 * @param enabled Non-zero to enable, zero to disable.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_emoji_enabled(
    LaprdusHandle handle,
    int enabled
);

/**
 * Check if emoji processing is enabled.
 * @param handle Engine handle.
 * @return Non-zero if enabled, zero if disabled.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_is_emoji_enabled(LaprdusHandle handle);

// =============================================================================
// Pause Settings
// =============================================================================

/**
 * Set pause duration after sentence-ending punctuation (. ! ?).
 * @param handle Engine handle.
 * @param pause_ms Pause duration in milliseconds (0-2000, default 100).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_sentence_pause(
    LaprdusHandle handle,
    uint32_t pause_ms
);

/**
 * Set pause duration after commas.
 * @param handle Engine handle.
 * @param pause_ms Pause duration in milliseconds (0-2000, default 100).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_comma_pause(
    LaprdusHandle handle,
    uint32_t pause_ms
);

/**
 * Set pause duration for newlines.
 * @param handle Engine handle.
 * @param pause_ms Pause duration in milliseconds (0-2000, default 100).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_newline_pause(
    LaprdusHandle handle,
    uint32_t pause_ms
);

/**
 * Get current sentence pause setting.
 * @param handle Engine handle.
 * @return Pause duration in milliseconds.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_sentence_pause(LaprdusHandle handle);

/**
 * Get current comma pause setting.
 * @param handle Engine handle.
 * @return Pause duration in milliseconds.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_comma_pause(LaprdusHandle handle);

/**
 * Get current newline pause setting.
 * @param handle Engine handle.
 * @return Pause duration in milliseconds.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_newline_pause(LaprdusHandle handle);

/**
 * Set the pause between the words of a clause.
 *
 * It stands before every word written apart, as long at every speech rate, and
 * the melody of the sentence goes on over it. Two words never stand closer
 * than it, so a shorter pause of a comma or a sentence end between two words
 * is as long. A preposition without a vowel (s, k, Slovenian v, z, h) stays
 * with its word, and what is written as one word stays whole (USB, A17), but a
 * number has it between its words (25, H2O). The singing presets have none,
 * nor have spelled characters among themselves.
 * @param handle Engine handle.
 * @param pause_ms Pause duration in milliseconds (0-2000, default 0: none).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_word_pause(
    LaprdusHandle handle,
    uint32_t pause_ms
);

/**
 * Get the pause between words.
 * @param handle Engine handle.
 * @return Pause duration in milliseconds.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_word_pause(LaprdusHandle handle);

/**
 * Set pause duration between spelled characters.
 * @param handle Engine handle.
 * @param pause_ms Pause duration in milliseconds (0-2000, default 200).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_spelling_pause(
    LaprdusHandle handle,
    uint32_t pause_ms
);

/**
 * Get current spelling pause setting.
 * @param handle Engine handle.
 * @return Pause duration in milliseconds.
 */
LAPRDUS_API uint32_t LAPRDUS_CALL laprdus_get_spelling_pause(LaprdusHandle handle);

// =============================================================================
// Spelling Mode and Speed
// =============================================================================

/** How letters are read when text is spelled. */
typedef enum {
    LAPRDUS_SPELLING_LETTER_NAMES = 0,  /**< "b" -> "be", "h" -> "ha", "j" -> "je" */
    LAPRDUS_SPELLING_LETTER_SOUNDS = 1  /**< "b" -> [b], "f" -> [f], "h" -> [x] */
} LaprdusSpellingMode;

/**
 * Choose whether spelled letters are read by their sounds (the default) or
 * by their names. Letter names follow the language spoken. The foreign
 * letters q, x and y, digits, punctuation and symbols are read by name in both
 * modes, and so is w but for its v ("duplo v"), and so is every letter of a
 * language whose spelling is not phonemic (Polish: see
 * laprdus_language_spells_by_sound()); the mode set here is kept for the other
 * languages.
 * @param handle Engine handle.
 * @param mode Spelling mode.
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_spelling_mode(
    LaprdusHandle handle,
    LaprdusSpellingMode mode
);

/**
 * Get the spelling mode.
 * @param handle Engine handle.
 * @return Spelling mode, LAPRDUS_SPELLING_LETTER_NAMES for an invalid handle.
 */
LAPRDUS_API LaprdusSpellingMode LAPRDUS_CALL laprdus_get_spelling_mode(LaprdusHandle handle);

/**
 * Set the spelling cadence by adding silence after each character.
 * Characters always use the normal speech rate. 100 adds no extra silence,
 * 50 (the default) adds about 0.41 times the character duration, 20 about
 * 0.74 times, and 0 adds its whole duration. The configured spelling pause
 * is added on top (laprdus_set_spelling_pause), including after the final
 * character (see laprdus_synthesize_spelled_ex() to leave that one out).
 * @param handle Engine handle.
 * @param percent Spelling speed (0-100, default 50).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_spelling_speed(
    LaprdusHandle handle,
    int percent
);

/**
 * Get the spelling speed.
 * @param handle Engine handle.
 * @return Spelling speed in percent, 50 for an invalid handle.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_get_spelling_speed(LaprdusHandle handle);

// =============================================================================
// Number Processing Mode
// =============================================================================

/**
 * Number processing mode enumeration.
 */
typedef enum LaprdusNumberMode {
    LAPRDUS_NUMBER_MODE_WHOLE = 0,      // "123" -> "sto dvadeset tri" (default)
    LAPRDUS_NUMBER_MODE_DIGIT = 1       // "123" -> "jedan dva tri"
} LaprdusNumberMode;

/**
 * Set number processing mode.
 * @param handle Engine handle.
 * @param mode Number processing mode (LAPRDUS_NUMBER_MODE_WHOLE or LAPRDUS_NUMBER_MODE_DIGIT).
 * @return LAPRDUS_OK on success, error code on failure.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_set_number_mode(
    LaprdusHandle handle,
    LaprdusNumberMode mode
);

/**
 * Get current number processing mode.
 * @param handle Engine handle.
 * @return Current number mode.
 */
LAPRDUS_API LaprdusNumberMode LAPRDUS_CALL laprdus_get_number_mode(LaprdusHandle handle);

// =============================================================================
// User Configuration Functions
// =============================================================================

/**
 * Get the path to the user configuration directory.
 * - Windows: %APPDATA%\Laprdus
 * - Linux: ~/.config/Laprdus
 * @param buffer Buffer to receive the path.
 * @param buffer_size Size of the buffer.
 * @return Length of the path, or 0 on failure.
 */
LAPRDUS_API size_t LAPRDUS_CALL laprdus_get_config_directory(
    char* buffer,
    size_t buffer_size
);

/**
 * Load user configuration from the user config directory.
 * Creates default settings.json if it doesn't exist. A settings.json that
 * is there is never written: one that cannot be read gives the defaults.
 * Applies every setting of settings.json, the pauses included, and, unless
 * they are switched off there, the user's dictionaries (user.json,
 * spelling.json, emoji.json, accents.json) on top of the bundled ones: call
 * it after loading the bundled dictionaries. Called again, it replaces the
 * user's entries of the last call instead of adding them a second time.
 * @param handle Engine handle.
 * @return LAPRDUS_OK on success; LAPRDUS_ERROR_LOAD_FAILED when there is no
 *         settings.json and none could be written: the default settings are
 *         applied then, and the user's dictionaries are loaded all the same.
 */
LAPRDUS_API LaprdusError LAPRDUS_CALL laprdus_load_user_config(LaprdusHandle handle);

/**
 * Check if a user dictionary file exists.
 * @param filename Name of the dictionary file (e.g., "user.json").
 * @return Non-zero if file exists, zero otherwise.
 */
LAPRDUS_API int LAPRDUS_CALL laprdus_user_dictionary_exists(const char* filename);

/**
 * Get the full path to a user dictionary file.
 * @param filename Name of the dictionary file (e.g., "user.json").
 * @param buffer Buffer to receive the path.
 * @param buffer_size Size of the buffer.
 * @return Length of the path, or 0 on failure.
 */
LAPRDUS_API size_t LAPRDUS_CALL laprdus_get_user_dictionary_path(
    const char* filename,
    char* buffer,
    size_t buffer_size
);

#ifdef __cplusplus
}
#endif

#endif // LAPRDUS_API_H

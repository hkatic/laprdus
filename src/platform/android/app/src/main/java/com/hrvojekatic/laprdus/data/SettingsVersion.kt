package com.hrvojekatic.laprdus.data

import androidx.datastore.preferences.core.MutablePreferences
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import com.hrvojekatic.laprdus.tts.VoiceInfo

/**
 * The rate and pitch of a settings store that Laprdus 1.0 wrote.
 *
 * 1.0 used the two for apps only when they were forced. Since 2.0 an unforced
 * one is the user's normal, which the app's rate or pitch multiplies
 * ([VoiceInfo.requestValue]), so a slider somebody had once moved in 1.0, to
 * no effect, would make TalkBack faster or higher after the update. An
 * unforced one of such a store therefore reads as normal (2026-12-24, I-110),
 * the rule of `UserSettings::parse()` in the engine for `settings.json`: change
 * the two together. Apple needs none, as it never had a version 1.0.
 *
 * A store holds only what the user has changed. One is 2.0's when it has a
 * [KEY], which every change writes since this rule exists, or anything 1.0 did
 * not know. A beta of 2.0 left no other trace, so a rate or pitch that is the
 * only thing changed in one cannot be told from 1.0's, and goes back to
 * normal once.
 *
 * Reading applies the rule without writing ([current]), so it holds also
 * where the store cannot be written; the first change makes it permanent
 * ([bringUpToDate]).
 */
internal object SettingsVersion {
    val KEY = intPreferencesKey("settings_version")
    const val CURRENT = 2

    private val SPEED = floatPreferencesKey("speed")
    private val PITCH = floatPreferencesKey("pitch")
    private val FORCE_SPEED = booleanPreferencesKey("force_speed")
    private val FORCE_PITCH = booleanPreferencesKey("force_pitch")
    private val DEFAULT_VOICE = stringPreferencesKey("default_voice")

    /** Every key 1.0 wrote. */
    private val KEYS_OF_1_0 = setOf(
        "default_voice", "speed", "pitch", "volume",
        "force_speed", "force_pitch", "force_volume", "force_language",
        "emoji_enabled", "inflection_enabled",
        "sentence_pause", "comma_pause", "newline_pause", "number_mode",
        "dont_ask_default_tts", "user_dictionaries_enabled"
    )

    /** The range of the rate and pitch sliders of 1.0. */
    private val RANGE_OF_1_0 = 0.5f..2.0f

    /** Whether 2.0 wrote to the store, so that its rate and pitch mean what they do now. */
    fun isCurrent(preferences: Preferences): Boolean =
        preferences.asMap().keys.any { it.name !in KEYS_OF_1_0 } ||
            VoiceInfo.isFormantVoice(preferences[DEFAULT_VOICE]) ||
            listOf(SPEED, PITCH).any { key -> preferences[key]?.let { it !in RANGE_OF_1_0 } ?: false }

    /** Whether [name] is the rate or the pitch and [preferences], a store of 1.0, does not force it. */
    fun isUnused(name: String, preferences: Preferences): Boolean =
        name == SPEED.name && preferences[FORCE_SPEED] != true ||
            name == PITCH.name && preferences[FORCE_PITCH] != true

    /** The store as 2.0 reads it. */
    fun current(preferences: Preferences): Preferences =
        if (preferences.asMap().isEmpty() || isCurrent(preferences)) preferences
        else preferences.toMutablePreferences().also(::bringUpToDate)

    /** Makes a store 2.0's. Every change of a setting calls it first. */
    fun bringUpToDate(preferences: MutablePreferences) {
        if (!isCurrent(preferences)) {
            for (key in listOf(SPEED, PITCH)) {
                if (isUnused(key.name, preferences)) preferences.remove(key)
            }
        }
        preferences[KEY] = CURRENT
    }
}

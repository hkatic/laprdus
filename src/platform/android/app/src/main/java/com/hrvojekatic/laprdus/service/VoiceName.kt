package com.hrvojekatic.laprdus.service

import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.tts.VoiceInfo

/**
 * The name of a system voice: `<voice id>-<language>`, as in `zvonko-hr`,
 * `djedo-sr`, `lika_velebit-bs`. The system sees one voice for every voice
 * in every language it speaks, 89 in all: 17 in Croatian, Serbian and
 * Bosnian, 13 in Slovenian and in Polish, which the recorded voices do not
 * speak, 3 in Spanish and in each English, which only Zvonko, Stojan and
 * Mirsad speak. The names keep the ids (stojan-hr is Krešimir), so that what
 * apps saved stays valid.
 *
 * English is three languages, its accents (2026-12-08), each with Michael,
 * John and Chris alone: `zvonko-en_us`, `stojan-en_gb`, `mirsad-en_au`. A
 * name says its accent: `zvonko-en` is no voice.
 */
data class VoiceName(val voiceId: String, val language: String) {

    /** The name as the system sees it. */
    val name: String
        get() = "$voiceId-$language"

    companion object {
        /** All the names of a voice list, in the engine's order. */
        fun all(voices: List<VoiceInfo>): List<VoiceName> =
            voices.flatMap { voice -> Language.ALL.filter { voice.speaks(it) }.map { VoiceName(voice.id, it) } }

        /**
         * Parses a system voice name. A bare id (`zvonko`, also an id of
         * an earlier version such as `djed`) means the voice in its native
         * language. A voice in a language it does not speak (`josip-sl`, a
         * name an app may have saved before 2026-12-01) is the default
         * voice in that language. Returns null for a name that is not a
         * Laprdus voice.
         *
         * @param voices the engine's voice list; a voice must be in it
         */
        fun parse(name: String?, voices: List<VoiceInfo>): VoiceName? {
            if (name.isNullOrBlank()) return null
            val dash = name.lastIndexOf('-')
            if (dash > 0) {
                val tag = name.substring(dash + 1)
                // English without its accent names no voice
                val language = if (Language.isEnglishWithoutAccent(tag)) null else Language.fromTag(tag)
                val voice = find(name.substring(0, dash), voices)
                if (language != null && voice != null) {
                    return VoiceName(if (voice.speaks(language)) voice.id else VoiceInfo.STAND_IN_ID, language)
                }
            }
            val voice = find(name, voices) ?: return null
            return VoiceName(voice.id, voice.nativeLanguage)
        }

        private fun find(id: String, voices: List<VoiceInfo>): VoiceInfo? {
            val canonical = VoiceInfo.normalizeId(id)
            return voices.firstOrNull { it.id == canonical }
        }
    }
}

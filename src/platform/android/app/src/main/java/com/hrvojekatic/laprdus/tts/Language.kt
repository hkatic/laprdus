package com.hrvojekatic.laprdus.tts

import java.util.Locale

/**
 * The languages Laprdus speaks (a voice speaks those it is named in: see
 * [VoiceInfo.names]); the
 * language (letter-to-sound rules, accent lexicon, letter names, number
 * words) is chosen separately from the voice, as a short code: "hr", "sr",
 * "bs", "sl", "pl" or "es" (Latin American Spanish, one profile for every
 * Spanish tag). These codes are what the settings store and the engine's
 * [LaprdusTTS.setLanguage] take.
 */
object Language {
    const val CROATIAN = "hr"
    const val SERBIAN = "sr"
    const val BOSNIAN = "bs"
    const val SLOVENIAN = "sl"
    const val POLISH = "pl"
    const val SPANISH = "es"

    /** Every language, in the engine's order. */
    val ALL: List<String> = listOf(CROATIAN, SERBIAN, BOSNIAN, SLOVENIAN, POLISH, SPANISH)

    /** The language spoken when nothing else is asked for. */
    const val DEFAULT = CROATIAN

    /**
     * The short code of a language tag or name, or null for any other
     * language: "hr", "hr-HR", "hr_HR", "hrv" (the ISO3 code the Android
     * framework passes on the engine boundary), "sr-Latn-RS", "srp", "bs",
     * "bos", "sl", "slv", "pl", "pol", "es", "es-419", "es-MX", "spa", "Croatian",
     * "hrvatski", "Slovenian", "Polish", "polski", in any case. Only the first subtag counts.
     */
    fun fromTag(tag: String?): String? {
        if (tag.isNullOrBlank()) return null
        val first = tag.trim().split('-', '_', '.', '@')[0].lowercase(Locale.ROOT)
        return when (first) {
            "hr", "hrv", "croatian", "hrvatski" -> CROATIAN
            "sr", "srp", "serbian", "srpski" -> SERBIAN
            "bs", "bos", "bosnian", "bosanski" -> BOSNIAN
            "sl", "slv", "slovenian", "slovene", "slovenščina", "slovenscina", "slovenski" -> SLOVENIAN
            "pl", "pol", "polish", "polski" -> POLISH
            "es", "spa", "spanish", "español", "espanol", "castellano" -> SPANISH
            else -> null
        }
    }

    /** Whether [code] is one of the short codes. */
    fun isValid(code: String?): Boolean = code in ALL

    /** The BCP-47 tag of a language: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL", "es-419". */
    fun bcp47(code: String): String = when (code) {
        SERBIAN -> "sr-RS"
        BOSNIAN -> "bs-BA"
        SLOVENIAN -> "sl-SI"
        POLISH -> "pl-PL"
        SPANISH -> "es-419"
        else -> "hr-HR"
    }

    /** The locale of a language, for the system's voice list. */
    fun locale(code: String): Locale = Locale.forLanguageTag(bcp47(code))

    /**
     * The language as the Android TTS framework names it on the engine
     * boundary: ISO3 language, ISO3 country, variant. Latin America has no
     * ISO3 country: Android's `Locale.getISO3Country()` gives the region's
     * UN M.49 code itself (libcore `Locale.java`), so "419" is what the
     * framework passes for es-419.
     */
    fun iso3(code: String): Array<String> = when (code) {
        SERBIAN -> arrayOf("srp", "SRB", "")
        BOSNIAN -> arrayOf("bos", "BIH", "")
        SLOVENIAN -> arrayOf("slv", "SVN", "")
        POLISH -> arrayOf("pol", "POL", "")
        SPANISH -> arrayOf("spa", "419", "")
        else -> arrayOf("hrv", "HRV", "")
    }

    /**
     * The language of the device when it is one Laprdus speaks, else
     * Croatian: the default of the Language setting.
     */
    fun deviceDefault(locale: Locale = Locale.getDefault()): String =
        fromTag(locale.language) ?: DEFAULT

    /** The language of the device when Laprdus speaks it, else null. */
    fun deviceLanguage(locale: Locale = Locale.getDefault()): String? = fromTag(locale.language)

    /**
     * The language spoken when no app asks for one (the in-app Speak button,
     * a request without a locale): the system language when Laprdus speaks
     * it, unless "Force language" is on, which makes the chosen language
     * speak everywhere. An unsupported system language falls back to the
     * chosen one.
     */
    fun effective(forceLanguage: Boolean, chosen: String, locale: Locale = Locale.getDefault()): String {
        val wanted = fromTag(chosen) ?: DEFAULT
        if (forceLanguage) return wanted
        return deviceLanguage(locale) ?: wanted
    }
}

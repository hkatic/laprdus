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

    /**
     * English is three languages (2026-12-08), its reference accents:
     * General American, Standard Southern British and General Australian.
     * The codes are the engine's (`Language::short_code`).
     */
    const val ENGLISH_US = "en_us"
    const val ENGLISH_GB = "en_gb"
    const val ENGLISH_AU = "en_au"

    /** Every language, in the engine's order. */
    val ALL: List<String> =
        listOf(CROATIAN, SERBIAN, BOSNIAN, SLOVENIAN, POLISH, SPANISH, ENGLISH_US, ENGLISH_GB, ENGLISH_AU)

    /** The three accents of English. */
    val ENGLISH: List<String> = listOf(ENGLISH_US, ENGLISH_GB, ENGLISH_AU)

    /** Whether [code] is one of the accents of English. */
    fun isEnglish(code: String?): Boolean = code in ENGLISH

    /**
     * The code of the dictionary files of English, one set for its three
     * accents: `user_en.json`, `accents_en.json` (the engine's
     * `Language::dictionary_code`).
     */
    const val ENGLISH_DICTIONARIES = "en"

    /**
     * The languages that have dictionary files of their own, by the code in
     * the file's name: every language, with English once.
     */
    val DICTIONARIES: List<String> =
        listOf(CROATIAN, SERBIAN, BOSNIAN, SLOVENIAN, POLISH, SPANISH, ENGLISH_DICTIONARIES)

    /** The code in the names of a language's dictionary files: "en" for "en_gb". */
    fun dictionaryCode(code: String): String = if (isEnglish(code)) ENGLISH_DICTIONARIES else code

    /** The language spoken when nothing else is asked for. */
    const val DEFAULT = CROATIAN

    /**
     * The short code of a language tag or name, or null for any other
     * language: "hr", "hr-HR", "hr_HR", "hrv" (the ISO3 code the Android
     * framework passes on the engine boundary), "sr-Latn-RS", "srp", "bs",
     * "bos", "sl", "slv", "pl", "pol", "es", "es-419", "es-MX", "spa", "Croatian",
     * "hrvatski", "Slovenian", "Polish", "polski", in any case. Only the first subtag counts.
     *
     * English is the accent of its region ("en-GB", "en_gb", "eng-GBR"), or
     * the reference accent nearest to it ([englishOfRegion]). English alone
     * ("en", "eng", "English", "en-001") is [chosenEnglish], the English the
     * user chose in the settings, when it is one; else the accent of
     * [systemRegion], the region of the device, when that is the United
     * States, the United Kingdom or Australia; else American. This is the
     * engine's `Language::resolve` (src/common/language.rs), which
     * `JniContractTest` compares it with: change the two together.
     */
    fun fromTag(tag: String?, chosenEnglish: String? = null, systemRegion: String? = null): String? {
        if (tag.isNullOrBlank()) return null
        val subtags = tag.trim().split('-', '_', '.', '@')
        val first = subtags[0].lowercase(Locale.ROOT)
        return when (first) {
            "hr", "hrv", "croatian", "hrvatski" -> CROATIAN
            "sr", "srp", "serbian", "srpski" -> SERBIAN
            "bs", "bos", "bosnian", "bosanski" -> BOSNIAN
            "sl", "slv", "slovenian", "slovene", "slovenščina", "slovenscina", "slovenski" -> SLOVENIAN
            "pl", "pol", "polish", "polski" -> POLISH
            "es", "spa", "spanish", "español", "espanol", "castellano" -> SPANISH
            "en", "eng", "english" ->
                accentOf(subtags)
                    ?: chosenEnglish?.takeIf(::isEnglish)
                    ?: systemRegion?.let(::region)?.takeIf { it in OWN_REGIONS }?.let(::englishOfRegion)
                    ?: ENGLISH_US
            else -> null
        }
    }

    /** The accent the region of an English tag names, or null where it names none. */
    private fun accentOf(subtags: List<String>): String? =
        subtags.drop(1).firstNotNullOfOrNull(::region)?.let(::englishOfRegion)

    /**
     * Whether a tag or name says English without saying which: "en", "eng",
     * "English", "en-001", and with a region no accent is near ("en-DE").
     * The engine's `Language::is_english_without_accent`.
     */
    fun isEnglishWithoutAccent(tag: String?): Boolean {
        if (tag.isNullOrBlank()) return false
        val subtags = tag.trim().split('-', '_', '.', '@')
        return subtags[0].lowercase(Locale.ROOT) in setOf("en", "eng", "english") && accentOf(subtags) == null
    }

    /** The regions English is spoken with an accent of its own here. */
    private val OWN_REGIONS = setOf("US", "GB", "UK", "AU")

    /**
     * The table of the engine's `Language::english_of_region`: the accent of
     * a region, and for a region that is none of the three the reference
     * accent nearest to how English is taught and spoken there. A choice of
     * the engine's, made so that such a system gets English at all; not a
     * claim that Canadian is American or New Zealand English Australian.
     */
    private val NEAREST_ENGLISH: Map<String, String> = mapOf(
        "US" to ENGLISH_US, "GB" to ENGLISH_GB, "UK" to ENGLISH_GB, "AU" to ENGLISH_AU,
        "CA" to ENGLISH_US, "PH" to ENGLISH_US, "PR" to ENGLISH_US,
        "NZ" to ENGLISH_AU, "FJ" to ENGLISH_AU, "PG" to ENGLISH_AU,
        "IE" to ENGLISH_GB, "IN" to ENGLISH_GB, "PK" to ENGLISH_GB, "ZA" to ENGLISH_GB, "NG" to ENGLISH_GB,
        "KE" to ENGLISH_GB, "GH" to ENGLISH_GB, "SG" to ENGLISH_GB, "MY" to ENGLISH_GB, "HK" to ENGLISH_GB,
        "MT" to ENGLISH_GB, "JM" to ENGLISH_GB, "TT" to ENGLISH_GB, "ZW" to ENGLISH_GB,
    )

    /**
     * The regions of the table by the three-letter codes the Android TTS
     * framework passes ("GBR" for "GB"), as `Locale` gives them.
     */
    private val REGION_OF_ISO3: Map<String, String> by lazy {
        NEAREST_ENGLISH.keys.mapNotNull { region ->
            runCatching { Locale.Builder().setRegion(region).build().isO3Country }.getOrNull()
                ?.takeIf { it.isNotEmpty() }
                ?.let { it.uppercase(Locale.ROOT) to region }
        }.toMap()
    }

    /**
     * The region a subtag names, in capitals: two letters ("gb"), or the
     * three letters of a region of the table ("GBR"). Null for a script, a
     * variant, a number ("001") and anything else.
     */
    private fun region(subtag: String): String? {
        val upper = subtag.uppercase(Locale.ROOT)
        if (!upper.all { it in 'A'..'Z' }) return null
        return when (upper.length) {
            2 -> upper
            3 -> REGION_OF_ISO3[upper]
            else -> null
        }
    }

    /**
     * Whether a country, as two letters or the framework's three ("GB",
     * "gbr"), is one English is spoken in with an accent of its own here.
     */
    fun isEnglishCountry(country: String?): Boolean = country?.let(::region) in OWN_REGIONS

    /** The English accent of a region ("GB", "nz"), or null for one the table does not have. */
    fun englishOfRegion(region: String): String? = NEAREST_ENGLISH[region.uppercase(Locale.ROOT)]

    /**
     * The tag of a language and country as the Android TTS framework passes
     * them ("eng", "GBR"): "eng-GBR", or the language alone without a
     * country.
     */
    fun tag(language: String?, country: String?): String? =
        if (language.isNullOrBlank() || country.isNullOrBlank()) language else "$language-$country"

    /** Whether [code] is one of the short codes. */
    fun isValid(code: String?): Boolean = code in ALL

    /**
     * The BCP-47 tag of a language: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL",
     * "es-419", "en-US", "en-GB", "en-AU".
     */
    fun bcp47(code: String): String = when (code) {
        SERBIAN -> "sr-RS"
        BOSNIAN -> "bs-BA"
        SLOVENIAN -> "sl-SI"
        POLISH -> "pl-PL"
        SPANISH -> "es-419"
        ENGLISH_US -> "en-US"
        ENGLISH_GB -> "en-GB"
        ENGLISH_AU -> "en-AU"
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
        ENGLISH_US -> arrayOf("eng", "USA", "")
        ENGLISH_GB -> arrayOf("eng", "GBR", "")
        ENGLISH_AU -> arrayOf("eng", "AUS", "")
        else -> arrayOf("hrv", "HRV", "")
    }

    /**
     * The language of the device when it is one Laprdus speaks, else
     * Croatian: the default of the Language setting.
     */
    fun deviceDefault(locale: Locale = Locale.getDefault()): String =
        deviceLanguage(locale) ?: DEFAULT

    /**
     * The language of the device when Laprdus speaks it, else null. An
     * English device is the accent of its region; where its region is none
     * the table has ("en-DE"), [chosenEnglish], else American.
     */
    fun deviceLanguage(locale: Locale = Locale.getDefault(), chosenEnglish: String? = null): String? =
        fromTag(tag(locale.language, locale.country), chosenEnglish, locale.country)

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
        return deviceLanguage(locale, wanted) ?: wanted
    }
}

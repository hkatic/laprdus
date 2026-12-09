package com.hrvojekatic.laprdus.tts

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.util.Locale

/** The language codes, tags and names the service and the settings exchange. */
class LanguageTest {

    @Test
    fun `tags and ISO3 codes of the languages are recognized`() {
        assertEquals("hr", Language.fromTag("hr"))
        assertEquals("hr", Language.fromTag("hr-HR"))
        assertEquals("hr", Language.fromTag("hr_HR"))
        assertEquals("hr", Language.fromTag("hrv"))
        assertEquals("hr", Language.fromTag("HRV"))
        assertEquals("sr", Language.fromTag("sr"))
        assertEquals("sr", Language.fromTag("srp"))
        assertEquals("sr", Language.fromTag("sr-Latn-RS"))
        assertEquals("sr", Language.fromTag("sr-Cyrl"))
        assertEquals("bs", Language.fromTag("bs"))
        assertEquals("bs", Language.fromTag("bos"))
        assertEquals("bs", Language.fromTag("bs-BA"))
        assertEquals("sl", Language.fromTag("sl"))
        assertEquals("sl", Language.fromTag("slv"))
        assertEquals("sl", Language.fromTag("sl-SI"))
        assertEquals("sl", Language.fromTag("SL_si"))
        assertEquals("pl", Language.fromTag("pl"))
        assertEquals("pl", Language.fromTag("pol"))
        assertEquals("pl", Language.fromTag("POL"))
        assertEquals("pl", Language.fromTag("pl-PL"))
        assertEquals("pl", Language.fromTag("pl_PL"))
        // One Latin American profile for every Spanish tag (2026-12-03)
        for (tag in listOf("es", "spa", "es-419", "es_419", "es-MX", "es-PA", "es-ES", "ES", "spa-419")) {
            assertEquals(tag, "es", Language.fromTag(tag))
        }
    }

    @Test
    fun `language names are recognized`() {
        assertEquals("hr", Language.fromTag("Croatian"))
        assertEquals("hr", Language.fromTag("hrvatski"))
        assertEquals("sr", Language.fromTag("Serbian"))
        assertEquals("sr", Language.fromTag("srpski"))
        assertEquals("bs", Language.fromTag("Bosnian"))
        assertEquals("bs", Language.fromTag("bosanski"))
        assertEquals("sl", Language.fromTag("Slovenian"))
        assertEquals("sl", Language.fromTag("slovenščina"))
        assertEquals("pl", Language.fromTag("Polish"))
        assertEquals("pl", Language.fromTag("polski"))
        assertEquals("es", Language.fromTag("Spanish"))
        assertEquals("es", Language.fromTag("español"))
    }

    @Test
    fun `other languages are not`() {
        assertNull(Language.fromTag("de"))
        assertNull(Language.fromTag("deu"))
        assertNull(Language.fromTag("de-DE"))
        assertNull(Language.fromTag("cs"))
        assertNull(Language.fromTag(""))
        assertNull(Language.fromTag(null))
        assertNull(Language.fromTag("h"))
    }

    @Test
    fun `codes map to tags, locales and ISO3 triples`() {
        assertEquals("hr-HR", Language.bcp47("hr"))
        assertEquals("sr-RS", Language.bcp47("sr"))
        assertEquals("bs-BA", Language.bcp47("bs"))
        assertEquals("sl-SI", Language.bcp47("sl"))
        assertEquals("pl-PL", Language.bcp47("pl"))
        assertEquals("es-419", Language.bcp47("es"))
        assertEquals(Locale("es", "419"), Language.locale("es"))
        assertEquals(Locale.forLanguageTag("sr-RS"), Language.locale("sr"))
        assertEquals(Locale.forLanguageTag("pl-PL"), Language.locale("pl"))
        assertArrayEquals(arrayOf("hrv", "HRV", ""), Language.iso3("hr"))
        assertArrayEquals(arrayOf("srp", "SRB", ""), Language.iso3("sr"))
        assertArrayEquals(arrayOf("bos", "BIH", ""), Language.iso3("bs"))
        assertArrayEquals(arrayOf("slv", "SVN", ""), Language.iso3("sl"))
        assertArrayEquals(arrayOf("pol", "POL", ""), Language.iso3("pl"))
        assertArrayEquals(arrayOf("spa", "419", ""), Language.iso3("es"))
    }

    @Test
    fun `the system language is spoken unless the chosen one is forced`() {
        // A Croatian phone speaks Croatian whatever the setting says ...
        assertEquals("hr", Language.effective(false, "sl", Locale("hr", "HR")))
        assertEquals("sl", Language.effective(false, "hr", Locale("sl", "SI")))
        // ... unless the language is forced
        assertEquals("sl", Language.effective(true, "sl", Locale("hr", "HR")))
        // A phone in a language Laprdus does not speak gets the chosen one
        assertEquals("sl", Language.effective(false, "sl", Locale.FRANCE))
        assertEquals("hr", Language.effective(false, "xx", Locale.FRANCE))
        assertEquals("sl", Language.deviceLanguage(Locale("sl", "SI")))
        assertEquals("pl", Language.deviceLanguage(Locale("pl", "PL")))
        assertEquals("pl", Language.effective(false, "hr", Locale("pl", "PL")))
        assertEquals("hr", Language.effective(true, "hr", Locale("pl", "PL")))
        assertEquals("es", Language.effective(false, "hr", Locale("es", "PA")))
        assertNull(Language.deviceLanguage(Locale.GERMANY))
    }

    @Test
    fun `the device language is the default when Laprdus speaks it`() {
        assertEquals("hr", Language.deviceDefault(Locale("hr", "HR")))
        assertEquals("sr", Language.deviceDefault(Locale("sr", "RS")))
        assertEquals("sr", Language.deviceDefault(Locale.forLanguageTag("sr-Latn-RS")))
        assertEquals("bs", Language.deviceDefault(Locale("bs", "BA")))
        assertEquals("sl", Language.deviceDefault(Locale("sl", "SI")))
        assertEquals("pl", Language.deviceDefault(Locale("pl", "PL")))
        assertEquals("es", Language.deviceDefault(Locale("es", "MX")))
        assertEquals("en_us", Language.deviceDefault(Locale.US))
        assertEquals("hr", Language.deviceDefault(Locale.GERMANY))
    }

    // ==========================================================================
    // English: three languages, its accents (2026-12-08)
    // ==========================================================================

    @Test
    fun `English with a region is the accent of that region`() {
        for (tag in listOf("en-US", "en_US", "en_us", "EN-us", "eng-USA", "eng_USA", "en-Latn-US", "en_US.UTF-8")) {
            assertEquals(tag, "en_us", Language.fromTag(tag))
        }
        for (tag in listOf("en-GB", "en_GB", "en_gb", "en-UK", "eng-GBR", "en-Latn-GB")) {
            assertEquals(tag, "en_gb", Language.fromTag(tag))
        }
        for (tag in listOf("en-AU", "en_AU", "en_au", "eng-AUS")) {
            assertEquals(tag, "en_au", Language.fromTag(tag))
        }
        // The region wins over the user's English and the device's region
        assertEquals("en_au", Language.fromTag("en-AU", "en_gb", "US"))
        assertEquals("en_us", Language.fromTag("eng-USA", "en_au", "GB"))
    }

    @Test
    fun `a region without an accent of its own gets the nearest one`() {
        assertEquals("en_us", Language.fromTag("en-CA"))
        assertEquals("en_au", Language.fromTag("en-NZ"))
        assertEquals("en_au", Language.fromTag("eng-NZL"))
        assertEquals("en_gb", Language.fromTag("en-IE"))
        assertEquals("en_gb", Language.fromTag("en-IN"))
        assertEquals("en_gb", Language.fromTag("eng-ZAF"))
        assertEquals("en_gb", Language.englishOfRegion("sg"))
        assertNull(Language.englishOfRegion("DE"))
        assertNull(Language.englishOfRegion(""))
    }

    @Test
    fun `English alone is the user's English, else the device's, else American`() {
        for (tag in listOf("en", "eng", "EN", "English", "en-001", "en-150", "en-DE", "eng-DEU", "en-Latn")) {
            // The English chosen in the settings
            assertEquals(tag, "en_gb", Language.fromTag(tag, "en_gb", "US"))
            assertEquals(tag, "en_au", Language.fromTag(tag, "en_au", null))
            // No English chosen: the device's region, where it is one of the three
            assertEquals(tag, "en_au", Language.fromTag(tag, "hr", "AU"))
            assertEquals(tag, "en_gb", Language.fromTag(tag, null, "gb"))
            assertEquals(tag, "en_gb", Language.fromTag(tag, null, "UK"))
            assertEquals(tag, "en_us", Language.fromTag(tag, null, "US"))
            // ... and not the nearest accent of another region: American
            assertEquals(tag, "en_us", Language.fromTag(tag, null, "NZ"))
            assertEquals(tag, "en_us", Language.fromTag(tag, "sl", "DE"))
            assertEquals(tag, "en_us", Language.fromTag(tag))
            assertTrue(tag, Language.isEnglishWithoutAccent(tag))
        }
        for (tag in listOf("en-GB", "en_au", "eng-USA", "en-NZ", "hr", "de", "", null)) {
            assertFalse(tag.toString(), Language.isEnglishWithoutAccent(tag))
        }
    }

    @Test
    fun `the codes of English map to tags, locales and ISO3 triples`() {
        assertEquals(listOf("en_us", "en_gb", "en_au"), Language.ENGLISH)
        assertEquals(listOf("hr", "sr", "bs", "sl", "en_us", "en_gb", "en_au"), Language.ALL.take(4) + Language.ENGLISH)
        assertTrue(Language.ALL.containsAll(Language.ENGLISH))
        for ((code, tag, country) in listOf(
            Triple("en_us", "en-US", "USA"), Triple("en_gb", "en-GB", "GBR"), Triple("en_au", "en-AU", "AUS")
        )) {
            assertTrue(Language.isValid(code))
            assertTrue(Language.isEnglish(code))
            assertEquals(tag, Language.bcp47(code))
            assertEquals(Locale.forLanguageTag(tag), Language.locale(code))
            assertArrayEquals(arrayOf("eng", country, ""), Language.iso3(code))
            // What the framework hands back is the same language again
            assertEquals(code, Language.fromTag(Language.tag("eng", country)))
            assertEquals(code, Language.fromTag(tag))
            assertEquals(code, Language.fromTag(code))
            assertEquals("en", Language.dictionaryCode(code))
        }
        assertFalse(Language.isEnglish("hr"))
        assertFalse(Language.isEnglish("en"))
        assertFalse(Language.isValid("en"))
        assertEquals("sl", Language.dictionaryCode("sl"))
        assertEquals(listOf("hr", "sr", "bs", "sl", "en"), Language.DICTIONARIES.take(4) + Language.DICTIONARIES.last())
        assertEquals("eng-GBR", Language.tag("eng", "GBR"))
        assertEquals("eng", Language.tag("eng", ""))
        assertEquals("eng", Language.tag("eng", null))
        assertNull(Language.tag(null, "GBR"))
    }

    @Test
    fun `an English device speaks the English of its region`() {
        assertEquals("en_us", Language.deviceLanguage(Locale.US))
        assertEquals("en_gb", Language.deviceLanguage(Locale.UK))
        assertEquals("en_au", Language.deviceLanguage(Locale("en", "AU")))
        assertEquals("en_au", Language.deviceLanguage(Locale("en", "NZ")))
        assertEquals("en_gb", Language.effective(false, "hr", Locale.UK))
        // The chosen English does not move a device whose region has an accent
        assertEquals("en_gb", Language.effective(false, "en_au", Locale.UK))
        // English of a region without one ("en-DE"), or of none: the chosen
        // English, else American
        assertEquals("en_au", Language.effective(false, "en_au", Locale("en", "DE")))
        assertEquals("en_us", Language.effective(false, "hr", Locale("en", "DE")))
        assertEquals("en_gb", Language.effective(false, "en_gb", Locale.ENGLISH))
        assertEquals("en_us", Language.effective(false, "sl", Locale.ENGLISH))
        // Forced: the setting, whatever the device
        assertEquals("en_au", Language.effective(true, "en_au", Locale.US))
        assertEquals("hr", Language.effective(true, "hr", Locale.UK))
        assertEquals("en_au", Language.deviceDefault(Locale("en", "AU")))
        assertEquals("en_us", Language.deviceDefault(Locale.ENGLISH))
    }

    /**
     * The table of regions is the engine's (`Language::english_of_region`,
     * src/common/language.rs), read from the Rust source: a region added or
     * moved there must be added or moved in [Language] too.
     */
    @Test
    fun `the regions of English are those of the engine`() {
        val source = engineSource("src/common/language.rs").readText()
        val table = source.substringAfter("const NEAREST: [(&str, Language);").substringBefore("];")
        val rows = Regex("""\("([A-Z]{2})", Language::English(Us|Gb|Au)\)""").findAll(table)
            .associate { it.groupValues[1] to "en_" + it.groupValues[2].lowercase(Locale.ROOT) }
        assertTrue("the table of language.rs was not found: update this test", rows.size >= 24)
        for ((region, accent) in rows) {
            assertEquals(region, accent, Language.englishOfRegion(region))
            assertEquals(region, accent, Language.fromTag("en-$region"))
            // The three letters the framework passes name the same region
            // ("UK" is no ISO region and has none)
            val iso3 = runCatching { Locale("", region).isO3Country }.getOrNull()
            assertEquals(region, region == "UK", iso3.isNullOrEmpty())
            if (!iso3.isNullOrEmpty()) assertEquals(iso3, accent, Language.fromTag(Language.tag("eng", iso3)))
        }
        // ... and Kotlin has no region the engine does not
        for (first in 'A'..'Z') for (second in 'A'..'Z') {
            val region = "$first$second"
            assertEquals(region, rows[region], Language.englishOfRegion(region))
        }
    }

    /** A file of the repository, found from the module folder Gradle runs the tests in (`app/`). */
    private fun engineSource(relative: String): File {
        var folder: File? = File(System.getProperty("user.dir")).absoluteFile
        while (folder != null) {
            val file = File(folder, relative)
            if (file.isFile && File(folder, "Cargo.toml").isFile) return file
            folder = folder.parentFile
        }
        error("$relative not found above ${System.getProperty("user.dir")}")
    }
}

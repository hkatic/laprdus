package com.hrvojekatic.laprdus.ui

import android.app.Application
import android.content.res.Configuration
import androidx.annotation.StringRes
import com.hrvojekatic.laprdus.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.xmlpull.v1.XmlPullParser
import java.util.Locale

/**
 * The language of the app's own texts, as Android's resources choose it.
 *
 * The Serbian texts are in Latin script. A folder that names no script is one
 * of the language's usual script to Android, Cyrillic for Serbian, so a phone
 * set to Serbian (Latin) showed the app in English (ISSUES.md I-290). The
 * build makes the folder of that script from `res/values-sr`.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [37], application = Application::class)
class InterfaceLanguageTest {

    private val app: Application get() = RuntimeEnvironment.getApplication()

    /** A text of the app on a phone set to the language of [tag]. */
    private fun shown(tag: String, @StringRes id: Int = R.string.settings_title): String {
        val configuration = Configuration(app.resources.configuration).apply { setLocale(Locale.forLanguageTag(tag)) }
        return app.createConfigurationContext(configuration).getString(id)
    }

    @Test
    fun `a phone in Serbian has the Serbian texts in either script`() {
        assertEquals("Podešavanja", shown("sr-RS"))
        for (tag in listOf("sr", "sr-Cyrl-RS", "sr-Latn", "sr-Latn-RS", "sr-Latn-ME", "sr-Latn-BA")) {
            for (field in R.string::class.java.fields) {
                val id = field.getInt(null)
                assertEquals("${field.name} in $tag", shown("sr-RS", id), shown(tag, id))
            }
        }
    }

    @Test
    fun `the other languages are as they were`() {
        assertEquals("Postavke", shown("hr-HR"))
        assertEquals("Nastavitve", shown("sl-SI"))
        assertEquals("Settings", shown("en-US"))
        assertEquals("Settings", shown("de-DE"))
    }

    @Test
    fun `the system offers both kinds of Serbian for the app`() {
        val offered = mutableListOf<String>()
        app.resources.getXml(R.xml.locales_config).use { file ->
            while (file.next() != XmlPullParser.END_DOCUMENT) {
                if (file.eventType == XmlPullParser.START_TAG && file.name == "locale") {
                    offered += file.getAttributeValue(ANDROID, "name")
                }
            }
        }
        assertTrue("offered: $offered", offered.containsAll(listOf("en", "hr", "sr", "sr-Latn", "sl")))
    }

    private companion object {
        const val ANDROID = "http://schemas.android.com/apk/res/android"
    }
}

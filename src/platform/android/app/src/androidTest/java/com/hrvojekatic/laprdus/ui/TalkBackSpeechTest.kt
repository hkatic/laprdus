package com.hrvojekatic.laprdus.ui

import android.app.UiAutomation
import android.os.SystemClock
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.hrvojekatic.laprdus.SettingsActivity
import com.hrvojekatic.laprdus.service.SpeechRequestLog
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.data.SettingsRepository
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.After
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * What TalkBack really says on the Settings screen, through Laprdus.
 *
 * Runs only where TalkBack is on and Laprdus is its engine (the developer's
 * test phone); skipped elsewhere. It changes no setting of TalkBack or of
 * the phone. While the language the screen follows is spelled by letter
 * names (Polish), whose screen has no letter-sounds switch (the maintainer's
 * rule of 2026-12-02), it speaks Croatian for its run and puts the app's
 * language back afterwards. The transcript goes to logcat (tag TalkBackWalker) and to
 * `Android/data/com.hrvojekatic.laprdus/files/talkback/`.
 */
@RunWith(AndroidJUnit4::class)
class TalkBackSpeechTest {

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private lateinit var automation: UiAutomation
    private lateinit var walker: TalkBackWalker

    @Before
    fun setUp() {
        assumeTrue("TalkBack with Laprdus as its engine is needed", TalkBackWalker.isAvailable(context))
        // Must be the first UiAutomation of the process: without the flag
        // the system switches TalkBack off for the test.
        automation = instrumentation.getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES)
        walker = TalkBackWalker(automation, context.packageName)
        // The screen shows the letter-sounds switch only for a language
        // spelled by its sounds; on a phone set to Polish it would be missing
        // (found on 2026-12-02: "no spelling switch").
        val settings = SettingsRepository.getInstance(context)
        val saved = runBlocking { settings.readSettingsNow() }
        if (!LaprdusTTS.languageSpellsBySound(Language.effective(saved.forceLanguage, saved.language))) {
            savedLanguage = saved.language to saved.forceLanguage
            runBlocking {
                settings.setLanguage("hr")
                settings.setForceLanguage(true)
            }
        }
        SpeechRequestLog.clear()
    }

    private var savedLanguage: Pair<String, Boolean>? = null

    @After
    fun restoreLanguage() {
        val (language, force) = savedLanguage ?: return
        runBlocking {
            val settings = SettingsRepository.getInstance(context)
            settings.setLanguage(language)
            settings.setForceLanguage(force)
        }
    }

    /** Opens Settings and waits until TalkBack speaks through this process again. */
    private fun openSettings(): ActivityScenario<SettingsActivity> {
        val scenario = ActivityScenario.launch(SettingsActivity::class.java)
        // The instrumentation restarted the process, so TalkBack has to
        // reconnect to the engine; its window announcement shows it has.
        // TalkBack does not always reconnect by itself: it starts its engine
        // again when the default engine setting changes, so the setting is
        // switched away and back (it ends as it was).
        if (!awaitAnySpeech(8_000)) {
            shell("settings put secure tts_default_synth com.google.android.tts")
            SystemClock.sleep(1_500)
            shell("settings put secure tts_default_synth ${context.packageName}")
            scenario.recreate()
            awaitAnySpeech(20_000)
        }
        walker.awaitSpeech(0, quietMs = 1_500, maxWaitMs = 6_000)
        return scenario
    }

    private fun awaitAnySpeech(timeoutMs: Long): Boolean {
        val start = SystemClock.elapsedRealtime()
        while (SpeechRequestLog.entries().isEmpty() && SystemClock.elapsedRealtime() - start < timeoutMs) {
            SystemClock.sleep(100)
        }
        return SpeechRequestLog.entries().isNotEmpty()
    }

    private fun shell(command: String) {
        automation.executeShellCommand(command).close()
    }

    /**
     * Every setting is spoken in full, its title before its summary, as they
     * are shown; the slider's name and value both, then its restore button;
     * nothing is silent. Also
     * the settings under "More voice settings" once it is expanded.
     */
    @Test
    fun everySettingIsSpokenInFull() {
        openSettings().use {
            val stops = walker.walk().toMutableList()
            val more = walker.findStopContaining(s(R.string.setting_more_voice))
            assertNotNull("no 'More voice settings' row", more)
            walker.click(more!!)
            stops += walker.walk().map { it.copy(index = it.index + 1000) }
            val transcript = TalkBackWalker.transcript("Settings (checked)", stops)
            TalkBackWalker.save(context, "settings-checked.txt", transcript)

            val silent = stops.filter { it.utterances.isEmpty() }
            assertTrue("silent stops: " + silent.joinToString("; ") { it.node.toString() }, silent.isEmpty())

            // Samsung's TalkBack sends the parts of a row one by one, Google's
            // and SandFly all of them in one text with commas, SandFly without
            // the percent signs and quotes: what counts is the words, in order.
            fun words(text: String) = " " + text.replace(Regex("[^\\p{L}\\p{N}]+"), " ").trim() + " "
            fun said(stop: TalkBackWalker.Stop) = words(stop.utterances.joinToString(" ") { it.text })

            // Switches and rows: the title, then the summary under it.
            for ((title, summary) in listOf(
                R.string.setting_spelling_mode to R.string.setting_spelling_mode_subtitle,
                R.string.setting_force_language_title to R.string.setting_force_language_subtitle,
                R.string.setting_force_speed_title to R.string.setting_force_speed_subtitle,
                R.string.setting_number_mode_title to R.string.setting_number_mode_subtitle,
                R.string.setting_emoji_enabled_title to R.string.setting_emoji_enabled_subtitle,
                R.string.setting_user_dict_enabled_title to R.string.setting_user_dict_enabled_subtitle,
                R.string.setting_manage_dictionaries to R.string.setting_manage_dictionaries_desc,
            )) {
                val row = words(s(title) + " " + s(summary))
                assertTrue("${s(title)}: not spoken with the summary after it", stops.any { row in said(it) })
            }
            // Sliders: the name and the value, in one stop, then the button
            // that restores the default, named for the setting (I-16).
            for ((title, restore) in listOf(
                R.string.setting_speech_rate to R.string.restore_default_speed,
                R.string.setting_speech_pitch to R.string.restore_default_pitch,
                R.string.setting_speech_volume to R.string.restore_default_volume,
                R.string.setting_acceleration to R.string.restore_default_acceleration,
                R.string.setting_inflection_level to R.string.restore_default_inflection_level,
                R.string.setting_volume_boost_title to R.string.restore_default_volume_boost,
                R.string.setting_head_size to R.string.restore_default_head_size,
                R.string.setting_breathiness to R.string.restore_default_breathiness,
                R.string.setting_roughness to R.string.restore_default_roughness,
                R.string.setting_brightness to R.string.restore_default_brightness,
                R.string.setting_bass to R.string.restore_default_bass,
                R.string.setting_mid to R.string.restore_default_mid,
                R.string.setting_treble to R.string.restore_default_treble,
                R.string.setting_spelling_speed to R.string.restore_default_spelling_speed,
                R.string.setting_sentence_pause to R.string.restore_default_sentence_pause,
            )) {
                val stop = stops.firstOrNull { it.node.hasRange && it.node.contentDescription.startsWith(s(title)) }
                assertNotNull("no slider ${s(title)}", stop)
                val spoken = said(stop!!)
                assertTrue("${s(title)}: name not spoken: $spoken", words(s(title)) in spoken)
                assertTrue("${s(title)}: value not spoken: $spoken", words(stop.node.stateDescription) in spoken)
                // A percentage, or a pause's milliseconds, never a setting's
                // own value such as "1,0x" (2026-12-02)
                val value = stop.node.stateDescription
                assertTrue("${s(title)}: not a percentage: $value", "%" in value || title == R.string.setting_sentence_pause)
                assertFalse("${s(title)}: a multiplier: $value", Regex("\\d[.,]\\d+x").containsMatchIn(value))
                val next = stops.getOrNull(stops.indexOf(stop) + 1)
                assertTrue(
                    "${s(title)}: not followed by ${s(restore)}: ${next?.node?.label} ${next?.let { said(it) }}",
                    next != null && next.node.label == s(restore) && words(s(restore)) in said(next),
                )
            }
            // TalkBack starts speaking soon after a focus change.
            val audio = stops.map { it.audioLatencyMs }.sorted()
            assertTrue("median focus-to-audio ${audio[audio.size / 2]} ms", audio[audio.size / 2] < 400)
        }
    }

    private fun s(id: Int): String = context.getString(id)

    private fun savedSpellingMode(): String =
        runBlocking { SettingsRepository.getInstance(context).readSettingsNow().spellingMode }


    /**
     * The letter-sounds switch reads its title, then its summary, its state
     * follows a toggle, and the toggle says it. Toggled twice, and put back
     * whatever happens, so the phone's setting ends as it was.
     */
    @Test
    fun spellingSwitchFollowsItsState() {
        val before = savedSpellingMode()
        val other = if (before == SettingsRepository.SPELLING_MODE_SOUNDS) SettingsRepository.SPELLING_MODE_NAMES
        else SettingsRepository.SPELLING_MODE_SOUNDS
        fun awaitSaved(mode: String): Boolean {
            val deadline = SystemClock.elapsedRealtime() + 5_000
            while (savedSpellingMode() != mode && SystemClock.elapsedRealtime() < deadline) SystemClock.sleep(50)
            return savedSpellingMode() == mode
        }
        try {
            openSettings().use {
                val title = s(R.string.setting_spelling_mode)
                val row = walker.findStopContaining(title)
                assertNotNull("no spelling switch", row)
                val spoken = mutableListOf<String>()
                // Samsung's TalkBack sends the parts one by one, Google's and
                // SandFly all of them in one text with commas
                fun parts(said: List<SpeechRequestLog.Entry>) = said.flatMap { it.text.split(", ") }.map { it.trim() }
                fun listen(label: String): List<String> {
                    // Focus away and back, so TalkBack reads the row afresh.
                    row!!.refresh()
                    row.performAction(AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS)
                    SystemClock.sleep(300)
                    val said = parts(walker.focus(0, row).utterances)
                    spoken += "$label: " + said.joinToString(" | ")
                    return said
                }
                fun toggle(label: String): List<String> {
                    row!!.refresh()
                    val said = parts(walker.click(row))
                    spoken += "$label: " + said.joinToString(" | ")
                    return said
                }

                val first = listen("focus")
                val atToggle = toggle("toggle")
                assertTrue("the switch did not change the setting", awaitSaved(other))
                val toggled = listen("focus after toggle")
                val atToggleBack = toggle("toggle back")
                assertTrue("the switch did not change the setting back", awaitSaved(before))
                val back = listen("focus after toggling back")
                TalkBackWalker.save(context, "spelling-switch.txt", spoken.joinToString("\n"))

                val report = spoken.joinToString("; ")
                // Each time the title and the summary, in that order; TalkBack's
                // state word (first) changes with the switch and comes back.
                val summary = s(R.string.setting_spelling_mode_subtitle)
                for (said in listOf(first, toggled, back)) {
                    assertTrue(report, said.indexOf(title) in 0 until said.indexOf(summary))
                }
                assertTrue(report, first.first() != toggled.first())
                assertEquals(report, first.first(), back.first())
                // The tap itself says the new state, once, with the focus
                // where it is (I-349: it was silent, and the state was heard
                // only after going away and back)
                assertEquals(report, listOf(toggled.first()), atToggle)
                assertEquals(report, listOf(back.first()), atToggleBack)
            }
        } finally {
            if (savedSpellingMode() != before) {
                runBlocking { SettingsRepository.getInstance(context).setSpellingMode(before) }
            }
        }
        assertEquals("the spelling mode must end as it was", before, savedSpellingMode())
    }

    @Test
    fun recordSettingsTranscript() {
        val label = InstrumentationRegistry.getArguments().getString("talkbackLabel") ?: "current"
        openSettings().use {
            val opening = SpeechRequestLog.entries().joinToString(" | ") { it.text }
            val stops = walker.walk()
            val text = "window: \"$opening\"\n\n" + TalkBackWalker.transcript("Settings ($label)", stops)
            TalkBackWalker.save(context, "settings-$label.txt", text)
        }
    }
}

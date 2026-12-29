package com.hrvojekatic.laprdus.ui.screens

import android.os.Bundle
import android.os.Parcel
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.lifecycle.ViewModelProvider
import com.hrvojekatic.laprdus.DictionaryActivity
import com.hrvojekatic.laprdus.LaprdusApplication
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryJson
import com.hrvojekatic.laprdus.data.DictionaryType
import com.hrvojekatic.laprdus.data.storage.LaprdusStorage
import com.hrvojekatic.laprdus.viewmodel.DictionaryViewModel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.android.controller.ActivityController
import org.robolectric.annotation.Config
import java.io.File

/**
 * An entry being written on the dictionary screens (ISSUES.md I-293), with the
 * real activity, view model and files: what was typed stays when the phone is
 * turned and when the system ends the process in the background, and it is
 * still of the entry and the file it was typed for; a second tap on a button
 * of a screen that is closing does nothing; a Save that is refused says why.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [37], application = LaprdusApplication::class, qualifiers = "h1600dp")
class DictionaryEntryTest {

    @get:Rule
    val rule = createEmptyComposeRule()

    private lateinit var folder: File
    private lateinit var screen: ActivityController<DictionaryActivity>

    @Before
    fun setup() {
        LaprdusStorage.resetForTesting()
        folder = LaprdusStorage.dictionaryDir(RuntimeEnvironment.getApplication()).apply { mkdirs() }
        write(DictionaryType.MAIN, null)
        write(DictionaryType.SPELLING, "sl", "." to "pika", "@" to "afna")
        screen = Robolectric.buildActivity(DictionaryActivity::class.java).setup()
    }

    @After
    fun cleanup() {
        screen.pause().stop().destroy()
        LaprdusStorage.resetForTesting()
    }

    // The files

    private fun file(type: DictionaryType, language: String?) = File(folder, type.fileName(language))

    private fun write(type: DictionaryType, language: String?, vararg entries: Pair<String, String>) =
        file(type, language).writeText(
            DictionaryJson.generate(entries.map { DictionaryEntry(grapheme = it.first, phoneme = it.second) }, type)
        )

    private fun entries(type: DictionaryType, language: String? = null): List<Pair<String, String>> =
        DictionaryJson.parse(file(type, language).readText(), type).map { it.grapheme to it.phoneme }

    // The screens

    private fun s(id: Int): String = RuntimeEnvironment.getApplication().getString(id)

    private fun fields() = rule.onAllNodes(hasSetTextAction())

    private fun typed(): List<String> =
        fields().fetchSemanticsNodes().take(2).map { it.config[SemanticsProperties.EditableText].text }

    private fun waitForText(text: String) =
        rule.waitUntil(TIMEOUT_MS) { rule.onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty() }

    private fun showSpellingInSlovenian() {
        val viewModel = ViewModelProvider(screen.get())[DictionaryViewModel::class.java]
        // The list is there before a user chooses another one
        rule.waitUntil(TIMEOUT_MS) { !viewModel.uiState.value.isLoading }
        viewModel.loadDictionary(DictionaryType.SPELLING, "sl")
        rule.waitUntil(TIMEOUT_MS) { rule.onAllNodesWithContentDescription("@, afna").fetchSemanticsNodes().isNotEmpty() }
    }

    private fun openEntry(description: String) {
        rule.onNodeWithContentDescription(description).performClick()
        rule.onNodeWithText(s(R.string.dict_action_edit)).performClick()
        waitForText(s(R.string.dict_entry_title_edit))
    }

    private fun openNewEntry() {
        rule.onNodeWithContentDescription(s(R.string.dict_add_entry)).performClick()
        waitForText(s(R.string.dict_entry_title_add))
    }

    /** Two taps in one place, the second while the screens are changing. */
    private fun tapTwice(button: SemanticsMatcher) {
        val place = rule.onNode(button).fetchSemanticsNode().boundsInRoot.center
        rule.mainClock.autoAdvance = false
        rule.onAllNodes(isRoot()).onFirst().performTouchInput { click(place) }
        rule.mainClock.advanceTimeBy(SECOND_TAP_MS)
        rule.onAllNodes(isRoot()).onFirst().performTouchInput { click(place) }
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
    }

    /** The process ends in the background; the system starts the screens again from what they saved. */
    private fun endTheProcess() {
        val state = Bundle()
        screen.pause().stop().saveInstanceState(state)
        // The system keeps a copy, and makes it before the screens are gone
        val copy = Parcel.obtain().apply {
            writeBundle(state)
            setDataPosition(0)
        }
        screen.destroy()
        screen = Robolectric.buildActivity(DictionaryActivity::class.java)
            .setup(copy.readBundle(DictionaryActivity::class.java.classLoader))
        rule.waitForIdle()
    }

    @Test
    fun `an entry being typed stays when the phone is turned`() {
        openNewEntry()
        fields()[0].performTextInput("Sean")
        fields()[1].performTextInput("Šon")

        screen.recreate()

        assertEquals(listOf("Sean", "Šon"), typed())
    }

    @Test
    fun `an entry that is changed is the same one after the process has ended`() {
        showSpellingInSlovenian()
        openEntry("@, afna")
        fields()[1].performTextReplacement("afna, na")

        endTheProcess()

        waitForText(s(R.string.dict_entry_title_edit))
        assertEquals(listOf("@", "afna, na"), typed())
        rule.onNodeWithText(s(R.string.dict_save)).performClick()
        waitForText(s(R.string.dict_notice_saved))
        assertEquals(listOf("." to "pika", "@" to "afna, na"), entries(DictionaryType.SPELLING, "sl"))
        assertEquals(emptyList<Any>(), entries(DictionaryType.MAIN))
    }

    @Test
    fun `a new entry goes into the file it was typed for after the process has ended`() {
        showSpellingInSlovenian()
        openNewEntry()
        fields()[0].performTextInput("#")
        fields()[1].performTextInput("lojtra")

        endTheProcess()

        assertEquals(listOf("#", "lojtra"), typed())
        rule.onNodeWithText(s(R.string.dict_save)).performClick()
        waitForText(s(R.string.dict_notice_added))
        assertEquals(listOf("." to "pika", "@" to "afna", "#" to "lojtra"), entries(DictionaryType.SPELLING, "sl"))
        assertEquals(emptyList<Any>(), entries(DictionaryType.MAIN))
    }

    @Test
    fun `a second tap on Save stores the entry once and leaves the list open`() {
        openNewEntry()
        fields()[0].performTextInput("Sean")
        fields()[1].performTextInput("Šon")

        tapTwice(hasText(s(R.string.dict_save)))

        waitForText(s(R.string.dict_screen_title))
        waitForText(s(R.string.dict_notice_added))
        assertEquals(listOf("Sean" to "Šon"), entries(DictionaryType.MAIN))
    }

    @Test
    fun `a second tap on Back leaves the list open`() {
        openNewEntry()

        tapTwice(SemanticsMatcher.expectValue(SemanticsProperties.ContentDescription, listOf(s(R.string.cd_back_button))))

        waitForText(s(R.string.dict_screen_title))
        assertFalse(screen.get().isFinishing)
    }

    /** TalkBack activates the button it is on, which is there until the screens have changed. */
    @Test
    fun `a second activation of Add opens one form`() {
        val add = rule.onNodeWithContentDescription(s(R.string.dict_add_entry))
        rule.mainClock.autoAdvance = false
        add.performSemanticsAction(SemanticsActions.OnClick)
        rule.mainClock.advanceTimeBy(SECOND_TAP_MS)
        add.performSemanticsAction(SemanticsActions.OnClick)
        rule.mainClock.autoAdvance = true
        waitForText(s(R.string.dict_entry_title_add))

        rule.onNodeWithContentDescription(s(R.string.cd_back_button)).performClick()

        waitForText(s(R.string.dict_screen_title))
        rule.waitForIdle()
        rule.onNodeWithText(s(R.string.dict_entry_title_add)).assertDoesNotExist()
    }

    /** The focus is still on Save then: the error of a field is what TalkBack says by itself. */
    @Test
    fun `a Save that is refused says why`() {
        openNewEntry()

        rule.onNodeWithText(s(R.string.dict_save)).performClick()

        val errors = fields().fetchSemanticsNodes().map { it.config.getOrNull(SemanticsProperties.Error) }
        val empty = s(R.string.dict_error_empty_fields)
        assertEquals(listOf(empty, empty, null), errors)
        assertEquals(emptyList<Any>(), entries(DictionaryType.MAIN))
    }

    private companion object {
        const val TIMEOUT_MS = 30_000L
        /** Within the 700 ms of the change from one screen to the other. */
        const val SECOND_TAP_MS = 200L
    }
}

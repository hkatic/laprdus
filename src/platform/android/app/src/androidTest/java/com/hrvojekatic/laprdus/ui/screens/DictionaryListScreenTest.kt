package com.hrvojekatic.laprdus.ui.screens

import androidx.activity.ComponentActivity
import androidx.annotation.StringRes
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.ui.theme.LaprdusTheme
import com.hrvojekatic.laprdus.viewmodel.DictionaryAction
import com.hrvojekatic.laprdus.viewmodel.DictionaryNotice
import com.hrvojekatic.laprdus.viewmodel.DictionaryUiState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The short message (a snackbar) that confirms an action on a dictionary
 * entry: its text for each action, that TalkBack is told (a polite live
 * region), that it goes by itself and is reported as shown, and that a
 * newer one replaces it. The strings come from the app's resources, so the
 * test passes in any device language.
 */
@RunWith(AndroidJUnit4::class)
class DictionaryListScreenTest {

    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private fun s(@StringRes id: Int): String = rule.activity.getString(id)

    private val entries = listOf(DictionaryEntry(id = "e-1", grapheme = "Facebook", phoneme = "Fejzbuk"))

    private var state by mutableStateOf(DictionaryUiState(isLoading = false, entries = entries))
    private val shown = mutableListOf<Long>()

    private fun show(notice: DictionaryNotice?) {
        state = state.copy(notice = notice)
        rule.setContent {
            LaprdusTheme {
                DictionaryListScreen(
                    uiState = state,
                    onNavigateBack = {},
                    onTypeSelected = {},
                    onLanguageSelected = {},
                    onEntryClick = {},
                    onAddEntry = {},
                    onDeleteEntry = {},
                    onDuplicateEntry = {},
                    onClearError = {},
                    onNoticeShown = { id ->
                        shown += id
                        if (state.notice?.id == id) state = state.copy(notice = null)
                    }
                )
            }
        }
    }

    private val politeLiveRegion =
        SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)

    @Test
    fun noNotice_showsNoMessage() {
        show(null)

        for (id in MESSAGES.values) rule.onAllNodes(hasText(s(id))).assertCountEquals(0)
    }

    @Test
    fun everyAction_hasItsMessage() {
        assertEquals("every action has a message", DictionaryAction.entries.toSet(), MESSAGES.keys)
        show(null)

        var id = 0L
        for ((action, message) in MESSAGES) {
            state = state.copy(notice = DictionaryNotice(action, ++id))
            rule.waitUntil(TIMEOUT_MS) {
                rule.onAllNodes(hasText(s(message))).fetchSemanticsNodes().isNotEmpty()
            }
            rule.onNode(hasText(s(message))).assertIsDisplayed()
        }
    }

    @Test
    fun message_isAnnouncedToTalkBack() {
        show(DictionaryNotice(DictionaryAction.SAVED, 1))

        // The snackbar is a polite live region: TalkBack says its text when
        // it appears, and its focus stays where it was
        val message = hasText(s(R.string.dict_notice_saved))
        rule.waitUntil(TIMEOUT_MS) { rule.onAllNodes(message).fetchSemanticsNodes().isNotEmpty() }
        val announced = rule.onAllNodes(message and (politeLiveRegion or hasAnyAncestor(politeLiveRegion)))
            .fetchSemanticsNodes(atLeastOneRootRequired = false)
        assertTrue("the message is in a polite live region", announced.isNotEmpty())
    }

    @Test
    fun message_goesByItselfAndIsReportedShown() {
        rule.mainClock.autoAdvance = false
        show(DictionaryNotice(DictionaryAction.DELETED, 7))
        val message = hasText(s(R.string.dict_notice_deleted))

        rule.mainClock.advanceTimeBy(1_000)
        rule.onNode(message).assertIsDisplayed()
        assertTrue("not reported while it is shown", shown.isEmpty())

        // No action on it, so it is not kept on screen: well within a minute
        rule.mainClock.advanceTimeBy(60_000)
        rule.onAllNodes(message).assertCountEquals(0)
        assertEquals(listOf(7L), shown)
    }

    @Test
    fun newerNotice_replacesTheMessageOnScreen() {
        rule.mainClock.autoAdvance = false
        show(DictionaryNotice(DictionaryAction.ADDED, 1))
        rule.mainClock.advanceTimeBy(1_000)
        rule.onNode(hasText(s(R.string.dict_notice_added))).assertIsDisplayed()

        state = state.copy(notice = DictionaryNotice(DictionaryAction.DELETED, 2))
        rule.mainClock.advanceTimeBy(1_000)

        rule.onNode(hasText(s(R.string.dict_notice_deleted))).assertIsDisplayed()
        rule.onAllNodes(hasText(s(R.string.dict_notice_added))).assertCountEquals(0)
    }

    private companion object {
        const val TIMEOUT_MS = 5_000L
        val MESSAGES = mapOf(
            DictionaryAction.ADDED to R.string.dict_notice_added,
            DictionaryAction.SAVED to R.string.dict_notice_saved,
            DictionaryAction.DUPLICATED to R.string.dict_notice_duplicated,
            DictionaryAction.DELETED to R.string.dict_notice_deleted,
        )
    }
}

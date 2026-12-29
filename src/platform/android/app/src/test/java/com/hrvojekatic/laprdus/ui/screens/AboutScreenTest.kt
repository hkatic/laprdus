package com.hrvojekatic.laprdus.ui.screens

import android.app.Application
import android.content.Intent
import androidx.activity.ComponentActivity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import com.hrvojekatic.laprdus.R
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The links of the About screen. On a phone without a browser or an e-mail app
 * one of them ended the app's process, and the speech service lives in it: the
 * screen reader fell silent (ISSUES.md I-292).
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [37], application = Application::class, qualifiers = "h1600dp")
class AboutScreenTest {

    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val links = listOf(R.string.about_privacy_policy, R.string.about_license, R.string.about_contact_email)

    private fun follow(link: Int) = rule.onNodeWithContentDescription(rule.activity.getString(link)).performClick()

    @Test
    fun `a link that no app can open says so`() {
        // Starting an activity that no app has throws, as on a phone
        shadowOf(rule.activity.application).checkActivities(true)
        rule.setContent { AboutScreen(onNavigateBack = {}) }

        val message = hasText(rule.activity.getString(R.string.about_no_app))
        for (link in links) {
            follow(link)
            // In the snackbar, a polite live region: TalkBack says it by itself
            val spoken = SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)
            rule.onNode(message and hasAnyAncestor(spoken), useUnmergedTree = true).assertIsDisplayed()
            rule.mainClock.advanceTimeBy(MESSAGE_GONE_MS)
        }
    }

    @Test
    fun `a link is opened by the app for it`() {
        rule.setContent { AboutScreen(onNavigateBack = {}) }

        val opened = links.map { link ->
            follow(link)
            rule.waitForIdle()
            shadowOf(rule.activity).nextStartedActivity.let { "${it.action} ${it.data?.scheme}" }
        }
        assertEquals(
            listOf("${Intent.ACTION_VIEW} https", "${Intent.ACTION_VIEW} https", "${Intent.ACTION_SENDTO} mailto"),
            opened
        )
    }

    private companion object {
        /** Longer than a snackbar stays. */
        const val MESSAGE_GONE_MS = 15_000L
    }
}

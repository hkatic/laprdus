package com.hrvojekatic.laprdus.audio

import android.app.Application
import android.media.AudioTrack
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.Implementation
import org.robolectric.annotation.Implements
import org.robolectric.shadows.ShadowAudioTrack

/**
 * The player of the main screen's preview over a track that starts as
 * Android's does: when its buffer is full, and not before (`AudioTrack.play()`
 * in Android's reference). Every test ends by itself or runs out of time.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [37], application = Application::class, shadows = [AudioPlayerTest.Track::class])
class AudioPlayerTest {

    /** What the tracks of a test were given, and whether they take it. */
    companion object {
        const val BUFFER_FRAMES = 2048
        const val TIMEOUT_MS = 10_000L
        val heard = ArrayList<Short>()
        var refuses = false
    }

    @Implements(AudioTrack::class)
    class Track : ShadowAudioTrack() {
        private var written = 0

        @Implementation
        protected fun native_get_buffer_capacity_frames(): Int = BUFFER_FRAMES

        @Implementation
        protected fun native_write_short(audio: ShortArray, offset: Int, size: Int, format: Int, blocking: Boolean): Int {
            if (refuses) return AudioTrack.ERROR_DEAD_OBJECT
            for (i in offset until offset + size) heard += audio[i]
            written += size
            return size
        }

        @Implementation
        override fun getPlaybackHeadPosition(): Int = if (written < BUFFER_FRAMES) 0 else written
    }

    private val player = AudioPlayer()

    @Before
    fun setup() {
        heard.clear()
        refuses = false
    }

    private fun play(samples: ShortArray) = runBlocking { withTimeout(TIMEOUT_MS) { player.play(samples) } }

    @Test
    fun `a text is played whole`() {
        player.initialize()
        val samples = ShortArray(3 * BUFFER_FRAMES + 5) { (it + 1).toShort() }

        play(samples)

        assertArrayEquals(samples, heard.toShortArray())
    }

    /** ISSUES.md I-295: the main screen that is closed releases the player of the one left. */
    @Test
    fun `a player that another screen released plays again`() {
        player.initialize()
        player.release()

        play(ShortArray(3 * BUFFER_FRAMES) { 7 })

        assertEquals(3 * BUFFER_FRAMES, heard.size)
    }

    /** ISSUES.md I-295: "da" at the highest rate has 1,936 samples, and the track never started. */
    @Test
    fun `a text shorter than the buffer is heard and ends`() {
        player.initialize()

        play(ShortArray(1936) { 7 })

        assertTrue(heard.take(1936).all { it == 7.toShort() })
        assertTrue("the rest is silence", heard.drop(1936).all { it == 0.toShort() })
        assertTrue("${heard.size} frames fill the buffer", heard.size >= BUFFER_FRAMES)
    }

    /** A track the system took away: nothing more is played, so there is no end to wait for. */
    @Test
    fun `a track that takes nothing more ends the playback`() {
        player.initialize()
        refuses = true

        play(ShortArray(3 * BUFFER_FRAMES) { 7 })

        assertTrue(heard.isEmpty())
    }
}
